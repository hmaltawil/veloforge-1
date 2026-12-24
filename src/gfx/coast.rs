//! The shape of the Coast scenery's shore and what stands along it: coves
//! with beaches, points of limestone, capes that run out to a lighthouse,
//! islands, the villages, and the stacks and boats in the water.
//!
//! Everything here follows from the route and its seed, so it is the same
//! however the route is ridden and in every window of land. The models are
//! in `riviera.rs`; the great ones are drawn as Otherworld's great things
//! are (`wonders.rs`, which numbers them).

use super::terrain::{fbm, smoothstep, Near, RouteGeo};
use super::wonders::{self, Rng, Wonder};
use crate::route::Route;
use std::f64::consts::TAU;

/// Land running out into the sea, a lighthouse near its end.
#[derive(Clone, Copy, Debug)]
pub struct Cape {
    /// Where it leaves the road, and which way it runs (unit).
    at: [f64; 2],
    dir: [f64; 2],
    long: f64,
    /// Half its width.
    half: f64,
    /// Its top's height where it leaves the road and at its end.
    from: f64,
    to: f64,
}

/// An island: its middle, how far across (radius) and how high.
#[derive(Clone, Copy, Debug)]
struct Isle {
    at: [f64; 2],
    r: f64,
    h: f64,
}

/// What shapes a route's shore besides the lie of its road.
#[derive(Clone, Debug, Default)]
pub struct Coast {
    capes: Vec<Cape>,
    isles: Vec<Isle>,
    /// How far along the road each village's middle is.
    pub villages: Vec<f64>,
    /// The route's length if it is a loop.
    lap: Option<f64>,
}

/// Half the length of road a village takes up (m).
pub const VILLAGE: f64 = 95.0;
/// How far along the road from a village's middle its jetty is (m).
pub const JETTY_AT: f64 = 26.0;
/// How far short of its cape's end a lighthouse stands (m).
const LIGHT_IN: f64 = 26.0;

/// The point `out` metres to the side `side` of the road at `d`, and the
/// unit vector that way.
fn beside(route: &Route, d: f64, side: f64, out: f64) -> ([f64; 2], [f64; 2]) {
    let p = route.at(d);
    let u = [side * p.heading.cos(), -side * p.heading.sin()];
    ([p.x + u[0] * out, p.z + u[1] * out], u)
}

