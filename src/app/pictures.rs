//! Pictures of every scenery (`--pictures <folder>`): the 3D view alone, at
//! the same spots, times of day and size every time, saved as `.png` files
//! to set beside those of another version (`tools/pictures`).
//!
//! Two runs of one version give the same pictures to the last pixel: the
//! 3D world's clock stands still, your rider holds one pose, each spot
//! starts afresh, and a picture is kept only once everything built in the
//! background is there and several frames in a row came out the same.

use super::*;
use crate::world::{Camera, TimeOfDay, Weather};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

/// How big the pictures are, in pixels.
const SIZE: [f32; 2] = [960.0, 540.0];
/// Metres along the road from one spot to the next. (Fixed, rather than a
/// share of the route, so that a longer route keeps its pictures.)
const APART: f64 = 1500.0;
/// The first spot: clear of the start's own banner.
const FIRST: f64 = 200.0;
/// Every so many spots, a picture at sunset and one at night as well.
const EVENINGS: usize = 4;
/// The 3D world's clock in every picture, in seconds.
const CLOCK: f64 = 40.0;
/// Frames in a row that must come out the same.
const SAME: u32 = 3;
/// Frames drawn for one picture before giving up on that.
const RESTLESS: u32 = 60;
/// Seconds one picture may take, its land and shaders included.
const TOO_LONG: u64 = 300;

/// One picture to take.
#[derive(Debug, Clone, PartialEq)]
struct Shot {
    route: usize,
    /// Metres along it.
    at: f64,
    time: TimeOfDay,
    weather: Weather,
    /// Its file's name, without `.png`.
    name: String,
}

/// The pictures to take: all along one built-in route of each scenery by
/// day, some at sunset and at night, and one in the rain; or the same along
/// the route `only`. Of the sceneries, those of `share` (which, out of how
/// many): several computers can take one share each.
fn shots(routes: &[Route], only: Option<usize>, share: (usize, usize)) -> Vec<Shot> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for (i, r) in routes.iter().enumerate() {
        match only {
            Some(o) if o != i => continue,
            None if seen.contains(&r.scenery) => continue,
            _ => seen.push(r.scenery),
        }
        if (seen.len() - 1) % share.1 != share.0 {
            continue;
        }
        let spots = ((r.length - FIRST) / APART).ceil().max(1.0) as usize;
        for k in 0..spots {
            let at = FIRST + k as f64 * APART;
            let mut take = |time: TimeOfDay, weather: Weather, what: &str| {
                out.push(Shot {
                    route: i,
                    at,
                    time,
                    weather,
                    name: format!("{}-{:04.1}km-{what}", r.id, at / 1000.0),
                });
            };
            take(TimeOfDay::Day, Weather::Clear, "day");
            if k % EVENINGS == 1 % spots {
                take(TimeOfDay::Evening, Weather::Clear, "sunset");
                take(TimeOfDay::Night, Weather::Clear, "night");
            }
            if k == 2 % spots {
                take(TimeOfDay::Day, Weather::Rain, "rain");
            }
        }
    }
    out
}

/// `--pictures`: the pictures being taken.
pub(super) struct Pictures {
    folder: PathBuf,
    shots: Vec<Shot>,
    /// The one being taken, and since when.
    now: usize,
    since: Instant,
    /// The last frame of it, how many before it were the same, and how many
    /// have been looked at.
    last: Option<egui::ColorImage>,
    same: u32,
    frames: u32,
    /// The frame asked for, on its way.
    coming: Option<Receiver<egui::ColorImage>>,
    /// Those that never came out the same twice.
    restless: Vec<String>,
}

/// The share `text` names, as in `2/6` (the second of six), counted from 0.
fn share(text: &str) -> Option<(usize, usize)> {
    let (which, of) = text.split_once('/')?;
    let (which, of): (usize, usize) = (which.parse().ok()?, of.parse().ok()?);
    (1..=of).contains(&which).then(|| (which - 1, of))
}

/// Whether the app was started to take pictures.
pub fn wanted() -> bool {
    std::env::args().any(|a| a == "--pictures")
}

/// A data folder of this run's own, so that the pictures are taken with the
/// usual settings, whatever yours are.
pub fn own_data() -> PathBuf {
    std::env::temp_dir().join(format!("veloforge-pictures-{}", std::process::id()))
}

/// Take that folder away again.
pub fn clear_up(data: &Path) {
    if data == own_data() {
        let _ = std::fs::remove_dir_all(data);
    }
}

