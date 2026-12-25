//! The countryside of the farmland and hills scenery: its patchwork of
//! fields, the hedges and hedgerow trees along them, poplar avenues, flocks
//! and herds, and its windmills and villages.

use super::super::countryside;
use super::*;

/// What grows in a field (`farm_field` in `FARM`, the shaders' side of it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Crop {
    Wheat,
    Barley,
    Rapeseed,
    Lavender,
    Green,
    Pasture,
    Hay,
    Stubble,
}

/// A field of the farmland patchwork: some 170 by 115 m, its edges bending
/// with the land, each row of them set off from the next.
pub(super) struct FarmField {
    pub cell: (i64, i64),
    pub crop: Crop,
    /// Metres to its nearest edge.
    pub edge: f64,
    /// The turn (as an instance's) of its rows.
    pub rows: f32,
}

const FIELD: (f64, f64) = (170.0, 115.0);

/// How far the patchwork is bent at `x`, `z` (as `farm_field`).
fn bent(x: f64, z: f64) -> (f64, f64) {
    (
        11.0 * (z * 0.0131).sin() + 6.0 * (z * 0.031).sin(),
        11.0 * (x * 0.0117).sin() + 5.0 * (x * 0.029).sin(),
    )
}

/// Where a place in the patchwork (in fields: across, and row) is.
fn unbent(qx: f64, qy: f64, row: f64) -> (f64, f64) {
    let (u, v) = ((qx - (0.618 * row).rem_euclid(1.0)) * FIELD.0, qy * FIELD.1);
    // The turn undone (it scales by 0.94² + 0.34² too).
    let k = 1.0 / (0.94 * 0.94 + 0.34 * 0.34);
    let (bx, bz) = ((0.94 * u + 0.34 * v) * k, (0.94 * v - 0.34 * u) * k);
    let (mut x, mut z) = (bx, bz);
    for _ in 0..12 {
        let (dx, dz) = bent(x, z);
        (x, z) = (bx - dx, bz - dz);
    }
    (x, z)
}

/// A place in the patchwork: across in fields, along in rows, and its row.
fn patch(x: f64, z: f64) -> (f64, f64, f64) {
    let (dx, dz) = bent(x, z);
    let (x, z) = (x + dx, z + dz);
    let qy = (0.34 * x + 0.94 * z) / FIELD.1;
    let row = qy.floor();
    let qx = (0.94 * x - 0.34 * z) / FIELD.0 + (0.618 * row).rem_euclid(1.0);
    (qx, qy, row)
}

fn crop_of(cell: (i64, i64)) -> Crop {
    match hash12(cell.0 as f32 + 3.7, cell.1 as f32 + 3.7) {
        id if id < 0.24 => Crop::Wheat,
        id if id < 0.34 => Crop::Barley,
        id if id < 0.47 => Crop::Rapeseed,
        id if id < 0.55 => Crop::Lavender,
        id if id < 0.63 => Crop::Green,
        id if id < 0.82 => Crop::Pasture,
        id if id < 0.91 => Crop::Hay,
        _ => Crop::Stubble,
    }
}

impl FarmField {
    pub fn at(x: f64, z: f64) -> FarmField {
        let (qx, qy, row) = patch(x, z);
        let cell = (qx.floor() as i64, row as i64);
        let (fx, fy) = (qx - qx.floor(), qy - row);
        FarmField {
            cell,
            crop: crop_of(cell),
            edge: (fx.min(1.0 - fx) * FIELD.0).min(fy.min(1.0 - fy) * FIELD.1),
            rows: (-0.34f32).atan2(0.94),
        }
    }
}

