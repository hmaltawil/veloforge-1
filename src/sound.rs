//! Everything you hear: the workout's beeps, and the ride itself (the wind,
//! the bike and the land around you). It is worked out as it plays (`mix.rs`,
//! and `calls.rs` for the birds and the like), all but some of the chains,
//! the freewheel and the tyres, which are recorded (`recorded.rs`), on a
//! thread of its own, and sent straight to the system's sound (`output.rs`).
//! With nothing to hear the sound card is let go.

mod calls;
mod mix;
mod output;
mod recorded;

pub use calls::{Caller, GATE_LEAD};
pub use mix::{ChainSound, Heard, Moment, Shore, Sounds, TyreSound};

use mix::{Mixer, BLOCK};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// Countdown tick before an interval change.
    Tick,
    /// The interval changes now.
    Change,
    /// Workout complete.
    Done,
    /// Something needs attention (e.g. the trainer disconnected).
    Alert,
}

impl Cue {
    /// (frequency Hz, duration ms) notes; 0 Hz is a pause.
    fn notes(self) -> &'static [(f32, u32)] {
        match self {
            Cue::Tick => &[(880.0, 110)],
            Cue::Change => &[(1320.0, 380)],
            Cue::Done => &[
                (660.0, 160),
                (0.0, 40),
                (880.0, 160),
                (0.0, 40),
                (1320.0, 420),
            ],
            Cue::Alert => &[(440.0, 220), (0.0, 90), (330.0, 320)],
        }
    }
}

/// What to tell someone whose computer has no way to play sound: on Linux the
/// command that installs what is missing (from /etc/os-release), or a general
/// hint where the system is not one we know.
pub fn install_hint() -> &'static str {
    if cfg!(any(windows, target_os = "macos")) {
        return "Check that the computer has a sound output.";
    }
    static HINT: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    HINT.get_or_init(|| {
        let release = ["/etc/os-release", "/usr/lib/os-release"]
            .iter()
            .find_map(|p| std::fs::read_to_string(p).ok());
        release.map_or(GENERAL_HINT, |r| install_hint_for(&r))
    })
}

const GENERAL_HINT: &str = "Install ALSA's library and PipeWire's ALSA plugin (pipewire-alsa) \
                            with your package manager.";

/// The install hint for the system an os-release file describes: its `ID`
/// first, then the systems it says it is like (`ID_LIKE`).
fn install_hint_for(os_release: &str) -> &'static str {
    let field = |key: &str| {
        os_release
            .lines()
            .find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches(['"', '\'']).to_ascii_lowercase())
            .unwrap_or_default()
    };
    let (id, like) = (field("ID"), field("ID_LIKE"));
    for name in id.split_whitespace().chain(like.split_whitespace()) {
        let hint = match name {
            "debian" | "ubuntu" => {
                "It may be fixed with: sudo apt install libasound2 pipewire-alsa"
            }
            "fedora" | "rhel" | "centos" => {
                "It may be fixed with: sudo dnf install alsa-lib pipewire-alsa"
            }
            "arch" => "It may be fixed with: sudo pacman -S alsa-lib pipewire-alsa",
            n if n == "suse" || n.starts_with("opensuse") => {
                "It may be fixed with: sudo zypper install libasound2 pipewire-alsa"
            }
            _ => continue,
        };
        return hint;
    }
    GENERAL_HINT
}

/// The ride is not heard any more once the app has said nothing about it
/// for this long (it is busy, or the computer slept).
const STALE: Duration = Duration::from_secs(4);
/// How long to wait before trying a sound output that failed again.
const RETRY: Duration = Duration::from_secs(10);

/// What the app tells the sound thread, and hears back.
#[derive(Default)]
struct Shared {
    heard: Option<(Heard, Instant)>,
    moments: Vec<Moment>,
    quit: bool,
    /// Why there is no sound, if there is not.
    problem: Option<String>,
    log: Vec<String>,
}

pub struct Sound {
    shared: Arc<(Mutex<Shared>, Condvar)>,
    volume: f32,
}

impl Sound {
    /// `volume` is the beeps'; `old_files` is where earlier versions kept
    /// them as files, cleared away.
    pub fn new(old_files: &Path, volume: f32) -> Sound {
        for f in ["tick.wav", "change.wav", "done.wav", "alert.wav"] {
            let _ = std::fs::remove_file(old_files.join(f));
        }
        let _ = std::fs::remove_dir(old_files);
        let shared = Arc::new((Mutex::new(Shared::default()), Condvar::new()));
        let theirs = shared.clone();
        let started = std::thread::Builder::new()
            .name("sound".into())
            .spawn(move || play_on(&theirs));
        if let (Err(e), Ok(mut s)) = (started, shared.0.lock()) {
            s.problem = Some(e.to_string());
        }
        Sound { shared, volume }
    }

