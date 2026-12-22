//! Talking to other services: intervals.icu, Strava, the update check and
//! the phone remote.

use super::*;

impl App {
    pub(super) fn start_remote(&mut self) {
        self.remote = None;
        let s = &mut self.store.settings;
        if s.remote_token.is_empty() {
            s.remote_token = crate::remote::new_token();
            self.dirty = true;
        }
        let ctx = self.egui_ctx.clone();
        let port = s.remote_port;
        match crate::remote::Remote::start(port, s.remote_token.clone(), move || {
            ctx.request_repaint()
        }) {
            Ok(r) => {
                self.remote_url = r.url();
                self.remote_error = None;
                self.remote = Some(r);
                self.log_line(format!("Phone remote listening on port {port}"));
            }
            Err(e) => {
                let msg = if e.kind() == std::io::ErrorKind::AddrInUse {
                    format!(
                        "Port {port} is already in use. Is VeloForge already open in another window?"
                    )
                } else {
                    format!("Could not start the phone remote: {e}")
                };
                self.log_line(msg.clone());
                self.remote_error = Some(msg);
            }
        }
    }

    /// Handle phone actions and publish the ride state for the phone.
    pub(super) fn pump_remote(&mut self, ctx: &egui::Context) {
        let Some(r) = &self.remote else { return };
        let actions: Vec<_> = r.rx.try_iter().collect();
        let acted = !actions.is_empty();
        for a in actions {
            // The phone shows Resume and Done in place of Start then: this
            // was Pause, pressed just as the ride finished, and another ride
            // started now would mean the finished one can't be taken back.
            if a == crate::remote::Action::Toggle && self.resume_left().is_some() {
                self.notify("Ride finished: press Resume ride or Done");
                continue;
            }
            self.ride_action(a);
        }
        // After a button press, answer at once so the phone shows the result.
        if acted || self.remote_pushed.elapsed().as_millis() >= 150 {
            self.remote_pushed = Instant::now();
            // As on the ride screen, the ride just finished stays up while
            // it can be taken back.
            let resume_left = self.resume_left();
            self.show_finished();
            let state = self.remote_state(resume_left);
            self.hide_finished();
            if let Some(r) = &self.remote {
                r.set_state(state);
            }
        }
        let Some(r) = &self.remote else { return };
        if r.phone_connected() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// Live numbers and controls for the phone page, as JSON. `resume_left`:
    /// the seconds left to take back the ride just finished, if it is that
    /// one on screen.
    fn remote_state(&self, resume_left: Option<f32>) -> String {
        let live = resume_left.is_none();
        let s = &self.store.settings;
        let ftp = s.ftp;
        let hex = |c: Color32| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        let power = self.metrics.power3s();
        let hr = fresh(&self.metrics.hr);
        let target = self.ride.target_watts(ftp).filter(|_| live);
        let t = self.ride.workout_time() as f32;
        let interval = match (&self.ride.workout, self.ride.mode) {
            (Some(w), Mode::Workout) if self.ride.workout_done() => Some(serde_json::json!({
                "label": w.name,
                "now": "Workout complete!",
                "next": "Keep spinning to cool down, then finish",
                "progress": 1.0,
                "color": "#78dc8c",
            })),
            (Some(w), Mode::Workout) => workout::segment_index(&self.ride.segs, t).map(|i| {
                let seg = self.ride.segs[i];
                // The phone's cadence tile shows the current cadence target,
                // so this big line stays short enough not to wrap.
                let now = if seg.free {
                    "Free ride".to_string()
                } else {
                    format!("{:.0} W", seg.at(t) * self.ride.intensity * ftp)
                };
                let next = self.ride.next_step(i, ftp);
                let col = if seg.free {
                    Color32::GRAY
                } else {
                    charts::zone_color(seg.at(t))
                };
                serde_json::json!({
                    "label": format!("{} · {}/{}", w.name, i + 1, self.ride.segs.len()),
                    "now": format!("{now} · {} left", fmt_clock((seg.end() - t).ceil() as f64)),
                    "next": next.unwrap_or_else(|| "Last interval".into()),
                    "progress": (t - seg.start) / seg.secs,
                    "color": hex(col),
                })
            }),
            _ => None,
        }
        .filter(|_| live);
        let (adjust_label, adjust_value) = match self.ride.mode {
            Mode::Workout => ("Intensity", format!("{:.0}%", self.ride.intensity * 100.0)),
            Mode::Slope => (
                "Slope",
                format!("{}%", text::signed(self.ride.manual_grade, 1)),
            ),
            Mode::Route => (
                "Trainer difficulty",
                format!("{:.0}%", s.difficulty * 100.0),
            ),
            Mode::HeartRate => (
                "Target heart rate",
                format!("{:.0} bpm", self.ride.hr_control.target_bpm),
            ),
        };
        let companion = self
            .companion_status()
            .filter(|_| live)
            .map(|(title, value, unit, _)| {
                let who = title.split(" · ").next().unwrap_or("").to_lowercase();
                let mut who = who.chars();
                let who: String = who
                    .next()
                    .map(|c| c.to_uppercase().chain(who).collect())
                    .unwrap_or_default();
                format!("{who} {value} {unit}")
            });
        let grade = if self.ride.mode == Mode::Slope {
            self.ride.manual_grade as f64
        } else {
            self.routes[self.route_idx].grade(self.ride.route_pos())
        };
        serde_json::json!({
            "state": match self.ride.state {
                ride::State::Ready => "ready",
                ride::State::Running => "running",
                ride::State::Paused => "paused",
            },
            "finished": resume_left.map(|left| serde_json::json!({
                "title": if self.finished_file().is_some() {
                    "Ride saved"
                } else {
                    "Practice ride finished (not saved)"
                },
                "left": left.ceil(),
            })),
            "title": format!(
                "{} · {}",
                self.ride.title(),
                self.store.settings.units.route_name(&self.routes[self.route_idx].name)
            ),
            "power": power.map(f32::round),
            "power_color": power.map(|p| hex(charts::zone_color(p / ftp))),
            "hr": hr.map(f32::round),
            "hr_color": hr.map(|h| hex(charts::hr_zone_color(s.hr_zones().zone(h)))),
            "target": target,
            "target_color": target.map(|t| hex(charts::zone_color(t / ftp))),
            "cadence": fresh(&self.metrics.cadence).map(f32::round),
            "cadence_target": self.ride.target_cadence().filter(|_| live).map(f32::round),
            "speed": s.units.speed(self.ride.speed * 3.6),
            "speed_unit": s.units.speed_unit(),
            "distance_unit": s.units.distance_unit(),
            "grade": grade,
            "grade_color": hex(charts::grade_color(grade as f32)),
            "draft": (self.ride.draft >= 0.02).then(|| (self.ride.draft * 100.0).round()),
            "segment": self.segment_lines().into_iter().take(if live { 2 } else { 0 }).map(|l| l.0).collect::<Vec<_>>(),
            "notice": self
                .toast
                .as_ref()
                .filter(|(_, at)| at.elapsed().as_secs_f32() < 5.0)
                .map(|(m, _)| m.clone()),
            "camera": s.camera.label(),
            "time": fmt_clock(self.ride.elapsed),
            "distance": s.units.distance(self.ride.distance),
            "interval": interval,
            "companion": companion,
            "can_start": self.can_start(),
            "can_skip": live && self.ride.mode == Mode::Workout && self.ride_active() && !self.ride.workout_done(),
            "adjust_label": adjust_label,
            "adjust_value": adjust_value,
            "view_3d": s.view_3d,
            // The phone has room for the teeth; the gear number and any
            // note go in the caption above.
            "gear": self.gear_status().map(|_| crate::gears::teeth(s.gear)),
            "gear_note": self.gear_status().map(|(_, note, _)| {
                let n = format!("Gear {}/{}", crate::gears::clamp(s.gear) + 1, crate::gears::GEARS.len());
                match note {
                    Some(note) => format!("{n} · {note}"),
                    None => n,
                }
            }),
        })
        .to_string()
    }

    pub(super) fn icu_sync(&mut self) {
        if !self.icu_creds.is_set() || !self.store.settings.icu_sync_plan {
            return;
        }
        let today = Local::now().date_naive();
        self.icu_busy = true;
        self.icu_last_sync = Some(Instant::now());
        self.icu.send(crate::icu::Request::Sync {
            creds: self.icu_creds.clone(),
            oldest: today - Duration::days(1),
            newest: today + Duration::days(28),
        });
    }

    /// The rider asked for this ride to go to intervals.icu.
    pub(super) fn icu_upload(&mut self, file: &str) {
        if let Some(h) = self.store.history.iter_mut().find(|h| h.file == file) {
            h.icu_waiting = true;
            self.icu_queue.hurry();
            self.mark_dirty();
        }
    }

    /// The rider asked for this ride to go to Strava.
    pub(super) fn strava_upload(&mut self, file: &str) {
        if let Some(h) = self.store.history.iter_mut().find(|h| h.file == file) {
            h.strava_waiting = true;
            self.strava_queue.hurry();
            self.mark_dirty();
        }
    }

    /// Send the next ride waiting to go to each service, when it is time
    /// to. The ride just finished waits until it can no longer be resumed,
    /// so a ride taken back never reaches Strava or intervals.icu half done.
    pub(super) fn send_waiting(&mut self) {
        if self.second_window() {
            return;
        }
        let held = self.finished_file().map(String::from);
        let now = Instant::now();
        let history = &self.store.history;
        let free = |h: &&Summary| Some(&h.file) != held.as_ref();
        let icu = self.icu_creds.is_set().then(|| {
            let waiting = history.iter().filter(free).filter(|h| h.icu_waiting);
            self.icu_queue.next(waiting.map(|h| h.file.as_str()), now)
        });
        let strava = self.strava_creds.is_connected().then(|| {
            let waiting = history.iter().filter(free).filter(|h| h.strava_waiting);
            self.strava_queue
                .next(waiting.map(|h| h.file.as_str()), now)
        });
        let ride = |file: Option<Option<&str>>| {
            let file = file.flatten()?;
            history
                .iter()
                .find(|h| h.file == file)
                .map(|h| (h.file.clone(), h.name.clone()))
        };
        let (icu, strava) = (ride(icu), ride(strava));
        if let Some((file, name)) = icu {
            self.log_line(format!("Uploading “{name}” to intervals.icu…"));
            self.icu_queue.sent(file.clone());
            self.icu.send(crate::icu::Request::Upload {
                creds: self.icu_creds.clone(),
                file,
                name,
            });
        }
        if let Some((key, name)) = strava {
            // As its FIT file where there is one.
            let fit = Path::new(&key).with_extension("fit");
            let file = if fit.exists() {
                fit.display().to_string()
            } else {
                key.clone()
            };
            self.log_line(format!("Uploading “{name}” to Strava…"));
            self.strava_queue.sent(key.clone());
            self.strava.send(crate::strava::Request::Upload {
                creds: self.strava_creds.clone(),
                file,
                name,
                key,
            });
        }
    }

    /// An upload did not work: say so, once for each ride, and whether it
    /// goes by itself later.
    fn upload_failed(&mut self, file: &str, service: &str, f: &crate::upload::Failure) {
        self.log_line(format!("Upload to {service} failed: {}", f.why));
        if f.again == crate::upload::Again::Never {
            self.notify(format!("Upload to {service} failed: {}", f.why));
        } else if self.told_waiting.insert(format!("{service} {file}")) {
            self.notify(match f.again {
                crate::upload::Again::Later => format!(
                    "Couldn't reach {service} just now. Your ride is saved, and goes there by itself later."
                ),
                _ => format!("{} Your ride goes there once that is done.", f.why),
            });
        }
    }

    /// Asked to close with rides on their way: wait for them, for a while
    /// (they would go the next time the app opens, but that may be days).
    /// Asked again, it closes at once.
    pub(super) fn wait_to_close(&mut self, ctx: &egui::Context) {
        const LIMIT: f32 = 25.0;
        let asked = ctx.input(|i| i.viewport().close_requested());
        if asked && self.closing.is_none() && self.bench.is_none() {
            if self.ride_active() && self.ride.samples.len() >= 10 {
                self.finish_ride();
            }
            // Closing is final: no Resume after this.
            self.settle_finish();
            self.send_waiting();
            if self.icu_queue.busy() || self.strava_queue.busy() {
                self.closing = Some(Instant::now());
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            return;
        }
        if let Some(since) = self.closing {
            let busy = self.icu_queue.busy() || self.strava_queue.busy();
            if !busy || since.elapsed().as_secs_f32() > LIMIT {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// "Sending your ride": what the window is waiting for before it closes.
    pub(super) fn closing_card(&mut self, ctx: &egui::Context) {
        if self.closing.is_none() {
            return;
        }
        let to = match (self.strava_queue.busy(), self.icu_queue.busy()) {
            (true, true) => "Strava and intervals.icu",
            (false, true) => "intervals.icu",
            _ => "Strava",
        };
        egui::Area::new(egui::Id::unique("closing"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_CENTER, [0.0, -60.0])
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(20)
                    .show(ui, |ui| {
                        ui.set_width(340.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Sending your ride").size(20.0).strong());
                            ui.add_space(4.0);
                            ui.label(format!("VeloForge closes once it is on {to}."));
                            ui.add_space(8.0);
                            ui.spinner();
                            ui.add_space(8.0);
                            if ui
                                .button("Close now")
                                .on_hover_text("It goes the next time you open VeloForge")
                                .clicked()
                            {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    });
            });
    }

    pub(super) fn pump_strava(&mut self) {
        use crate::strava::Reply;
        while let Ok(reply) = self.strava.rx.try_recv() {
            match reply {
                Reply::Connected(Ok(creds)) => {
                    self.strava_busy = false;
                    let who = if creds.athlete.is_empty() {
                        "Connected".to_string()
                    } else {
                        format!("Connected as {}", creds.athlete)
                    };
                    self.log_line(format!("Strava: {who}"));
                    self.strava_status = Some(Ok(who));
                    if let Err(e) = creds.save(&self.paths.strava_file()) {
                        self.notify(format!("Could not save the Strava connection: {e}"));
                    }
                    self.strava_edit = creds.clone();
                    self.strava_creds = creds;
                    self.strava_queue.hurry();
                }
                Reply::Connected(Err(e)) => {
                    self.strava_busy = false;
                    self.log_line(format!("Strava: {e}"));
                    self.strava_status = Some(Err(e));
                }
                Reply::Uploaded { key, result, creds } => {
                    if let Some(c) = creds {
                        let _ = c.save(&self.paths.strava_file());
                        self.strava_creds = c;
                    }
                    let name = self
                        .store
                        .history
                        .iter()
                        .find(|h| h.file == key)
                        .map(|h| h.name.clone())
                        .unwrap_or_default();
                    match result {
                        Ok(id) => {
                            self.strava_queue.arrived(&key);
                            if let Some(h) = self.store.history.iter_mut().find(|h| h.file == key) {
                                h.strava_id = Some(id);
                                h.strava_waiting = false;
                            }
                            if let Some(Modal::Saved(s)) = &mut self.modal {
                                if s.file == key {
                                    s.strava_id = Some(String::new());
                                }
                            }
                            self.mark_dirty();
                            self.log_line(format!("Uploaded “{name}” to Strava"));
                            self.notify("Ride uploaded to Strava");
                        }
                        Err(f) => {
                            self.strava_queue.failed(&key, f.again);
                            if f.again == crate::upload::Again::Never {
                                if let Some(h) =
                                    self.store.history.iter_mut().find(|h| h.file == key)
                                {
                                    h.strava_waiting = false;
                                }
                                self.mark_dirty();
                            }
                            self.upload_failed(&key, "Strava", &f);
                        }
                    }
                }
            }
        }
    }

    /// Ask GitHub, in the background, whether a newer version exists.
    pub(super) fn check_for_update(&mut self) {
        let url = std::env::var("VELOFORGE_UPDATE_URL")
            .unwrap_or_else(|_| crate::update::LATEST_URL.to_string());
        self.update = Some(crate::update::Status::Checking);
        self.update_rx = Some(crate::update::check(self.egui_ctx.clone(), url));
    }

    pub(super) fn pump_update(&mut self) {
        use crate::update::Status;
        use std::sync::mpsc::TryRecvError;
        let Some(rx) = &self.update_rx else { return };
        let status = match rx.try_recv() {
            Ok(status) => status,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Status::Failed("the check stopped".into()),
        };
        self.update_rx = None;
        match &status {
            Status::Available(r) => {
                self.log_line(format!("VeloForge {} is available: {}", r.version, r.url))
            }
            Status::UpToDate => self.log_line("VeloForge is up to date".into()),
            Status::Failed(e) => self.log_line(format!("Could not check for a new version: {e}")),
            Status::Checking => {}
        }
        self.update = Some(status);
    }

    pub(super) fn pump_icu(&mut self) {
        use crate::icu::Reply;
        while let Ok(reply) = self.icu.rx.try_recv() {
            match reply {
                Reply::Connected(Ok((a, creds))) => {
                    self.icu_busy = false;
                    self.icu_status = Some(Ok(format!("Connected as {}", a.name)));
                    if self.icu_creds != creds {
                        self.icu_creds = creds;
                        if let Err(e) = self.icu_creds.save(&self.paths.credentials_file()) {
                            self.notify(format!("Could not save intervals.icu settings: {e}"));
                        }
                    }
                    self.log_line(format!("intervals.icu: connected as {}", a.name));
                    self.icu_athlete = Some(a);
                    self.icu_queue.hurry();
                    self.icu_sync();
                }
                Reply::Connected(Err(e)) => {
                    self.icu_busy = false;
                    self.log_line(format!("intervals.icu: {e}"));
                    // No connection yet (opened before the Wi-Fi was up,
                    // say): the calendar is brought in once there is one.
                    if e.again == crate::upload::Again::Later && self.icu_athlete.is_none() {
                        self.icu_retry = Some(Instant::now() + std::time::Duration::from_secs(120));
                    }
                    self.icu_status = Some(Err(e.why));
                }
                Reply::Synced {
                    oldest,
                    newest,
                    result,
                } => {
                    self.icu_busy = false;
                    match result {
                        Ok(events) => self.apply_icu_sync(oldest, newest, events),
                        Err(e) => {
                            self.log_line(format!("intervals.icu sync failed: {e}"));
                            self.icu_note = Some(format!("Sync failed: {e}"));
                        }
                    }
                }
                Reply::Uploaded { file, result } => match result {
                    Ok(id) => {
                        self.icu_queue.arrived(&file);
                        let name = self
                            .store
                            .history
                            .iter()
                            .find(|h| h.file == file)
                            .map(|h| h.name.clone())
                            .unwrap_or_default();
                        if let Some(h) = self.store.history.iter_mut().find(|h| h.file == file) {
                            h.icu_id = Some(id);
                            h.icu_waiting = false;
                        }
                        self.mark_dirty();
                        self.log_line(format!("Uploaded “{name}” to intervals.icu"));
                        self.notify("Ride uploaded to intervals.icu");
                    }
                    Err(f) => {
                        self.icu_queue.failed(&file, f.again);
                        if f.again == crate::upload::Again::Never {
                            if let Some(h) = self.store.history.iter_mut().find(|h| h.file == file)
                            {
                                h.icu_waiting = false;
                            }
                            self.mark_dirty();
                        }
                        self.upload_failed(&file, "intervals.icu", &f);
                    }
                },
            }
        }
    }

    /// Mirror intervals.icu's planned rides into the calendar.
    fn apply_icu_sync(
        &mut self,
        oldest: NaiveDate,
        newest: NaiveDate,
        events: Vec<crate::icu::PlannedRide>,
    ) {
        let keep: std::collections::HashSet<String> = events
            .iter()
            .map(|(e, _)| format!("icu-{}", e.id))
            .collect();
        // Planned rides removed on intervals.icu disappear here too.
        self.store.plan.retain(|p| {
            !(p.workout_id.starts_with("icu-")
                && !p.done
                && p.date >= oldest
                && p.date <= newest
                && !keep.contains(&p.workout_id))
        });
        let mut unreadable = Vec::new();
        for (event, zwo) in &events {
            let id = format!("icu-{}", event.id);
            match zwo
                .clone()
                .and_then(|x| workout::parse_zwo(&x, &id).map_err(|e| e.to_string()))
            {
                Ok(mut w) => {
                    w.name = event.name.clone();
                    w.category = Category::Intervals;
                    self.store.custom_workouts.retain(|c| c.id != id);
                    self.store.custom_workouts.push(w);
                }
                Err(e) => {
                    if !self.store.custom_workouts.iter().any(|c| c.id == id) {
                        unreadable.push(format!("{} ({e})", event.name));
                        continue;
                    }
                }
            }
            match self.store.plan.iter_mut().find(|p| p.workout_id == id) {
                Some(p) => p.follow(event.date),
                None => {
                    let mut p = PlannedWorkout::new(event.date, id);
                    p.follow(event.date);
                    self.store.plan.push(p);
                }
            }
        }
        // Forget downloaded workouts nothing refers to any more.
        let used: std::collections::HashSet<String> = self
            .store
            .plan
            .iter()
            .map(|p| p.workout_id.clone())
            .collect();
        self.store
            .custom_workouts
            .retain(|c| !c.id.starts_with("icu-") || used.contains(&c.id));
        self.store.plan.sort_by_key(|p| p.date);
        self.mark_dirty();
        let n = events.len() - unreadable.len();
        self.icu_note = Some(format!(
            "Synced at {} · {n} planned ride{}",
            Local::now().format("%H:%M"),
            if n == 1 { "" } else { "s" }
        ));
        self.log_line(format!("intervals.icu: {n} planned rides synced"));
        for u in unreadable {
            self.log_line(format!("intervals.icu: could not use planned ride {u}"));
        }
    }
}
