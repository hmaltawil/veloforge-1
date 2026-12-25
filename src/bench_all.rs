//! `--bench all`: the benchmark on every scenery, one after another, and one
//! table of the results beside the last ones. Each scenery is a run of the
//! app of its own (as `--bench` by hand is), so none inherits another's
//! land, shaders or memory; this side opens no window.

use crate::route::Scenery;
use crate::store::Paths;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Where a run of the app is told to leave its [`Outcome`].
pub const OUTCOME: &str = "VELOFORGE_BENCH_OUTCOME";

/// The stretch ridden in each scenery: its built-in route, from where it is
/// heavy to draw. Changing one makes its earlier results no comparison:
/// `Row::stretch` keeps them apart.
struct Stretch {
    scenery: Scenery,
    route: &'static str,
    km: f64,
    reverse: bool,
}

const STRETCHES: [Stretch; 6] = [
    Stretch {
        scenery: Scenery::Hills,
        route: "valley-loop",
        km: 0.0,
        reverse: false,
    },
    // This way round it starts along the lake, by the castle.
    Stretch {
        scenery: Scenery::Lake,
        route: "lakeside",
        km: 0.0,
        reverse: true,
    },
    Stretch {
        scenery: Scenery::Alpine,
        route: "col-loop",
        km: 0.0,
        reverse: false,
    },
    // Through a village.
    Stretch {
        scenery: Scenery::Coast,
        route: "island-coast",
        km: 5.0,
        reverse: false,
    },
    Stretch {
        scenery: Scenery::Japan,
        route: "sakura-lake",
        km: 0.0,
        reverse: false,
    },
    // Under the willows of light.
    Stretch {
        scenery: Scenery::Otherworld,
        route: "halo-reach",
        km: 0.5,
        reverse: false,
    },
];

impl Stretch {
    /// As the arguments that ride it alone.
    fn args(&self) -> String {
        let mut out = format!("--route {}", self.route);
        if self.km > 0.0 {
            out += &format!(" --km {}", self.km);
        }
        if self.reverse {
            out += " --reverse";
        }
        out
    }
}

/// What one run measured, handed from the app to the table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outcome {
    pub setup: Setup,
    pub numbers: Numbers,
    /// The whole report, as `--bench` prints it.
    pub report: String,
}

/// What results must share to be compared.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub detail: String,
    /// The share of the view's pixels the world is drawn at, in percent.
    pub percent: f32,
    pub size: (f32, f32),
    pub graphics: String,
}

impl Setup {
    /// Whether results can be compared. The view's height differs by a few
    /// pixels from run to run with the desktop's panels: no matter.
    fn like(&self, o: &Setup) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() <= 0.02 * a.max(b);
        self.detail == o.detail
            && self.graphics == o.graphics
            && near(self.percent, o.percent)
            && near(self.size.0, o.size.0)
            && near(self.size.1, o.size.1)
    }
}

/// The numbers in the table; the times are milliseconds a frame.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Numbers {
    pub fps: f32,
    pub slowest: f32,
    pub slow_frames: u32,
    /// None where the driver cannot time the graphics card.
    pub card: Option<Card>,
}

/// The graphics card's time, part by part.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    pub total: f32,
    pub shadows: f32,
    pub trees: f32,
    pub ground: f32,
    pub grass: f32,
    pub sky: f32,
    pub water: f32,
    pub finishing: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Row {
    scenery: String,
    stretch: String,
    numbers: Numbers,
}

/// Every scenery measured once.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Run {
    when: String,
    /// The version, and the branch and commit when run by cargo from the
    /// source.
    build: String,
    secs: f64,
    setup: Setup,
    rows: Vec<Row>,
}

/// How many runs `bench-all.json` keeps.
const KEPT: usize = 30;

/// The seconds to ride each scenery if the arguments ask for `--bench all`,
/// or why they cannot be followed.
pub fn asked(args: &[String]) -> Option<Result<f64, String>> {
    let i = args.iter().position(|a| a == "--bench")?;
    if args.get(i + 1).map(String::as_str) != Some("all") {
        return None;
    }
    let secs = args.get(i + 2).and_then(|v| v.parse::<f64>().ok());
    // Everything else would change what is measured for this run only.
    let known = i + 2 + usize::from(secs.is_some());
    if let Some(other) = args[1..i].iter().chain(&args[known..]).next() {
        return Some(Err(format!(
            "--bench all takes only the seconds to ride each scenery, not {other:?}"
        )));
    }
    Some(Ok(secs.unwrap_or(60.0).clamp(5.0, 600.0)))
}

