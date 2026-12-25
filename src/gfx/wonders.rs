//! Where Otherworld's great things stand along a route: the ring in the
//! lake, the rings the road runs through, the spires and the islands in the
//! sky with their waterfalls. Placed once for the whole route (they are seen
//! from kilometres away, beyond the land window), from the route's seed, so
//! they stay where they are however it is ridden.

use super::otherlife as life;
use super::otherworld as ow;
use super::riviera;
use super::terrain::{Near, RouteGeo};
use super::{lake_houses, lakeside, landmarks};
use crate::route::Route;
use std::f64::consts::TAU;

/// The models, each a number: islands and spires in `SHAPES` shapes, each
/// near (`detail`) and far.
pub const SHAPES: usize = 3;
pub const ISLE: usize = 0;
pub const ISLE_FAR: usize = ISLE + SHAPES;
pub const SPIRE: usize = ISLE_FAR + SHAPES;
pub const SPIRE_FAR: usize = SPIRE + SHAPES;
pub const GATE: usize = SPIRE_FAR + SHAPES;
pub const GREAT: usize = GATE + 1;
pub const ARCH: usize = GREAT + 1;
pub const SHARDS: usize = ARCH + SHAPES;
pub const LILY: usize = SHARDS + 1;
pub const LILY_FAR: usize = LILY + 1;
/// These two sway in the wind.
pub const WILLOW: usize = LILY_FAR + 1;
pub const WILLOW_FAR: usize = WILLOW + 1;
/// The same, on the side of the road away from the lake.
pub const LAND_WILLOW: usize = WILLOW_FAR + 1;
pub const LAND_WILLOW_FAR: usize = LAND_WILLOW + 1;
pub const LAND_SHARDS: usize = LAND_WILLOW_FAR + 1;
pub const FILM: usize = LAND_SHARDS + 1;
pub const FALL: usize = FILM + 1;
pub const JELLY: usize = FALL + 1;
/// How many of the models are Otherworld's; then come Japan's
/// (`landmarks.rs`) and the lake's (`lakeside.rs`, `lake_houses.rs`), all
/// solid, and the Coast's (`coast.rs`).
pub const OTHERS: usize = JELLY + 1;
/// How many of Otherworld's are solid (the rest are drawn see-through,
/// last).
pub const SOLID: usize = FILM;
pub const GREAT_TORII: usize = OTHERS;
pub const ROAD_GATE: usize = OTHERS + 1;
pub const LANE_GATE: usize = OTHERS + 2;
pub const FESTOON: usize = OTHERS + 3;
pub const PINE_ISLE: usize = OTHERS + 4;
pub const BOAT: usize = OTHERS + 5;
pub const LANTERNS: usize = OTHERS + 6;
pub const CASTLE: usize = OTHERS + 7;
pub const LANE_GATE_FAR: usize = OTHERS + 8;
pub const LANE_HEAD: usize = OTHERS + 9;
pub const LANE_LAMPS: usize = OTHERS + 10;
pub const PINE_ISLE_FAR: usize = OTHERS + 11;
/// Where Japan's end and the Lakeside scenery's (`lakeside.rs`) begin.
pub const LAKES: usize = OTHERS + 12;
pub const CASTLE_ISLE: usize = LAKES;
pub const CASTLE_ISLE_FAR: usize = LAKES + 1;
pub const WOOD_ISLE: usize = LAKES + 2;
pub const WOOD_ISLE_FAR: usize = LAKES + 3;
pub const BOATHOUSE: usize = LAKES + 4;
pub const LAKE_JETTY: usize = LAKES + 5;
pub const ROWBOAT: usize = LAKES + 6;
pub const SAILBOAT: usize = LAKES + 7;
pub const SWANS: usize = LAKES + 8;
pub const LILIES: usize = LAKES + 9;
pub const TIMBER_GATE: usize = LAKES + 10;
pub const STREET_LAMPS: usize = LAKES + 11;
pub const SAILBOAT_FAR: usize = LAKES + 12;
/// Where the Coast's begin: solid but for the last.
pub const COASTAL: usize = LAKES + 13;
pub const LIGHTHOUSE: usize = COASTAL;
pub const STACK: usize = LIGHTHOUSE + 1;
pub const SEA_ARCH: usize = STACK + SHAPES;
pub const STACK_FAR: usize = SEA_ARCH + 1;
pub const SEA_ARCH_FAR: usize = STACK_FAR + SHAPES;
pub const JETTY: usize = SEA_ARCH_FAR + 1;
/// Fishing boats and sailing boats, two of each.
pub const FISHER: usize = JETTY + 1;
pub const SAIL: usize = FISHER + 2;
/// The lighthouses' beams, drawn on their own as light (`BEAM_FS`).
pub const BEAMS: usize = SAIL + 2;
pub const MODELS: usize = BEAMS + 1;

