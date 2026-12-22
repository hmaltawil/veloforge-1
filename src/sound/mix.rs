//! What the ride sounds like, worked out as it plays: the air and the tyres
//! at your speed, the chain at your cadence, the freewheel when you coast,
//! and the land around you. `Mixer::block` makes the next hundredth of a
//! second of it from what the ride is doing (`Heard`), always moving
//! gently from one state to the next, so nothing clicks or jumps.

use super::calls::{self, Caller, Filter, Rng, Tuning, RATE};
use super::recorded::{self, Hub, Recording, Tape};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_4, TAU};
use std::thread::JoinHandle;

/// Frames in a block (a hundredth of a second), each a left and a right.
pub const BLOCK: usize = 480;
const BLOCK_SECS: f32 = BLOCK as f32 / RATE;
/// How loud the ride is, turned right up: at the usual volume, about as
/// loud as the background of a game, under music and the beeps.
const LOUD: f32 = 2.2;

/// What a scenery sounds like (one entry each in `scenery.rs`).
#[derive(Debug, PartialEq)]
pub struct Sounds {
    /// Wind in leaves, and running water nearby (0 to 1).
    pub leaves: f32,
    pub brook: f32,
    /// Otherworld's own: the air hums, and each ring of light has a note.
    pub hum: bool,
    /// Who calls by day, at sunset and at night, and how long it is on
    /// average between one call of theirs and the next (s).
    pub callers: [&'static [(Caller, f32)]; 3],
}

/// The water a scenery has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shore {
    Lake,
    Sea,
}

/// What the ride is doing, as far as it can be heard.
#[derive(Debug, Clone, Copy)]
pub struct Heard {
    /// How loud your bike is (its tyres and gears), its chain and freewheel,
    /// the wind, and the land around you.
    pub bike: f32,
    pub chain: f32,
    pub wind: f32,
    pub land: f32,
    pub chain_sound: ChainSound,
    pub tyre_sound: TyreSound,
    /// The clock is running (else only the land is heard, softer).
    pub riding: bool,
    /// Metres a second.
    pub speed: f32,
    /// Turns of the pedals a minute, 0 when coasting.
    pub cadence: f32,
    /// Power as a share of FTP.
    pub effort: f32,
    /// How much of the air the rider ahead takes.
    pub draft: f32,
    pub sounds: &'static Sounds,
    /// Day, sunset or night: 0 to 2.
    pub hour: usize,
    pub rain: bool,
    /// The water beside the road, how near it is (0 to 1) and on which
    /// side (-1 left, 1 right).
    pub water: Option<(Shore, f32, f32)>,
}

/// Something that happens at a moment.
#[derive(Debug, Clone)]
pub enum Moment {
    /// One of the workout's beeps, already as loud as it should be.
    Beep(Vec<f32>),
    Shift,
    Lap,
    /// A ring of light sets out from the rider, for this effort.
    Ring(f32),
    /// `calls::GATE_LEAD` seconds from riding through a ring.
    Gate,
}

/// Which volume something follows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Beep,
    Bike,
    Land,
}

/// Something playing once.
struct Voice {
    samples: Vec<f32>,
    at: usize,
    part: Part,
    loud: f32,
    /// Where it is: metres ahead of you and to your right. (0, 0) is with
    /// you, in the middle.
    ahead: f32,
    side: f32,
    echo: f32,
    /// Left and right as they were at the end of the last block, and the
    /// high notes the air takes on the way.
    gain: Option<[f32; 2]>,
    dull: f32,
}

/// A value that follows another over about `secs`.
#[derive(Default, Clone, Copy)]
struct Ease(f32);

impl Ease {
    fn to(&mut self, target: f32, secs: f32) -> f32 {
        self.0 += (target - self.0) * (1.0 - (-BLOCK_SECS / secs).exp());
        self.0
    }
}

/// A wandering value from 0 to 1: gusts, and the like.
struct Drift {
    from: f32,
    to: f32,
    u: f32,
    /// How long it takes from one value to the next (s).
    secs: f32,
}

impl Drift {
    fn new(secs: f32) -> Drift {
        Drift {
            from: 0.5,
            to: 0.5,
            u: 1.0,
            secs,
        }
    }
    fn step(&mut self, r: &mut Rng) -> f32 {
        self.u += BLOCK_SECS / self.secs;
        if self.u >= 1.0 {
            self.u = 0.0;
            self.from = self.to;
            self.to = r.within(0.0, 1.0);
        }
        let s = self.u * self.u * (3.0 - 2.0 * self.u);
        self.from + (self.to - self.from) * s
    }
}

