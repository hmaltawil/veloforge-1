//! The History tab and the window showing one saved ride.

use super::*;

/// What a click on a ride in History asks for.
enum RowAction {
    None,
    Open,
    Upload,
    UploadStrava,
    ShowFile,
    Delete,
}

impl App {
    pub(super) fn history_tab(&mut self, ui: &mut egui::Ui) {
        let mut open: Option<usize> = None;
        let mut upload: Option<String> = None;
        let mut strava: Option<String> = None;
        let mut delete = None;
        let mut show_file = None;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            page_title(ui, "History");
            help_tip(
                ui,
                "Every ride you finish, newest first. Click one for its charts and zones. Each \
                 is also saved as a .tcx file you can upload to Strava, intervals.icu, \
                 TrainingPeaks or GoldenCheetah; trends and totals are in Progress.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("Open folder")
                    .on_hover_text(self.paths.activities.display().to_string())
                    .clicked()
                {
                    let _ = std::fs::create_dir_all(&self.paths.activities);
                    crate::platform::open(&self.paths.activities);
                }
            });
        });
        ui.add_space(10.0);
        if self.store.history.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("No rides yet").size(18.0));
                ui.label(
                    RichText::new("Your rides show here once you press Finish.")
                        .color(theme::TEXT_DIM),
                );
            });
            return;
        }
        let units = self.store.settings.units;
        let icu = self.icu_creds.is_set();
        let order = self.find_bar(ui);
        if order.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("No rides found").size(18.0));
                ui.label(
                    RichText::new("Nothing fits this search. Clear shows every ride again.")
                        .color(theme::TEXT_DIM),
                );
            });
            return;
        }
        // How many rides each month has, found or not.
        let month_of = |i: usize| {
            let d = self.store.history[i].start;
            (d.year(), d.month())
        };
        let mut in_month: BTreeMap<(i32, u32), usize> = BTreeMap::new();
        for i in 0..self.store.history.len() {
            *in_month.entry(month_of(i)).or_default() += 1;
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Clear of the scroll bar floating over the right edge.
                ui.set_max_width(ui.available_width() - 14.0);
                let wide = ui.available_width() > 1150.0;
                // Room for where each ride was uploaded, if any is.
                let uploads = icu
                    || self.strava_creds.is_connected()
                    || (self.store.history.iter())
                        .any(|h| h.icu_id.is_some() || h.strava_id.is_some());
                // Newest first, a card for each month.
                for month in order.chunk_by(|&a, &b| month_of(a) == month_of(b)) {
                    let first = &self.store.history[month[0]];
                    let secs: f32 = month.iter().map(|&i| self.store.history[i].secs).sum();
                    let km: f64 = month
                        .iter()
                        .map(|&i| self.store.history[i].distance_m)
                        .sum();
                    let tss: f32 = month.iter().map(|&i| self.store.history[i].tss).sum();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(first.start.format("%B %Y").to_string())
                                .font(theme::semibold(16.0))
                                .color(theme::TEXT),
                        );
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let dot = || RichText::new("  ·  ").color(theme::TEXT_FAINT);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(count_of(month.len(), in_month[&month_of(month[0])]))
                                .color(theme::TEXT_FAINT),
                        );
                        ui.label(dot());
                        ui.label(RichText::new(text::total(secs)).color(theme::measure::TIME));
                        ui.label(dot());
                        ui.label(
                            RichText::new(units.fmt_distance(km, 0))
                                .color(theme::measure::DISTANCE),
                        );
                        ui.label(dot());
                        ui.label(
                            RichText::new(format!("{tss:.0} TSS")).color(theme::measure::LOAD),
                        );
                    });
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(14)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (k, &i) in month.iter().enumerate() {
                                if k > 0 {
                                    let (r, _) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 1.0),
                                        Sense::hover(),
                                    );
                                    ui.painter().hline(
                                        r.x_range().shrink(10.0),
                                        r.center().y,
                                        Stroke::new(1.0, Color32::from_white_alpha(10)),
                                    );
                                }
                                let h = &self.store.history[i];
                                match self.history_row(ui, h, wide, icu, uploads) {
                                    RowAction::Open => open = Some(i),
                                    RowAction::Upload => upload = Some(h.file.clone()),
                                    RowAction::UploadStrava => strava = Some(h.file.clone()),
                                    RowAction::ShowFile => show_file = Some(h.file.clone()),
                                    RowAction::Delete => delete = Some(i),
                                    RowAction::None => {}
                                }
                            }
                        });
                    ui.add_space(18.0);
                }
            });
        if let Some(i) = open {
            self.open_ride(self.store.history[i].clone());
        }
        if let Some(file) = show_file {
            let dir = Path::new(&file)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default();
            crate::platform::open(dir);
        }
        if let Some(i) = delete {
            self.modal = Some(Modal::ConfirmDelete(i));
        }
        if let Some(file) = upload {
            self.icu_upload(&file);
        }
        if let Some(file) = strava {
            self.strava_upload(&file);
        }
    }

    /// The row to find rides with, and the rides it finds, newest first (as
    /// places in the store's history).
    fn find_bar(&mut self, ui: &mut egui::Ui) -> Vec<usize> {
        let history = &self.store.history;
        let order = self.history_find.rides(
            history,
            text::today(),
            |h| self.route_ridden(h),
            |id| self.workout_category(id).map(Category::label),
        );
        let years: std::collections::BTreeSet<i32> =
            history.iter().map(|h| h.start.year()).collect();
        let years: Vec<i32> = years.into_iter().rev().collect();
        let secs: f32 = order.iter().map(|&i| history[i].secs).sum();
        let km: f64 = order.iter().map(|&i| history[i].distance_m).sum();
        let mut count = count_of(order.len(), history.len());
        if !order.is_empty() && ui.available_width() > 1150.0 {
            count += &format!(
                "  ·  {}  ·  {}",
                text::total(secs),
                self.store.settings.units.fmt_distance(km, 0)
            );
        }
        self.history_find.bar(ui, &years, &count);
        ui.add_space(12.0);
        order
    }

    /// The name of the route a ride was on, without its length, if the
    /// route is still there.
    fn route_ridden(&self, h: &Summary) -> Option<String> {
        let id = h.route_id.as_deref()?;
        let name = &self.routes.iter().find(|r| r.id == id)?.name;
        Some(name.split(" · ").next().unwrap_or(name).to_string())
    }

    /// Open a ride from History: its charts, zones and segments.
    pub(super) fn open_ride(&mut self, summary: Summary) {
        let activity = std::fs::read_to_string(&summary.file)
            .map_err(|e| format!("Could not open {}: {e}", summary.file))
            .and_then(|x| crate::activity::parse_tcx(&x).map_err(|e| e.to_string()));
        self.details = Some(RideDetails { summary, activity });
    }

    /// Whether a ride is marked to go to Strava.
    pub(super) fn strava_waits(&self, file: &str) -> bool {
        self.store
            .history
            .iter()
            .any(|h| h.file == file && h.strava_waiting)
    }

    /// One ride in History: its date, name (and anything it measured), its
    /// figures and zones, where it was uploaded, and a menu. Clicking it
    /// opens the ride.
    fn history_row(
        &self,
        ui: &mut egui::Ui,
        h: &ride::Summary,
        wide: bool,
        icu: bool,
        uploads: bool,
    ) -> RowAction {
        let units = self.store.settings.units;
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::click());
        let mut action = if resp.clicked() {
            RowAction::Open
        } else {
            RowAction::None
        };
        // A long history draws only the rides in view.
        if !ui.is_rect_visible(rect) {
            return action;
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        // A painter of its own, so buttons can be added beside the painting.
        let painter = ui.painter().clone();
        let p = &painter;
        if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(8), Color32::from_white_alpha(7));
        }
        let cy = rect.center().y;
        super::home_screen::day_badge(p, Pos2::new(rect.left() + 8.0, cy), h.start.date_naive());

        // On the right, from the edge in: the menu, uploads, zones, figures.
        let mut right = rect.right() - 8.0;
        let menu = Rect::from_center_size(Pos2::new(right - 14.0, cy), Vec2::new(28.0, 28.0));
        right = menu.left() - 10.0;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(menu));
        child.menu_button(RichText::new("⋯").size(16.0), |ui| {
            if self.strava_creds.is_connected()
                && h.strava_id.is_none()
                && !h.strava_waiting
                && ui.button("Upload to Strava").clicked()
            {
                action = RowAction::UploadStrava;
                ui.close();
            }
            if icu
                && h.icu_id.is_none()
                && !h.icu_waiting
                && ui.button("Upload to intervals.icu").clicked()
            {
                action = RowAction::Upload;
                ui.close();
            }
            if ui.button("Show the file").on_hover_text(&h.file).clicked() {
                action = RowAction::ShowFile;
                ui.close();
            }
            if ui
                .button(RichText::new("Delete ride…").color(theme::BAD))
                .on_hover_text(format!("Its file goes to the {TRASH}"))
                .clicked()
            {
                action = RowAction::Delete;
                ui.close();
            }
        });
        // Uploads: a tick where it went, where it is still to go, or a
        // button to send it.
        let status_w = if uploads { 150.0 } else { 0.0 };
        let status = Rect::from_min_max(
            Pos2::new(right - status_w, rect.top()),
            Pos2::new(right, rect.bottom()),
        );
        right = status.left() - 14.0;
        let mut lines: Vec<(&str, Color32)> = Vec::new();
        if h.icu_id.is_some() {
            lines.push(("✓ intervals.icu", theme::GOOD));
        }
        if h.strava_id.is_some() {
            lines.push(("✓ Strava", Color32::from_rgb(252, 120, 60)));
        }
        let waits = |on: bool| if on { "Sending to" } else { "Waiting for" };
        let mut still = Vec::new();
        if h.icu_waiting && icu {
            still.push(format!(
                "{} intervals.icu",
                waits(self.icu_queue.is_sending(&h.file))
            ));
        }
        if h.strava_waiting && self.strava_creds.is_connected() {
            still.push(format!(
                "{} Strava",
                waits(self.strava_queue.is_sending(&h.file))
            ));
        }
        lines.extend(still.iter().map(|s| (s.as_str(), theme::TEXT_DIM)));
        if h.icu_id.is_none() && icu && !h.icu_waiting && lines.is_empty() {
            let b = Rect::from_center_size(
                Pos2::new(status.right() - 60.0, cy),
                Vec2::new(120.0, 24.0),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(b)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            if child
                .small_button("↑ intervals.icu")
                .on_hover_text("Upload this ride to intervals.icu")
                .clicked()
            {
                action = RowAction::Upload;
            }
        } else {
            let n = lines.len() as f32;
            for (k, (text, colour)) in lines.into_iter().enumerate() {
                p.text(
                    Pos2::new(status.right(), cy + (k as f32 - (n - 1.0) / 2.0) * 17.0),
                    Align2::RIGHT_CENTER,
                    text,
                    theme::medium(12.5),
                    colour,
                );
            }
        }
        // The zones, power above heart rate.
        if wide && !h.power_zones.is_empty() {
            let z = Rect::from_min_max(
                Pos2::new(right - 120.0, cy - 8.0),
                Pos2::new(right, cy + 8.0),
            );
            charts::zone_bar(
                p,
                Rect::from_min_size(z.min, Vec2::new(z.width(), 7.0)),
                &h.power_zones,
                power_zone_color,
            );
            charts::zone_bar(
                p,
                Rect::from_min_size(z.min + Vec2::new(0.0, 9.0), Vec2::new(z.width(), 7.0)),
                &h.hr_zones,
                charts::hr_zone_color,
            );
            // Unlabelled on the row, so say what they are under the pointer.
            ui.interact(z.expand(3.0), resp.id.with("zones"), Sense::hover())
                .on_hover_ui(|ui| zone_note(ui, &h.power_zones, &h.hr_zones));
            right = z.left() - 22.0;
        }
        // The figures, each a value over a faint label, right-aligned.
        use theme::measure as m;
        let mut figures = vec![
            ("time", text::total(h.secs), m::TIME),
            ("distance", units.fmt_distance(h.distance_m, 1), m::DISTANCE),
            ("avg power", format!("{:.0} W", h.avg_power), m::POWER),
            ("TSS", format!("{:.0}", h.tss), m::LOAD),
        ];
        if wide {
            figures.insert(3, ("NP", format!("{:.0} W", h.np), m::POWER));
            figures.push((
                "heart rate",
                h.avg_hr.map_or("—".to_string(), |v| format!("{v:.0}")),
                m::HEART,
            ));
        }
        let col = 86.0;
        for (label, value, colour) in figures.iter().rev() {
            p.text(
                Pos2::new(right, cy - 8.0),
                Align2::RIGHT_CENTER,
                value,
                theme::medium(14.5),
                *colour,
            );
            p.text(
                Pos2::new(right, cy + 11.0),
                Align2::RIGHT_CENTER,
                label,
                theme::regular(11.5),
                theme::TEXT_FAINT,
            );
            right -= col;
        }
        // The name, with what the ride measured, and when it was ridden.
        let x = rect.left() + 62.0;
        let room = (right + col - 24.0 - x).max(80.0);
        let g =
            super::home_screen::one_line(p, h.name.clone(), theme::medium(15.0), theme::TEXT, room);
        let name_w = g.size().x;
        p.galley(Pos2::new(x, cy - 10.0 - g.size().y / 2.0), g, theme::TEXT);
        let mut tx = x + name_w + 10.0;
        for (tag, c) in [
            h.ftp_estimate
                .map(|f| (format!("FTP {f:.0} W"), theme::measure::POWER)),
            h.lthr_estimate
                .map(|t| (format!("threshold HR {t:.0}"), theme::measure::HEART)),
        ]
        .into_iter()
        .flatten()
        {
            let g = p.layout_no_wrap(tag, theme::medium(11.5), c);
            let r = Rect::from_min_size(
                Pos2::new(tx, cy - 10.0 - g.size().y / 2.0 - 3.0),
                g.size() + Vec2::new(14.0, 6.0),
            );
            if r.right() > x + room {
                break;
            }
            p.rect_filled(r, CornerRadius::same(255), c.gamma_multiply(0.16));
            p.galley(r.min + Vec2::new(7.0, 3.0), g, c);
            tx = r.right() + 6.0;
        }
        let mut when = text::short_date_time(h.start.naive_local());
        if let Some(route) = self.route_ridden(h) {
            when += &format!("  ·  {route}");
        }
        let g = super::home_screen::one_line(p, when, theme::regular(12.5), theme::TEXT_DIM, room);
        p.galley(
            Pos2::new(x, cy + 10.0 - g.size().y / 2.0),
            g,
            theme::TEXT_DIM,
        );
        action
    }

    pub(super) fn details_window(&mut self, ctx: &egui::Context) {
        let Some(d) = &self.details else { return };
        let mut open = true;
        let ftp = self.store.settings.ftp;
        let s = &d.summary;
        // On Strava already, on its way, or not yet (None: not connected).
        let strava = self.strava_creds.is_connected().then(|| {
            let done = self
                .store
                .history
                .iter()
                .any(|h| h.file == s.file && h.strava_id.is_some());
            (done, self.strava_queue.is_sending(&s.file))
        });
        let waiting = self.strava_waits(&s.file);
        let mut upload = None;
        let mut series = self.store.settings.history_series;
        let mut series_changed = false;
        let wid = egui::Id::unique("ride-details");
        egui::Window::new(RichText::new(&s.name).strong())
            .id(wid)
            .constrain_to(page_rect(ctx))
            .open(&mut open)
            .collapsible(false)
            .default_size([960.0, 640.0])
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                // Never taller than the window it sits in: scroll instead.
                let room = (page_rect(ui.ctx()).height() - 110.0).max(200.0);
                egui::ScrollArea::vertical()
                    .max_height(room)
                    .min_scrolled_height(room.min(820.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(text::long_date_time(s.start.naive_local()))
                                .color(theme::TEXT_DIM),
                        );
                        ui.add_space(10.0);
                        // From the stored training load, so it matches the TSS:
                        // both use the FTP at the time of the ride.
                        let ifac = if s.secs > 0.0 {
                            (s.tss * 36.0 / s.secs).max(0.0).sqrt()
                        } else {
                            0.0
                        };
                        stat_tiles(ui, &ride_figures(s, self.store.settings.units, Some(ifac)));
                        ui.add_space(4.0);
                        match &d.activity {
                            Ok(a) => {
                                inset_card(ui, "", |ui| {
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 230.0),
                                        Sense::hover(),
                                    );
                                    let targets = self.ride_targets(s, a);
                                    // In the chart's corner, across from its legend.
                                    let corner = Rect::from_min_max(
                                        r.min + Vec2::new(0.0, 4.0),
                                        r.right_top() + Vec2::new(-6.0, 32.0),
                                    );
                                    let mut menu = ui.new_child(
                                        egui::UiBuilder::new()
                                            .id_salt("chart-lines")
                                            .max_rect(corner)
                                            .layout(egui::Layout::right_to_left(
                                                egui::Align::Center,
                                            )),
                                    );
                                    charts::ride_chart(
                                        ui.painter(),
                                        r,
                                        &a.samples,
                                        ftp,
                                        targets.as_deref().filter(|_| series.target),
                                        series,
                                        theme::WELL,
                                        resp.hover_pos(),
                                    );
                                    series_changed |=
                                        series_menu(&mut menu, &mut series, targets.is_some());
                                });
                                ui.columns(2, |cols| {
                                    inset_card(&mut cols[0], "Zones", |ui| zone_breakdown(ui, s));
                                    inset_card(&mut cols[1], "Best efforts", |ui| {
                                        let best = crate::activity::best_efforts(&a.samples);
                                        if best.is_empty() {
                                            ui.label(
                                                RichText::new(
                                                    "Ride longer than 5 seconds to see best efforts.",
                                                )
                                                .color(theme::TEXT_DIM),
                                            );
                                        }
                                        egui::Grid::new("best")
                                            .num_columns(3)
                                            .spacing([24.0, 7.0])
                                            .show(ui, |ui| {
                                                for (label, _, w) in best {
                                                    ui.label(label);
                                                    ui.label(
                                                        RichText::new(format!("{w:.0} W"))
                                                            .strong()
                                                            .color(theme::measure::POWER),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{:.0}% of FTP",
                                                            w / ftp.max(1.0) * 100.0
                                                        ))
                                                        .color(theme::TEXT_FAINT),
                                                    );
                                                    ui.end_row();
                                                }
                                            });
                                    });
                                });
                            }
                            Err(e) => {
                                ui.colored_label(Color32::from_rgb(240, 150, 80), e);
                            }
                        }
                        self.segment_results(ui, s);
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Show the file").on_hover_text(&s.file).clicked() {
                                let dir = Path::new(&s.file)
                                    .parent()
                                    .map(|p| p.to_path_buf())
                                    .unwrap_or_default();
                                crate::platform::open(dir);
                            }
                            match strava {
                                Some((true, _)) => {
                                    ui.colored_label(theme::GOOD, "✓ On Strava");
                                }
                                Some((false, true)) => {
                                    ui.spinner();
                                    ui.label("Uploading to Strava…");
                                }
                                Some((false, false)) if waiting => {
                                    ui.label(
                                        RichText::new("Waiting for Strava").color(theme::TEXT_DIM),
                                    )
                                    .on_hover_text(
                                        "It goes by itself as soon as Strava can be reached",
                                    );
                                }
                                Some((false, false)) if ui.button("Upload to Strava").clicked() => {
                                    upload = Some(s.file.clone());
                                }
                                _ => {}
                            }
                        });
                    });
            });
        if series_changed {
            self.store.settings.history_series = series;
            self.mark_dirty();
        }
        if let Some(file) = upload {
            self.strava_upload(&file);
        }
        if !open {
            self.details = None;
        }
    }
}