impl Coast {
    pub fn new(geo: &RouteGeo, side: f64, level: f64) -> Coast {
        let route = &geo.route;
        let mut out = Coast {
            lap: route.is_loop().then_some(route.length),
            ..Default::default()
        };
        let span = route.span();
        // Capes: the first soon after the start, then one every few
        // kilometres, wherever the sea is open enough.
        let mut rng = Rng::new(1, 7, route.seed + 601);
        let mut from = 900.0f64.min(span * 0.2);
        while from < span - 250.0 {
            let long = 170.0 + 70.0 * rng.next();
            let open = |d: f64| {
                let mut worst = 1.0f64;
                for k in 1..=6 {
                    let u = (long + 90.0) * k as f64 / 6.0;
                    let (p, _) = beside(route, d, side, u);
                    let near = geo.nearest(p[0], p[1]);
                    if near.side != side {
                        return 0.0;
                    }
                    worst = worst.min(near.dist / u);
                }
                worst
            };
            let best = (0..14)
                .map(|k| from + 60.0 * k as f64)
                .filter(|&d| d < span - 150.0)
                .map(|d| {
                    let above = route.at(d).ele - level;
                    (open(d) - 0.012 * (above - 17.0).abs(), open(d), d)
                })
                .filter(|b| b.1 > 0.8)
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, _, d)) = best {
                let (at, dir) = beside(route, d, side, 0.0);
                let ele = route.at(d).ele;
                out.capes.push(Cape {
                    at,
                    dir,
                    long,
                    half: 34.0 + 14.0 * rng.next(),
                    from: ele,
                    to: level + (ele - level).clamp(13.0, 24.0),
                });
            }
            from += 2700.0 + 1700.0 * rng.next();
        }
        // Villages: where the road runs low by the sea and the land behind
        // it is gentle, clear of the capes.
        let mut from = 1900.0f64.min(span * 0.4);
        while from < span - 300.0 {
            let score = |d: f64| {
                let above = route.at(d).ele - level;
                let climb = (route.at(d + VILLAGE).ele - route.at(d - VILLAGE).ele).abs();
                let mut s = (above - 7.0).abs() * 1.2 + climb;
                for lateral in [24.0, 50.0] {
                    let (p, _) = beside(route, d, -side, lateral);
                    s += 0.5 * (geo.sample(p[0], p[1]).h - route.at(d).ele).abs();
                }
                let (p, _) = beside(route, d, side, 200.0);
                if geo.nearest(p[0], p[1]).dist < 150.0 {
                    s += 60.0;
                }
                for c in &out.capes {
                    let (p, _) = beside(route, d, side, 0.0);
                    if (p[0] - c.at[0]).hypot(p[1] - c.at[1]) < c.half + VILLAGE + 60.0 {
                        s += 100.0;
                    }
                }
                s
            };
            let best = (0..24)
                .map(|k| from + 55.0 * k as f64)
                .filter(|&d| d < span - 200.0)
                .map(|d| (score(d), d))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((s, d)) = best {
                if s < 45.0 {
                    out.villages.push(d);
                }
            }
            from += 3300.0;
        }
        // Islands, off the shore.
        let pts = route.points();
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in pts {
            for (k, v) in [p.x, p.z].into_iter().enumerate() {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        let cell = 780.0;
        let range = |k: usize| {
            ((lo[k] - 2600.0) / cell).floor() as i64..((hi[k] + 2600.0) / cell).ceil() as i64
        };
        for j in range(1) {
            for i in range(0) {
                let mut rng = Rng::new(i, j, route.seed + 607);
                let at = [
                    (i as f64 + rng.next()) * cell,
                    (j as f64 + rng.next()) * cell,
                ];
                if rng.next() > 0.6 {
                    continue;
                }
                let near = geo.nearest(at[0], at[1]);
                let r = 90.0 + 170.0 * rng.next().powi(2);
                if near.side != side || near.dist < 330.0 + r || near.dist > 2700.0 {
                    continue;
                }
                let h = r * (0.26 + 0.24 * rng.next());
                out.isles.push(Isle { at, r, h });
            }
        }
        out
    }

    /// How much `d` along the road is by a village's beach (0 to 1).
    fn by_village(&self, d: f64) -> f64 {
        self.villages
            .iter()
            .map(|&v| {
                let mut off = (d - v).abs();
                if let Some(lap) = self.lap {
                    off = off.min((lap - off).abs());
                }
                1.0 - smoothstep(VILLAGE + 10.0, VILLAGE + 130.0, off)
            })
            .fold(0.0, f64::max)
    }

    /// The shore's height at (`x`, `z`) on the sea's side of the road:
    /// `road` the height of the land by the road there, `level` the sea's.
    /// Also how wooded it is.
    pub fn shore(
        &self,
        (x, z): (f64, f64),
        near: &Near,
        road: f64,
        level: f64,
        seed: u64,
    ) -> (f64, f64) {
        let above = (road - level).max(0.5);
        let out = near.dist;
        // Coves and points take turns along the shore.
        let point = smoothstep(-0.12, 0.3, fbm(x / 390.0 + 5.0, z / 390.0, 3, seed + 31));
        let village = self.by_village(near.d);
        let point = point * (1.0 - village);
        // Sand where the road runs low by a cove, else rock down to the sea.
        let sandy = ((1.0 - smoothstep(0.1, 0.65, point)) * (1.0 - smoothstep(15.0, 27.0, above)))
            .max(village);
        let shelf = 4.0 + point * (14.0 + 34.0 * smoothstep(2.0, 14.0, above)) * (1.0 - sandy);
        let run = 9.0 + above * (0.55 + 1.0 * sandy);
        let sand = 4.0 + 30.0 * sandy;
        let toe = level + 0.9 + 1.5 * sandy;
        let brow = 9.0 + shelf;
        let foot = brow + run;
        let edge = foot + sand;
        // The land by the road leans towards the sea.
        let top = road - (0.2 * (out - 9.0)).clamp(0.0, 0.3 * above);
        let rough = fbm(x / 26.0, z / 26.0, 3, seed + 3);
        let mut h = if out < foot {
            let t = smoothstep(brow, foot, out);
            top + (toe - top) * t
                + rough
                    * (0.8 + 0.12 * above * (4.0 * t * (1.0 - t)) * (1.0 - sandy))
                    * smoothstep(9.0, 16.0, out)
        } else if out < edge {
            let t = (out - foot) / sand;
            toe + (level - 0.5 - toe) * t + rough * 0.35 * (1.0 - sandy)
        } else {
            // Shallows over sand and reef for some way out, then deep.
            let off = out - edge;
            let reef = fbm(x / 85.0, z / 85.0, 3, seed + 37);
            let shallow = 0.5 + 0.045 * off + 4.5 * smoothstep(45.0, 130.0, off);
            level - shallow - 12.0 * smoothstep(120.0, 330.0, off)
                + reef * 1.8 * smoothstep(55.0, 110.0, off)
        };
        let mut forest = 0.0f64;
        for c in &self.capes {
            let (dx, dz) = (x - c.at[0], z - c.at[1]);
            let u = dx * c.dir[0] + dz * c.dir[1];
            let v = (dx * c.dir[1] - dz * c.dir[0]).abs();
            if u < 5.0 || u > c.long + 45.0 || v > c.half * 2.0 + 60.0 {
                continue;
            }
            let ragged = 11.0 * fbm(x / 38.0, z / 38.0, 3, seed + 41);
            // Wide where it leaves the land, a waist, and a broader head.
            let along = u / c.long;
            let half = c.half
                * (1.25 - 0.75 * smoothstep(0.0, 0.5, along) + 0.4 * smoothstep(0.55, 0.9, along))
                + ragged;
            let inside = (half - v).min((c.long - u) * 1.2 + ragged);
            let top = c.from + (c.to - c.from) * smoothstep(0.1, 0.8, along)
                - 2.0 * (4.0 * along * (1.0 - along)).clamp(0.0, 1.0)
                + 1.6 * rough;
            // Its cliffs, nearly sheer, and rock under the water at their
            // foot.
            let up = smoothstep(-13.0, 4.0, inside);
            let cape = (level - 7.0) + (top - (level - 7.0)) * up;
            let k = smoothstep(10.0, 26.0, out);
            if cape > h {
                h += (cape - h) * k;
                forest = forest.max(0.0);
            }
        }
        for i in &self.isles {
            let d = (x - i.at[0]).hypot(z - i.at[1]);
            if d > i.r * 1.7 {
                continue;
            }
            let wander = 0.34 * fbm(x / 120.0, z / 120.0, 4, seed + 43);
            let t = d / i.r + wander;
            // Cliffs round a rounded, wooded top.
            let body = (1.0 - t * t).max(0.0).sqrt();
            let up = smoothstep(1.12, 0.94, t);
            let isle =
                level - 9.0 + up * (9.0 + 0.24 * i.h) + 0.76 * i.h * body * (0.9 + 0.5 * wander);
            if isle > h {
                h = isle;
                forest = forest.max(0.55 * smoothstep(0.25, 0.6, body));
            }
        }
        (h, forest)
    }

    /// The great things along the shore: lighthouses, stacks, the arch,
    /// jetties and boats.
    pub fn place(&self, geo: &RouteGeo, side: f64, level: f64) -> Vec<Wonder> {
        let route = &geo.route;
        let mut out: Vec<Wonder> = Vec::new();
        let mut put = |model: usize, at: [f64; 2], y: f64, rot: f64, size: f64, reach: f32| {
            out.push(Wonder {
                model,
                at: [at[0], y, at[1]],
                rot: rot as f32,
                scale: [size as f32; 2],
                reach: reach * size as f32,
                keep: 0.0,
            });
        };
        let depth = |p: [f64; 2]| level - geo.sample(p[0], p[1]).h;
        for c in &self.capes {
            let u = c.long - LIGHT_IN;
            let p = [c.at[0] + c.dir[0] * u, c.at[1] + c.dir[1] * u];
            // The keepers' house (its -x) on the landward side.
            let rot = c.dir[1].atan2(c.dir[0]);
            put(
                wonders::LIGHTHOUSE,
                p,
                geo.sample(p[0], p[1]).h + 0.4,
                rot,
                1.0,
                30.0,
            );
        }
        // Stacks: companies of them off the points and the capes' ends.
        for (n, c) in self.capes.iter().enumerate() {
            let mut rng = Rng::new(n as i64, 3, route.seed + 611);
            for k in 0..3 {
                let u = c.long + 48.0 + 46.0 * k as f64 + 20.0 * rng.next();
                let v = 44.0 * (rng.next() - 0.5) * (1.0 + 0.4 * k as f64);
                let p = [
                    c.at[0] + c.dir[0] * u + c.dir[1] * v,
                    c.at[1] + c.dir[1] * u - c.dir[0] * v,
                ];
                let (size, turn) = (0.95 - 0.2 * k as f64 + 0.2 * rng.next(), rng.next() * TAU);
                if depth(p) > 1.5 {
                    put(
                        wonders::STACK + (n + k) % wonders::SHAPES,
                        p,
                        level,
                        turn,
                        size,
                        46.0,
                    );
                }
            }
        }
        let span = route.span();
        for k in 0..(span / 430.0) as i64 {
            let mut rng = Rng::new(k, 11, route.seed + 613);
            let d = 430.0 * (k as f64 + rng.next());
            let (pick, off, turn) = (rng.next(), rng.next(), rng.next() * TAU);
            let village = self.by_village(d) > 0.0;
            // (The first is the arch, seen soon after the start.)
            if k == 1 || (pick < 0.12 && !village) {
                let (p, u) = beside(route, d, side, 135.0 + 80.0 * off);
                let near = geo.nearest(p[0], p[1]);
                if near.side == side && near.dist > 95.0 && depth(p) > 1.0 {
                    // Seen through as you come up to it.
                    let rot = u[1].atan2(u[0]) + 0.5 * (rng.next() - 0.5);
                    put(
                        wonders::SEA_ARCH,
                        p,
                        level,
                        rot,
                        0.8 + 0.35 * rng.next(),
                        42.0,
                    );
                }
            } else if pick < 0.5 && !village {
                let n = 1 + (3.0 * rng.next()) as usize;
                for i in 0..n {
                    let (p, _) = beside(
                        route,
                        d + 60.0 * (rng.next() - 0.5) + 24.0 * i as f64,
                        side,
                        95.0 + 150.0 * off + 34.0 * i as f64,
                    );
                    let size = 0.35 + 0.6 * rng.next();
                    let near = geo.nearest(p[0], p[1]);
                    if near.side == side && near.dist > 70.0 && depth(p) > 0.8 {
                        let shape = (rng.next() * 3.0) as usize % wonders::SHAPES;
                        put(
                            wonders::STACK + shape,
                            p,
                            level,
                            turn + i as f64,
                            size,
                            46.0,
                        );
                    }
                }
            }
        }
        // Each village's jetty, and boats moored about it.
        for (n, &d) in self.villages.iter().enumerate() {
            let mut rng = Rng::new(n as i64, 13, route.seed + 617);
            let mid = d + JETTY_AT;
            let edge = (20..200)
                .map(|m| m as f64)
                .find(|&m| depth(beside(route, mid, side, m).0) > 0.2);
            let Some(edge) = edge else { continue };
            let (p, u) = beside(route, mid, side, edge - 5.0);
            let rot = u[0].atan2(-u[1]);
            put(wonders::JETTY, p, level, rot, 1.0, 40.0);
            for k in 0..9 {
                let along = mid + (k as f64 - 4.0) * 17.0 + 6.0 * rng.next();
                let (p, _) = beside(route, along, side, edge + 14.0 + 38.0 * rng.next());
                let clear = (along - mid).abs() > 7.0;
                if clear && depth(p) > 0.7 {
                    let model = wonders::FISHER + usize::from(rng.next() < 0.45);
                    put(model, p, level, rng.next() * TAU, 1.0, 5.0);
                }
            }
        }
        // Boats moored in the coves, and sails out on the water.
        for k in 0..(span / 260.0) as i64 {
            let mut rng = Rng::new(k, 17, route.seed + 619);
            let d = 260.0 * (k as f64 + rng.next());
            let far = 170.0 + 900.0 * rng.next().powf(1.5);
            let (p, _) = beside(route, d, side, far);
            let near = geo.nearest(p[0], p[1]);
            if rng.next() > 0.75 || near.side != side || near.dist < 150.0 {
                continue;
            }
            let (r, _) = sails(p, 0.0).1;
            // Room to sail round in.
            let clear = (0..10).all(|i| {
                let a = i as f64 / 10.0 * TAU;
                let q = [p[0] + a.cos() * r, p[1] + a.sin() * r];
                geo.nearest(q[0], q[1]).dist > 85.0 && depth(q) > 2.5
            });
            if clear {
                let model = wonders::SAIL + usize::from(rng.next() < 0.35);
                put(model, p, level, 0.0, 1.0, 17.0 + r as f32);
            }
        }
        // No boat sails through the rocks.
        let rocks: Vec<[f64; 2]> = out
            .iter()
            .filter(|w| (wonders::STACK..=wonders::SEA_ARCH).contains(&w.model))
            .map(|w| [w.at[0], w.at[2]])
            .collect();
        out.retain(|w| {
            !(wonders::SAIL..=wonders::SAIL + 1).contains(&w.model)
                || rocks.iter().all(|r| {
                    let c = [w.at[0], w.at[2]];
                    let round = sails(c, 0.0).1 .0;
                    let d = (r[0] - c[0]).hypot(r[1] - c[1]);
                    (d - round).abs() > 45.0
                })
        });
        out
    }

    /// Whether (`x`, `z`) is on open ground by a lighthouse.
    pub fn on_a_cape(&self, x: f64, z: f64) -> bool {
        self.capes.iter().any(|c| {
            let u = c.long - LIGHT_IN;
            let p = [c.at[0] + c.dir[0] * u, c.at[1] + c.dir[1] * u];
            (x - p[0]).hypot(z - p[1]) < 24.0
        })
    }
}

