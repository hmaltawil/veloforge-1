//! What calls out from the land as you ride by: birds, insects, frogs,
//! bells, and Otherworld's chimes and leviathans. Nothing is a recording:
//! each call is worked out from notes when it is needed, a little different
//! every time, as one stretch of mono samples peaking at about 1.

use std::f32::consts::TAU;

pub const RATE: f32 = 48_000.0;

/// Who or what is calling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// Slow, fluted phrases ending in a twitter.
    Blackbird,
    /// "Teacher, teacher, teacher."
    GreatTit,
    /// A rattle running down to a flourish.
    Chaffinch,
    /// A long, hurried warble high over the fields.
    Skylark,
    Cuckoo,
    WoodPigeon,
    Duck,
    Gull,
    /// The Japanese bush warbler: a long swelling whistle, then "ho-ke-kyo".
    BushWarbler,
    /// The evening cicada (higurashi): "kana-kana-kana", running down.
    EveningCicada,
    /// The bell cricket (suzumushi) of Japanese nights.
    BellCricket,
    Cricket,
    Frogs,
    Owl,
    /// A few cows grazing with bells on.
    Cowbells,
    /// A temple's great bell, struck once, far off.
    TempleBell,
    /// The leviathans of Otherworld, calling to each other.
    Leviathan,
    /// A run of small glassy notes from Otherworld's bell trees.
    BellTree,
}

impl Caller {
    #[cfg(test)]
    pub const ALL: [Caller; 18] = [
        Caller::Blackbird,
        Caller::GreatTit,
        Caller::Chaffinch,
        Caller::Skylark,
        Caller::Cuckoo,
        Caller::WoodPigeon,
        Caller::Duck,
        Caller::Gull,
        Caller::BushWarbler,
        Caller::EveningCicada,
        Caller::BellCricket,
        Caller::Cricket,
        Caller::Frogs,
        Caller::Owl,
        Caller::Cowbells,
        Caller::TempleBell,
        Caller::Leviathan,
        Caller::BellTree,
    ];

    /// How loud it is close by, how far off it is (m, nearest and
    /// furthest), and how much of it comes back as an echo.
    pub fn range(self) -> (f32, f32, f32, f32) {
        match self {
            Caller::Skylark => (0.059, 35.0, 70.0, 0.25),
            Caller::Cuckoo => (0.153, 90.0, 180.0, 0.7),
            Caller::WoodPigeon => (0.117, 25.0, 70.0, 0.4),
            Caller::Duck => (0.059, 25.0, 60.0, 0.3),
            Caller::Gull => (0.090, 30.0, 110.0, 0.35),
            Caller::BushWarbler => (0.117, 25.0, 80.0, 0.6),
            Caller::EveningCicada => (0.054, 25.0, 70.0, 0.5),
            Caller::BellCricket => (0.032, 8.0, 30.0, 0.2),
            Caller::Cricket => (0.032, 8.0, 35.0, 0.1),
            Caller::Frogs => (0.059, 20.0, 60.0, 0.3),
            Caller::Owl => (0.135, 60.0, 150.0, 0.8),
            Caller::Cowbells => (0.090, 40.0, 120.0, 0.4),
            Caller::TempleBell => (0.225, 200.0, 300.0, 0.6),
            Caller::Leviathan => (0.189, 120.0, 200.0, 1.0),
            Caller::BellTree => (0.054, 20.0, 60.0, 1.0),
            _ => (0.090, 18.0, 65.0, 0.4),
        }
    }
}

/// Random numbers, the same every time from the same seed.
#[derive(Debug, Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9e37_79b9) | 1)
    }
    pub fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// From -1 to 1: white noise.
    pub fn noise(&mut self) -> f32 {
        self.bits() as i32 as f32 / 2_147_483_648.0
    }
    pub fn within(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (0.5 + 0.5 * self.noise())
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.bits() >> 8) as usize % n
    }
}

/// A stretch of sound being put together.
#[derive(Default)]
struct Strip(Vec<f32>);