/// Whether model `k` sways in the wind.
pub fn sways(k: usize) -> bool {
    (WILLOW..LAND_SHARDS).contains(&k)
}

/// Whether model `k` stands between the road and the lake or over the road,
/// near you: drawn after the water. (The rest is drawn before the land, so
/// the land behind it is never worked out.)
pub fn over_the_road(k: usize) -> bool {
    k == GATE || (ARCH..LILY).contains(&k) || k == WILLOW || k == WILLOW_FAR
}

/// The model of number `k`.
pub fn model(k: usize) -> super::mesh::Mesh {
    let shape = |first: usize| (k - first) as u32 + 1;
    match k {
        _ if k < ISLE_FAR => ow::island(shape(ISLE), true),
        _ if k < SPIRE => ow::island(shape(ISLE_FAR), false),
        _ if k < SPIRE_FAR => ow::spire(shape(SPIRE), true),
        _ if k < GATE => ow::spire(shape(SPIRE_FAR), false),
        GATE => ow::gate(),
        GREAT => ow::great_ring(),
        _ if k < SHARDS => life::arch(shape(ARCH)),
        SHARDS | LAND_SHARDS => life::shards(),
        LILY => life::lily(true),
        LILY_FAR => life::lily(false),
        WILLOW | LAND_WILLOW => life::willow(true),
        WILLOW_FAR | LAND_WILLOW_FAR => life::willow(false),
        JELLY => life::jelly(),
        FILM => ow::gate_film(),
        FALL => ow::fall(),
        GREAT_TORII => landmarks::great_torii(),
        ROAD_GATE => landmarks::road_gate(),
        LANE_GATE => landmarks::lane_gate(),
        FESTOON => landmarks::festoon(),
        PINE_ISLE => landmarks::pine_isle(true),
        PINE_ISLE_FAR => landmarks::pine_isle(false),
        BOAT => landmarks::boat(),
        LANTERNS => landmarks::floating_lanterns(),
        LANE_GATE_FAR => landmarks::lane_gate_far(),
        LANE_HEAD => landmarks::lane_head(),
        LANE_LAMPS => landmarks::lane_lamps(),
        CASTLE => landmarks::castle(),
        CASTLE_ISLE => lake_houses::castle_isle(true),
        CASTLE_ISLE_FAR => lake_houses::castle_isle(false),
        WOOD_ISLE => lakeside::wood_isle(true),
        WOOD_ISLE_FAR => lakeside::wood_isle(false),
        BOATHOUSE => lakeside::boathouse(),
        LAKE_JETTY => lakeside::jetty(),
        ROWBOAT => lakeside::rowboat(),
        SAILBOAT => lakeside::sailboat(true),
        SAILBOAT_FAR => lakeside::sailboat(false),
        SWANS => lakeside::swans(),
        LILIES => lakeside::lilies(),
        TIMBER_GATE => lakeside::timber_gate(),
        STREET_LAMPS => lakeside::lamps(),
        LIGHTHOUSE => riviera::lighthouse(),
        _ if k < SEA_ARCH => riviera::stack((k - STACK) as u32, true),
        SEA_ARCH => riviera::arch(true),
        _ if k < SEA_ARCH_FAR => riviera::stack((k - STACK_FAR) as u32, false),
        SEA_ARCH_FAR => riviera::arch(false),
        JETTY => riviera::jetty(),
        _ if k < SAIL => riviera::fishing_boat(k > FISHER),
        _ if k < BEAMS => riviera::sailing_boat(k > SAIL),
        _ => riviera::beams(),
    }
}

/// One of them: where its foot is in the world (x east, height, z north).
#[derive(Debug, Clone)]
pub struct Wonder {
    /// Its model: the near one, where it has a far one too.
    pub model: usize,
    pub at: [f64; 3],
    pub rot: f32,
    /// Its scale, across and up.
    pub scale: [f32; 2],
    /// How far any of it reaches from `at` (m).
    pub reach: f32,
    /// How far the land's own trees keep from it (m). Those they keep from
    /// come first in the list, the rest have none.
    pub keep: f32,
}