/// "12 rides", or "3 of 12 rides" when only some of them are shown.
fn count_of(shown: usize, of: usize) -> String {
    let rides = if of == 1 { "ride" } else { "rides" };
    if shown == of {
        format!("{of} {rides}")
    } else {
        format!("{shown} of {of} {rides}")
    }
}

/// A ride's headline figures, as the finish window and the ride's details
/// show them: time, distance, climbing (if any), power, intensity (if
/// given), load and work, and heart rate and cadence where measured.
pub(super) fn ride_figures(
    s: &ride::Summary,
    units: crate::units::Units,
    intensity: Option<f32>,
) -> Vec<(&'static str, String, Color32)> {
    use theme::measure as m;
    let mut v = vec![
        ("Time", text::total(s.secs), m::TIME),
        ("Distance", units.fmt_distance(s.distance_m, 2), m::DISTANCE),
    ];
    // No climbing (a workout or heart rate ride): left out rather than "0 m".
    if s.ascent_m >= 0.5 {
        v.push(("Climbing", units.fmt_height(s.ascent_m), m::CLIMB));
    }
    v.push(("Avg power", format!("{:.0} W", s.avg_power), m::POWER));
    v.push(("Normalized", format!("{:.0} W", s.np), m::POWER));
    if let Some(i) = intensity {
        v.push(("Intensity", format!("{i:.2}"), m::LOAD));
    }
    v.push(("TSS", format!("{:.0}", s.tss), m::LOAD));
    v.push(("Work", format!("{:.0} kJ", s.kj), m::WORK));
    if let Some(h) = s.avg_hr {
        v.push(("Avg HR", format!("{h:.0} bpm"), m::HEART));
    }
    if let Some(h) = s.max_hr {
        v.push(("Max HR", format!("{h:.0} bpm"), m::HEART));
    }
    if let Some(c) = s.avg_cadence {
        v.push(("Cadence", format!("{c:.0} rpm"), m::CADENCE));
    }
    v
}

/// The note under the pointer on a ride's two zone bars: which is which,
/// and the share of the ride in each zone that has any.
fn zone_note(ui: &mut egui::Ui, power: &[f32], hr: &[f32]) {
    let shares = |secs: &[f32], names: &[&str]| -> String {
        let total: f32 = secs.iter().sum();
        if total <= 0.0 {
            return "none recorded".into();
        }
        secs.iter()
            .zip(names)
            .filter(|(s, _)| **s / total >= 0.01)
            .map(|(s, n)| format!("{} {:.0}%", n, s / total * 100.0))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let zones = ["Z1", "Z2", "Z3", "Z4", "Z5", "Z6", "Z7"];
    ui.label(RichText::new("Time in zones").strong());
    ui.label(format!("Power, above: {}", shares(power, &zones)));
    ui.label(format!("Heart rate, below: {}", shares(hr, &zones)));
}