/// A boat sailing slowly round about `at`, `time` seconds into the ride:
/// where it is and its heading (as an instance's turn), and the circle it
/// sails (radius, and radians a second).
fn sails(at: [f64; 2], time: f64) -> (([f64; 2], f64), (f64, f64)) {
    let mut rng = Rng::new(at[0] as i64, at[1] as i64, 623);
    let r = 60.0 + 130.0 * rng.next();
    let way = if rng.next() < 0.5 { -1.0 } else { 1.0 };
    let turn = way * (2.2 + 1.6 * rng.next()) / r;
    let a = rng.next() * TAU + turn * time;
    let p = [at[0] + r * a.cos(), at[1] + r * a.sin()];
    // Heading along the circle; +x of the model forward.
    let v = [-way * a.sin(), way * a.cos()];
    ((p, v[1].atan2(v[0])), (r, turn))
}

/// Where `w` is now if it floats (boats ride the swell, and sails move
/// on), and its turn.
pub fn afloat(w: &Wonder, time: f64) -> ([f64; 3], f32) {
    let ph = w.at[0] * 0.37 + w.at[2] * 0.21;
    match w.model {
        m if (wonders::SAIL..wonders::SAIL + 2).contains(&m) => {
            let ((p, rot), _) = sails([w.at[0], w.at[2]], time);
            let y = w.at[1] + 0.14 * (time * 0.8 + ph).sin();
            ([p[0], y, p[1]], rot as f32)
        }
        m if (wonders::FISHER..wonders::FISHER + 2).contains(&m) => {
            let y = w.at[1] + 0.09 * (time * 1.1 + ph).sin();
            (
                [w.at[0], y, w.at[2]],
                w.rot + 0.16 * (time * 0.23 + ph).sin() as f32,
            )
        }
        _ => (w.at, w.rot),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints what stands where on the built-in coast route.
    #[test]
    #[ignore = "prints; run by hand"]
    fn print_coast() {
        let r = crate::route::builtin()
            .into_iter()
            .find(|r| r.id == "island-coast")
            .unwrap();
        let geo = RouteGeo::new(&r);
        let c = &geo.coast;
        println!("villages {:?}, {} isles", c.villages, c.isles.len());
        for w in geo.wonders.iter() {
            let n = geo.nearest(w.at[0], w.at[2]);
            println!(
                "model {} at km {:.2}, {:.0} m off",
                w.model - wonders::OTHERS,
                n.d / 1000.0,
                n.dist
            );
        }
        for b in &c.capes {
            println!(
                "cape {:?} at {:.2}",
                b,
                geo.nearest(b.at[0], b.at[1]).d / 1000.0
            );
        }
    }
}