impl RouteGeo {
    /// Windmills on the rises beside the road, and villages: an inn, an
    /// oast house and a few houses round them. `farm` numbers from a million up, each
    /// building with a level yard of its own.
    pub(super) fn landmarks(&self, (x0, z0, size): (f64, f64, f64), out: &mut Vec<Building>) {
        let route = &self.route;
        let mut id = 1_000_000;
        let taken: Vec<(f64, f64, f64)> = out.iter().map(|b| (b.x, b.z, b.reach)).collect();
        let mut stood: Vec<(f64, f64, f64)> = Vec::new();
        let mut place = |kind, d: f64, lateral: f64, along: f64, scale: f32, tint, reach: f64| {
            id += 1;
            let p = route.at(d);
            let (x, z) = (
                p.x + lateral * p.heading.cos() + along * p.heading.sin(),
                p.z - lateral * p.heading.sin() + along * p.heading.cos(),
            );
            let near = self.nearest(x, z);
            let clear = |list: &[(f64, f64, f64)]| {
                list.iter()
                    .all(|b| (b.0 - x).hypot(b.1 - z) > b.2 + reach + 9.0)
            };
            // Well clear of every road (its level ground too).
            if near.dist < reach + 22.0 || !clear(&taken) || !clear(&stood) {
                return false;
            }
            // The front to the road where it is nearest.
            let q = route.at(near.d);
            let rot = (q.x - x).atan2(-(q.z - z)) as f32;
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for k in 0..9 {
                let a = k as f64 * std::f64::consts::FRAC_PI_4;
                let r = if k == 8 { 0.0 } else { reach * 0.75 };
                // (The land before any levelling, so that the second look,
                // on the levelled land, chooses the same places.)
                let g = self.land(x + a.cos() * r, z + a.sin() * r);
                if g.water || g.forest > 0.5 {
                    return false;
                }
                lo = lo.min(g.h);
                hi = hi.max(g.h);
            }
            if hi - lo > 5.0 {
                return false;
            }
            let h = self.sample(x, z).h;
            stood.push((x, z, reach));
            if x >= x0 && x <= x0 + size && z >= z0 && z <= z0 + size {
                out.push(Building {
                    kind,
                    farm: id,
                    x,
                    z,
                    h: h - 0.1,
                    rot,
                    scale: (scale, scale),
                    tint,
                    reach,
                });
            }
            true
        };
        // Windmills: one about every 4 km, on the highest of a few places.
        let caps = [[0.12, 0.13, 0.15], [0.3, 0.09, 0.05], [0.09, 0.14, 0.1]];
        for k in 0..(route.span() / 4000.0).ceil() as i64 {
            let mut rng = Rng(hash2(k, 1, self.seed + 1201));
            let from = k as f64 * 4000.0 + 700.0;
            let mut spots: Vec<(f64, f64, f64)> = (0..24)
                .map(|_| {
                    let d = from + 1900.0 * rng.next();
                    let side = if rng.next() < 0.5 { -1.0 } else { 1.0 };
                    (d, side * (60.0 + 110.0 * rng.next()))
                })
                .filter(|s| s.0 < route.span())
                .map(|(d, lateral)| {
                    let p = route.at(d);
                    let h = self
                        .land(
                            p.x + lateral * p.heading.cos(),
                            p.z - lateral * p.heading.sin(),
                        )
                        .h;
                    (h - p.ele, d, lateral)
                })
                .collect();
            spots.sort_by(|a, b| b.0.total_cmp(&a.0));
            let cap = caps[(rng.next() * 3.0) as usize % 3];
            let scale = (1.0 + 0.2 * rng.next()) as f32;
            for (_, d, lateral) in spots {
                if place(WINDMILL, d, lateral, 0.0, scale, cap, 6.0) {
                    break;
                }
            }
        }
        // Villages: one about every 5 km, its inn by the road, an oast house
        // behind and its houses along the same side.
        for k in 0..(route.span() / 5000.0).ceil() as i64 {
            let mut rng = Rng(hash2(k, 2, self.seed + 1213));
            for _ in 0..24 {
                let d = k as f64 * 5000.0 + 2600.0 + 2000.0 * (rng.next() - 0.5);
                let side = if rng.next() < 0.5 { -1.0 } else { 1.0 };
                let lateral = side * (36.0 + 16.0 * rng.next());
                if d > route.span()
                    || !place(INN, d, lateral, 0.0, 1.0, roof(INN, rng.next()), 10.5)
                {
                    continue;
                }
                let (off, tone) = (24.0 * (rng.next() - 0.5), rng.next());
                place(
                    OAST_HOUSE,
                    d,
                    lateral + side * 38.0,
                    off,
                    1.0,
                    roof(OAST_HOUSE, tone),
                    9.0,
                );
                for n in 0..11 {
                    let along = (n as f64 - 5.0) * 19.0 + 7.0 * (rng.next() - 0.5);
                    let back = [2.0, 33.0][n % 2] + 8.0 * (rng.next() - 0.5);
                    let kind = match rng.next() {
                        r if r < 0.4 => COTTAGE,
                        r if r < 0.7 => BRICK_HOUSE,
                        _ => STONE_HOUSE,
                    };
                    let tint = roof(kind, rng.next());
                    let scale = (0.92 + 0.14 * rng.next()) as f32;
                    place(kind, d, lateral + side * back, along, scale, tint, 7.8);
                }
                break;
            }
        }
    }