/// Ride every scenery, then print the table and keep the results. Returns
/// the exit code.
pub fn run(secs: f64) -> i32 {
    match measure(secs) {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("veloforge: {why}");
            1
        }
    }
}

fn measure(secs: f64) -> Result<(), String> {
    let data = Paths::new().data;
    std::fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
    let history = data.join("bench-all.json");
    let mut runs = load(&history)?;
    println!(
        "Riding {} sceneries for {secs:.0} s each: about {:.0} minutes. Leave the window alone.",
        STRETCHES.len(),
        (STRETCHES.len() as f64 * (secs + 15.0) / 60.0).ceil()
    );
    let mut setup: Option<Setup> = None;
    let mut rows = Vec::new();
    let mut reports = String::new();
    for (i, s) in STRETCHES.iter().enumerate() {
        println!(
            "{} of {}: {} ({})",
            i + 1,
            STRETCHES.len(),
            s.scenery.label(),
            s.args()
        );
        let got = ride(s, secs, &data.join("bench-outcome.json"))
            .map_err(|e| format!("{}: {e}. Nothing was kept.", s.scenery.label()))?;
        println!("    {}", in_short(&got.numbers));
        // A window resized or settings changed halfway.
        let first = setup.get_or_insert_with(|| got.setup.clone());
        if !first.like(&got.setup) {
            return Err(format!(
                "{}: the window or the graphics settings changed since the first scenery, \
                 so the results can't share a table. Nothing was kept.",
                s.scenery.label()
            ));
        }
        reports += &format!("\n{}", got.report);
        rows.push(Row {
            scenery: s.scenery.label().into(),
            stretch: s.args(),
            numbers: got.numbers,
        });
    }
    let run = Run {
        when: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        build: build(),
        secs,
        setup: setup.unwrap_or_default(),
        rows,
    };
    let table = table(&run, last_like(&runs, &run), !runs.is_empty());
    println!("\n{table}");
    let text = data.join("bench-all.txt");
    crate::disk::write(&text, format!("{table}{reports}").as_bytes())
        .map_err(|e| format!("{}: {e}", text.display()))?;
    runs.push(run);
    let old = runs.len().saturating_sub(KEPT);
    runs.drain(..old);
    let json = serde_json::to_vec_pretty(&runs).map_err(|e| e.to_string())?;
    crate::disk::write(&history, &json).map_err(|e| format!("{}: {e}", history.display()))?;
    println!("Each scenery's full report: {}", text.display());
    Ok(())
}

/// The runs kept so far. A file that cannot be read stops the benchmark
/// before it starts, rather than be written over at the end.
fn load(path: &Path) -> Result<Vec<Run>, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
            format!(
                "the earlier results in {} can't be read ({e}); move the file away to start afresh",
                path.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Run the app on one stretch and read what it measured.
fn ride(s: &Stretch, secs: f64, outcome: &Path) -> Result<Outcome, String> {
    let _ = std::fs::remove_file(outcome);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = Command::new(exe)
        .args(["--bench", &secs.to_string()])
        .args(s.args().split(' '))
        .env(OUTCOME, outcome)
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // Long enough for shaders built for the first time on a slow machine.
    let limit = Instant::now() + Duration::from_secs_f64(secs + 180.0);
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break status,
            None if Instant::now() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("the benchmark never finished".into());
            }
            None => std::thread::sleep(Duration::from_millis(200)),
        }
    };
    let bytes = std::fs::read(outcome).map_err(|_| {
        if status.success() {
            "the window was closed before the end".to_string()
        } else {
            format!("the benchmark stopped early ({status})")
        }
    })?;
    let _ = std::fs::remove_file(outcome);
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