/// A level that glides over each block from what it was to what it is.
#[derive(Default, Clone, Copy)]
pub struct Level {
    was: f32,
    step: f32,
}

impl Level {
    pub fn set(&mut self, to: f32) {
        self.step = (to - self.was) / BLOCK as f32;
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.was += self.step;
        self.was
    }
    pub fn silent(&self) -> bool {
        self.was.abs() < 1e-6 && self.step.abs() < 1e-9
    }
}

/// Hiss, shaped: what wind, tyres, leaves, surf and rain are made of. Its
/// two sides are different, so it is all around you.
struct Bed {
    noise: Rng,
    first: [Filter; 2],
    second: [Filter; 2],
    left: Level,
    right: Level,
}

impl Bed {
    fn new(seed: u32) -> Bed {
        Bed {
            noise: Rng::new(seed),
            first: Default::default(),
            second: Default::default(),
            left: Level::default(),
            right: Level::default(),
        }
    }

    /// Add a block of it: noise around `freq` (the wider the lower `q`),
    /// nothing above `top`, `loud`, with `pan` from -1 (left) to 1.
    fn add(&mut self, out: &mut [[f32; 2]], freq: f32, q: f32, top: f32, loud: f32, pan: f32) {
        let [l, r] = panned(pan);
        self.left.set(loud * l);
        self.right.set(loud * r);
        if self.left.silent() && self.right.silent() {
            return;
        }
        let (around, below) = (Tuning::new(freq, q), Tuning::new(top, 0.6));
        for o in out {
            let g = [self.left.next(), self.right.next()];
            for k in 0..2 {
                let x = self.noise.noise();
                let x = self.first[k].run(x, &around).band;
                o[k] += g[k] * self.second[k].run(x, &below).low;
            }
        }
    }
}

/// How loud on the left and on the right (1 each in the middle).
fn panned(pan: f32) -> [f32; 2] {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
    [
        a.cos() * std::f32::consts::SQRT_2,
        a.sin() * std::f32::consts::SQRT_2,
    ]
}

/// The room of the open land: four delays feeding each other.
struct Echo {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    dull: [f32; 4],
}

impl Echo {
    fn new() -> Echo {
        Echo {
            lines: [2_939, 3_803, 4_643, 5_557].map(|n| vec![0.0; n]),
            at: [0; 4],
            dull: [0.0; 4],
        }
    }
    #[inline]
    fn run(&mut self, x: f32, keep: f32) -> [f32; 2] {
        let mut v = [0.0; 4];
        for k in 0..4 {
            let heard = self.lines[k][self.at[k]];
            self.dull[k] += (heard - self.dull[k]) * 0.45;
            v[k] = self.dull[k] * keep;
        }
        // Each line hears all the others, none of it lost or gained.
        let half = 0.5 * (v[0] + v[1] + v[2] + v[3]);
        for k in 0..4 {
            self.lines[k][self.at[k]] = x + v[k] - half;
            self.at[k] = (self.at[k] + 1) % self.lines[k].len();
        }
        [v[0] + v[2], v[1] + v[3]]
    }
}

/// One of the tones of Otherworld's hum.
struct Tone {
    freq: f32,
    turn: [f32; 2],
    level: Level,
    drift: Drift,
}

/// Otherworld's chords, by day, at sunset and at night: steps in half
/// tones from the D two octaves below middle C's.
const CHORDS: [[i32; 6]; 3] = [
    [0, 7, 12, 16, 21, 26],
    [0, 7, 14, 17, 21, 24],
    [-3, 9, 12, 16, 19, 26],
];