impl Wonder {
    /// The far model, and from how far off it does.
    pub fn far(&self) -> Option<(usize, f32)> {
        if self.model < ISLE_FAR {
            Some((self.model + SHAPES, 5.0 * self.reach + 250.0))
        } else if (SPIRE..SPIRE_FAR).contains(&self.model) {
            Some((self.model + SHAPES, 2.0 * self.reach + 200.0))
        } else if self.model == LANE_GATE {
            Some((LANE_GATE_FAR, 55.0))
        } else if self.model == PINE_ISLE {
            Some((PINE_ISLE_FAR, 300.0))
        } else if self.model == CASTLE_ISLE {
            Some((CASTLE_ISLE_FAR, 1000.0))
        } else if self.model == SAILBOAT {
            Some((SAILBOAT_FAR, 260.0))
        } else if self.model == WOOD_ISLE {
            Some((WOOD_ISLE_FAR, 330.0))
        } else if (STACK..=SEA_ARCH).contains(&self.model) {
            Some((self.model + STACK_FAR - STACK, 330.0 + 4.0 * self.reach))
        } else if self.model == LILY {
            Some((LILY_FAR, 110.0))
        } else if self.model == WILLOW || self.model == LAND_WILLOW {
            Some((self.model + 1, 140.0))
        } else {
            None
        }
    }

    /// How far off it is still drawn (m).
    pub fn seen_to(&self) -> f32 {
        match self.model {
            SHARDS | LAND_SHARDS => 700.0,
            LILY => 800.0,
            WILLOW | LAND_WILLOW => 1800.0,
            JELLY => 1100.0,
            FESTOON => 650.0,
            LANE_GATE | LANE_HEAD => 1400.0,
            LANE_LAMPS => 260.0,
            LANTERNS => 1100.0,
            BOAT | SAILBOAT => 2200.0,
            BOATHOUSE => 1600.0,
            LAKE_JETTY | ROWBOAT => 700.0,
            STREET_LAMPS => 500.0,
            SWANS | LILIES => 220.0,
            PINE_ISLE | WOOD_ISLE => 4500.0,
            JETTY => 1800.0,
            _ if (FISHER..SAIL).contains(&self.model) => 700.0,
            _ if self.model >= SAIL => 2600.0,
            _ => 7000.0,
        }
    }

    /// How far round it no tree may stand (m; 0: as near as you like).
    pub fn clearing(&self) -> f64 {
        match self.model {
            CASTLE => 0.9 * self.reach as f64,
            _ => 0.0,
        }
    }
}

pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(a: i64, b: i64, seed: u64) -> Rng {
        let mut h = seed ^ 0x9E37_79B9_7F4A_7C15;
        for v in [a as u64, b as u64] {
            h = (h ^ v).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h ^= h >> 29;
            h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
            h ^= h >> 32;
        }
        Rng(h | 1)
    }
    pub(super) fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// How far along `route` the rings over the road are: a kilometre and a half
/// or so apart, the first soon after the start, where the road runs straight
/// and level enough.
pub fn gates(route: &Route) -> Vec<f64> {
    let mut rng = Rng::new(3, 9, route.seed);
    let mut out = Vec::new();
    let mut d = 420.0;
    while d < route.length - 60.0 {
        let mut at = d;
        for k in 0..12 {
            let s = d + 25.0 * k as f64;
            let turn = wrap(route.at(s + 25.0).heading - route.at(s - 25.0).heading).abs();
            if turn < 0.1 {
                at = s;
                break;
            }
        }
        out.push(at);
        d = at + 1100.0 + 1300.0 * rng.next();
    }
    out
}

