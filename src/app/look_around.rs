//! Looking around: flying a free camera through the 3D view (`look.rs`),
//! with the ride paused meanwhile, its keys, and the panels that say where
//! it is.

use super::*;
use crate::gfx::Glass;
use crate::look::{Flight, Look, Wish};

/// The free camera, from L until L again.
pub(super) struct LookAround {
    flight: Flight,
    /// What the keys held ask for this frame.
    wish: Wish,
    /// The route looked at; choosing another ends it.
    route_id: String,
    /// It paused the ride, which goes on afterwards.
    paused: bool,
    /// The panels over the view are put away (H).
    bare: bool,
}

/// How far one press moves along the road (metres).
const JUMP: f64 = 250.0;
/// How far dragging turns the camera (radians a point).
const DRAG: f64 = 0.0035;

const MARGIN: f32 = 14.0;
const PAD: f32 = 14.0;
const PLACE: Vec2 = Vec2::new(280.0, 141.0);
const KEYS: &str = "Drag or arrow keys: look  ·  W A S D: fly  ·  E / Q: up / down  ·  \
                    Shift: faster  ·  + / -: speed  ·  ] / [ or Page Up / Down: along the road  ·  \
                    T: time of day  ·  Space: ride on / pause  ·  P: report this spot (picture and place)  ·  \
                    H: hide these  ·  B: debugging menu  ·  L: back to the rider";

impl App {
    /// Whether the detailed 3D world is what the ride screen shows.
    pub(super) fn detailed_3d(&self) -> bool {
        let s = &self.store.settings;
        s.view_3d && s.gpu_3d && self.gpu_capable && self.gpu.error().is_none()
    }

    /// Start looking around, from where the camera is now; the ride waits.
    pub(super) fn look_around(&mut self) {
        if !self.detailed_3d() {
            self.notify("Looking around needs the detailed 3D view (Settings → Display)");
            return;
        }
        let route = &self.routes[self.route_idx];
        let d = self.still.unwrap_or(self.ride.route_pos());
        let rig = self.store.settings.camera.rig(route, d, crate::world::LANE);
        self.look_from(Look::at(route, rig.0, rig.1, d));
    }

    /// Look around from `look`; the ride waits.
    pub(super) fn look_from(&mut self, look: Look) {
        let paused = self.ride.state == ride::State::Running;
        if paused {
            self.ride.state = ride::State::Paused;
        }
        self.looking = Some(LookAround {
            flight: Flight::new(look),
            wish: Wish::default(),
            route_id: self.routes[self.route_idx].id.clone(),
            paused,
            bare: false,
        });
    }

    /// Back to the rider, the ride going on if looking around paused it.
    pub(super) fn stop_looking(&mut self) {
        let Some(l) = self.looking.take() else {
            return;
        };
        if l.paused && self.ride.state == ride::State::Paused {
            self.ride_action(crate::remote::Action::Toggle);
        }
    }

    /// The free camera, while it is out.
    pub(super) fn look(&self) -> Option<Look> {
        self.looking.as_ref().map(|l| l.flight.look)
    }

    /// Whether the free camera is moving (the view is then drawn at its
    /// full rate).
    pub(super) fn look_moves(&self) -> bool {
        self.looking
            .as_ref()
            .is_some_and(|l| l.flight.moving() || l.wish != Wish::default())
    }

    /// Another route, or no 3D view any more: nothing to look around in.
    pub(super) fn check_looking(&mut self) {
        let route = &self.routes[self.route_idx].id;
        if self.looking.as_ref().is_some_and(|l| l.route_id != *route) || !self.detailed_3d() {
            self.stop_looking();
        }
    }