/// This version, with the branch and commit when cargo runs it from the
/// source: two branches being compared have the same version.
fn build() -> String {
    let version = env!("CARGO_PKG_VERSION").to_string();
    // Set by `cargo run`, not in an installed app.
    let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR") else {
        return version;
    };
    let git = |args: &[&str]| -> Option<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (out.status.success() && !text.is_empty()).then_some(text)
    };
    let Some(commit) = git(&["rev-parse", "--short", "HEAD"]) else {
        return version;
    };
    let branch = git(&["branch", "--show-current"]).unwrap_or_else(|| "no branch".into());
    let changed = git(&["status", "--porcelain", "--untracked-files=no"]).is_some();
    format!(
        "{version}, {branch} at {commit}{}",
        if changed { " with changes" } else { "" }
    )
}

/// The latest run that can be compared with this one.
fn last_like<'a>(runs: &'a [Run], run: &Run) -> Option<&'a Run> {
    runs.iter()
        .rev()
        .find(|r| r.secs == run.secs && r.setup.like(&run.setup))
}

fn in_short(n: &Numbers) -> String {
    let card = n.card.map_or(String::new(), |c| {
        format!(", graphics card {:.1} ms", c.total)
    });
    format!("{:.1} frames a second{card}", n.fps)
}

/// The results, each beside the last one, and the change in each part of
/// the graphics card's time.
fn table(run: &Run, last: Option<&Run>, earlier: bool) -> String {
    let s = &run.setup;
    let mut out = format!(
        "VeloForge benchmark of every scenery, {:.0} s each\n\
         Detail {}, world drawn at {:.0}% of {:.0}x{:.0} pixels\n\
         Graphics: {}\n\
         Now:  {} ({})\n",
        run.secs, s.detail, s.percent, s.size.0, s.size.1, s.graphics, run.when, run.build
    );
    out += &match last {
        Some(l) => format!("Last: {} ({})\n", l.when, l.build),
        None if earlier => {
            "Last: none with these graphics settings, window size and length\n".into()
        }
        None => "Last: none yet, the next run is set beside this one\n".into(),
    };
    let before = |r: &Row| {
        last.and_then(|l| l.rows.iter().find(|o| o.stretch == r.stretch))
            .map(|o| &o.numbers)
    };
    let was = |v: Option<f32>| v.map_or("-".into(), |v| format!("{v:.1}"));
    // Two columns, now and last, for each of these.
    out += &format!(
        "\n{:<20}{:>14}{:>16}{:>16}{:>9}{:>14}\n{:<20}{:>7}{:>7}{:>9}{:>7}{:>9}{:>7}{:>9}{:>7}{:>7}\n",
        "", "Frames/s", "Slowest 1% ms", "Card ms", "", "Slow frames",
        "", "now", "last", "now", "last", "now", "last", "change", "now", "last",
    );
    for r in &run.rows {
        let (n, b) = (&r.numbers, before(r));
        let card = n.card.map(|c| c.total);
        let card_was = b.and_then(|b| b.card).map(|c| c.total);
        let change = match (card, card_was) {
            (Some(a), Some(b)) => signed(a - b),
            _ => "-".into(),
        };
        out += &format!(
            "{:<20}{:>7}{:>7}{:>9}{:>7}{:>9}{:>7}{:>9}{:>7}{:>7}\n",
            r.scenery,
            was(Some(n.fps)),
            was(b.map(|b| b.fps)),
            was(Some(n.slowest)),
            was(b.map(|b| b.slowest)),
            was(card),
            was(card_was),
            change,
            n.slow_frames,
            b.map_or("-".into(), |b| b.slow_frames.to_string()),
        );
    }
    if run.rows.iter().any(|r| r.numbers.card.is_some()) {
        out += &format!(
            "\nGraphics card ms by part{}\n",
            if last.is_some() {
                " (and the change since last)"
            } else {
                ""
            }
        );
        out += &format!("{:<20}", "");
        for (name, _) in PARTS {
            out += &format!("{name:>13}");
        }
        out += "\n";
        for r in &run.rows {
            let Some(c) = &r.numbers.card else { continue };
            let old = before(r).and_then(|b| b.card);
            out += &format!("{:<20}", r.scenery);
            for (_, part) in PARTS {
                let cell = match &old {
                    Some(o) => format!("{:.1} ({})", part(c), signed(part(c) - part(o))),
                    None => format!("{:.1}", part(c)),
                };
                out += &format!("{cell:>13}");
            }
            out += "\n";
        }
    }
    out
}