impl Strip {
    /// Add a tone from `at`, `secs` long: its pitch (Hz) and loudness at
    /// each point of it (0 to 1), and how strong its overtones are.
    fn tone(
        &mut self,
        at: f32,
        secs: f32,
        pitch: impl Fn(f32) -> f32,
        loud: impl Fn(f32) -> f32,
        overtones: &[f32],
    ) {
        let first = (at.max(0.0) * RATE) as usize;
        let n = (secs * RATE) as usize;
        if self.0.len() < first + n {
            self.0.resize(first + n, 0.0);
        }
        let mut turn = 0.0f32;
        for (i, out) in self.0[first..first + n].iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            turn = (turn + pitch(u) / RATE).fract();
            let mut v = (turn * TAU).sin();
            for (k, o) in overtones.iter().enumerate() {
                v += o * (turn * (k + 2) as f32 * TAU).sin();
            }
            *out += v * loud(u);
        }
    }

    /// A whistled note gliding from `f0` to `f1`.
    fn whistle(&mut self, at: f32, secs: f32, f0: f32, f1: f32, loud: f32) {
        self.tone(
            at,
            secs,
            |u| f0 + (f1 - f0) * u,
            |u| loud * swell(u),
            &[0.06],
        );
    }

    /// Something struck: tones at `parts` times `pitch`, each with its
    /// loudness and how long it takes to die away (s, to a third).
    fn struck(&mut self, at: f32, pitch: f32, loud: f32, parts: &[(f32, f32, f32)]) {
        for &(times, share, dies) in parts {
            let f = pitch * times;
            if f > RATE * 0.4 {
                continue;
            }
            let secs = dies * 5.0;
            let rise = 0.0015 + 0.4 / f;
            self.tone(
                at,
                secs,
                |_| f,
                |u| {
                    let t = u * secs;
                    loud * share
                        * (-t / dies).exp()
                        * (t / rise).min(1.0)
                        * ((1.0 - u) * 8.0).min(1.0)
                },
                &[],
            );
        }
    }

    /// As loud as it should be: peaking at 1.
    fn done(mut self) -> Vec<f32> {
        let peak = self.0.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        if peak > 1e-6 {
            for v in &mut self.0 {
                *v /= peak;
            }
        }
        self.0
    }
}

/// Up quickly and away softly, for a note.
fn swell(u: f32) -> f32 {
    let up = (u * 6.0).min(1.0);
    let down = ((1.0 - u) * 3.0).min(1.0);
    let v = up * down;
    v * v * (3.0 - 2.0 * v)
}

/// A bump from 0 to 1 and back, `n` times over.
fn pulses(u: f32, n: f32) -> f32 {
    0.5 - 0.5 * (u * n * TAU).cos()
}

