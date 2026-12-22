//! The parts of the bike that are recorded (`assets/sounds`, see its
//! README): chains and roads that join up end to end, played faster or
//! slower with the bike, and the single clicks of a freewheel, played at
//! the speed of the wheel.

use super::calls::{Rng, RATE};
use super::mix::Level;
use std::sync::LazyLock;

/// A recording, and how loud it is played.
pub struct Recording {
    samples: LazyLock<Vec<f32>>,
    loud: f32,
}

macro_rules! recording {
    ($name:ident, $file:literal, $loud:literal) => {
        pub static $name: Recording = Recording {
            samples: LazyLock::new(|| {
                unpack(include_bytes!(concat!(
                    "../../assets/sounds/",
                    $file,
                    ".ulaw"
                )))
            }),
            loud: $loud,
        };
    };
}

recording!(CHAIN_RIDDEN, "chain-ridden", 1.37);
recording!(CHAIN_MOUNTAIN, "chain-mountain", 1.28);
recording!(ROAD_WET, "road-wet", 0.109);
recording!(ROAD_SOFT, "road-soft", 0.1);
recording!(FREEWHEEL_RIDDEN, "freewheel-ridden", 0.147);
recording!(FREEWHEEL_MOUNTAIN, "freewheel-mountain", 0.155);

/// Samples from -1 to 1 from their bytes, whose steps are finer for quiet
/// than for loud (`pack` in `tools/sounds/bike.py`).
fn unpack(bytes: &[u8]) -> Vec<f32> {
    let table: Vec<f32> = (0..256)
        .map(|b| {
            let v = (b as f32 - 128.0) / 127.0;
            v.signum() * (256f32.powf(v.abs()) - 1.0) / 255.0
        })
        .collect();
    bytes.iter().map(|b| table[usize::from(*b)]).collect()
}

impl Recording {
    /// It at `at` samples, coming round again after its end.
    #[inline]
    fn read(samples: &[f32], at: f64) -> f32 {
        let i = at as usize;
        let u = (at - i as f64) as f32;
        let n = samples.len();
        samples[i % n] * (1.0 - u) + samples[(i + 1) % n] * u
    }
}

/// A chain or a road, playing.
#[derive(Default)]
pub struct Tape {
    at: f64,
    left: Level,
    right: Level,
}

impl Tape {
    /// Add a block of a chain at `speed` (1 as recorded).
    pub fn chain(&mut self, out: &mut [[f32; 2]], what: &Recording, speed: f32, loud: f32) {
        self.left.set(loud * what.loud);
        if self.left.silent() {
            return;
        }
        let samples: &[f32] = &what.samples;
        self.at %= samples.len() as f64;
        for o in out {
            let v = Recording::read(samples, self.at) * self.left.next();
            self.at += f64::from(speed);
            o[0] += v * 0.96;
            o[1] += v * 1.04;
        }
    }

    /// Add a block of a road: heard on each side from another place in it,
    /// so it is all around you.
    pub fn road(&mut self, out: &mut [[f32; 2]], what: &Recording, speed: f32, loud: f32) {
        self.right.set(loud * what.loud);
        if self.right.silent() {
            return;
        }
        let samples: &[f32] = &what.samples;
        let n = samples.len() as f64;
        self.at %= n;
        for o in out {
            let g = self.right.next();
            let a = Recording::read(samples, self.at);
            let b = Recording::read(samples, self.at + 0.47 * n);
            self.at += f64::from(speed);
            o[0] += g * (0.82 * a + 0.27 * b);
            o[1] += g * (0.82 * b + 0.27 * a);
        }
    }
}

/// Clicks of a freewheel to a turn of the wheel, and the road that is.
const PAWLS: f32 = 16.0;
const WHEEL: f32 = 2.1;
/// How many samples one lasts.
const CLICK: usize = 1200;

/// The freewheel: its pawls clicking over the teeth while you coast.
pub struct Hub {
    r: Rng,
    /// How far to the next click.
    pawl: f32,
    last: usize,
    /// Those that are sounding: which, and how far along.
    clicks: Vec<(usize, usize)>,
    level: Level,
}

impl Hub {
    pub fn new(seed: u32) -> Hub {
        Hub {
            r: Rng::new(seed),
            pawl: 0.0,
            last: 0,
            clicks: Vec::new(),
            level: Level::default(),
        }
    }

    pub fn add(&mut self, out: &mut [[f32; 2]], what: &Recording, speed: f32, loud: f32) {
        // Slower, each click is softer.
        self.level
            .set(loud * what.loud * (0.35 + 0.65 * (speed / 9.0).min(1.0)));
        if self.level.silent() {
            self.clicks.clear();
            return;
        }
        let samples: &[f32] = &what.samples;
        let step = speed / WHEEL * PAWLS / RATE;
        for o in out {
            self.pawl += step;
            if self.pawl >= 1.0 {
                self.pawl -= 1.0 + self.r.within(-0.025, 0.025);
                // Any but the last one: the same few in a row would drone.
                let others = samples.len() / CLICK - 1;
                self.last = (self.last + 1 + self.r.below(others)) % (others + 1);
                self.clicks.push((self.last, 0));
            }
            let mut v = 0.0;
            for (which, at) in &mut self.clicks {
                v += samples[*which * CLICK + *at];
                *at += 1;
            }
            self.clicks.retain(|c| c.1 < CLICK);
            let v = v * self.level.next();
            o[0] += v;
            o[1] += v;
        }
    }
}