    /// Whether `x`, `z` lies in a field of the farmland (away from its
    /// edges, where the hedges and their trees grow).
    pub(super) fn in_farm_field(
        &self,
        x: f64,
        z: f64,
        smp: &Sample,
        ground: &dyn Fn(f64, f64) -> f64,
    ) -> bool {
        (-0.5..0.24).contains(&smp.forest)
            && smp.dist > 11.0
            && slope(x, z, ground) < 0.33
            && FarmField::at(x, z).edge > 2.5
    }

    /// Hedges along the fields' edges with trees standing in them, poplars
    /// along stretches of road, and the animals in the pastures.
    pub(super) fn farmland(
        &self,
        window: (f64, f64, f64),
        ground: &dyn Fn(f64, f64) -> f64,
        rel: &dyn Fn(f64, f64) -> (f32, f32),
        farms: &[&Building],
        out: &mut [Vec<f32>; KINDS],
        shadows: &mut Vec<f32>,
    ) {
        let (x0, z0, size) = window;
        let inside = |x: f64, z: f64| x >= x0 && x <= x0 + size && z >= z0 && z <= z0 + size;
        let clear =
            |x: f64, z: f64, r: f64| farms.iter().all(|b| (x - b.x).hypot(z - b.z) > b.reach + r);
        // The fields that reach into the window.
        let corners = [
            (x0, z0),
            (x0 + size, z0),
            (x0, z0 + size),
            (x0 + size, z0 + size),
        ]
        .map(|(x, z)| patch(x, z));
        let range = |v: [f64; 4]| {
            let lo = v.iter().copied().fold(f64::MAX, f64::min).floor() as i64 - 1;
            let hi = v.iter().copied().fold(f64::MIN, f64::max).ceil() as i64 + 1;
            lo..=hi
        };
        let rows = range(corners.map(|c| c.1));
        for row in rows {
            for col in range(corners.map(|c| c.0)) {
                let (c, r) = (col as f64, row as f64);
                // Its west edge and its south one: a hedge along most.
                for (e, len) in [(0, FIELD.1), (1, FIELD.0)] {
                    let mut rng = Rng(hash2(col * 2 + e, row, self.seed + 1301));
                    let hedged = rng.next() < 0.62;
                    let gate = 0.15 + 0.7 * rng.next();
                    let n = (len / countryside::HEDGE_PIECE).round() as usize;
                    let at = |i: f64| {
                        let t = i / n as f64;
                        if e == 0 {
                            unbent(c, r + t, r)
                        } else {
                            unbent(c + t, r, r)
                        }
                    };
                    for i in 0..n {
                        let (pick, tone, tall, own) =
                            (rng.next(), rng.next(), rng.next(), rng.next());
                        let mid = i as f64 + 0.5;
                        let (x, z) = at(mid);
                        if !inside(x, z) {
                            continue;
                        }
                        let smp = self.sample(x, z);
                        if smp.water
                            || smp.dist < 12.0
                            || smp.forest > 0.3
                            || !clear(x, z, 4.0)
                            || slope(x, z, ground) > 0.6
                        {
                            continue;
                        }
                        let (rx, rz) = rel(x, z);
                        if pick < if hedged { 0.085 } else { 0.03 }
                            && smp.dist > 13.0
                            && !self.hides(x, z)
                        {
                            let kind = match own {
                                k if k < 0.55 => OAK,
                                k if k < 0.8 => BROADLEAF,
                                _ => MAPLE,
                            };
                            let height = 8.0 + 6.0 * tall;
                            let width = height * if kind == OAK { 1.15 } else { 0.95 };
                            plant_tinted(
                                out,
                                shadows,
                                kind,
                                (rx, rz),
                                ground,
                                (x, z),
                                height,
                                width,
                                tone,
                                leaf_tint(tone as f32, own as f32),
                            );
                        }
                        // Hedges are too small to see far from the road.
                        let gateway = (mid / n as f64 - gate).abs() * len < 3.4;
                        if !hedged || gateway || smp.dist > 430.0 {
                            continue;
                        }
                        let (a, b) = (at(mid - 0.5), at(mid + 0.5));
                        let turn = (b.1 - a.1).atan2(b.0 - a.0) as f32
                            + if i % 2 == 0 {
                                std::f32::consts::PI
                            } else {
                                0.0
                            };
                        let t = 0.85 + 0.3 * tone as f32;
                        out[HEDGE].extend_from_slice(&[
                            rx,
                            lowest(ground, x, z, HEDGE_FOOT) as f32 - 0.1,
                            rz,
                            turn,
                            1.0,
                            0.8 + 0.4 * tall as f32,
                            t * 1.08,
                            t,
                            t * 0.85,
                        ]);
                    }
                }
                self.flock((col, row), ground, rel, &inside, &clear, out, shadows);
            }
        }
        self.poplars(ground, rel, &inside, &clear, out, shadows);
    }