/// One call.
pub fn call(who: Caller, r: &mut Rng) -> Vec<f32> {
    let mut s = Strip::default();
    match who {
        Caller::Blackbird => {
            let mut t = 0.0;
            for _ in 0..4 + r.below(3) {
                let f = r.within(1700.0, 2700.0);
                let len = r.within(0.12, 0.32);
                let bend = f * r.within(0.82, 1.22);
                s.whistle(t, len, f, bend, r.within(0.7, 1.0));
                t += len + r.within(0.02, 0.12);
            }
            for _ in 0..5 + r.below(5) {
                let f = r.within(3400.0, 5600.0);
                s.whistle(t, 0.045, f, f * r.within(0.75, 1.25), 0.25);
                t += r.within(0.05, 0.08);
            }
        }
        Caller::GreatTit => {
            let (hi, lo) = (r.within(4300.0, 4900.0), r.within(3200.0, 3700.0));
            let beat = r.within(0.13, 0.17);
            for k in 0..3 + r.below(4) {
                let t = k as f32 * beat * 2.2;
                s.whistle(t, beat, hi, hi * 0.98, 0.8);
                s.whistle(t + beat * 1.05, beat, lo, lo * 0.97, 1.0);
            }
        }
        Caller::Chaffinch => {
            let mut t = 0.0;
            let mut f = r.within(4600.0, 5200.0);
            let mut gap = 0.115;
            for _ in 0..11 {
                s.whistle(t, gap * 0.75, f * 1.18, f * 0.8, 0.7);
                t += gap;
                gap *= 0.955;
                f *= 0.95;
            }
            s.whistle(t, 0.1, 2300.0, 4200.0, 1.0);
            s.whistle(t + 0.1, 0.13, 4300.0, 2500.0, 0.9);
        }
        Caller::Skylark => {
            let mut t = 0.0;
            let long = r.within(5.0, 8.0);
            while t < long {
                // The same syllable a few times, then another.
                let f = r.within(3000.0, 5600.0);
                let g = f * r.within(0.72, 1.35);
                let len = r.within(0.035, 0.09);
                for _ in 0..2 + r.below(6) {
                    let fade = (t * 0.8).min(1.0) * ((long + 0.7 - t) * 0.8).clamp(0.0, 1.0);
                    s.whistle(t, len, f, g, fade * r.within(0.6, 1.0));
                    t += len * 1.25;
                }
            }
        }
        Caller::Cuckoo => {
            let f = r.within(640.0, 690.0);
            for k in 0..3 + r.below(4) {
                let t = k as f32 * 1.25;
                let hollow = &[0.05, 0.07];
                s.tone(t, 0.2, |u| f * (1.0 + 0.015 * u), swell, hollow);
                s.tone(t + 0.34, 0.32, |_| f * 0.81, |u| 0.85 * swell(u), hollow);
            }
        }
        Caller::WoodPigeon => {
            let f = r.within(440.0, 490.0);
            let mut t = 0.0;
            for _ in 0..2 + r.below(2) {
                for (gap, len, up, loud) in [
                    (0.0, 0.2, 0.96, 0.7),
                    (0.26, 0.5, 1.06, 1.0),
                    (0.84, 0.42, 1.0, 0.9),
                    (1.42, 0.2, 1.03, 0.75),
                    (1.7, 0.3, 0.98, 0.75),
                ] {
                    // Breathy: a flutter on the note.
                    s.tone(
                        t + gap,
                        len,
                        |u| f * up * (1.0 - 0.05 * (u - 0.4).abs()),
                        |u| loud * swell(u) * (0.85 + 0.15 * (u * len * 28.0 * TAU).sin()),
                        &[0.12, 0.04],
                    );
                }
                t += 2.3;
            }
        }
        Caller::Duck => {
            let f = r.within(215.0, 260.0);
            let mut t = 0.0;
            let n = 2 + r.below(5);
            for k in 0..n {
                let loud = 1.0 - 0.6 * k as f32 / n as f32;
                rasp(
                    &mut s,
                    t,
                    0.13,
                    f,
                    f * 0.86,
                    loud,
                    [1150.0, 2300.0],
                    0.25,
                    r,
                );
                t += r.within(0.19, 0.24);
            }
        }
        Caller::Gull => {
            let f = r.within(680.0, 860.0);
            let mut t = 0.0;
            // One long cry, then a run of shorter ones.
            let n = 2 + r.below(5);
            for k in 0..n {
                let len = if k == 0 {
                    r.within(0.5, 0.8)
                } else {
                    r.within(0.22, 0.3)
                };
                let top = f * r.within(1.25, 1.4);
                let loud = 1.0 - 0.45 * k as f32 / n as f32;
                s.tone(
                    t,
                    len,
                    |u| {
                        let rise = (u * 5.0).min(1.0);
                        f * 0.9
                            + (top - f * 0.9) * rise * (1.0 - 0.55 * u)
                            + 12.0 * (u * len * 38.0 * TAU).sin()
                    },
                    |u| loud * swell(u),
                    &[0.75, 0.5, 0.3, 0.16, 0.08],
                );
                t += len + r.within(0.06, 0.16);
            }
        }
        Caller::BushWarbler => {
            let f = r.within(1080.0, 1300.0);
            let hold = r.within(0.9, 1.3);
            s.tone(
                0.0,
                hold,
                |_| f,
                |u| 0.75 * u * u * ((1.0 - u) * 30.0).min(1.0),
                &[0.03],
            );
            let t = hold + 0.03;
            s.whistle(t, 0.09, f * 1.75, f * 2.7, 0.9);
            s.whistle(t + 0.11, 0.1, f * 3.0, f * 2.1, 1.0);
            s.whistle(t + 0.23, 0.26, f * 2.35, f * 1.7, 0.95);
        }
        Caller::EveningCicada => {
            let f = r.within(3500.0, 3900.0);
            let mut t = 0.0;
            let n = 14 + r.below(9);
            for k in 0..n {
                let u = k as f32 / n as f32;
                let len = 0.11 + 0.08 * u;
                let pitch = f * (1.0 - 0.13 * u);
                s.tone(
                    t,
                    len,
                    |v| pitch * (1.03 - 0.08 * v),
                    |v| (u * 6.0 + 0.2).min(1.0) * (1.0 - 0.7 * u) * swell(v),
                    &[0.2],
                );
                t += len + 0.015;
            }
        }
        Caller::BellCricket => {
            let f = r.within(4050.0, 4400.0);
            let mut t = 0.0;
            for _ in 0..3 + r.below(3) {
                let len = r.within(0.9, 1.3);
                s.tone(
                    t,
                    len,
                    |_| f,
                    |u| swell(u) * (0.35 + 0.65 * pulses(u, (len * 24.0).round())),
                    &[],
                );
                t += len + r.within(0.25, 0.5);
            }
        }
        Caller::Cricket => {
            let f = r.within(4300.0, 5100.0);
            let gap = r.within(0.36, 0.5);
            let n = 14 + r.below(10);
            for k in 0..n {
                let edge = ((k.min(n - 1 - k) as f32 + 1.0) / 4.0).min(1.0);
                s.tone(k as f32 * gap, 0.15, |_| f, |u| edge * pulses(u, 3.0), &[]);
            }
        }
        Caller::Frogs => {
            for _ in 0..5 + r.below(5) {
                let f = r.within(75.0, 120.0);
                let formant = r.within(900.0, 1500.0);
                let mut t = r.within(0.0, 3.0);
                let beat = r.within(0.28, 0.42);
                for _ in 0..4 + r.below(7) {
                    let loud = r.within(0.35, 0.8);
                    rasp(
                        &mut s,
                        t,
                        0.15,
                        f,
                        f * 1.12,
                        loud,
                        [formant, formant * 2.1],
                        0.1,
                        r,
                    );
                    t += beat * r.within(0.93, 1.07);
                }
            }
        }
        Caller::Owl => {
            let f = r.within(690.0, 790.0);
            s.tone(
                0.0,
                0.7,
                |u| f * (0.97 + 0.05 * (1.0 - u)),
                swell,
                &[0.05, 0.04],
            );
            let t = 0.7 + r.within(1.2, 1.9);
            s.tone(t, 0.14, |_| f * 0.95, |u| 0.6 * swell(u), &[0.05]);
            s.tone(
                t + 0.3,
                1.3,
                |u| f * (1.02 - 0.1 * u) * (1.0 + 0.012 * (u * 10.0 * TAU).sin()),
                |u| swell(u) * (0.72 + 0.28 * pulses(u, 13.0)),
                &[0.06, 0.04],
            );
        }
        Caller::Cowbells => {
            for _ in 0..2 + r.below(3) {
                let f = r.within(480.0, 900.0);
                let mut t = r.within(0.0, 1.5);
                for _ in 0..6 + r.below(9) {
                    // Beaten iron: short, and far from a scale.
                    let loud = r.within(0.25, 0.9);
                    let bell = [
                        (1.0, 0.8, 0.16),
                        (1.51, 0.5, 0.11),
                        (2.27, 0.42, 0.08),
                        (3.13, 0.3, 0.05),
                        (4.4, 0.16, 0.03),
                    ];
                    s.struck(t, f, loud, &bell);
                    t += r.within(0.12, 0.7);
                }
            }
        }
        Caller::TempleBell => {
            let bell = [
                (0.5, 0.45, 3.4),
                (1.0, 1.0, 2.6),
                // Two so close together that they beat, slowly.
                (1.006, 0.6, 2.6),
                (1.67, 0.5, 1.4),
                (2.31, 0.35, 0.9),
                (3.02, 0.25, 0.5),
                (4.17, 0.15, 0.25),
            ];
            s.struck(0.0, r.within(168.0, 176.0), 1.0, &bell);
        }
        Caller::Leviathan => {
            let mut t = 0.0;
            for _ in 0..2 + r.below(2) {
                let f = r.within(130.0, 210.0);
                let g = f * r.within(1.4, 2.1);
                let len = r.within(2.0, 3.4);
                let end = r.within(0.7, 1.3);
                s.tone(
                    t,
                    len,
                    |u| {
                        let up = (u * std::f32::consts::PI * end).sin().max(-0.2);
                        (f + (g - f) * up) * (1.0 + 0.012 * (u * len * 5.0 * TAU).sin())
                    },
                    |u| swell(u) * (0.8 + 0.2 * (u * len * 3.1 * TAU).sin()),
                    &[0.5, 0.22, 0.12, 0.05],
                );
                t += len + r.within(0.3, 1.1);
            }
        }
        Caller::BellTree => {
            let mut t = 0.0;
            for _ in 0..3 + r.below(5) {
                let f = note(r.below(6) as i32 + 9);
                s.struck(t, f, r.within(0.4, 1.0), &GLASS);
                t += r.within(0.09, 0.34);
            }
        }
    }
    s.done()
}

