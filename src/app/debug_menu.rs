//! The debugging menu (B, or Debug in the top bar): the free camera, where
//! it is and what it looks at, a report of the spot, time and weather, parts
//! of the picture to leave out, the flicker finder, distances, and what each
//! part costs the graphics card. Kept on its own branch: not for a release.

use super::debug_keys::{cap, Do, Keys};
use super::*;
use crate::gfx;

struct Spot {
    /// Its place, in words.
    place: String,
    since: Instant,
    /// The picture comes here, once it has been asked for.
    picture: Option<std::sync::mpsc::Receiver<std::sync::Arc<egui::ColorImage>>>,
}

#[derive(Default)]
pub(super) struct DebugMenu {
    pub(super) open: bool,
    /// The world's clock stands still: wind, water, clouds and boats.
    pub(super) frozen: bool,
    /// What each key does while the camera flies, and what the next key
    /// pressed is to do.
    pub(super) keys: Keys,
    pub(super) changing: Option<Do>,
    /// A picture being taken of the spot these words name, since then.
    spot: Option<Spot>,
}

impl DebugMenu {
    pub(super) fn new(keys: Keys) -> DebugMenu {
        DebugMenu {
            keys,
            ..Default::default()
        }
    }
}

impl App {
    pub(super) fn debug_window(&mut self, ctx: &egui::Context) {
        let taking = self.taking_spot();
        self.save_spot(ctx);
        if !self.debug.open || self.tab != Tab::Ride || taking {
            self.debug.changing = None;
            return;
        }
        let mut open = true;
        egui::Window::new("Debugging")
            .open(&mut open)
            .default_pos(Pos2::new(ctx.content_rect().right() - 330.0, 66.0))
            .default_width(296.0)
            .default_height(ctx.content_rect().height() - 90.0)
            .resizable(false)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.set_width(290.0);
                self.debug_camera(ui);
                ui.separator();
                self.debug_costs(ui);
                ui.separator();
                self.debug_parts(ui);
                ui.separator();
                self.debug_flicker(ui);
                ui.separator();
                self.debug_sky(ui);
                ui.separator();
                self.debug_distances(ui);
                ui.separator();
                self.debug_keys(ui);
            });
        self.debug.open = open;
    }

    fn debug_camera(&mut self, ui: &mut egui::Ui) {
        ui.strong("Camera");
        let mut free = self.looking.is_some();
        if checkbox(ui, &mut free, "Free camera (L)").changed() {
            if free {
                self.look_around();
            } else {
                self.stop_looking();
            }
        }
        self.debug_route(ui);
        let route = &self.routes[self.route_idx];
        let Some(look) = self.look() else {
            ui.weak("Turn it on to fly around and to jump along the route.");
            return;
        };
        // Along the course; the camera keeps its place beside the road.
        if let Some(by) = along_slider(ui, route, look.d, "camera") {
            self.look_along(by);
        }
        ui.horizontal(|ui| {
            if ui
                .button(format!(
                    "Report this spot ({})",
                    self.debug.keys.words(Do::Report)
                ))
                .clicked()
            {
                self.report_spot(ui.ctx());
            }
            if ui.button("Onto the road").clicked() {
                self.look_onto_road();
            }
        });
        let seen = self.gpu.looked_at(look.eye, look.yaw, look.tilt);
        ui.weak("In the middle of the view:");
        for k in 0..4 {
            match seen.get(k) {
                Some((d, name)) => ui.label(format!("{name}, {d:.0} m")),
                None if k == 0 => ui.label("nothing that stands on the land"),
                // The menu keeps its height as things come and go.
                None => ui.label(""),
            };
        }
        ui.separator();
        self.debug_rider(ui);
    }

    /// Where the rider is, and moving them.
    fn debug_rider(&mut self, ui: &mut egui::Ui) {
        ui.strong("Rider");
        let can = self.rider_moves();
        ui.add_enabled_ui(can, |ui| {
            let d = self.ride.route_pos();
            let route = &self.routes[self.route_idx];
            if let Some(by) = along_slider(ui, route, d, "rider") {
                self.move_rider(d + by);
            }
        });
        ui.horizontal(|ui| {
            let keys = &self.debug.keys;
            let bring = format!("Bring here ({})", keys.words(Do::BringRider));
            let go = format!("Go to them ({})", keys.words(Do::ToRider));
            if ui.add_enabled(can, egui::Button::new(bring)).clicked() {
                self.bring_rider();
            }
            if ui.button(go).clicked() {
                self.look_at_rider();
            }
        });
        ui.weak(format!(
            "Hold {} / {} to roll them back or on, {} / {} for left or right, {} to turn the \
             pedals. A tap is a centimetre or two; Shift is faster.",
            self.debug.keys.words(Do::RiderBack),
            self.debug.keys.words(Do::RiderOn),
            self.debug.keys.words(Do::RiderLeft),
            self.debug.keys.words(Do::RiderRight),
            self.debug.keys.words(Do::Pedals),
        ));
        if !can {
            ui.weak("They stay where they are in a real ride, which is recorded.");
        }
    }

    /// The free camera's keys, to change.
    fn debug_keys(&mut self, ui: &mut egui::Ui) {
        ui.strong("Keys");
        ui.weak("Press one, then the key you want for it (Esc: as it was).");
        let mut want = self.debug.changing;
        egui::Grid::new("debug-keys").num_columns(2).show(ui, |ui| {
            for (what, label) in Keys::all() {
                ui.label(label);
                let waits = self.debug.changing == Some(what);
                let text = if waits {
                    "press a key…".to_string()
                } else {
                    self.debug.keys.words(what)
                };
                let button = egui::Button::selectable(waits, text)
                    .frame_when_inactive(true)
                    .min_size(Vec2::new(110.0, 0.0));
                if ui.add(button).clicked() {
                    want = if waits { None } else { Some(what) };
                }
                ui.end_row();
            }
        });
        self.debug.changing = want;
        ui.weak("L (camera), B (this menu) and Shift (fly faster) stay as they are.");
        let usual = self.debug.keys == Keys::default();
        if ui
            .add_enabled(!usual, egui::Button::new("Usual keys"))
            .clicked()
        {
            self.debug.keys = Keys::default();
            self.debug.changing = None;
            self.save_keys();
        }
    }

    /// The key pressed for what the menu waits to change, before anything
    /// else hears of it.
    pub(super) fn change_key(&mut self, ctx: &egui::Context) {
        let Some(what) = self.debug.changing else {
            return;
        };
        let mut key = None;
        ctx.input_mut(|i| {
            i.events.retain(|e| match e {
                egui::Event::Key {
                    key: k, pressed, ..
                } => {
                    if *pressed && key.is_none() {
                        key = Some(*k);
                    }
                    false
                }
                _ => true,
            })
        });
        let Some(key) = key else {
            return;
        };
        self.debug.changing = None;
        if key == egui::Key::Escape {
            return;
        }
        if self.debug.keys.set(what, key) {
            self.save_keys();
        } else {
            self.notify(format!("{} stays as it is: choose another", cap(key)));
        }
    }

    fn save_keys(&mut self) {
        if let Err(e) = self.debug.keys.save(&self.paths.data) {
            self.notify(format!("Could not save the keys: {e}"));
        }
    }

    /// Another route to look at (not while a real ride is on).
    fn debug_route(&mut self, ui: &mut egui::Ui) {
        if self.ride_active() && !self.practice() {
            return;
        }
        let now = self.routes[self.route_idx].id.clone();
        let mut want = now.clone();
        egui::ComboBox::from_id_salt("debug-route")
            .width(270.0)
            .selected_text(self.routes[self.route_idx].name.clone())
            .show_ui(ui, |ui| {
                // By scenery, each under its name.
                let mut routes: Vec<&Route> = self.routes.iter().collect();
                routes.sort_by_key(|r| r.scenery.label());
                let mut last = None;
                for r in routes {
                    if last.replace(r.scenery) != Some(r.scenery) {
                        ui.weak(r.scenery.label());
                    }
                    ui.selectable_value(&mut want, r.id.clone(), &r.name);
                }
            });
        if want != now {
            let looking = self.looking.is_some();
            self.choose_route(want);
            if looking {
                self.look_from_start();
            }
        }
    }

    fn debug_sky(&mut self, ui: &mut egui::Ui) {
        ui.strong("Time and weather");
        let s = &mut self.store.settings;
        let mut changed = false;
        ui.horizontal(|ui| {
            for t in TimeOfDay::ALL {
                changed |= ui
                    .selectable_value(&mut s.time_of_day, t, t.label())
                    .changed();
            }
        });
        ui.horizontal(|ui| {
            for w in Weather::ALL {
                changed |= ui.selectable_value(&mut s.weather, w, w.label()).changed();
            }
        });
        if changed {
            self.mark_dirty();
        }
        checkbox(
            ui,
            &mut self.debug.frozen,
            "Stand still (wind, water, clouds)",
        );
    }

    fn debug_parts(&mut self, ui: &mut egui::Ui) {
        ui.strong("Show");
        let d = &mut self.gpu.debug;
        let mut parts = [
            (&mut d.no_trees, "Trees, bushes"),
            (&mut d.no_buildings, "Buildings"),
            (&mut d.no_grass, "Grass"),
            (&mut d.no_flowers, "Wild flowers"),
            (&mut d.no_things, "Other things"),
            (&mut d.no_water, "Water"),
            (&mut d.no_road, "Road"),
            (&mut d.no_land, "Land"),
            (&mut d.no_shadows, "Shadows"),
            (&mut d.no_riders, "Riders"),
        ];
        egui::Grid::new("debug-parts")
            .num_columns(2)
            .show(ui, |ui| {
                for pair in parts.chunks_mut(2) {
                    for (hidden, name) in pair {
                        let mut shown = !**hidden;
                        if checkbox(ui, &mut shown, *name).changed() {
                            **hidden = !shown;
                        }
                    }
                    ui.end_row();
                }
            });
        checkbox(ui, &mut d.wires, "Wires only");
    }

    fn debug_flicker(&mut self, ui: &mut egui::Ui) {
        ui.strong("Flicker finder");
        let d = &mut self.gpu.debug;
        let mut on = d.overlaps > 0;
        if checkbox(ui, &mut on, "Colour surfaces nearly touching")
            .on_hover_text(
                "Pink: two surfaces the graphics card can hardly tell apart from here, so they \
                 flicker as you move. Buildings, things, road and land are looked at; trees, \
                 grass and riders are not. Parts turned off above are left out.",
            )
            .changed()
        {
            d.overlaps = if on { 4 } else { 0 };
        }
        ui.add_enabled_ui(on, |ui| {
            let mut steps = d.overlaps.max(1);
            let slider = egui::Slider::new(&mut steps, 1..=64)
                .logarithmic(true)
                .text("how close");
            if ui.add(slider).changed() && on {
                d.overlaps = steps;
            }
        });
    }

    fn debug_distances(&mut self, ui: &mut egui::Ui) {
        ui.strong("Distances");
        let usual = match self.store.settings.graphics().trees {
            gfx::Graphics::NEAR => 150.0,
            gfx::Graphics::MIDDLE => 200.0,
            _ => 300.0,
        };
        let d = &mut self.gpu.debug;
        let mut flat = d.flat_from.unwrap_or(usual);
        let slider = egui::Slider::new(&mut flat, 20.0..=800.0)
            .fixed_decimals(0)
            .suffix(" m")
            .text("trees turn flat");
        if ui.add(slider).changed() {
            d.flat_from = Some(flat);
        }
        for (v, to, what) in [
            (&mut d.shadow_reach, 0.25..=4.0, "shadows reach"),
            (&mut d.haze, 0.0..=4.0, "haze"),
        ] {
            let slider = egui::Slider::new(v, to)
                .fixed_decimals(2)
                .prefix("× ")
                .text(what);
            ui.add(slider);
        }
        let off = *d == gfx::Debug::default();
        if ui
            .add_enabled(!off, egui::Button::new("Picture as usual"))
            .on_hover_text("Every part shown, usual distances, flicker finder off")
            .clicked()
        {
            *d = gfx::Debug::default();
        }
    }

    /// Report the spot the free camera is at: its place copied, and a
    /// picture of the window saved (`save_spot`) once it is taken.
    pub(super) fn report_spot(&mut self, ctx: &egui::Context) {
        let Some(place) = self.place_words() else {
            return;
        };
        ctx.copy_text(place.clone());
        self.debug.spot = Some(Spot {
            place,
            since: Instant::now(),
            picture: None,
        });
        ctx.request_repaint();
    }

    /// Whether the picture of a spot is being taken: the menu and the keys
    /// make way for it.
    pub(super) fn taking_spot(&self) -> bool {
        self.debug.spot.is_some()
    }

    /// Save the picture asked for, when it comes.
    pub(super) fn save_spot(&mut self, ctx: &egui::Context) {
        let Some(spot) = &mut self.debug.spot else {
            return;
        };
        let Some(taken) = &spot.picture else {
            // Asked for a frame later, when the menu and keys are away.
            let (tx, rx) = std::sync::mpsc::channel();
            let take = egui::ScreenshotCallback::new(move |image| {
                let _ = tx.send(image);
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(take));
            spot.picture = Some(rx);
            ctx.request_repaint();
            return;
        };
        let Ok(picture) = taken.try_recv() else {
            if spot.since.elapsed().as_secs() >= 3 {
                self.debug.spot = None;
                self.notify("Copied this place, but no picture could be taken");
            }
            ctx.request_repaint();
            return;
        };
        let place = spot.place.clone();
        // With the panels away (H), the view alone: a photograph.
        let bare = self.bare_view();
        let picture = match bare {
            Some(view) => std::sync::Arc::new(picture.region(&view, Some(ctx.pixels_per_point()))),
            None => picture,
        };
        let look = self.look();
        let route = &self.routes[self.route_idx];
        let km = look.map_or(0.0, |l| route.along(l.d) / 1000.0);
        let name = format!(
            "{} {}-km-{km:.2}",
            Local::now().format("%Y-%m-%d %H.%M.%S"),
            route.id.replace(|c: char| !c.is_ascii_alphanumeric(), "-"),
        );
        let dir = directories::UserDirs::new()
            .and_then(|d| d.picture_dir().map(|p| p.join("VeloForge")))
            .unwrap_or_else(|| self.paths.data.join("spots"));
        let file = dir.join(format!("{name}.png"));
        let saved = std::fs::create_dir_all(&dir)
            .map_err(|e| e.to_string())
            .and_then(|_| write_png(&file, &picture, &place));
        self.debug.spot = None;
        self.notify(match saved {
            Ok(()) if bare.is_some() => format!("Saved {} (its place is copied)", file.display()),
            Ok(()) => format!(
                "Saved {} (its place is in the picture, and copied)",
                file.display()
            ),
            Err(e) => format!("Copied this place, but its picture was not saved: {e}"),
        });
    }

    fn debug_costs(&mut self, ui: &mut egui::Ui) {
        ui.strong("Each frame (milliseconds)");
        ui.label(match self.frame_rate.shown {
            Some(m) => format!(
                "{:.0} a second, {:.1} ms, slowest {:.1}",
                m.fps, m.avg_ms, m.worst_ms
            ),
            None => String::new(),
        });
        // Dashes until they are measured (not every driver can).
        let ms = self.gpu.gpu_ms().unwrap_or([f32::NAN; gfx::STAGES]);
        let finishing: f32 = ms[gfx::STAGE_FINISHING..].iter().sum();
        egui::Grid::new("debug-costs").show(ui, |ui| {
            for (k, (what, t)) in [
                ("Graphics card", ms.iter().sum()),
                ("Shadows", ms[0]),
                ("Trees, things", ms[1]),
                ("Ground, road", ms[2]),
                ("Grass", ms[3]),
                ("Sky", ms[gfx::STAGE_SKY]),
                ("Water", ms[gfx::STAGE_WATER]),
                ("Finishing", finishing),
            ]
            .into_iter()
            .enumerate()
            {
                ui.weak(what);
                ui.monospace(if t.is_nan() {
                    "     –".to_string()
                } else {
                    format!("{t:6.1}")
                });
                if k % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }
}

/// Write `picture` to `file`, with the words for its place in it too.
fn write_png(
    file: &std::path::Path,
    picture: &egui::ColorImage,
    place: &str,
) -> Result<(), String> {
    let out = std::fs::File::create(file).map_err(|e| e.to_string())?;
    let [w, h] = picture.size;
    let mut png = png::Encoder::new(std::io::BufWriter::new(out), w as u32, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.set_compression(png::Compression::Fast);
    png.add_itxt_chunk("Description".into(), place.into())
        .map_err(|e| e.to_string())?;
    let rgb: Vec<u8> = picture
        .pixels
        .iter()
        .flat_map(|c| [c.r(), c.g(), c.b()])
        .collect();
    png.write_header()
        .and_then(|mut w| w.write_image_data(&rgb))
        .map_err(|e| e.to_string())
}

/// A slider along the course for something at `d`: how far to move it, if
/// it was moved.
fn along_slider(ui: &mut egui::Ui, route: &Route, d: f64, what: &str) -> Option<f64> {
    let at = route.along(d) / 1000.0;
    let mut km = at;
    // (To the last whole 10 m, which it rounds to, before the end: on a loop
    // that is its start, and a slider held there would go round again every
    // frame.)
    let end = ((route.length - 1.0) / 10.0).floor() / 100.0;
    let slider = egui::Slider::new(&mut km, 0.0..=end)
        .fixed_decimals(2)
        .suffix(" km")
        .text(what);
    // (The slider rounds what it shows: that alone moves nothing.)
    (ui.add(slider).changed() && (km - at).abs() > 0.006).then_some((km - at) * 1000.0)
}