    /// The sheep or cows in the field `cell`, if it is a pasture.
    #[allow(clippy::too_many_arguments)]
    fn flock(
        &self,
        cell: (i64, i64),
        ground: &dyn Fn(f64, f64) -> f64,
        rel: &dyn Fn(f64, f64) -> (f32, f32),
        inside: &dyn Fn(f64, f64) -> bool,
        clear: &dyn Fn(f64, f64, f64) -> bool,
        out: &mut [Vec<f32>; KINDS],
        shadows: &mut Vec<f32>,
    ) {
        if crop_of(cell) != Crop::Pasture {
            return;
        }
        let mut rng = Rng(hash2(cell.0, cell.1, self.seed + 1327));
        let (kind, n) = match rng.next() {
            r if r < 0.58 => (SHEEP, 12 + (14.0 * rng.next()) as usize),
            r if r < 0.92 => (COW, 6 + (7.0 * rng.next()) as usize),
            _ => return,
        };
        // Brown herds and black ones.
        let coat = if rng.next() < 0.5 {
            [0.03, 0.028, 0.027]
        } else {
            [0.17, 0.065, 0.025]
        };
        let (cx, cy) = (0.25 + 0.5 * rng.next(), 0.25 + 0.5 * rng.next());
        for _ in 0..n {
            // Gathered about one place, a few straying.
            let near = 0.15 + 0.3 * rng.next();
            let (dx, dy) = (
                (rng.next() - 0.5) * near * 1.6,
                (rng.next() - 0.5) * near * 2.0,
            );
            let (turn, grey) = (rng.next(), rng.next());
            let row = cell.1 as f64;
            let (x, z) = unbent(cell.0 as f64 + cx + dx, row + cy + dy, row);
            if !inside(x, z) || !clear(x, z, 5.0) {
                continue;
            }
            let smp = self.sample(x, z);
            if smp.dist > 300.0
                || smp.dist < 14.0
                || !self.in_farm_field(x, z, &smp, ground)
                || FarmField::at(x, z).edge < 5.0
            {
                continue;
            }
            let (rx, rz) = rel(x, z);
            let size = (0.9 + 0.2 * grey) as f32;
            let tint = if kind == SHEEP {
                [0.85 + 0.25 * grey as f32; 3]
            } else {
                coat
            };
            let h = lowest(ground, x, z, ANIMAL_FOOT) as f32;
            out[kind].extend_from_slice(&[
                rx,
                h,
                rz,
                (turn * std::f64::consts::TAU) as f32,
                size,
                size,
                tint[0],
                tint[1],
                tint[2],
            ]);
            let wide = if kind == SHEEP { 0.5 } else { 0.9 };
            shadows.extend_from_slice(&[rx, ground(x, z) as f32 + 0.08, rz, wide]);
        }
    }

    /// Avenues of poplars: evenly spaced along stretches of road, on one
    /// side or both. The same trees from every window (every choice is
    /// made along the whole road).
    fn poplars(
        &self,
        ground: &dyn Fn(f64, f64) -> f64,
        rel: &dyn Fn(f64, f64) -> (f32, f32),
        inside: &dyn Fn(f64, f64) -> bool,
        clear: &dyn Fn(f64, f64, f64) -> bool,
        out: &mut [Vec<f32>; KINDS],
        shadows: &mut Vec<f32>,
    ) {
        let route = &self.route;
        let mut rng = Rng(hash2(0, 0, self.seed + 1361));
        let mut d = 150.0 + 500.0 * rng.next();
        while d < route.span() {
            let trees = 7 + (12.0 * rng.next()) as usize;
            let (both, side) = (rng.next() < 0.5, if rng.next() < 0.5 { -1.0 } else { 1.0 });
            for _ in 0..trees {
                for s in [side, -side] {
                    let (tall, tone, turn, off) = (rng.next(), rng.next(), rng.next(), rng.next());
                    let (shift, age, full) = (rng.next(), rng.next(), rng.next());
                    // Some are gone from the row.
                    if (s != side && !both) || age > 0.9 {
                        continue;
                    }
                    let p = route.at(d + 3.4 * (shift - 0.5));
                    let lateral = s * (11.4 + 1.1 * off);
                    let (x, z) = (
                        p.x + lateral * p.heading.cos(),
                        p.z - lateral * p.heading.sin(),
                    );
                    if !inside(x, z) || !clear(x, z, 3.0) {
                        continue;
                    }
                    let smp = self.sample(x, z);
                    if smp.water
                        || smp.dist < 10.5
                        || smp.forest > 0.3
                        || slope(x, z, ground) > 0.6
                        || self.hides(x, z)
                    {
                        continue;
                    }
                    // Mostly grown, no two alike; here and there one planted
                    // since, or an old one the wind has broken.
                    let old = (0.62..0.8).contains(&age);
                    let height = if age < 0.12 {
                        6.5 + 3.5 * tall
                    } else {
                        11.5 + 7.0 * tall
                    };
                    plant_tinted(
                        out,
                        shadows,
                        if old { OLD_POPLAR } else { POPLAR },
                        rel(x, z),
                        ground,
                        (x, z),
                        height,
                        (2.2 + height * 0.16) * (0.82 + 0.42 * full),
                        turn,
                        leaf_tint(1.3 * tone as f32 - 0.2, 0.75 * off as f32),
                    );
                }
                d += 11.0;
            }
            d += 700.0 + 900.0 * rng.next();
        }
    }
}

