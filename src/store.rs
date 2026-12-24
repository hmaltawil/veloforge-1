//! Persistent state: settings, calendar, history, custom workouts and routes,
//! stored as JSON in the XDG data directory.

use crate::plan::PlannedWorkout;
use crate::ride::Summary;
use crate::route::GpxRoute;
use crate::workout::Workout;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ftp: f32,
    pub rider_kg: f32,
    pub bike_kg: f32,
    /// Fraction of the route grade sent to the trainer.
    pub difficulty: f32,
    pub auto_pause: bool,
    /// Start the ride by itself once you have pedalled for `AUTO_START` s.
    pub auto_start: bool,
    pub jersey: [u8; 3],
    /// Your bike's frame colour.
    pub bike_colour: [u8; 3],
    /// The rest of the kit: helmet, gloves, socks and shoes.
    pub helmet_colour: [u8; 3],
    pub glove_colour: [u8; 3],
    /// Gloves, rather than bare hands.
    pub gloves: bool,
    pub sock_colour: [u8; 3],
    pub shoe_colour: [u8; 3],
    /// The club kit worn (`kit::CLUB_KITS` id), or empty for your own
    /// colours; and your own colours, kept while a club kit is worn.
    pub club_kit: String,
    pub own_kit: Option<crate::kit::Colours>,
    /// The water bottle on the bike (its cap is the jersey's colour).
    pub bottle_colour: [u8; 3],
    pub cda: f32,
    pub crr: f32,
    pub route_id: String,
    pub auto_connect: Vec<String>,
    /// Ride screen: 3D world (true) or numbers dashboard (false).
    pub view_3d: bool,
    /// Series shown in the live Ride charts.
    pub ride_series: crate::charts::RideSeries,
    /// Series shown in the chart of a ride in History.
    pub history_series: crate::charts::RideSeries,
    /// How big the screens' text and controls are (1 is as designed).
    pub ui_scale: f32,
    /// Show the trainer's wheel speed rather than virtual speed.
    pub trainer_speed: bool,
    /// Riding close behind the pacer or a ghost saves effort.
    pub drafting: bool,
    /// Take power from the trainer even when a power meter (pedals, a crank)
    /// is connected too. Off: the power meter's reading is used.
    pub power_from_trainer: bool,
    /// Ride workouts as if the road were flat.
    pub flat_workouts: bool,
    /// Ease the power the trainer holds (ERG) while your cadence is low.
    pub ease_low_cadence: bool,
    /// Metric or imperial units on screen.
    pub units: crate::units::Units,
    pub max_hr: f32,
    /// Threshold heart rate (LTHR) in bpm, 0 while unknown.
    pub lthr: f32,
    /// What the heart rate zones are worked out from.
    pub hr_basis: HrBasis,
    /// Audio cues during workouts.
    pub sounds: bool,
    pub volume: f32,
    /// Hear the ride: the wind, the chain and freewheel, the rest of the
    /// bike, and the land around you, each with its volume (0 to 1).
    pub ride_sounds: bool,
    pub wind_volume: f32,
    pub chain_volume: f32,
    pub chain_sound: crate::sound::ChainSound,
    pub tyre_sound: crate::sound::TyreSound,
    pub bike_volume: f32,
    pub land_volume: f32,
    /// Render the 3D world on the GPU (false: simple software view).
    pub gpu_3d: bool,
    /// How much detail the GPU view draws.
    pub gfx_quality: crate::gfx::Quality,
    /// Shadows, grass, smooth edges and trees set on their own (Custom),
    /// or `None` to follow `gfx_quality`.
    pub gfx_custom: Option<crate::gfx::Graphics>,
    /// How sharply the 3D world is drawn, in percent of the view; 0 picks
    /// by `gfx_quality`.
    pub resolution: u8,
    /// Most frames per second on the ride screen; 0 = as often as the
    /// screen refreshes.
    pub fps_limit: u32,
    /// Show the frame rate over the ride's 3D view.
    pub show_fps: bool,
    /// On Linux, how the window reaches the screen (`window::AUTOMATIC`,
    /// `WAYLAND` or `X11`), from the next start.
    pub window_system: u8,
    /// Where the window was (`window::Place`): an X11 window that was
    /// maximized opens at its maximized size.
    pub window_place: crate::window::Place,
    /// The first-run welcome has been completed.
    pub onboarded: bool,
    /// Download planned workouts from intervals.icu into the calendar.
    pub icu_sync_plan: bool,
    /// Upload finished rides to intervals.icu.
    pub icu_upload: bool,
    /// Upload finished rides to Strava (once connected).
    pub strava_upload: bool,
    /// Time of day and weather in the 3D world.
    pub time_of_day: crate::world::TimeOfDay,
    pub camera: crate::world::Camera,
    pub weather: crate::world::Weather,
    /// Serve the phone remote on the local network.
    pub remote_enabled: bool,
    pub remote_port: u16,
    /// Access code the phone must present (part of the QR code link).
    pub remote_token: String,
    /// Ask GitHub at start-up whether a newer version has been released.
    pub check_updates: bool,
    /// Ask the system not to dim or blank the screen during a ride.
    pub keep_awake: bool,
    /// What the next random route is made of (its seed is new each time).
    pub random_route: crate::routegen::RandomRoute,
    /// Virtual shifting, for a bike with one fixed cog on the trainer (a
    /// Zwift Cog): the gears are the app's, and set the trainer's power.
    pub virtual_shifting: bool,
    /// The virtual gear you are in (an index into `gears::GEARS`), kept
    /// from ride to ride.
    pub gear: usize,
}