pub struct Mixer {
    r: Rng,
    // How loud each part is now, on its way to what is asked for.
    bike: Ease,
    chain_loud: Ease,
    wind_loud: Ease,
    land: Ease,
    duck: Ease,
    speed: Ease,
    pedals: Ease,
    effort: Ease,
    coast: Ease,
    water: Ease,
    water_side: Ease,
    gust: Drift,
    breeze: Drift,
    wind: Bed,
    rumble: Bed,
    tyres: Bed,
    road: Tape,
    grit: Bed,
    leaves: Bed,
    brook: [Bed; 2],
    bubbles: [Drift; 2],
    surf: [Bed; 2],
    lap: Bed,
    lapping: Drift,
    rain: Bed,
    drops: Drops,
    chain: Chain,
    chain_sound: ChainSound,
    tyre_sound: TyreSound,
    hub: Hub,
    waves: [f32; 2],
    hum: Vec<Tone>,
    hum_on: Ease,
    voices: Vec<Voice>,
    /// Sounds being worked out on threads of their own (a long call takes
    /// longer than a block), to join `voices` when they are ready.
    making: Vec<(JoinHandle<Vec<f32>>, Voice)>,
    /// Wait for them instead, so the same seed gives the same sound.
    pub patient: bool,
    /// Each caller of the scenery's, and how long until it calls (s).
    waiting: Vec<(Caller, f32, f32)>,
    place: Option<(&'static Sounds, usize)>,
    last_note: i32,
    echo: Echo,
    far: bool,
    /// How long it has been silent (s).
    quiet: f32,
}

impl Heard {
    /// Whether any of it is turned up.
    pub fn audible(&self) -> bool {
        self.bike.max(self.chain).max(self.wind).max(self.land) > 0.0
    }
}

impl Mixer {
    pub fn new(seed: u32) -> Mixer {
        let mut r = Rng::new(seed);
        let mut bed = || Bed::new(r.bits());
        let (wind, rumble, tyres, grit, leaves) = (bed(), bed(), bed(), bed(), bed());
        let (brook, surf, lap, rain) = ([bed(), bed()], [bed(), bed()], bed(), bed());
        let hum = (0..18)
            .map(|i| {
                let semitones = CHORDS[i / 6][i % 6];
                Tone {
                    freq: 73.42 * (semitones as f32 / 12.0).exp2(),
                    turn: [0.0, 0.3],
                    level: Level::default(),
                    drift: Drift::new(5.0 + (i % 6) as f32 * 0.7),
                }
            })
            .collect();
        Mixer {
            bike: Ease(0.0),
            chain_loud: Ease(0.0),
            wind_loud: Ease(0.0),
            land: Ease(0.0),
            duck: Ease(1.0),
            speed: Ease(0.0),
            pedals: Ease(0.0),
            effort: Ease(0.0),
            coast: Ease(0.0),
            water: Ease(0.0),
            water_side: Ease(0.0),
            gust: Drift::new(1.7),
            breeze: Drift::new(3.6),
            wind,
            rumble,
            tyres,
            road: Tape::default(),
            grit,
            leaves,
            brook,
            bubbles: [Drift::new(0.09), Drift::new(0.13)],
            surf,
            lap,
            lapping: Drift::new(0.7),
            rain,
            drops: Drops::default(),
            chain: Chain::new(r.bits()),
            chain_sound: ChainSound::default(),
            tyre_sound: TyreSound::default(),
            hub: Hub::new(!seed),
            waves: [0.0, 0.45],
            hum,
            hum_on: Ease(0.0),
            voices: Vec::new(),
            making: Vec::new(),
            patient: false,
            waiting: Vec::new(),
            place: None,
            last_note: 5,
            echo: Echo::new(),
            far: false,
            quiet: 0.0,
            r,
        }
    }

    /// Whether nothing has been heard for a while, so the sound card can
    /// be let go.
    pub fn idle(&self) -> bool {
        self.quiet > 2.0
    }

    /// Something happens now.
    pub fn moment(&mut self, m: Moment) {
        self.quiet = 0.0;
        let voice = |part, loud, echo| Voice {
            samples: Vec::new(),
            at: 0,
            part,
            loud,
            ahead: 0.0,
            side: 0.0,
            echo,
            gain: None,
            dull: 0.0,
        };
        match m {
            Moment::Beep(samples) => self.voices.push(Voice {
                samples,
                ..voice(Part::Beep, 1.0, 0.0)
            }),
            Moment::Shift => {
                let samples = calls::shift(&mut self.r);
                self.voices.push(Voice {
                    samples,
                    ..voice(Part::Bike, 0.3, 0.05)
                });
            }
            Moment::Lap => self.make(voice(Part::Land, 0.2, 0.3), |_| calls::lap_bell()),
            Moment::Gate => self.make(voice(Part::Land, 0.22, 0.8), |_| calls::gate()),
            Moment::Ring(effort) => {
                // A tune that wanders by itself, higher the harder you ride.
                let home = 3 + (effort.clamp(0.0, 1.4) * 6.0) as i32;
                let step = [-2, -1, -1, 1, 1, 2][self.r.below(6)];
                let pull = (home - self.last_note).signum() * i32::from(self.r.below(3) > 0);
                self.last_note = (self.last_note + step + pull)
                    .clamp(home - 4, home + 4)
                    .max(0);
                let k = self.last_note;
                let v = Voice {
                    ahead: 3.0,
                    side: self.r.within(-3.0, 3.0),
                    ..voice(Part::Land, 0.011 + 0.02 * effort.clamp(0.0, 1.2), 0.8)
                };
                self.make(v, move |_| calls::chime(k));
            }
        }
    }