/// A hoarse voice: a buzz at the pitch, shaped by two resonances (Hz).
#[allow(clippy::too_many_arguments)]
fn rasp(
    s: &mut Strip,
    at: f32,
    secs: f32,
    f0: f32,
    f1: f32,
    loud: f32,
    formants: [f32; 2],
    breath: f32,
    r: &mut Rng,
) {
    let first = (at * RATE) as usize;
    let n = (secs * RATE) as usize;
    if s.0.len() < first + n {
        s.0.resize(first + n, 0.0);
    }
    let mut turn = 0.0f32;
    let mut body = [Filter::default(), Filter::default()];
    let tuned = formants.map(|f| Tuning::new(f, 5.0));
    for (i, out) in s.0[first..first + n].iter_mut().enumerate() {
        let u = i as f32 / n as f32;
        turn += (f0 + (f1 - f0) * u) / RATE;
        let click = if turn >= 1.0 { 6.0 } else { 0.0 };
        turn = turn.fract();
        let x = click + breath * r.noise();
        let v = body[0].run(x, &tuned[0]).band + 0.6 * body[1].run(x, &tuned[1]).band;
        *out += v * loud * swell(u);
    }
}

/// Glass, struck: what Otherworld's notes sound like.
const GLASS: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 0.55),
    (2.003, 0.28, 0.35),
    (2.76, 0.16, 0.14),
    (5.4, 0.07, 0.05),
];