/// What heart rate zones are worked out from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HrBasis {
    #[default]
    Max,
    Threshold,
}

impl Settings {
    /// Heart rate zones from max heart rate, or from threshold heart rate
    /// when chosen and known.
    pub fn hr_zones(&self) -> crate::charts::HrZones {
        match self.hr_basis {
            HrBasis::Threshold if self.lthr > 0.0 => {
                crate::charts::HrZones::from_threshold(self.lthr, self.max_hr)
            }
            _ => crate::charts::HrZones::from_max(self.max_hr),
        }
    }
}

impl Settings {
    /// Shadows, grass, smooth edges and trees as the 3D view draws them.
    pub fn graphics(&self) -> crate::gfx::Graphics {
        self.gfx_custom
            .unwrap_or_else(|| self.gfx_quality.graphics())
    }

    /// The level of detail's name, or Custom with what it is.
    pub fn detail_label(&self) -> String {
        let g = self.graphics();
        match g.level() {
            Some(q) => q.label().to_string(),
            None => format!("Custom ({})", g.describe()),
        }
    }
}

impl Settings {
    /// The five kit colours worn: jersey, helmet, gloves, socks, shoes.
    pub fn kit(&self) -> crate::kit::Colours {
        [
            self.jersey,
            self.helmet_colour,
            self.glove_colour,
            self.sock_colour,
            self.shoe_colour,
        ]
    }

    /// What is worn besides the jersey.
    pub fn worn(&self) -> crate::kit::Worn {
        crate::kit::Worn {
            second: crate::kit::find(&self.club_kit).map(|k| k.second),
            helmet: self.helmet_colour,
            gloves: self.gloves.then_some(self.glove_colour),
            socks: self.sock_colour,
            shoes: self.shoe_colour,
        }
    }

    /// The colours of your bike.
    pub fn bike(&self) -> crate::kit::Bike {
        crate::kit::Bike {
            frame: self.bike_colour,
            bottle: self.bottle_colour,
        }
    }

    /// Someone who never changed the usual kit wears the new one.
    fn renew_kit(&mut self) {
        if self.club_kit.is_empty() && self.kit() == crate::kit::USUAL_BEFORE {
            self.set_kit(crate::kit::USUAL);
            if self.bottle_colour == [238, 238, 235] {
                self.bottle_colour = Settings::default().bottle_colour;
            }
        }
        if self.own_kit == Some(crate::kit::USUAL_BEFORE) {
            self.own_kit = Some(crate::kit::USUAL);
        }
    }