    /// Have `v`'s samples worked out, on a thread of their own.
    fn make(&mut self, v: Voice, how: impl FnOnce(&mut Rng) -> Vec<f32> + Send + 'static) {
        let mut r = Rng::new(self.r.bits());
        if let Ok(t) = std::thread::Builder::new()
            .name("sound-call".into())
            .spawn(move || how(&mut r))
        {
            self.making.push((t, v));
        }
    }

    /// Those that are ready start playing.
    fn made(&mut self) {
        let mut i = 0;
        while i < self.making.len() {
            if !(self.patient || self.making[i].0.is_finished()) {
                i += 1;
                continue;
            }
            let (t, v) = self.making.remove(i);
            if let Ok(samples) = t.join() {
                self.voices.push(Voice { samples, ..v });
            }
        }
    }

    /// The next block: `out` is `BLOCK` pairs of samples from -1 to 1.
    pub fn block(&mut self, heard: Option<&Heard>, out: &mut [[f32; 2]; BLOCK]) {
        *out = [[0.0; 2]; BLOCK];
        self.made();
        let beeping = self.voices.iter().any(|v| v.part == Part::Beep);
        // Everything else makes way for a beep.
        let duck = self.duck.to(
            if beeping { 0.4 } else { 1.0 },
            if beeping { 0.03 } else { 0.4 },
        );
        let riding = heard.is_some_and(|h| h.riding);
        let asked = heard.map_or([0.0; 3], |h| [h.bike, h.chain, h.wind]);
        let bike = self.bike.to(LOUD * asked[0], 0.12) * duck;
        let chain = self.chain_loud.to(LOUD * asked[1], 0.12) * duck;
        let wind = self.wind_loud.to(LOUD * asked[2], 0.12) * duck;
        let land = heard.map_or(0.0, |h| {
            1.3 * LOUD * h.land * if riding { 1.0 } else { 0.55 }
        });
        let land = self.land.to(land, 0.35) * duck;
        let loudest = bike.max(chain).max(wind).max(land);
        let mut far = [0.0f32; BLOCK];

        if let Some(h) = heard {
            self.ride(h, [bike, chain, wind], out);
            self.land(h, land, out);
            self.call(h);
        } else if loudest > 1e-4 {
            // Going quiet: the beds stop by themselves, a block at a time.
            self.stop(out);
        }
        self.play(heard, bike, land, out, &mut far);

        // The echo runs on after what made it.
        let otherworld = heard.is_some_and(|h| h.sounds.hum);
        let keep = if otherworld { 0.9 } else { 0.72 };
        if self.far {
            let mut loudest = 0.0f32;
            for (o, x) in out.iter_mut().zip(&far) {
                let e = self.echo.run(*x, keep);
                o[0] += 0.5 * e[0];
                o[1] += 0.5 * e[1];
                loudest = loudest.max(e[0].abs());
            }
            self.far = loudest > 1e-5 || far.iter().any(|x| *x != 0.0);
        }

        let mut peak = 0.0f32;
        for o in out.iter_mut() {
            for v in o {
                *v = soft(*v);
                peak = peak.max(v.abs());
            }
        }
        let silent =
            peak < 2e-5 && self.voices.is_empty() && self.making.is_empty() && loudest < 1e-3;
        self.quiet = if silent { self.quiet + BLOCK_SECS } else { 0.0 };
    }