/// Otherworld's scale: step `k` from the D above middle C, five steps to
/// the octave, so that any two of its notes go together.
pub fn note(k: i32) -> f32 {
    const STEPS: [i32; 5] = [0, 2, 4, 7, 9];
    let semitones = 12 * k.div_euclid(5) + STEPS[k.rem_euclid(5) as usize];
    293.66 * (semitones as f32 / 12.0).exp2()
}

/// The note a ring of light sets out with, step `k` of the scale.
pub fn chime(k: i32) -> Vec<f32> {
    let mut s = Strip::default();
    s.struck(0.0, note(k), 1.0, &GLASS);
    // A breath of the octave below, to round it.
    s.tone(0.0, 1.2, |_| note(k) * 0.5, |u| 0.3 * swell(u), &[]);
    s.done()
}

/// Riding through one of Otherworld's rings over the road: a chord that
/// swells, is loudest `GATE_LEAD` seconds in, and rings away.
pub fn gate() -> Vec<f32> {
    let mut s = Strip::default();
    for (i, k) in [0, 3, 5, 7, 8, 10, 12].into_iter().enumerate() {
        let late = GATE_LEAD - 0.42 + 0.07 * i as f32;
        s.struck(late, note(k), 0.5, &GLASS);
        let len = GATE_LEAD + 2.2;
        let peak = GATE_LEAD / len;
        s.tone(
            0.0,
            len,
            |_| note(k) * (1.0 + 0.0015 * i as f32),
            |u| {
                let v = if u < peak {
                    u / peak
                } else {
                    (1.0 - u) / (1.0 - peak)
                };
                0.16 * v * v * v
            },
            &[0.2],
        );
    }
    s.done()
}