    pub fn set_kit(&mut self, c: crate::kit::Colours) {
        [
            self.jersey,
            self.helmet_colour,
            self.glove_colour,
            self.sock_colour,
            self.shoe_colour,
        ] = c;
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ftp: 200.0,
            rider_kg: 75.0,
            bike_kg: 9.0,
            difficulty: 0.5,
            auto_pause: true,
            auto_start: false,
            jersey: crate::kit::USUAL[0],
            bike_colour: crate::kit::USUAL_BIKE.frame,
            helmet_colour: crate::kit::USUAL[1],
            glove_colour: crate::kit::USUAL[2],
            gloves: false,
            sock_colour: crate::kit::USUAL[3],
            shoe_colour: crate::kit::USUAL[4],
            club_kit: String::new(),
            own_kit: None,
            bottle_colour: crate::kit::USUAL_BIKE.bottle,
            cda: 0.32,
            crr: 0.004,
            route_id: "valley-loop".into(),
            auto_connect: Vec::new(),
            view_3d: true,
            ride_series: Default::default(),
            history_series: Default::default(),
            ui_scale: 1.0,
            trainer_speed: true,
            drafting: true,
            power_from_trainer: false,
            flat_workouts: false,
            ease_low_cadence: true,
            units: Default::default(),
            max_hr: 185.0,
            lthr: 0.0,
            hr_basis: HrBasis::Max,
            sounds: true,
            volume: 0.6,
            ride_sounds: true,
            wind_volume: 0.6,
            chain_volume: 0.6,
            chain_sound: Default::default(),
            tyre_sound: Default::default(),
            bike_volume: 0.6,
            land_volume: 0.6,
            gpu_3d: true,
            gfx_quality: Default::default(),
            gfx_custom: None,
            resolution: 0,
            fps_limit: 60,
            show_fps: false,
            window_system: crate::window::AUTOMATIC,
            window_place: Default::default(),
            onboarded: false,
            icu_sync_plan: true,
            icu_upload: true,
            strava_upload: true,
            time_of_day: Default::default(),
            camera: Default::default(),
            weather: Default::default(),
            remote_enabled: false,
            remote_port: crate::remote::DEFAULT_PORT,
            remote_token: String::new(),
            check_updates: true,
            keep_awake: true,
            random_route: Default::default(),
            virtual_shifting: false,
            gear: crate::gears::START_GEAR,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub settings: Settings,
    pub plan: Vec<PlannedWorkout>,
    pub history: Vec<Summary>,
    pub custom_workouts: Vec<Workout>,
    pub gpx_routes: Vec<GpxRoute>,
    /// Random routes made, kept by what they were made from.
    pub random_routes: Vec<crate::routegen::RandomRoute>,
    /// FTP over time, one entry per day it changed.
    pub ftp_history: Vec<crate::progress::FtpEntry>,
    /// Every timed ride of a route's segments.
    pub efforts: Vec<crate::segment::Effort>,
}

pub struct Paths {
    pub data: PathBuf,
    pub activities: PathBuf,
}

impl Paths {
    pub fn new() -> Paths {
        let data = std::env::var_os("VELOFORGE_DATA")
            .map(PathBuf::from)
            .or_else(|| {
                directories::ProjectDirs::from("", "", "veloforge")
                    .map(|p| p.data_dir().to_path_buf())
            })
            .unwrap_or_else(|| PathBuf::from(".veloforge"));
        let activities = data.join("activities");
        Paths { data, activities }
    }

    pub fn state_file(&self) -> PathBuf {
        self.data.join("state.json")
    }

    pub fn log_file(&self) -> PathBuf {
        self.data.join("veloforge.log")
    }

    /// intervals.icu credentials, kept apart from the rest and private.
    pub fn credentials_file(&self) -> PathBuf {
        self.data.join("credentials.json")
    }

    pub fn strava_file(&self) -> PathBuf {
        self.data.join("strava.json")
    }

    /// Copies of the state from the last days it was opened on.
    pub fn backups(&self) -> PathBuf {
        self.data.join("backups")
    }