    fn tell(&self, f: impl FnOnce(&mut Shared)) {
        if let Ok(mut s) = self.shared.0.lock() {
            f(&mut s);
            self.shared.1.notify_one();
        }
    }

    /// Why there is no sound, once it has been tried and failed.
    pub fn problem(&self) -> Option<String> {
        self.shared.0.lock().ok().and_then(|s| s.problem.clone())
    }

    /// Lines for the log since the last call.
    pub fn take_log(&self) -> Vec<String> {
        self.shared
            .0
            .lock()
            .map(|mut s| std::mem::take(&mut s.log))
            .unwrap_or_default()
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
    }

    /// One of the workout's beeps.
    pub fn play(&self, cue: Cue) {
        self.moment(Moment::Beep(render(cue.notes(), self.volume)));
    }

    /// Something to be heard now.
    pub fn moment(&self, m: Moment) {
        self.tell(|s| {
            // With no output to play them on they are not saved up.
            if s.moments.len() < 16 {
                s.moments.push(m);
            }
        });
    }

    /// What the ride is doing now (told every frame), or that there is none
    /// to be heard.
    pub fn hear(&self, heard: Option<Heard>) {
        self.tell(|s| s.heard = heard.map(|h| (h, Instant::now())));
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.tell(|s| s.quit = true);
    }
}

/// The sound thread: waits until there is something to hear, then plays
/// until there has been nothing for a while.
fn play_on((shared, news): &(Mutex<Shared>, Condvar)) {
    let mut mixer = Mixer::new(std::process::id());
    let mut known = false;
    loop {
        {
            let Ok(s) = shared.lock() else { return };
            let Ok(s) = news.wait_while(s, |s| {
                !s.quit && s.moments.is_empty() && !s.heard.is_some_and(|(h, _)| h.audible())
            }) else {
                return;
            };
            if s.quit {
                return;
            }
        }
        let played = match output::Output::open() {
            Ok(mut out) => {
                if let Ok(mut s) = shared.lock() {
                    s.problem = None;
                    if !known {
                        known = true;
                        s.log.push(format!("Sound: {}", out.name()));
                    }
                }
                play(shared, &mut mixer, &mut out)
            }
            Err(e) => Err(e),
        };
        match played {
            Ok(true) => {}
            Ok(false) => return,
            Err(e) => {
                let Ok(mut s) = shared.lock() else { return };
                if s.problem.as_ref() != Some(&e) {
                    s.log.push(format!("No sound: {e}"));
                }
                s.problem = Some(e);
                // Beeps due by now would only come late.
                s.moments.clear();
                let Ok((mut s, _)) = news.wait_timeout_while(s, RETRY, |s| !s.quit) else {
                    return;
                };
                if s.quit {
                    return;
                }
                s.moments.clear();
            }
        }
    }
}

/// Play until it has been quiet for a while (true) or the app closes
/// (false).
fn play(
    shared: &Mutex<Shared>,
    mixer: &mut Mixer,
    out: &mut output::Output,
) -> Result<bool, String> {
    let mut block = [[0.0f32; 2]; BLOCK];
    let mut samples = [0i16; BLOCK * 2];
    let (start, mut played) = (Instant::now(), Duration::ZERO);
    loop {
        let (heard, moments) = {
            let Ok(mut s) = shared.lock() else {
                return Ok(false);
            };
            if s.quit {
                return Ok(false);
            }
            let heard = s
                .heard
                .filter(|(h, at)| h.audible() && at.elapsed() < STALE)
                .map(|(h, _)| h);
            (heard, std::mem::take(&mut s.moments))
        };
        for m in moments {
            mixer.moment(m);
        }
        mixer.block(heard.as_ref(), &mut block);
        if heard.is_none() && mixer.idle() {
            return Ok(true);
        }
        for (o, v) in samples.iter_mut().zip(block.as_flattened()) {
            *o = (v * i16::MAX as f32) as i16;
        }
        out.write(&samples)?;
        // The output keeps the time, but one that throws the sound away
        // may not: never run far ahead.
        played += Duration::from_secs_f32(BLOCK as f32 / calls::RATE);
        if let Some(ahead) = played.checked_sub(start.elapsed() + Duration::from_millis(500)) {
            std::thread::sleep(ahead);
        }
    }
}

/// Sine tones with short fades so they do not click.
fn render(notes: &[(f32, u32)], volume: f32) -> Vec<f32> {
    let amp = volume.clamp(0.0, 1.0) * 0.8;
    let fade = calls::RATE / 125.0; // 8 ms
    let mut out = Vec::new();
    for &(freq, ms) in notes {
        let n = (calls::RATE * ms as f32 / 1000.0) as usize;
        for i in 0..n {
            let env = (i.min(n - 1 - i) as f32 / fade).min(1.0);
            // (0 Hz is silent by itself.)
            let v = (i as f32 * freq * std::f32::consts::TAU / calls::RATE).sin();
            out.push(v * env * amp);
        }
    }
    out
}

#[cfg(test)]
mod tests;