    /// The keys while looking around. `listen`: they are meant for it (no
    /// dialog is open, nothing is being typed).
    pub(super) fn look_keys(&mut self, ctx: &egui::Context, listen: bool) {
        use egui::Key;
        let Some(l) = &mut self.looking else {
            return;
        };
        l.wish = Wish::default();
        if !listen {
            return;
        }
        let pressed = |keys: &[Key]| {
            ctx.input_mut(|i| {
                // With Shift too: it is held to fly faster.
                keys.iter()
                    .map(|&k| {
                        i.count_and_consume_key(egui::Modifiers::NONE, k)
                            + i.count_and_consume_key(egui::Modifiers::SHIFT, k)
                    })
                    .sum::<usize>() as i32
            })
        };
        l.wish = ctx.input(|i| {
            let held = |keys: &[Key]| f64::from(u8::from(keys.iter().any(|&k| i.key_down(k))));
            // Ctrl+C and the like are not for flying.
            if i.modifiers.command || i.modifiers.alt {
                return Wish::default();
            }
            Wish {
                ahead: held(&[Key::W]) - held(&[Key::S]),
                right: held(&[Key::D]) - held(&[Key::A]),
                up: held(&[Key::E]) - held(&[Key::Q]),
                turn: held(&[Key::ArrowRight]) - held(&[Key::ArrowLeft]),
                tilt: held(&[Key::ArrowUp]) - held(&[Key::ArrowDown]),
                hurry: i.modifiers.shift,
            }
        });
        let faster = pressed(&[Key::Plus, Key::Equals]) - pressed(&[Key::Minus]);
        l.flight.change_speed(faster);
        let jumps = pressed(&[Key::CloseBracket, Key::PageUp])
            - pressed(&[Key::OpenBracket, Key::PageDown]);
        if jumps != 0 {
            self.look_along(JUMP * jumps as f64);
        }
        if pressed(&[Key::H]) % 2 == 1 {
            if let Some(l) = &mut self.looking {
                l.bare = !l.bare;
            }
        }
        if pressed(&[Key::P]) > 0 {
            self.report_spot(ctx);
        }
        if pressed(&[Key::T]) > 0 {
            let s = &mut self.store.settings;
            let all = TimeOfDay::ALL;
            let i = all.iter().position(|&t| t == s.time_of_day).unwrap_or(0);
            s.time_of_day = all[(i + 1) % all.len()];
            self.mark_dirty();
        }
        if pressed(&[Key::Space]) % 2 == 1 {
            // The rider rides on, or waits, as you say from now on.
            if let Some(l) = &mut self.looking {
                l.paused = false;
            }
            self.ride_action(crate::remote::Action::Toggle);
        }
        if pressed(&[Key::L, Key::Escape, Key::C]) > 0 {
            self.stop_looking();
        }
    }

    /// Move the free camera `by` metres along the road, as it is beside it.
    pub(super) fn look_along(&mut self, by: f64) {
        if let Some(l) = &mut self.looking {
            let gpu = &self.gpu;
            let route = &self.routes[self.route_idx];
            l.flight.along(route, by, |x, z| gpu.ground(x, z));
        }
    }

    /// Put the free camera on the road, looking along it.
    pub(super) fn look_onto_road(&mut self) {
        if let Some(l) = &mut self.looking {
            l.flight.onto_road(&self.routes[self.route_idx]);
        }
    }

    /// The free camera on a route just chosen: at its start.
    pub(super) fn look_from_start(&mut self) {
        let paused = self.looking.as_ref().is_some_and(|l| l.paused);
        let route = &self.routes[self.route_idx];
        let (eye, target) =
            crate::world::Camera::Chase.rig(route, ride::START_OFFSET, crate::world::LANE);
        self.look_from(Look::at(route, eye, target, 0.0));
        if let Some(l) = &mut self.looking {
            l.paused |= paused;
        }
    }

    /// Where the free camera is, in words and as arguments that open the
    /// app there, and what it looks at.
    pub(super) fn place_words(&self) -> Option<String> {
        let look = self.look()?;
        let s = &self.store.settings;
        let mut place = format!(
            "{}\n{}, {}",
            look.describe(&self.routes[self.route_idx]),
            s.time_of_day.label(),
            s.weather.label()
        );
        let seen = self.gpu.looked_at(look.eye, look.yaw, look.tilt);
        let seen: Vec<String> = (seen.iter().take(3))
            .map(|(d, name)| format!("{name} {d:.0} m"))
            .collect();
        if !seen.is_empty() {
            place += &format!("; looking at: {}", seen.join(", "));
        }
        Some(place)
    }