/// Every wonder of the route `geo` is.
pub fn place(geo: &RouteGeo, water_side: f64) -> Vec<Wonder> {
    let route = &geo.route;
    let seed = route.seed;
    let mut out = Vec::new();
    let pts = route.points();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in pts {
        for (k, v) in [p.x, p.z].into_iter().enumerate() {
            lo[k] = lo[k].min(v);
            hi[k] = hi[k].max(v);
        }
    }

    // The great ring: in the middle of the lake, as big as fits there; on a
    // route from one place to another, on the land well off its middle.
    let mut best = ([0.0; 2], 0.0f64);
    if geo.water_level.is_some() {
        let step = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / 48.0).max(40.0);
        let mut z = lo[1];
        while z < hi[1] {
            let mut x = lo[0];
            while x < hi[0] {
                let near = geo.nearest(x, z);
                if near.side == water_side && near.dist > best.1 && inside(pts, x, z) {
                    best = ([x, z], near.dist);
                }
                x += step;
            }
            z += step;
        }
    } else {
        let p = route.at(route.length * 0.45);
        for side in [-1.0, 1.0] {
            for off in [1300.0, 1700.0, 2100.0] {
                let (x, z) = (
                    p.x + side * off * p.heading.cos(),
                    p.z - side * off * p.heading.sin(),
                );
                let near = geo.nearest(x, z);
                if near.dist.min(1500.0) > best.1 + 1.0 {
                    best = ([x, z], near.dist.min(1500.0));
                }
            }
        }
    }
    let reach = (ow::GREAT_RADIUS + 60.0) as f64;
    let great = (
        best.0,
        (best.1 * 0.9 / reach).min(1.0),
        (seed % 628) as f64 / 100.0,
    );
    let has_great = great.1 > 0.12;
    if has_great {
        let foot = geo
            .water_level
            .unwrap_or_else(|| geo.sample(great.0[0], great.0[1]).h);
        out.push(Wonder {
            model: GREAT,
            at: [great.0[0], foot, great.0[1]],
            rot: great.2 as f32,
            scale: [great.1 as f32; 2],
            reach: (reach * 1.35 * great.1) as f32,
            keep: 0.0,
        });
    }
    // How near a spot is to the ring's plane, within its span.
    let by_great = |x: f64, z: f64, r: f64| {
        let (dx, dz) = (x - great.0[0], -(z - great.0[1]));
        let (s, c) = great.2.sin_cos();
        // (Turned as `OBJECT_VS` turns an instance.)
        let (along, across) = (c * dx - s * dz, s * dx + c * dz);
        has_great && along.abs() < reach * 1.3 * great.1 + r && across.abs() < 190.0 * great.1 + r
    };

    // Rings over the road.
    for at in gates(route) {
        let p = route.at(at);
        out.push(Wonder {
            model: GATE,
            at: [p.x, p.ele, p.z],
            rot: -p.heading as f32,
            scale: [1.0; 2],
            reach: 20.0,
            keep: ow::GATE_REACH + 4.0,
        });
    }

    let margin = 2600.0;
    let level = geo.water_level;
    // Spires: many in the lake, in companies on the land.
    let cells = |size: f64| {
        let i0 = ((lo[0] - margin) / size).floor() as i64;
        let i1 = ((hi[0] + margin) / size).ceil() as i64;
        let j0 = ((lo[1] - margin) / size).floor() as i64;
        let j1 = ((hi[1] + margin) / size).ceil() as i64;
        (j0..j1).flat_map(move |j| (i0..i1).map(move |i| (i, j)))
    };
    for (i, j) in cells(230.0) {
        let mut rng = Rng::new(i, j, seed + 11);
        let x = (i as f64 + rng.next()) * 230.0;
        let z = (j as f64 + rng.next()) * 230.0;
        let company = Rng::new(i.div_euclid(4), j.div_euclid(4), seed + 12).next();
        let pick = rng.next();
        if pick > 0.62 {
            continue;
        }
        let near: Near = geo.nearest(x, z);
        if near.dist > 3200.0 || near.dist < 60.0 {
            continue;
        }
        let smp = geo.sample(x, z);
        let share = if smp.water {
            0.3
        } else {
            0.05 + 0.4 * company * company * company
        };
        if pick > share {
            continue;
        }
        let r = rng.next();
        // Further from the road, taller.
        let h = (28.0 + 190.0 * r * r) * (0.55 + 0.45 * (near.dist / 500.0).min(1.0))
            + 60.0 * (near.dist / 1500.0).min(1.0);
        let wide = h * (0.75 + 0.55 * rng.next());
        if near.dist < 14.0 + wide * 0.26 || by_great(x, z, wide * 0.3) {
            continue;
        }
        out.push(Wonder {
            model: SPIRE + (rng.next() * SHAPES as f64) as usize % SHAPES,
            at: [x, smp.h, z],
            rot: (rng.next() * TAU) as f32,
            scale: [wide as f32, h as f32],
            reach: (h * 1.05) as f32,
            keep: 0.0,
        });
    }
    // Islands, high enough that nothing of them comes near the road.
    for (i, j) in cells(560.0) {
        let mut rng = Rng::new(i, j, seed + 23);
        let x = (i as f64 + rng.next()) * 560.0;
        let z = (j as f64 + rng.next()) * 560.0;
        if rng.next() > 0.36 {
            continue;
        }
        let near = geo.nearest(x, z);
        if near.dist > 3000.0 {
            continue;
        }
        let smp = geo.sample(x, z);
        let ground = level.map_or(smp.h, |l| smp.h.max(l));
        let r = 26.0 + 105.0 * rng.next().powi(2);
        let tall = r * (0.75 + 0.5 * rng.next());
        let clear = 75.0 + 210.0 * rng.next();
        let y = ground.max(route.at(near.d).ele) + clear + tall * ow::ISLE_DEPTH as f64;
        if by_great(x, z, r * 1.3) {
            continue;
        }
        let shape = (rng.next() * SHAPES as f64) as usize % SHAPES;
        let rot = (rng.next() * TAU) as f32;
        let at = [x, y, z];
        out.push(Wonder {
            model: ISLE + shape,
            at,
            rot,
            scale: [r as f32, tall as f32],
            reach: (r * 1.5).max(tall * 1.8) as f32,
            keep: 0.0,
        });
        if r > 38.0 && rng.next() < 0.75 {
            // Water off its rim, at the model's own +x.
            let rim = r * ow::island_rim(shape as u32 + 1) as f64 * 0.94;
            let (s, c) = (rot as f64).sin_cos();
            let drop = (y - ground).min(90.0 + 1.6 * r);
            out.push(Wonder {
                model: FALL,
                at: [x + c * rim, y - 0.01 * tall, z + s * rim],
                rot,
                scale: [(r * 1.5) as f32, drop as f32],
                reach: drop as f32,
                keep: 0.0,
            });
        }
    }
    beside_the_road(geo, water_side, &mut out);
    // Those trees keep from first (`RouteGeo::by_a_gate`).
    out.sort_by_key(|w| w.keep <= 0.0);
    out
}