    /// Take this data folder for ours, as long as the lock returned is
    /// kept: two windows open on it would each save over the other's rides.
    /// The system lets go of the lock when the app ends, however it ends.
    pub fn lock(&self) -> Lock {
        let _ = std::fs::create_dir_all(&self.data);
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.data.join("open.lock"));
        match file.map(|f| (f.try_lock(), f)) {
            Ok((Ok(()), f)) => Lock::Ours(Some(f)),
            Ok((Err(std::fs::TryLockError::WouldBlock), _)) => Lock::Taken,
            // A folder that cannot be locked (some network drives): carry
            // on as if it could.
            _ => Lock::Ours(None),
        }
    }
}

/// Whether this window has the data folder to itself (`Paths::lock`).
pub enum Lock {
    /// It has, for as long as this is kept.
    Ours(#[allow(dead_code)] Option<std::fs::File>),
    /// VeloForge is open already, in another window.
    Taken,
}

/// The state read at startup, and what the rider should know about it.
pub struct Loaded {
    pub store: Store,
    /// What went wrong, for the log.
    pub log: Vec<String>,
    /// In a sentence or two for the rider, if anything they had is not
    /// there now.
    pub tell: Option<String>,
    /// The file as read, when nothing was wrong with it: worth keeping as
    /// today's copy (`keep_backup`).
    pub sound: Option<Vec<u8>>,
}

/// How many days' copies of the state are kept.
const BACKUPS: usize = 7;

/// Keep `bytes`, the state as it was today at startup, among the copies in
/// `dir`, and drop the oldest ones.
pub fn keep_backup(dir: &Path, today: chrono::NaiveDate, bytes: &[u8]) -> std::io::Result<()> {
    crate::disk::write(&dir.join(format!("state-{today}.json")), bytes)?;
    for old in backups(dir).into_iter().skip(BACKUPS) {
        let _ = std::fs::remove_file(old.1);
    }
    Ok(())
}

/// The copies in `dir`, the newest first, with their dates.
fn backups(dir: &Path) -> Vec<(chrono::NaiveDate, PathBuf)> {
    let mut found: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let date = name.strip_prefix("state-")?.strip_suffix(".json")?;
            Some((date.parse().ok()?, e.path()))
        })
        .collect();
    found.sort_by(|a, b| b.cmp(a));
    found
}

/// Keep a log on disk for troubleshooting, rotated at 2 MB.
pub fn append_log(path: &Path, line: &str) {
    use std::io::Write;
    if std::fs::metadata(path).is_ok_and(|m| m.len() > 2_000_000) {
        let _ = std::fs::rename(path, path.with_extension("log.old"));
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{line}");
    }
}

impl Store {
    /// Forget climb times set in workouts (rides with a workout), from
    /// before climbs were timed only on free rides: the trainer held the
    /// workout's power, not the road, so they are no records. Gives how many
    /// were forgotten.
    pub fn drop_workout_efforts(&mut self) -> usize {
        let workouts: std::collections::HashSet<(i64, &str)> = self
            .history
            .iter()
            .filter(|h| h.workout_id.is_some())
            .filter_map(|h| Some((h.start.timestamp(), h.route_id.as_deref()?)))
            .collect();
        let before = self.efforts.len();
        self.efforts
            .retain(|e| !workouts.contains(&(e.date.timestamp(), e.route_id.as_str())));
        before - self.efforts.len()
    }