    /// Fly on for this frame, `dt` seconds.
    pub(super) fn fly(&mut self, ui: &egui::Ui, view: Rect, dt: f64) {
        let Some(l) = &mut self.looking else {
            return;
        };
        let drag = ui.interact(view, ui.scope_id().with("look-around"), Sense::drag());
        if drag.dragged() {
            let by = drag.drag_delta();
            l.flight.turn(by.x as f64 * DRAG, -by.y as f64 * DRAG);
        }
        let gpu = &self.gpu;
        let route = &self.routes[self.route_idx];
        l.flight.step(route, l.wish, dt, |x, z| gpu.ground(x, z));
    }

    /// The panels while looking around: the place, and the keys.
    pub(super) fn look_panels(&self, painter: &egui::Painter, view: Rect) -> Vec<Glass> {
        if self.looking.as_ref().is_none_or(|l| l.bare) {
            return Vec::new();
        }
        let place = Rect::from_min_size(view.min + Vec2::splat(MARGIN), PLACE);
        if self.taking_spot() {
            return vec![(place, 14.0)];
        }
        let keys = keys_text(painter, view).size() + Vec2::new(2.0 * PAD, 18.0);
        let keys = Rect::from_min_size(
            Pos2::new(
                view.center().x - keys.x / 2.0,
                view.bottom() - MARGIN - keys.y,
            ),
            keys,
        );
        vec![(place, 14.0), (keys, 14.0)]
    }

    pub(super) fn look_hud(&self, painter: &egui::Painter, view: Rect, frosted: bool) {
        let Some(l) = &self.looking else {
            return;
        };
        let panels = self.look_panels(painter, view);
        let Some(&(place, _)) = panels.first() else {
            return;
        };
        for &(r, radius) in &panels {
            theme::glass(painter, r, radius, frosted);
        }
        let units = self.store.settings.units;
        let route = &self.routes[self.route_idx];
        let look = &l.flight.look;
        let (aside, up) = look.beside_road(route);
        let side = if aside < 0.0 { "left" } else { "right" };
        let x = place.left() + PAD;
        let inside = painter.with_clip_rect(place.shrink2(Vec2::new(PAD, 0.0)));
        let line = |y: f32, text: String, font, colour| {
            inside.text(
                Pos2::new(x, place.top() + y),
                Align2::LEFT_TOP,
                text,
                font,
                colour,
            );
        };
        let name = units.route_name(&route.name);
        line(12.0, name, theme::medium(12.0), theme::TEXT_DIM);
        line(
            29.0,
            units.fmt_distance(route.along(look.d), 2),
            theme::bold(28.0),
            Color32::WHITE,
        );
        line(
            69.0,
            format!(
                "{} {side} of the road, {} above it",
                units.fmt_height(aside.abs()),
                units.fmt_height(up)
            ),
            theme::regular(12.5),
            theme::TEXT,
        );
        let waits = match self.ride.state {
            ride::State::Paused => "  ·  ride paused",
            _ => "",
        };
        line(
            90.0,
            format!(
                "Flying at {}{waits}",
                units.fmt_speed(l.flight.speed() * 3.6)
            ),
            theme::regular(12.5),
            theme::TEXT_DIM,
        );
        // As `--look` takes it, so a picture of the view tells its place.
        line(
            110.0,
            format!("at {}", look.arg()),
            theme::regular(11.5),
            theme::TEXT_FAINT,
        );
        let Some((keys, _)) = panels.get(1) else {
            return;
        };
        let text = keys_text(painter, view);
        painter.galley(keys.min + Vec2::new(PAD, 9.0), text, theme::TEXT);
    }
}

fn keys_text(painter: &egui::Painter, view: Rect) -> std::sync::Arc<egui::Galley> {
    painter.layout(
        KEYS.to_string(),
        theme::regular(12.5),
        theme::TEXT,
        (view.width() - 2.0 * (MARGIN + PAD)).min(900.0),
    )
}