/// What stands close to the road and drifts over it: arches, groves of
/// willows, companies of crystal, lilies along the shore, and jellies.
fn beside_the_road(geo: &RouteGeo, water_side: f64, out: &mut Vec<Wonder>) {
    let route = &geo.route;
    let seed = route.seed;
    let beside = |d: f64, lateral: f64| beside(route, d, 1.0, lateral);
    let gates = gates(route);
    // Away from the rings, from the kilometres' lettering in the air, and
    // from the start and finish.
    let free = |d: f64, room: f64| {
        d > 90.0
            && d < route.length - 90.0
            && gates.iter().all(|g| (g - d).abs() > room + 30.0)
            && (d - (d / 1000.0).round() * 1000.0).abs() > room + 14.0
    };
    // Whether only this stretch of road is within `r` of it at `d`.
    let alone = |d: f64, r: f64| {
        [-1.0, 1.0].into_iter().all(|side| {
            [0.35, 0.7, 1.0].into_iter().all(|k| {
                let (x, z) = beside(d, side * r * k);
                geo.nearest(x, z).dist > r * k - 1.6
            })
        })
    };

    // Arches, one or a few in a row, each a little different.
    let mut rng = Rng::new(5, 21, seed);
    let mut d = 170.0;
    while d < route.length {
        let rows = [1, 3, 2, 1, 5][(rng.next() * 5.0) as usize % 5];
        let gap = 30.0 + 8.0 * rng.next();
        for k in 0..rows {
            let at = d + gap * k as f64;
            let (size, shape, about) = (
                1.0 + 0.4 * rng.next(),
                (rng.next() * SHAPES as f64) as usize % SHAPES,
                rng.next() < 0.5,
            );
            let turn = wrap(route.at(at + 18.0).heading - route.at(at - 18.0).heading).abs();
            if !free(at, 24.0) || turn > 0.2 || !alone(at, 1.5 * life::ARCH_REACH as f64) {
                continue;
            }
            let p = route.at(at);
            // Its feet must find the ground.
            let feet = [-14.0, 14.0].map(|l| {
                let (x, z) = beside(at, l * size);
                geo.sample(x, z).h - p.ele
            });
            if feet.iter().any(|h| !(-3.6..6.0).contains(h)) {
                continue;
            }
            out.push(Wonder {
                model: ARCH + shape,
                at: [p.x, p.ele - 0.1, p.z],
                rot: -p.heading as f32 + if about { std::f32::consts::PI } else { 0.0 },
                scale: [size as f32; 2],
                reach: 1.5 * life::ARCH_REACH,
                keep: life::ARCH_REACH * size as f32 * 0.8,
            });
        }
        d += gap * rows as f64 + 1000.0 + 1100.0 * rng.next();
    }

    // Groves of willows, and companies of crystal between them.
    let mut rng = Rng::new(8, 33, seed);
    let mut d = 620.0;
    let mut willows = true;
    while d < route.length {
        let long = if willows { 150.0 } else { 90.0 } + 70.0 * rng.next();
        let step = if willows { 15.0 } else { 11.0 };
        for k in 0..(long / step) as i64 {
            for side in [-1.0, 1.0] {
                let at = d + step * (k as f64 + 0.7 * rng.next());
                let (r, more, turn) = (rng.next(), rng.next(), rng.next());
                let h = if willows {
                    10.0 + 7.0 * r
                } else {
                    1.6 + 7.5 * r * r
                };
                let wide = if willows { h * (0.95 + 0.2 * more) } else { h };
                let clear = if willows {
                    4.6 + 0.5 * wide
                } else {
                    5.6 + 0.4 * h
                };
                let (x, z) = beside(at, side * (clear + 6.0 * more * more));
                if !free(at, 12.0) || (!willows && rng.next() < 0.3) {
                    continue;
                }
                let near = geo.nearest(x, z);
                let smp = geo.sample(x, z);
                let e = 2.0;
                let slope = (geo.sample(x + e, z).h - geo.sample(x - e, z).h)
                    .hypot(geo.sample(x, z + e).h - geo.sample(x, z - e).h)
                    / (2.0 * e);
                let clash = out.iter().any(|w| {
                    w.keep > 0.0
                        && (w.at[0] - x).hypot(w.at[2] - z)
                            < w.keep as f64 * 0.7 + 0.22 * wide + 1.0
                });
                if smp.water || near.dist < clear - 0.4 || slope > 0.6 || clash {
                    continue;
                }
                out.push(Wonder {
                    model: match (willows, side == water_side) {
                        (true, true) => WILLOW,
                        (true, false) => LAND_WILLOW,
                        (false, true) => SHARDS,
                        (false, false) => LAND_SHARDS,
                    },
                    at: [x, smp.h - 0.25 - 0.5 * slope, z],
                    rot: (turn * TAU) as f32,
                    scale: [wide as f32, h as f32],
                    reach: h as f32 * 1.05,
                    keep: if willows { 0.45 * wide } else { 0.3 * h } as f32,
                });
            }
        }
        willows = !willows;
        d += long + 330.0 + 520.0 * rng.next();
    }

    // Lilies in companies along the shore, larger further out.
    if let Some(level) = geo.water_level {
        for k in 0..(route.length / 6.5) as i64 {
            let mut rng = Rng::new(k, 41, seed);
            let company = Rng::new(k.div_euclid(26), 42, seed).next();
            let (at, r, turn, size) = (
                6.5 * (k as f64 + rng.next()),
                rng.next(),
                rng.next(),
                rng.next(),
            );
            if company > 0.74 {
                continue;
            }
            let off = 9.0 + 84.0 * r * r;
            let (x, z) = beside(at, water_side * off);
            let big = 2.2 + 2.4 * size + 0.035 * off;
            // Afloat all round, and room between them.
            let afloat = (0..6).all(|n| {
                let a = n as f64 / 6.0 * TAU;
                let smp = geo.sample(x + a.cos() * big, z + a.sin() * big);
                smp.water && smp.h < level - 0.25
            });
            let crowded = out.iter().rev().take(40).any(|w| {
                w.model == LILY
                    && (w.at[0] - x).hypot(w.at[2] - z) < 1.15 * (big + w.scale[0] as f64)
            });
            if !afloat || crowded || geo.nearest(x, z).dist < 7.0 + big {
                continue;
            }
            out.push(Wonder {
                model: LILY,
                at: [x, level + 0.03, z],
                rot: (turn * TAU) as f32,
                scale: [big as f32; 2],
                reach: big as f32 * 1.3,
                keep: 0.0,
            });
        }
    }

    // Jellies, a bloom of them every kilometre or so, over the road and
    // the land beside it.
    let mut rng = Rng::new(13, 55, seed);
    let mut d = 300.0;
    while d < route.length {
        for _ in 0..6 + (rng.next() * 6.0) as usize {
            let at = d + 190.0 * (rng.next() - 0.5);
            let off = 95.0 * (rng.next() - 0.5);
            let r = rng.next();
            let size = 1.1 + 2.7 * r * r;
            let (x, z) = beside(at, off);
            let smp = geo.sample(x, z);
            let near = geo.nearest(x, z);
            let floor = smp.h.max(level_or(geo, smp.h)).max(route.at(near.d).ele);
            let high = 5.6 * size + 5.5 + 26.0 * rng.next().powi(2);
            out.push(Wonder {
                model: JELLY,
                at: [x, floor + high, z],
                rot: (rng.next() * TAU) as f32,
                scale: [size as f32, size as f32 * 0.95],
                reach: size as f32 * 4.0 + 6.0,
                keep: 0.0,
            });
        }
        d += 620.0 + 700.0 * rng.next();
    }
}