    /// The state saved at `path`. A file that cannot be read is never
    /// saved over: it is kept beside it as `state.json.bak`. What can be
    /// read of it is; where nothing can, the newest copy in `backups` that
    /// reads is taken instead.
    pub fn load(path: &Path, backup_dir: &Path) -> Loaded {
        let clean = |mut store: Store, sound| {
            store.settings.renew_kit();
            Loaded {
                store,
                log: Vec::new(),
                tell: None,
                sound,
            }
        };
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            // Nothing saved yet: a new rider.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return clean(Store::default(), None)
            }
            Err(e) => {
                let aside = path.with_extension("json.bak");
                let _ = std::fs::rename(path, aside);
                return Store::from_backup(
                    backup_dir,
                    vec![format!("Could not open {}: {e}", path.display())],
                );
            }
        };
        let error = match serde_json::from_slice(&bytes) {
            Ok(store) => return clean(store, Some(bytes)),
            Err(e) => e,
        };
        let mut log = vec![format!("Could not read all of {}: {error}", path.display())];
        if let Err(e) = std::fs::copy(path, path.with_extension("json.bak")) {
            log.push(format!("Could not keep a copy of it: {e}"));
        }
        let Some((mut store, lost)) = Store::from_readable(&String::from_utf8_lossy(&bytes)) else {
            return Store::from_backup(backup_dir, log);
        };
        store.settings.renew_kit();
        log.extend(
            lost.iter()
                .map(|part| format!("Left out {part} (kept in state.json.bak)")),
        );
        // Settings go back to how they came without a fuss; rides and the
        // rest are worth a word.
        let things = lost.iter().filter(|l| !l.starts_with("settings")).count();
        let tell = (things > 0).then(|| {
            format!(
                "{} in your saved data could not be read, and {} left out. The file as it was \
                 is kept as state.json.bak in the data folder (Settings › Data).",
                match things {
                    1 => "One thing".to_string(),
                    n => format!("{n} things"),
                },
                if things == 1 { "was" } else { "were" }
            )
        });
        Loaded {
            store,
            log,
            tell,
            sound: None,
        }
    }

    /// The newest copy that reads, in place of a state that does not.
    fn from_backup(dir: &Path, mut log: Vec<String>) -> Loaded {
        const KEPT: &str =
            "The damaged file is kept as state.json.bak in the data folder (Settings › Data).";
        for (date, path) in backups(dir) {
            let read = std::fs::read(&path)
                .ok()
                .and_then(|b| serde_json::from_slice::<Store>(&b).ok());
            let Some(mut store) = read else {
                log.push(format!("Could not read {} either", path.display()));
                continue;
            };
            store.settings.renew_kit();
            log.push(format!("Went back to {}", path.display()));
            return Loaded {
                store,
                log,
                tell: Some(format!(
                    "Your saved data could not be read, so VeloForge went back to its copy from \
                     {}. Rides since then are still in your activities folder: Settings › Data \
                     lists them. {KEPT}",
                    crate::text::long_date(date)
                )),
                sound: None,
            };
        }
        Loaded {
            store: Store::default(),
            log,
            tell: Some(format!(
                "Your saved data could not be read, so VeloForge starts afresh. Your rides are \
                 still in your activities folder. {KEPT}"
            )),
            sound: None,
        }
    }

    /// The state in `text`, leaving out only the parts that cannot be
    /// read (each named in the list returned): a setting, or an entry in a
    /// list (a ride, a route, a workout), rather than everything. Every
    /// field has a default, so each part can be tried on its own. None
    /// where nothing can be read (a file cut short, say).
    fn from_readable(text: &str) -> Option<(Store, Vec<String>)> {
        use serde_json::{Map, Value};
        let Ok(Value::Object(all)) = serde_json::from_str::<Value>(text) else {
            return None;
        };
        let reads = |key: &str, v: Value| {
            let mut m = Map::new();
            m.insert(key.to_string(), v);
            serde_json::from_value::<Store>(Value::Object(m)).is_ok()
        };
        let mut kept = Map::new();
        let mut lost = Vec::new();
        for (key, v) in all {
            if reads(&key, v.clone()) {
                kept.insert(key, v);
                continue;
            }
            match v {
                // A list: keep the entries that read.
                Value::Array(items) => {
                    let mut good = Vec::new();
                    for (i, item) in items.into_iter().enumerate() {
                        if reads(&key, Value::Array(vec![item.clone()])) {
                            good.push(item);
                        } else {
                            lost.push(format!("{key}[{i}]"));
                        }
                    }
                    kept.insert(key, Value::Array(good));
                }
                // The settings: keep the ones that read.
                Value::Object(fields) => {
                    let mut good = Map::new();
                    for (field, x) in fields {
                        let mut one = Map::new();
                        one.insert(field.clone(), x.clone());
                        if reads(&key, Value::Object(one)) {
                            good.insert(field, x);
                        } else {
                            lost.push(format!("{key}.{field}"));
                        }
                    }
                    kept.insert(key, Value::Object(good));
                }
                _ => lost.push(key),
            }
        }
        let store = serde_json::from_value(Value::Object(kept)).unwrap_or_default();
        Some((store, lost))
    }

    /// The saved state, as written to `state.json` (through
    /// `crate::disk`, so a crash never leaves it half written).
    pub fn to_json(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Scenery;

    /// Saved settings from before the separate graphics settings keep their
    /// level; changing one part shows Custom, and matching a level again
    /// names it.
    #[test]
    fn graphics_follow_the_level_until_set_on_their_own() {
        use crate::gfx::{Graphics, Quality};
        let old: Settings =
            serde_json::from_value(serde_json::json!({ "gfx_quality": "Medium" })).unwrap();
        assert_eq!(old.gfx_custom, None);
        assert_eq!(old.graphics(), Quality::Medium.graphics());
        assert_eq!(old.detail_label(), "Medium");
        let mut s = old.clone();
        let mut g = s.graphics();
        g.grass = Graphics::OFF;
        s.gfx_custom = Some(g);
        assert_eq!(
            s.detail_label(),
            "Custom (shadows Soft, grass Off, edge smoothing 2×, whole trees Middle)"
        );
        // Each level is told apart from the others by its settings.
        for q in Quality::ALL {
            assert_eq!(q.graphics().level(), Some(q));
        }
        s.gfx_custom = Some(Quality::Low.graphics());
        assert_eq!(s.detail_label(), "Low");
    }

    /// Climb times set in a workout are forgotten; a free ride's stay.
    #[test]
    fn climb_times_from_workouts_are_forgotten() {
        let ride = |start: &str, workout: Option<&str>| -> crate::ride::Summary {
            serde_json::from_value(serde_json::json!({
                "start": start, "name": "ride", "workout_id": workout, "secs": 3600.0,
                "distance_m": 30000.0, "ascent_m": 200.0, "avg_power": 200.0, "np": 210.0,
                "tss": 60.0, "kj": 700.0, "avg_hr": null, "avg_cadence": null, "file": "",
                "route_id": "col-loop"
            }))
            .unwrap()
        };
        let effort = |h: &crate::ride::Summary, secs: f32| crate::segment::Effort {
            route_id: "col-loop".into(),
            key: "climb-1".into(),
            name: "Col".into(),
            date: h.start,
            secs,
            avg_power: 250.0,
            avg_hr: None,
        };
        let workout = ride("2026-11-19T11:07:00+00:00", Some("ftp20"));
        let free = ride("2026-11-20T18:00:00+00:00", None);
        let mut store = Store {
            efforts: vec![effort(&workout, 300.0), effort(&free, 420.0)],
            history: vec![workout, free],
            ..Default::default()
        };
        assert_eq!(store.drop_workout_efforts(), 1);
        assert_eq!(store.efforts.len(), 1);
        assert_eq!(store.efforts[0].secs, 420.0);
        // Nothing more the second time.
        assert_eq!(store.drop_workout_efforts(), 0);
    }

    /// State saved by a newer version, with a scenery this one does not
    /// know, keeps everything: the routes with that scenery read as
    /// farmland and hills.
    #[test]
    fn a_scenery_from_a_newer_version_keeps_everything_else() {
        let mut store = Store::default();
        store.settings.ftp = 287.0;
        let spec = crate::routegen::RandomRoute::default();
        store.random_routes.push(spec.clone());
        store.settings.random_route = spec;
        store.gpx_routes.push(GpxRoute {
            id: "gpx-1".into(),
            name: "Somewhere".into(),
            pts: vec![(0.0, 100.0, 0.0, 0.0), (5.0, 100.0, 5.0, 0.0)],
            scenery: Some(Scenery::Coast),
            shape: None,
        });
        let text = serde_json::to_string(&store)
            .unwrap()
            .replace("\"Hills\"", "\"Desert\"")
            .replace("\"Coast\"", "\"Desert\"");
        assert!(text.contains("Desert"));
        let back: Store = serde_json::from_str(&text).expect("reads it all");
        assert_eq!(back.settings.ftp, 287.0);
        assert_eq!(back.random_routes.len(), 1);
        assert_eq!(back.random_routes[0].scenery, Scenery::Hills);
        assert_eq!(back.settings.random_route.scenery, Scenery::Hills);
        assert_eq!(back.gpx_routes[0].scenery, Some(Scenery::Hills));
    }

    /// Anything else that cannot be read loses only itself: one setting,
    /// one entry in a list; and the file is kept as it was.
    #[test]
    fn what_cannot_be_read_loses_only_itself() {
        let mut store = Store::default();
        store.settings.ftp = 301.0;
        store.settings.rider_kg = 71.5;
        let spec = crate::routegen::RandomRoute::default();
        store.random_routes = vec![spec.clone(), spec.clone(), spec];
        let mut v = serde_json::to_value(&store).unwrap();
        // A setting with a value no version knows, and a random route
        // spoiled beyond reading.
        v["settings"]["time_of_day"] = "Twilight".into();
        v["random_routes"][1] = "not a route".into();
        let dir = std::env::temp_dir().join(format!("veloforge-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");
        std::fs::write(&path, v.to_string()).unwrap();
        let loaded = Store::load(&path, &dir.join("backups"));
        assert_eq!(loaded.log.len(), 3, "{:?}", loaded.log);
        assert!(loaded.tell.unwrap().starts_with("One thing in your saved"));
        assert!(loaded.sound.is_none());
        let back = loaded.store;
        assert_eq!(back.settings.ftp, 301.0);
        assert_eq!(back.settings.rider_kg, 71.5);
        assert_eq!(back.settings.time_of_day, Settings::default().time_of_day);
        assert_eq!(back.random_routes.len(), 2);
        let kept = std::fs::read_to_string(dir.join("state.json.bak")).unwrap();
        assert!(kept.contains("Twilight") && kept.contains("not a route"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A state file cut short, or full of rubbish, goes back to the last
    /// day's copy that reads, says so, and is itself kept.
    #[test]
    fn a_damaged_file_goes_back_to_the_last_good_copy() {
        let dir = std::env::temp_dir().join(format!("veloforge-damaged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (path, copies) = (dir.join("state.json"), dir.join("backups"));
        // Nothing saved yet is no trouble.
        let new = Store::load(&path, &copies);
        assert!(new.tell.is_none() && new.log.is_empty() && new.sound.is_none());

        let day = |d| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        let state = |ftp: f32| {
            let mut s = Store::default();
            s.settings.ftp = ftp;
            s.to_json().unwrap()
        };
        for d in 1..=9 {
            keep_backup(&copies, day(d), &state(200.0 + d as f32)).unwrap();
        }
        // A week of them is kept.
        let kept: Vec<_> = backups(&copies).into_iter().map(|b| b.0).collect();
        assert_eq!(kept, (3..=9).rev().map(day).collect::<Vec<_>>());
        // The newest is damaged as well.
        std::fs::write(copies.join("state-2026-12-09.json"), "{").unwrap();

        let whole = state(250.0);
        for damaged in [
            &whole[..whole.len() / 2],
            &[0u8; 64][..],
            &[0xFF, 0xFE, b'{'][..],
        ] {
            std::fs::write(&path, damaged).unwrap();
            let back = Store::load(&path, &copies);
            assert_eq!(back.store.settings.ftp, 208.0);
            let tell = back.tell.unwrap();
            assert!(tell.contains("8 December 2026"), "{tell}");
            assert!(back.sound.is_none());
            assert_eq!(std::fs::read(dir.join("state.json.bak")).unwrap(), damaged);
        }

        std::fs::write(&path, &whole).unwrap();
        let back = Store::load(&path, &copies);
        assert_eq!(back.store.settings.ftp, 250.0);
        assert_eq!(back.sound.as_deref(), Some(&whole[..]));
        assert!(back.tell.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The second window to open knows it is the second.
    #[test]
    fn one_window_has_the_data_folder() {
        let data = std::env::temp_dir().join(format!("veloforge-lock-{}", std::process::id()));
        let paths = Paths {
            activities: data.join("activities"),
            data: data.clone(),
        };
        let first = paths.lock();
        assert!(matches!(first, Lock::Ours(Some(_))));
        assert!(matches!(paths.lock(), Lock::Taken));
        drop(first);
        assert!(matches!(paths.lock(), Lock::Ours(Some(_))));
        let _ = std::fs::remove_dir_all(&data);
    }
}