type Part = (&'static str, fn(&Card) -> f32);

const PARTS: [Part; 7] = [
    ("Shadows", |c| c.shadows),
    ("Trees", |c| c.trees),
    ("Ground", |c| c.ground),
    ("Grass", |c| c.grass),
    ("Sky", |c| c.sky),
    ("Water", |c| c.water),
    ("Finishing", |c| c.finishing),
];

/// A change with its sign, nought for one that rounds to nothing.
fn signed(v: f32) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v == 0.0 {
        "0.0".into()
    } else {
        format!("{v:+.1}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        std::iter::once("veloforge")
            .chain(s.split_whitespace())
            .map(String::from)
            .collect()
    }

    fn a_run(build: &str, fps: f32, trees: f32) -> Run {
        Run {
            when: "2026-12-25 06:00".into(),
            build: build.into(),
            secs: 60.0,
            setup: Setup {
                detail: "High".into(),
                percent: 100.0,
                size: (2540.0, 1296.0),
                graphics: "MX250".into(),
            },
            rows: STRETCHES
                .iter()
                .map(|s| Row {
                    scenery: s.scenery.label().into(),
                    stretch: s.args(),
                    numbers: Numbers {
                        fps,
                        slowest: 22.0,
                        slow_frames: 3,
                        card: Some(Card {
                            total: 10.0 + trees,
                            trees,
                            ..Default::default()
                        }),
                    },
                })
                .collect(),
        }
    }

    #[test]
    fn every_scenery_is_ridden_on_a_route_of_its_own() {
        let routes = crate::route::builtin();
        for scenery in Scenery::ALL {
            let s = STRETCHES.iter().filter(|s| s.scenery == scenery);
            assert_eq!(s.count(), 1, "{scenery:?}");
        }
        for s in &STRETCHES {
            let r = routes.iter().find(|r| r.id == s.route).expect(s.route);
            assert_eq!(r.scenery, s.scenery, "{}", s.route);
            assert!(s.km * 1000.0 < r.length, "{}", s.route);
        }
    }

    #[test]
    fn only_bench_all_is_taken() {
        assert_eq!(asked(&args("")), None);
        assert_eq!(asked(&args("--bench")), None);
        assert_eq!(asked(&args("--bench 60 --route coast")), None);
        assert_eq!(asked(&args("--bench all")), Some(Ok(60.0)));
        assert_eq!(asked(&args("--bench all 20")), Some(Ok(20.0)));
        for other in [
            "--bench all --km 5",
            "--demo --bench all 20",
            "--bench all 20 30",
        ] {
            assert!(matches!(asked(&args(other)), Some(Err(_))), "{other}");
        }
    }

    #[test]
    fn results_are_set_beside_the_last_like_them() {
        let now = a_run("new", 50.0, 4.0);
        let mut low = a_run("on Low", 60.0, 1.0);
        low.setup.detail = "Low".into();
        let mut taller = a_run("old", 45.0, 5.5);
        taller.setup.size.1 = 1287.0;
        let runs = [a_run("oldest", 40.0, 6.0), taller, low];
        let last = last_like(&runs, &now).expect("a run on High");
        assert_eq!(last.build, "old");
        let t = table(&now, Some(last), true);
        let row = |name: &str, nth: usize| -> Vec<String> {
            t.lines()
                .filter(|l| l.starts_with(name))
                .nth(nth)
                .expect(name)
                .trim_start_matches(name)
                .split_whitespace()
                .map(String::from)
                .collect()
        };
        for s in Scenery::ALL {
            assert_eq!(
                row(s.label(), 0),
                ["50.0", "45.0", "22.0", "22.0", "14.0", "15.5", "-1.5", "3", "3"]
            );
            assert!(row(s.label(), 1).join(" ").contains("4.0 (-1.5) 0.0 (0.0)"));
        }
        let t = table(&now, last_like(&runs[2..], &now), true);
        assert!(t.contains("Last: none with these"), "{t}");
    }
}