fn level_or(geo: &RouteGeo, h: f64) -> f64 {
    geo.water_level.unwrap_or(h)
}

/// An angle as the turn it is, from -pi to pi.
pub(super) fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI
}

/// The spot `off` metres to the side `side` of the road at `d`.
pub(super) fn beside(route: &Route, d: f64, side: f64, off: f64) -> (f64, f64) {
    let p = route.at(d);
    (
        p.x + side * off * p.heading.cos(),
        p.z - side * off * p.heading.sin(),
    )
}

/// Whether `d` is within a few metres of a kilometre's gate.
pub(super) fn at_a_km(d: f64) -> bool {
    (d / 1000.0 - (d / 1000.0).round()).abs() < 0.012
}

/// `model` over the road at `d`, square to it.
pub(super) fn across(route: &Route, model: usize, d: f64, reach: f32) -> Wonder {
    let p = route.at(d);
    Wonder {
        model,
        at: [p.x, p.ele, p.z],
        rot: -p.heading as f32,
        scale: [1.0; 2],
        reach,
        keep: 0.0,
    }
}

/// Things out on the water, at most one to each square of it.
pub(super) struct Adrift {
    pub model: usize,
    /// How wide the squares are, and the share of them with one.
    pub size: f64,
    pub share: f64,
    /// How far from the road they are, least and most.
    pub near: f64,
    pub far: f64,
    pub reach: f32,
    /// How big they are: at least, and by how much more at most.
    pub scale: (f32, f32),
    /// Where the numbers they are placed by start.
    pub seed: u64,
}