/// Say why there are no pictures, and stop: an app that shows the simple 3D
/// view must not pass for one that was checked.
fn give_up(why: &str) -> ! {
    eprintln!("veloforge: --pictures: {why}");
    std::process::exit(1);
}

impl App {
    /// Get ready to take pictures into the folder named after `--pictures`,
    /// all of them, only those along the route `only`, or the share of the
    /// sceneries named after `--share`.
    pub(super) fn start_pictures(&mut self, args: &[String], only: Option<usize>) {
        let folder = args
            .iter()
            .position(|a| a == "--pictures")
            .and_then(|i| args.get(i + 1))
            .filter(|f| !f.starts_with("--"));
        let Some(folder) = folder.map(PathBuf::from) else {
            give_up("name a folder for them, e.g. --pictures /tmp/pictures");
        };
        if let Err(e) = std::fs::create_dir_all(&folder) {
            give_up(&format!("{}: {e}", folder.display()));
        }
        if !self.gpu_capable {
            give_up("the detailed 3D view does not run here");
        }
        let share = match args.iter().position(|a| a == "--share") {
            None => (0, 1),
            Some(i) => match args.get(i + 1).and_then(|t| share(t)) {
                Some(s) => s,
                None => give_up("--share takes one like 2/6: the second of six"),
            },
        };
        let shots = shots(&self.routes, only, share);
        if shots.is_empty() {
            println!("No pictures in this share.");
            std::process::exit(0);
        }
        let s = &mut self.store.settings;
        s.view_3d = true;
        s.gpu_3d = true;
        s.gfx_quality = crate::gfx::Quality::High;
        s.resolution = 100;
        s.fps_limit = 0;
        s.sounds = false;
        s.ride_sounds = false;
        self.demo = true;
        self.tab = Tab::Ride;
        self.pictures = Some(Pictures {
            folder,
            shots,
            now: 0,
            since: Instant::now(),
            last: None,
            same: 0,
            frames: 0,
            coming: None,
            restless: Vec::new(),
        });
        self.point_at_shot(true);
    }

    /// Set the ride screen to the picture being taken; `moved` when it is at
    /// another spot than the one before.
    fn point_at_shot(&mut self, moved: bool) {
        let Some(p) = &self.pictures else { return };
        let shot = &p.shots[p.now];
        self.route_idx = shot.route;
        self.still = Some(shot.at);
        self.store.settings.time_of_day = shot.time;
        self.store.settings.weather = shot.weather;
        self.store.settings.camera = Camera::Chase;
        if moved {
            self.gpu.start_afresh(CLOCK);
        }
    }