    /// You and your bike, each part as loud as it should be.
    fn ride(&mut self, h: &Heard, [bike, chain, wind]: [f32; 3], out: &mut [[f32; 2]]) {
        let on = f32::from(u8::from(h.riding));
        let speed = self.speed.to(h.speed * on, 0.25);
        let turning = h.riding && h.cadence > 1.0;
        let pedals = self.pedals.to(
            if turning { h.cadence } else { 0.0 },
            if turning { 0.15 } else { 0.05 },
        );
        let effort = self.effort.to(if turning { h.effort } else { 0.0 }, 0.3);
        let coasting = h.riding && !turning && h.speed > 0.8;
        let coast = self.coast.to(f32::from(u8::from(coasting)), 0.05);

        // The air past your ears: louder and brighter the faster it comes,
        // and less of it behind another rider.
        let gust = self.gust.step(&mut self.r);
        let air = speed * (1.0 - 0.45 * h.draft) * (0.88 + 0.24 * gust);
        let push = (air / 11.0).powf(1.35).min(2.4);
        let hollow = 260.0 + 34.0 * air;
        let pan = 0.25 * (gust - 0.5);
        self.wind.add(
            out,
            hollow,
            0.55,
            900.0 + 130.0 * air,
            wind * 0.2 * push,
            pan,
        );
        self.rumble.add(
            out,
            95.0,
            0.7,
            240.0,
            wind * 0.28 * push * (0.6 + 0.8 * gust),
            -pan,
        );

        // Another chain or other tyres chosen in Settings: the old ones fade
        // over this block, and the new ones come in with the next.
        let chain = if h.chain_sound == self.chain_sound {
            chain
        } else {
            0.0
        };
        let bike = if h.tyre_sound == self.tyre_sound {
            bike
        } else {
            0.0
        };

        // The tyres on the road, hissing when it is wet.
        let roll = (speed / 11.0).min(2.0);
        let recorded = match self.tyre_sound {
            TyreSound::Soft => Some(&recorded::ROAD_SOFT),
            TyreSound::Wet => Some(&recorded::ROAD_WET),
            TyreSound::Hiss => None,
        };
        let grit = match (recorded, h.rain) {
            (None, false) => 1.0,
            (_, true) => 2.6,
            (Some(_), false) => 0.0,
        };
        if let Some(what) = recorded {
            let faster = 0.8 + 0.2 * (speed / 8.0).min(1.7);
            let loud = (speed / 8.0).powf(1.25).min(2.4);
            self.road.road(out, what, faster, bike * loud);
        }
        let made = f32::from(u8::from(recorded.is_none()));
        self.tyres.add(
            out,
            300.0 + 16.0 * speed,
            1.1,
            1400.0,
            bike * 0.19 * roll * made,
            0.0,
        );
        self.grit
            .add(out, 3100.0, 0.7, 7000.0, bike * 0.028 * roll * grit, 0.0);

        self.chain.add(out, self.chain_sound, pedals, effort, chain);
        self.hub
            .add(out, self.chain_sound.freewheel(), speed, chain * coast);
        (self.chain_sound, self.tyre_sound) = (h.chain_sound, h.tyre_sound);
    }

    /// The land around you.
    fn land(&mut self, h: &Heard, land: f32, out: &mut [[f32; 2]]) {
        let s = h.sounds;
        let breeze = self.breeze.step(&mut self.r);
        let sway = 0.35 + 0.9 * breeze * breeze;
        self.leaves.add(
            out,
            2600.0,
            0.45,
            6500.0,
            land * 0.045 * s.leaves * sway,
            0.5 * breeze - 0.25,
        );

        // A brook: a run of small swirls, on either side.
        for (k, (b, d)) in self.brook.iter_mut().zip(&mut self.bubbles).enumerate() {
            let v = d.step(&mut self.r);
            let freq = [620.0, 1300.0][k] * (0.75 + 0.6 * v);
            let loud = land * [0.085, 0.06][k] * s.brook * (0.4 + v);
            b.add(out, freq, 2.2, 5000.0, loud, [-0.35, 0.3][k]);
        }

        // The water: rollers breaking on the shore, or a lake's lapping.
        let (shore, near, side) = h.water.unwrap_or((Shore::Lake, 0.0, 0.0));
        let near = self.water.to(near, 1.0);
        let side = self.water_side.to(side * 0.55, 1.0);
        let sea = f32::from(u8::from(shore == Shore::Sea));
        for (k, b) in self.surf.iter_mut().enumerate() {
            let every = [9.5, 13.0][k];
            self.waves[k] = (self.waves[k] + BLOCK_SECS / every).fract();
            let u = self.waves[k];
            // It gathers, breaks, and draws back over the shingle.
            let swell = if u < 0.38 {
                (u / 0.38).powi(3)
            } else {
                (-(u - 0.38) * 5.0).exp()
            };
            let loud = land * 0.24 * sea * (0.08 + 0.92 * near) * (0.16 + 0.84 * swell);
            let freq = 330.0 + 480.0 * swell + if u > 0.38 { 900.0 * (u - 0.38) } else { 0.0 };
            b.add(
                out,
                freq,
                0.4,
                1100.0 + 4200.0 * swell,
                loud,
                side + [-0.25, 0.25][k],
            );
        }
        let v = self.lapping.step(&mut self.r);
        let lake = land * 0.13 * (1.0 - sea) * near * v * v;
        self.lap
            .add(out, 420.0 + 520.0 * v, 1.6, 2600.0, lake, side);

        let wet = land * f32::from(u8::from(h.rain));
        self.rain.add(out, 5200.0, 0.4, 9000.0, wet * 0.08, 0.0);
        self.drops.add(out, wet, &mut self.r);

        // Otherworld hums a chord, its notes coming and going.
        let hum = self.hum_on.to(if s.hum { land } else { 0.0 }, 1.5);
        if hum > 1e-4 {
            for (i, t) in self.hum.iter_mut().enumerate() {
                let v = t.drift.step(&mut self.r);
                let on = f32::from(u8::from(i / 6 == h.hour.min(2)));
                let target = hum * on * [0.02, 0.022, 0.024, 0.021, 0.018, 0.013][i % 6];
                // The chord changes over a second or so.
                let goal = target * (0.25 + 0.75 * v);
                let was = t.level.was;
                t.level.set(was + (goal - was) * (BLOCK_SECS / 0.8));
                if t.level.silent() {
                    continue;
                }
                for o in out.iter_mut() {
                    let g = t.level.next();
                    for (k, o) in o.iter_mut().enumerate() {
                        // The sides a hair apart, so it slowly turns.
                        let f = t.freq * [0.9991, 1.0009][k];
                        t.turn[k] = (t.turn[k] + f / RATE).fract();
                        let a = (t.turn[k] * TAU).sin();
                        // Rounder than a pure tone: small speakers carry it.
                        *o += g * (a + 0.35 * a * a * a);
                    }
                }
            }
        }
    }