impl Adrift {
    /// Set them on the lake by `side` of the road, its level `level`,
    /// wherever `clear` (given what stands already, and the spot) allows.
    pub fn set(
        &self,
        geo: &RouteGeo,
        (side, level): (f64, f64),
        out: &mut Vec<Wonder>,
        clear: impl Fn(&[Wonder], f64, f64) -> bool,
    ) {
        let (route, size) = (&geo.route, self.size);
        let mut seen = std::collections::HashSet::new();
        let mut d = 0.0;
        while d < route.length {
            let mut off = self.near;
            while off < self.far {
                let (x, z) = beside(route, d, side, off);
                let cell = ((x / size).floor() as i64, (z / size).floor() as i64);
                off += size * 0.5;
                if !seen.insert(cell) {
                    continue;
                }
                let mut rng = Rng::new(cell.0, cell.1, self.seed + self.model as u64);
                if rng.next() > self.share {
                    continue;
                }
                let x = (cell.0 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let z = (cell.1 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let dist = geo.nearest(x, z).dist;
                if dist < self.near
                    || dist > self.far + size
                    || !geo.sample(x, z).water
                    || !clear(out, x, z)
                {
                    continue;
                }
                let (least, more) = self.scale;
                let s = if more > 0.0 {
                    least + more * rng.next() as f32
                } else {
                    least
                };
                out.push(Wonder {
                    model: self.model,
                    at: [x, level, z],
                    rot: (rng.next() * TAU) as f32,
                    scale: [s; 2],
                    reach: self.reach * s,
                    keep: 0.0,
                });
            }
            d += 60.0;
        }
    }
}

/// Whether (`x`, `z`) is inside the loop through `pts`.
fn inside(pts: &[crate::route::RoutePt], x: f64, z: f64) -> bool {
    let mut odd = false;
    for w in pts.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if (a.z > z) != (b.z > z) && x < a.x + (z - a.z) / (b.z - a.z) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Scenery;

    fn wonders() -> (RouteGeo, Vec<Wonder>) {
        let r = crate::route::builtin()
            .into_iter()
            .find(|r| r.scenery == Scenery::Otherworld)
            .unwrap();
        let geo = RouteGeo::new(&r);
        let w = geo.wonders.as_ref().clone();
        (geo, w)
    }

    /// The signature route has them all, and no more than can be drawn.
    #[test]
    fn the_route_has_its_wonders() {
        let (_, w) = wonders();
        let count = |a: usize, b: usize| w.iter().filter(|w| (a..b).contains(&w.model)).count();
        println!(
            "{} islands, {} spires, {} rings, {} falls",
            count(ISLE, ISLE_FAR),
            count(SPIRE, SPIRE_FAR),
            count(GATE, GREAT),
            count(FALL, OTHERS)
        );
        assert_eq!(count(GREAT, ARCH), 1);
        assert!((5..=16).contains(&count(GATE, GREAT)));
        assert!((20..200).contains(&count(ISLE, ISLE_FAR)));
        assert!((40..500).contains(&count(SPIRE, SPIRE_FAR)));
        println!(
            "{} arches, {} willows, {} crystals, {} lilies, {} jellies",
            count(ARCH, SHARDS),
            count(WILLOW, LAND_SHARDS),
            count(SHARDS, LILY) + count(LAND_SHARDS, FILM),
            count(LILY, LILY_FAR),
            count(JELLY, OTHERS)
        );
        assert!(count(FALL, JELLY) > 8);
        assert!(count(ARCH, SHARDS) >= 6);
        assert!((40..400).contains(&count(WILLOW, LAND_SHARDS)));
        assert!((150..1500).contains(&count(LILY, LILY_FAR)));
        assert!((60..400).contains(&count(JELLY, OTHERS)));
    }

    /// Nothing solid stands on any stretch of road or hangs low over one, but
    /// the rings the road runs through, on routes of every kind; and their
    /// feet are clear of other stretches that pass close by.
    #[test]
    fn the_road_is_clear() {
        use crate::routegen::{Hills, RandomRoute};
        let mut routes = vec![wonders().0.route.clone()];
        for shape in crate::route::Shape::ALL {
            for (seed, km) in [(1, 5), (2, 15), (3, 15), (4, 30)] {
                let r = RandomRoute {
                    seed,
                    scenery: Scenery::Otherworld,
                    km,
                    hills: Hills::Hilly,
                    shape,
                }
                .route();
                routes.extend([r.reversed(), r]);
            }
        }
        // The Alpe's hairpins, close above one another.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/alpe_d_huez.gpx");
        let xml = std::fs::read_to_string(path).unwrap();
        let mut alpe = crate::route::parse_gpx(&xml, "alpe", "Alpe").unwrap();
        alpe.scenery = Some(Scenery::Otherworld);
        routes.push(alpe.to_route());
        for r in routes {
            let geo = RouteGeo::new(&r);
            assert!(geo.wonders.iter().any(|w| w.model == GATE), "{}", r.name);
            for w in geo.wonders.iter().filter(|w| w.model < SOLID) {
                let (s, c) = (-w.rot as f64).sin_cos();
                for p in r.points() {
                    let (dx, dz) = (p.x - w.at[0], p.z - w.at[2]);
                    let off = dx.hypot(dz);
                    let ok = match w.model {
                        m if m < SPIRE => {
                            off > 1.3 * w.scale[0] as f64
                                || w.at[1] - 1.2 * w.scale[1] as f64 > p.ele + 15.0
                        }
                        m if m < GATE => off > 4.0 + 0.24 * w.scale[0] as f64,
                        GATE => {
                            let (across, along) = (dx * c - dz * s, dx * s + dz * c);
                            along.abs() > 3.0 || !(4.5..15.0).contains(&across.abs())
                        }
                        m if (ARCH..SHARDS).contains(&m) => {
                            let k = w.scale[0] as f64;
                            let (across, along) = (dx * c - dz * s, dx * s + dz * c);
                            along.abs() > 8.0 * k || !(6.4 * k..17.5 * k).contains(&across.abs())
                        }
                        SHARDS | LAND_SHARDS => off > 3.6 + 0.3 * w.scale[0] as f64,
                        LILY => off > 4.0 + 1.2 * w.scale[0] as f64,
                        WILLOW | LAND_WILLOW => off > 3.4 + 0.45 * w.scale[0] as f64,
                        _ => off > (ow::GREAT_RADIUS * w.scale[0]) as f64,
                    };
                    assert!(ok, "{}: {w:?}, {off:.0} m from the road", r.name);
                }
            }
        }
    }
}