    /// Draw the 3D view alone in a corner of `avail` and look at how the
    /// frame before came out; keep it once nothing changes any more, and go
    /// on to the next picture, or quit after the last.
    pub(super) fn picture_frame(&mut self, ui: &egui::Ui, avail: Rect) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        if let Some(e) = self.gpu.error() {
            give_up(&format!(
                "the detailed 3D view failed, so riders would get the simple one: {e}"
            ));
        }
        self.look_at_frame(&ctx);
        let Some(p) = &mut self.pictures else { return };
        let points = ctx.pixels_per_point();
        let view = Rect::from_min_size(
            (avail.min * points).ceil() / points,
            Vec2::from(SIZE) / points,
        );
        if !avail.contains_rect(view) {
            give_up(&format!(
                "the window has room for {:.0}x{:.0} pixels, and they are {:.0}x{:.0}",
                avail.width() * points,
                avail.height() * points,
                SIZE[0],
                SIZE[1],
            ));
        }
        let shot = &p.shots[p.now];
        if p.since.elapsed().as_secs() > TOO_LONG {
            give_up(&format!("{} was not ready in {TOO_LONG} s", shot.name));
        }
        if p.coming.is_none() && self.gpu.settled() {
            let (tx, rx) = std::sync::mpsc::channel();
            p.coming = Some(rx);
            ctx.request_screenshot(move |image| {
                let _ = tx.send(image.region_by_pixels(
                    [
                        (view.min.x * points).round() as usize,
                        (view.min.y * points).round() as usize,
                    ],
                    [SIZE[0] as usize, SIZE[1] as usize],
                ));
            });
        }
        let [r, g, b] = self.store.settings.jersey;
        let you = Figure {
            key: crate::world::YOU,
            d: shot.at,
            lateral: crate::world::LANE,
            crank: 0.0,
            speed: 9.0,
            effort: 0.7,
            pedalling: true,
            jersey: Color32::from_rgb(r, g, b),
            tag: None,
        };
        let s = &self.store.settings;
        let route = &self.routes[self.route_idx];
        let scene = Self::scene_of(s, route, vec![you], self.still, 0.0, s.camera);
        self.gpu.draw(
            &ui.painter_at(avail),
            view,
            &scene,
            crate::gfx::Detail {
                level: s.gfx_quality,
                graphics: s.graphics(),
                render_scale: 1.0,
            },
            &[],
        );
    }

    /// Take in the frame asked for, if it has come.
    fn look_at_frame(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.pictures else { return };
        let Some(image) = p.coming.as_ref().and_then(|rx| rx.try_recv().ok()) else {
            return;
        };
        p.coming = None;
        p.frames += 1;
        p.same = match &p.last {
            Some(last) if *last == image => p.same + 1,
            _ => 1,
        };
        if p.same < SAME && p.frames < RESTLESS {
            p.last = Some(image);
            return;
        }
        let shot = &p.shots[p.now];
        if p.same < SAME {
            p.restless.push(shot.name.clone());
        }
        if let Err(e) = save(&p.folder.join(format!("{}.png", shot.name)), &image) {
            give_up(&format!("{}: {e}", shot.name));
        }
        println!(
            "{:3} of {}  {}  ({:.1} s)",
            p.now + 1,
            p.shots.len(),
            shot.name,
            p.since.elapsed().as_secs_f32()
        );
        let (route, at) = (shot.route, shot.at);
        p.now += 1;
        p.since = Instant::now();
        p.last = None;
        p.same = 0;
        p.frames = 0;
        match p.shots.get(p.now) {
            Some(next) => {
                let moved = (next.route, next.at) != (route, at);
                self.point_at_shot(moved);
            }
            None => {
                for name in &p.restless {
                    println!("Still changing from frame to frame when it was taken: {name}");
                }
                self.pictures = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// Save `image` as a `.png` file.
fn save(path: &Path, image: &egui::ColorImage) -> anyhow::Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut png = png::Encoder::new(file, image.width() as u32, image.height() as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.set_compression(png::Compression::Fast);
    let rgb: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|c| [c.r(), c.g(), c.b()])
        .collect();
    let mut writer = png.write_header()?;
    writer.write_image_data(&rgb)?;
    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scenery_is_pictured_at_every_time_of_day() {
        let routes = route::builtin();
        let all = shots(&routes, None, (0, 1));
        for scenery in routes.iter().map(|r| r.scenery) {
            let of: Vec<&Shot> = all
                .iter()
                .filter(|s| routes[s.route].scenery == scenery)
                .collect();
            for time in TimeOfDay::ALL {
                assert!(of.iter().any(|s| s.time == time), "{scenery:?} {time:?}");
            }
            assert!(of.iter().any(|s| s.weather == Weather::Rain));
            // One route of each, no spot past its end.
            assert!(of.iter().all(|s| s.route == of[0].route));
            assert!(of.iter().all(|s| s.at < routes[s.route].length));
        }
        let mut names: Vec<&str> = all.iter().map(|s| s.name.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all.len(), "two pictures of one name");
        // Pictures at one spot come one after another, so its land is
        // built once.
        let mut spots: Vec<(usize, f64)> = all.iter().map(|s| (s.route, s.at)).collect();
        spots.dedup();
        let day = all.iter().filter(|s| s.name.ends_with("-day")).count();
        assert_eq!(spots.len(), day);
    }

    #[test]
    fn the_shares_are_all_the_pictures_once() {
        let routes = route::builtin();
        for of in [2, 6, 9] {
            let mut together: Vec<Shot> = (1..=of)
                .flat_map(|k| shots(&routes, None, share(&format!("{k}/{of}")).unwrap()))
                .collect();
            together.sort_by(|a, b| a.name.cmp(&b.name));
            let mut all = shots(&routes, None, (0, 1));
            all.sort_by(|a, b| a.name.cmp(&b.name));
            assert_eq!(together, all, "{of} shares");
        }
        for wrong in ["0/6", "7/6", "1/0", "2", "a/b", ""] {
            assert_eq!(share(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn one_route_can_be_pictured_alone() {
        let routes = route::builtin();
        for i in 0..routes.len() {
            let some = shots(&routes, Some(i), (0, 1));
            assert!(some.len() >= 4, "{}: {}", routes[i].name, some.len());
            assert!(some.iter().all(|s| s.route == i));
        }
    }
}