/// The colour of a building's roof, by its kind: thatch, slate or clay tiles.
/// `pick` (0 to 1) chooses among them.
pub(super) fn roof(kind: usize, pick: f64) -> [f32; 3] {
    let of = match kind {
        COTTAGE => [[0.4, 0.31, 0.18], [0.3, 0.25, 0.175], [0.46, 0.34, 0.17]],
        STONE_HOUSE => [
            [0.17, 0.175, 0.185],
            [0.2, 0.185, 0.165],
            [0.26, 0.215, 0.16],
        ],
        BRICK_HOUSE => [[0.16, 0.17, 0.19], [0.38, 0.145, 0.08], [0.33, 0.13, 0.085]],
        _ => [[0.4, 0.155, 0.08], [0.33, 0.125, 0.075], [0.45, 0.2, 0.105]],
    };
    of[(pick * 3.0) as usize % 3]
}

/// How steeply the ground as drawn slopes at `x`, `z`.
fn slope(x: f64, z: f64, ground: &dyn Fn(f64, f64) -> f64) -> f64 {
    let e = 2.0;
    (ground(x + e, z) - ground(x - e, z)).hypot(ground(x, z + e) - ground(x, z - e)) / (2.0 * e)
}

/// The tint of a tree's leaves in the midsummer sun: each its own shade,
/// some yellower.
pub(super) fn leaf_tint(tone: f32, warm: f32) -> [f32; 3] {
    let t = 0.95 + 0.4 * tone;
    let w = warm * warm;
    [
        t * (1.05 + 0.4 * w),
        t * (1.02 + 0.1 * w),
        t * (0.8 - 0.2 * w),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_in_the_patchwork_is_found_again() {
        for (x, z) in [(12.0, 80.0), (-3100.5, 220.0), (5400.0, -7100.0)] {
            let (qx, qy, row) = patch(x, z);
            let (a, b) = unbent(qx, qy, row);
            assert!((a - x).hypot(b - z) < 0.01, "{x}, {z}: {a}, {b}");
        }
    }

    #[test]
    fn fields_grow_every_crop() {
        let mut seen = std::collections::HashSet::new();
        for i in 0..20 {
            for j in 0..20 {
                seen.insert(format!("{:?}", crop_of((i, j))));
            }
        }
        assert_eq!(seen.len(), 8);
    }

    #[test]
    fn the_countryside_has_its_landmarks_and_animals() {
        let r = &crate::route::builtin()[0];
        let g = RouteGeo::new(r);
        for b in g
            .farms
            .iter()
            .filter(|b| [WINDMILL, INN, OAST_HOUSE].contains(&b.kind))
        {
            let near = g.nearest(b.x, b.z);
            println!(
                "kind {} at {:.0} m, {:.0} m off",
                b.kind,
                near.d,
                near.side * near.dist
            );
        }
        for (kind, least) in [(WINDMILL, 2), (INN, 1), (OAST_HOUSE, 1)] {
            let n = g.farms.iter().filter(|b| b.kind == kind).count();
            assert!(n >= least, "{n} of kind {kind}");
        }
        let mut n = [0; KINDS];
        for at in [1000.0, 3000.0, 5000.0, 7000.0, 9000.0, 11000.0] {
            let p = r.at(at);
            let w = g.build_window(p.x, p.z, WINDOW_SIZE, WINDOW_VERTS);
            for (n, list) in n.iter_mut().zip(&w.instances) {
                *n += list.len() / INSTANCE_STRIDE;
            }
        }
        for kind in [HEDGE, POPLAR, SHEEP, COW] {
            assert!(n[kind] > 20, "{} of kind {kind}", n[kind]);
        }
    }
}