    /// Whoever's turn it is to call.
    fn call(&mut self, h: &Heard) {
        let place = (h.sounds, h.hour.min(2));
        if self.place != Some(place) {
            self.place = Some(place);
            self.waiting = place.0.callers[place.1]
                .iter()
                .map(|&(who, every)| (who, every, self.r.within(0.1, 1.0) * every))
                .collect();
        }
        if h.land <= 0.0 {
            return;
        }
        for i in 0..self.waiting.len() {
            let (who, every, left) = &mut self.waiting[i];
            let who = *who;
            // Rain sends most of them under cover.
            *left -= if h.rain && who != Caller::Frogs {
                BLOCK_SECS * 0.2
            } else {
                BLOCK_SECS
            };
            if *left > 0.0 {
                continue;
            }
            *left = *every * self.r.within(0.45, 1.55);
            // A great many at once would be a din.
            if self.voices.len() > 14 {
                continue;
            }
            let (loud, near, off, echo) = who.range();
            let dist = self.r.within(near, off);
            // Ahead of you, off to one side; gulls and ducks over the water.
            let by_water = matches!(who, Caller::Duck | Caller::Gull);
            let side = match h.water {
                Some((_, _, side)) if by_water && self.r.below(5) > 0 => side,
                _ => [-1.0, 1.0][self.r.below(2)],
            };
            let angle = self.r.within(0.25, 1.3);
            let v = Voice {
                samples: Vec::new(),
                at: 0,
                part: Part::Land,
                loud,
                ahead: dist * angle.cos(),
                side: side * dist * angle.sin(),
                echo,
                gain: None,
                dull: 0.0,
            };
            self.make(v, move |r| calls::call(who, r));
        }
    }

    /// Everything that plays once: where it is by now, and so how loud.
    fn play(
        &mut self,
        heard: Option<&Heard>,
        bike: f32,
        land: f32,
        out: &mut [[f32; 2]],
        far: &mut [f32],
    ) {
        let moved = heard.map_or(0.0, |h| if h.riding { h.speed * BLOCK_SECS } else { 0.0 });
        for v in &mut self.voices {
            let part = match v.part {
                Part::Beep => 1.0,
                Part::Bike => bike,
                Part::Land => land,
            };
            let dist = v.ahead.hypot(v.side);
            // Half as loud 40 m further on; the callers' own distances are
            // taken off their loudness here.
            let loud = v.loud * part * 40.0 / (40.0 + dist);
            let pan = if dist > 0.1 {
                0.85 * v.side / (dist + 2.0)
            } else {
                0.0
            };
            let to = panned(pan).map(|g| g * loud);
            let was = v.gain.unwrap_or(to);
            v.gain = Some(to);
            if v.ahead != 0.0 {
                v.ahead -= moved;
            }
            let air = (-dist / 260.0).exp();
            let n = BLOCK.min(v.samples.len() - v.at);
            let echo = v.echo * loud;
            for (i, x) in v.samples[v.at..v.at + n].iter().enumerate() {
                v.dull += (x - v.dull) * air;
                let u = i as f32 / BLOCK as f32;
                for k in 0..2 {
                    out[i][k] += v.dull * (was[k] + (to[k] - was[k]) * u);
                }
                far[i] += v.dull * echo;
            }
            v.at += n;
            self.far |= echo > 0.0;
        }
        // Once a ride is out of hearing, so is all that belongs to it.
        let over = heard.is_none() && bike.max(land) < 1e-3;
        self.voices
            .retain(|v| v.at < v.samples.len() && (v.part == Part::Beep || !over));
    }