pub const GATE_LEAD: f32 = 1.1;

/// The bell rung at the line for each lap.
pub fn lap_bell() -> Vec<f32> {
    let bell = [
        (0.5, 0.25, 0.7),
        (1.0, 1.0, 0.6),
        (1.19, 0.4, 0.4),
        (1.5, 0.35, 0.35),
        (2.0, 0.6, 0.35),
        (2.52, 0.25, 0.18),
        (3.01, 0.25, 0.14),
        (4.1, 0.15, 0.07),
    ];
    let mut s = Strip::default();
    for (k, loud) in [1.0, 0.75, 0.95, 0.7, 0.85].into_iter().enumerate() {
        s.struck(k as f32 * 0.21, 1046.5, loud, &bell);
    }
    s.done()
}

/// A gear changing: the chain climbing over, and landing.
pub fn shift(r: &mut Rng) -> Vec<f32> {
    let n = (0.16 * RATE) as usize;
    let mut out = vec![0.0; n];
    let clack = [(620.0, 7.0), (1750.0, 9.0), (3300.0, 9.0)].map(|(f, q)| Tuning::new(f, q));
    for (at, loud) in [(0.0, 0.5), (0.028, 0.35), (0.066, 1.0)] {
        let first = (at * RATE) as usize;
        let mut body = [Filter::default(); 3];
        for (i, o) in out[first..].iter_mut().enumerate() {
            let t = i as f32 / RATE;
            let x = r.noise() * (-t / 0.0012).exp();
            for (b, c) in body.iter_mut().zip(&clack) {
                *o += loud * b.run(x, c).band;
            }
        }
    }
    Strip(out).done()
}

/// How a `Filter` is set.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    g: f32,
    k: f32,
    a: f32,
}

impl Tuning {
    /// Around `freq` (Hz), the narrower the higher `q` is.
    pub fn new(freq: f32, q: f32) -> Tuning {
        let g = (std::f32::consts::PI * freq.clamp(10.0, RATE * 0.45) / RATE).tan();
        let k = 1.0 / q;
        Tuning {
            g,
            k,
            a: 1.0 / (1.0 + g * (g + k)),
        }
    }
}

/// A state variable filter: what is below where it is tuned, and what is
/// around it (as loud at `freq` as it came in), both at once.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filter {
    s1: f32,
    s2: f32,
}

pub struct Bands {
    pub low: f32,
    pub band: f32,
}

impl Filter {
    #[inline]
    pub fn run(&mut self, x: f32, t: &Tuning) -> Bands {
        let high = (x - (t.g + t.k) * self.s1 - self.s2) * t.a;
        let band = t.g * high + self.s1;
        let low = t.g * band + self.s2;
        self.s1 = t.g * high + band;
        self.s2 = t.g * band + low;
        Bands {
            low,
            band: band * t.k,
        }
    }
}
