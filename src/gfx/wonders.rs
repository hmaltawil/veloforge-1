//! Where Otherworld's great things stand along a route: the ring in the
//! lake, the rings the road runs through, the spires and the islands in the
//! sky with their waterfalls. Placed once for the whole route (they are seen
//! from kilometres away, beyond the land window), from the route's seed, so
//! they stay where they are however it is ridden.

use super::otherworld as ow;
use super::terrain::{Near, RouteGeo};
use super::{lake_houses, lakeside, landmarks};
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
pub const FILM: usize = GREAT + 1;
pub const FALL: usize = FILM + 1;
/// How many of the models are Otherworld's; the rest are Japan's
/// (`landmarks.rs`) and the lake's (`lakeside.rs`, `lake_houses.rs`), all solid.
pub const OTHERS: usize = FALL + 1;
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
pub const JETTY: usize = LAKES + 5;
pub const ROWBOAT: usize = LAKES + 6;
pub const SAILBOAT: usize = LAKES + 7;
pub const SWANS: usize = LAKES + 8;
pub const LILIES: usize = LAKES + 9;
pub const TIMBER_GATE: usize = LAKES + 10;
pub const STREET_LAMPS: usize = LAKES + 11;
pub const SAILBOAT_FAR: usize = LAKES + 12;
pub const MODELS: usize = LAKES + 13;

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
        JETTY => lakeside::jetty(),
        ROWBOAT => lakeside::rowboat(),
        SAILBOAT => lakeside::sailboat(true),
        SAILBOAT_FAR => lakeside::sailboat(false),
        SWANS => lakeside::swans(),
        LILIES => lakeside::lilies(),
        TIMBER_GATE => lakeside::timber_gate(),
        _ => lakeside::lamps(),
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
        } else {
            None
        }
    }

    /// How far off it is still drawn (m).
    pub fn seen_to(&self) -> f32 {
        match self.model {
            FESTOON => 650.0,
            LANE_GATE | LANE_HEAD => 1400.0,
            LANE_LAMPS => 260.0,
            LANTERNS => 1100.0,
            BOAT | SAILBOAT => 2200.0,
            BOATHOUSE => 1600.0,
            JETTY | ROWBOAT => 700.0,
            STREET_LAMPS => 500.0,
            SWANS | LILIES => 220.0,
            PINE_ISLE | WOOD_ISLE => 4500.0,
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
pub fn gates(route: &crate::route::Route) -> Vec<f64> {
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
            });
        }
    }
    out
}

fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI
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
        assert_eq!(count(GREAT, FILM), 1);
        assert!((5..=16).contains(&count(GATE, GREAT)));
        assert!((20..200).contains(&count(ISLE, ISLE_FAR)));
        assert!((40..500).contains(&count(SPIRE, SPIRE_FAR)));
        assert!(count(FALL, OTHERS) > 8);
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
                        _ => off > (ow::GREAT_RADIUS * w.scale[0]) as f64,
                    };
                    assert!(ok, "{}: {w:?}, {off:.0} m from the road", r.name);
                }
            }
        }
    }
}