    /// The beds and the bike fade out where there is no ride any more.
    fn stop(&mut self, out: &mut [[f32; 2]]) {
        let quiet = Heard {
            bike: 0.0,
            chain: 0.0,
            wind: 0.0,
            land: 0.0,
            chain_sound: self.chain_sound,
            tyre_sound: self.tyre_sound,
            riding: false,
            speed: 0.0,
            cadence: 0.0,
            effort: 0.0,
            draft: 0.0,
            sounds: self.place.map_or(&NOWHERE, |p| p.0),
            hour: self.place.map_or(0, |p| p.1),
            rain: false,
            water: None,
        };
        let land = self.land.0;
        let ride = [self.bike.0, self.chain_loud.0, self.wind_loud.0];
        self.ride(&quiet, ride, out);
        self.land(&quiet, land, out);
    }
}

const NOWHERE: Sounds = Sounds {
    leaves: 0.0,
    brook: 0.0,
    hum: false,
    callers: [&[]; 3],
};

/// Loud moments are rounded off rather than cut.
fn soft(v: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let a = v.abs();
    if a <= KNEE {
        v
    } else {
        (KNEE + (1.0 - KNEE) * ((a - KNEE) / (1.0 - KNEE)).tanh()) * v.signum()
    }
}

/// The chains to choose from in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChainSound {
    #[default]
    Standard,
    Soft,
    Dry,
    Ridden,
    Mountain,
}

impl ChainSound {
    pub const ALL: [ChainSound; 5] = [
        ChainSound::Standard,
        ChainSound::Soft,
        ChainSound::Dry,
        ChainSound::Ridden,
        ChainSound::Mountain,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ChainSound::Standard => "Standard",
            ChainSound::Soft => "Soft whirr",
            ChainSound::Dry => "Dry chain",
            ChainSound::Ridden => "Ridden bike",
            ChainSound::Mountain => "Mountain bike",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            ChainSound::Standard => "Bright, with a shimmer on each push of the leg",
            ChainSound::Soft => "A steady rustle, no ticking",
            ChainSound::Dry => "Scratchy, with one stiff link coming round",
            ChainSound::Ridden => "A recorded chain: even, bright ticking",
            ChainSound::Mountain => "Recorded on the move, close to the chain",
        }
    }
    fn freewheel(self) -> &'static Recording {
        match self {
            ChainSound::Mountain => &recorded::FREEWHEEL_MOUNTAIN,
            _ => &recorded::FREEWHEEL_RIDDEN,
        }
    }
    fn body(self) -> Body {
        match self {
            ChainSound::Standard => Body::Made(&Make {
                tuned: [(1900.0, 2.4), (3700.0, 3.0)],
                second: 0.7,
                fade: 0.0021,
                leg: 0.35,
                softest: 0.6,
                hiss: 0.035,
                uneven: 0.0,
                stiff: None,
                loud: 1.0,
            }),
            ChainSound::Soft => Body::Made(&Make {
                tuned: [(850.0, 0.7), (1900.0, 0.7)],
                second: 0.4,
                fade: 0.003,
                leg: 0.07,
                softest: 0.7,
                hiss: 0.25,
                uneven: 0.05,
                stiff: None,
                loud: 0.397,
            }),
            ChainSound::Dry => Body::Made(&Make {
                tuned: [(2300.0, 1.2), (4300.0, 1.5)],
                second: 0.9,
                fade: 0.0016,
                leg: 0.15,
                softest: 0.2,
                hiss: 0.16,
                uneven: 0.15,
                stiff: Some(1.7),
                loud: 0.46,
            }),
            ChainSound::Ridden => Body::Recorded(&recorded::CHAIN_RIDDEN),
            ChainSound::Mountain => Body::Recorded(&recorded::CHAIN_MOUNTAIN),
        }
    }
}

/// A chain is recorded, or worked out as it plays.
enum Body {
    Recorded(&'static Recording),
    Made(&'static Make),
}

/// The tyres to choose from in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TyreSound {
    #[default]
    Soft,
    Wet,
    Hiss,
}

impl TyreSound {
    pub const ALL: [TyreSound; 3] = [TyreSound::Soft, TyreSound::Wet, TyreSound::Hiss];
    pub fn label(self) -> &'static str {
        match self {
            TyreSound::Soft => "Soft roll",
            TyreSound::Wet => "Wet road",
            TyreSound::Hiss => "Hiss",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            TyreSound::Soft => "A recorded road: an even, soft roll",
            TyreSound::Wet => "Recorded on a wet road",
            TyreSound::Hiss => "The first tyres, worked out rather than recorded",
        }
    }
}

/// What makes a chain sound as it does.
struct Make {
    /// The two notes its links ring with (Hz, and how purely), and how loud
    /// the second is beside the first.
    tuned: [(f32, f32); 2],
    second: f32,
    /// How long a link rings (s).
    fade: f32,
    /// How much harder a link lands with a leg pushing down.
    leg: f32,
    /// The softest a link lands, of 1.
    softest: f32,
    /// The rustle between the links.
    hiss: f32,
    /// How far a link is out of step with the others, of 1.
    uneven: f32,
    /// How hard the one stiff link lands, where there is one.
    stiff: Option<f32>,
    loud: f32,
}

/// The chain: each tooth of the chainring taking up a link.
struct Chain {
    r: Rng,
    /// How far to the next tooth, and round the pedals (turns).
    tooth: f32,
    crank: f32,
    /// Which link of the chain's is next.
    link: u32,
    click: f32,
    body: [Filter; 2],
    level: Level,
    tape: Tape,
}

const TEETH: f32 = 50.0;
const LINKS: u32 = 114;

impl Chain {
    fn new(seed: u32) -> Chain {
        Chain {
            r: Rng::new(seed),
            tooth: 0.0,
            crank: 0.0,
            link: 0,
            click: 0.0,
            body: Default::default(),
            level: Level::default(),
            tape: Tape::default(),
        }
    }

    fn add(&mut self, out: &mut [[f32; 2]], which: ChainSound, rpm: f32, effort: f32, loud: f32) {
        let loud = loud * (rpm / 40.0).min(1.0) * (0.08 + 0.12 * effort.min(1.6));
        let make = match which.body() {
            Body::Recorded(what) => {
                let speed = 0.35 + 0.0076 * rpm;
                return self.tape.chain(out, what, speed, loud);
            }
            Body::Made(make) => make,
        };
        self.level.set(loud * make.loud);
        if self.level.silent() {
            return;
        }
        let turn = rpm / 60.0 / RATE;
        let tuned = make.tuned.map(|(freq, q)| Tuning::new(freq, q));
        let fade = (-1.0 / (make.fade * RATE)).exp();
        for o in out {
            self.crank = (self.crank + turn).fract();
            self.tooth += turn * TEETH;
            if self.tooth >= 1.0 {
                self.tooth -= 1.0 + self.r.within(-make.uneven, make.uneven);
                // Hardest with a leg pushing down, twice a turn.
                let leg = (self.crank * TAU * 2.0).sin();
                self.click = (0.75 + make.leg * leg) * self.r.within(make.softest, 1.0);
                self.link = (self.link + 1) % LINKS;
                if let (0, Some(hard)) = (self.link, make.stiff) {
                    self.click = hard;
                }
            }
            self.click *= fade;
            let x = self.r.noise() * (self.click + make.hiss);
            let v = self.body[0].run(x, &tuned[0]).band
                + make.second * self.body[1].run(x, &tuned[1]).band;
            let v = v * self.level.next();
            o[0] += v * 0.92;
            o[1] += v * 1.08;
        }
    }
}

/// Raindrops on the helmet, one by one.
#[derive(Default)]
struct Drops {
    level: Level,
    /// Each one's pitch, age (s), loudness and place.
    falling: Vec<(f32, f32, f32, f32)>,
}

impl Drops {
    fn add(&mut self, out: &mut [[f32; 2]], loud: f32, r: &mut Rng) {
        self.level.set(loud * 0.17);
        if self.level.silent() {
            return;
        }
        // Forty or so a second.
        if r.within(0.0, 1.0) < 40.0 * BLOCK_SECS {
            self.falling.push((
                r.within(1500.0, 4200.0),
                -r.within(0.0, BLOCK_SECS),
                r.within(0.1, 1.0).powi(2),
                r.within(-0.8, 0.8),
            ));
        }
        for o in out {
            let g = self.level.next();
            for (pitch, age, loud, pan) in &mut self.falling {
                *age += 1.0 / RATE;
                if *age > 0.0 {
                    let v = g * *loud * (*age * *pitch * TAU).sin() * (-*age / 0.0022).exp();
                    o[0] += v * (1.0 - *pan);
                    o[1] += v * (1.0 + *pan);
                }
            }
        }
        self.falling.retain(|d| d.1 < 0.02);
    }
}
