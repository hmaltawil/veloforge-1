//! The Mountains scenery's own models, in metres like the farm buildings
//! (a building's front, +z, faces the road): the chalet, the log
//! farmhouse, the stone house, the painted house and the hay hut, the cows
//! on the pastures; and the larch, unit height.

use super::buildings::{Side, Stuff, FOUNDATION};
use super::math::*;
use super::mesh::{
    hued, rnd, tinted, Mesh, MAT_BOARDS, MAT_GLOSS, MAT_LEAF, MAT_LOGS, MAT_MATT, MAT_PLASTER,
    MAT_RUBBLE, MAT_SHINGLES, MAT_TILES,
};

/// Spruce boards weathered by the sun, and in the shade of the eaves.
const BOARDS: V3 = [0.2, 0.105, 0.052];
const OLD_LOGS: V3 = [0.125, 0.085, 0.058];
const LIMEWASH: V3 = [0.7, 0.68, 0.63];
const RUBBLE: V3 = [0.3, 0.29, 0.27];
const FIELDSTONE: V3 = [0.29, 0.265, 0.235];
const OCHRE: V3 = [0.62, 0.4, 0.17];
const WHITE_TRIM: V3 = [0.72, 0.69, 0.62];
const LARCH_BARK: V3 = [0.13, 0.085, 0.06];
/// Needles turning in early autumn; each tree's tint takes it from green
/// gold to deep gold.
const LARCH_GOLD: V3 = [0.31, 0.17, 0.03];

/// A model built with its gable to the east (+x), turned so the gable
/// faces front (+z).
pub(super) fn gable_to_front(m: &mut Mesh) {
    for v in m.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        for at in [0, 3] {
            let (x, z) = (v[at], v[at + 2]);
            v[at] = -z;
            v[at + 2] = x;
        }
    }
}

/// A larch: a straight trunk and thin, drooping sprays in open tiers, so
/// the light comes through; golden in autumn, when no other conifer is.
pub fn larch() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.036),
            ([0.0, 0.05, 0.0], 0.025),
            ([0.006, 0.4, 0.003], 0.017),
            ([0.0, 0.85, 0.0], 0.006),
        ],
        6,
        |_, side| scale(LARCH_BARK, if side % 2 == 0 { 1.15 } else { 0.85 }),
    );
    m.mat = MAT_LEAF;
    let tiers = 17;
    for k in 0..tiers {
        let t = k as f32 / (tiers - 1) as f32;
        let q = |n: u32| rnd(211, k as u32, n);
        let y0 = 0.17 + 0.73 * t + 0.02 * (q(1) - 0.5);
        let r = (0.27 * (1.0 - t).powf(0.75) + 0.035) * (0.78 + 0.36 * q(2));
        let y1 = if k + 1 == tiers { 1.0 } else { y0 + 0.125 };
        let a = q(6) * std::f32::consts::TAU;
        let off = 0.018 * (1.0 - t);
        // Greener low down and inside, where the needles turn last.
        let col = hued(LARCH_GOLD, 0.7 * (q(3) - 0.7) + 0.3 * t, 0.72 + 0.5 * q(5));
        m.whorl(
            y0,
            y1,
            r,
            10,
            tinted(col),
            220 + k as u32,
            k as f32 * 2.399_963,
            [a.cos() * off, a.sin() * off],
        );
    }
    // Light comes down through the thin needles: the undersides of its
    // sprays glow where a spruce's are dark.
    for v in m.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        if v[9] == MAT_LEAF && v[4] < -0.9 {
            for c in &mut v[6..9] {
                *c *= 2.0;
            }
        }
    }
    m
}

impl Mesh {
    /// The same as [`Mesh::block`], of material `mat`.
    #[allow(clippy::too_many_arguments)]
    fn block_of(
        &mut self,
        mat: f32,
        side: Side,
        (u0, u1): (f32, f32),
        (v0, v1): (f32, f32),
        (d0, d1): (f32, f32),
        col: V3,
    ) {
        self.mat = mat;
        self.block(side, u0, u1, v0, v1, d0, d1, col);
        self.mat = MAT_MATT;
    }

    /// The ends of the beams that carry the roof, showing under it at both
    /// gables: one along each eave, one halfway up each side, one at the
    /// ridge, on brackets.
    fn beams(&mut self, len: f32, dep: f32, wall: f32, ridge: f32, over: f32, col: V3) {
        let (hx, hz) = (len / 2.0, dep / 2.0);
        for side in [Side::East, Side::West] {
            for f in [-0.96f32, -0.5, 0.0, 0.5, 0.96] {
                let u = f * hz;
                let v = wall + (ridge - wall) * (1.0 - f.abs()) - 0.05;
                let d = (hx - 0.1, hx + over - 0.12);
                self.block_of(MAT_MATT, side, (u - 0.11, u + 0.11), (v - 0.24, v), d, col);
                let d = (hx - 0.1, hx + over * 0.55);
                let dark = scale(col, 0.8);
                self.block_of(
                    MAT_MATT,
                    side,
                    (u - 0.08, u + 0.08),
                    (v - 0.44, v - 0.24),
                    d,
                    dark,
                );
            }
        }
    }

    /// A balcony along a wall `d` out, from `u0` to `u1`, its floor at
    /// `floor`: posts, a railing of upright boards and, if `flowers`, a
    /// trough of red and pink geraniums all along it.
    fn balcony(
        &mut self,
        side: Side,
        (u0, u1): (f32, f32),
        floor: f32,
        d: f32,
        wood: V3,
        flowers: bool,
    ) {
        let (b0, b1) = (d, d + 1.15);
        let base = scale(wood, 0.7);
        self.block(side, u0, u1, floor - 0.12, floor + 0.04, b0, b1, base);
        let posts = ((u1 - u0) / 2.6).ceil() as usize;
        for k in 0..=posts {
            let u = u0 + 0.07 + (u1 - u0 - 0.14) * k as f32 / posts as f32;
            self.block(
                side,
                u - 0.07,
                u + 0.07,
                floor,
                floor + 1.0,
                b1 - 0.14,
                b1,
                wood,
            );
            // The bracket under it, back to the wall.
            self.block(
                side,
                u - 0.07,
                u + 0.07,
                floor - 0.3,
                floor - 0.12,
                b0,
                b1 - 0.35,
                base,
            );
        }
        self.block(
            side,
            u0,
            u1,
            floor + 0.93,
            floor + 1.02,
            b1 - 0.13,
            b1 + 0.02,
            wood,
        );
        let boards = ((u1 - u0 - 0.2) / 0.27) as u32;
        for k in 0..boards {
            let u = u0 + 0.2 + 0.27 * k as f32;
            let tone = scale(wood, 1.0 + 0.45 * rnd(19, k, 0));
            for (v, w) in [(b1 - 0.02, 0.1), (b1 - 0.06, -0.1)] {
                self.panel(side, u - w, u + w, floor + 0.1, floor + 0.9, v, tone);
            }
        }
        if !flowers {
            return;
        }
        let trough = scale(wood, 0.8);
        self.block(
            side,
            u0,
            u1,
            floor + 0.72,
            floor + 0.96,
            b1 + 0.02,
            b1 + 0.26,
            trough,
        );
        let blooms = ((u1 - u0) / 0.3) as usize;
        for k in 0..blooms {
            let u = u0 + 0.17 + k as f32 * (u1 - u0 - 0.34) / (blooms - 1) as f32;
            let q = |n: u32| rnd(17, k as u32, n);
            let leaf = [0.05, 0.15, 0.035];
            self.block(
                side,
                u - 0.14,
                u + 0.14,
                floor + 0.9,
                floor + 1.06,
                b1,
                b1 + 0.3,
                leaf,
            );
            let red = if q(1) < 0.7 {
                [0.72, 0.035, 0.03]
            } else {
                [0.8, 0.22, 0.36]
            };
            let (h, s) = (0.1 + 0.14 * q(2), 0.09 + 0.05 * q(3));
            self.block(
                side,
                u - s,
                u + s,
                floor + 1.0,
                floor + 1.06 + h,
                b1 + 0.06,
                b1 + 0.34,
                red,
            );
            // Some hang down over the trough.
            if q(4) < 0.6 {
                self.block(
                    side,
                    u - 0.08,
                    u + 0.08,
                    floor + 0.66,
                    floor + 0.86,
                    b1 + 0.24,
                    b1 + 0.34,
                    red,
                );
            }
        }
    }

    /// Firewood stacked against a wall `d` out, from `u0` to `u1`: the cut
    /// ends of split logs, dark between them.
    fn firewood(&mut self, side: Side, u0: f32, u1: f32, d: f32) {
        let bark = [0.075, 0.05, 0.035];
        self.block(side, u0, u1, 0.0, 1.12, d + 0.04, d + 0.46, bark);
        let (out, axis) = match side {
            Side::Front => (1.0f32, [0.0, 0.0, 1.0]),
            _ => (-1.0, [0.0, 0.0, -1.0]),
        };
        let r = 0.105;
        for row in 0..6u32 {
            let shift = if row % 2 == 0 { 0.0 } else { r };
            for k in 0..((u1 - u0 - shift) / (2.0 * r)) as u32 {
                let q = |n: u32| rnd(29 + n, k, row);
                let u = u0 + shift + r * (2 * k + 1) as f32;
                let y = 0.1 + 0.178 * row as f32;
                let cut = scale([0.36, 0.235, 0.125], 0.6 + 0.65 * q(0));
                let at = [u * out, y, (d + 0.475 + 0.05 * q(1)) * out];
                self.disc(at, r * (0.8 + 0.2 * q(2)), axis, 7, cut);
            }
        }
    }

    /// Stones along both edges of a roof to hold its shingles down.
    fn roof_stones(&mut self, len: f32, dep: f32, wall: f32, ridge: f32) {
        let (hx, hz) = (len / 2.0, dep / 2.0);
        for k in 0..12u32 {
            let q = |n: u32| rnd(43, k, n);
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let x = -hx - 0.4 + (k / 2) as f32 * (len + 0.8) / 5.0;
            let across = hz * 0.8;
            let top = wall + (ridge - wall) * (1.0 - across / hz) + 0.24;
            let r = 0.13 + 0.07 * q(1);
            self.boulder([x, top, s * across], [r, r * 0.7, r], 3, 5, RUBBLE, 60 + k);
        }
    }

    /// A painted surround behind a window or door `w` wide from `v0` to
    /// `v1`: a border, and a pointed crown over it.
    #[allow(clippy::too_many_arguments)]
    fn surround(&mut self, side: Side, u: f32, w: f32, v0: f32, v1: f32, d: f32, col: V3) {
        let h = w / 2.0 + 0.22;
        self.block(
            side,
            u - h,
            u + h,
            v0 - 0.24,
            v1 + 0.22,
            d - 0.02,
            d + 0.02,
            col,
        );
        let steps = 4;
        for k in 0..steps {
            let f = k as f32 / steps as f32;
            let (hw, v) = (h * (1.0 - f) * 0.9, v1 + 0.22 + 0.09 * k as f32);
            self.block(side, u - hw, u + hw, v, v + 0.09, d - 0.02, d + 0.02, col);
        }
    }
}

/// A chalet: a limewashed ground floor with weathered boards above, a low,
/// broad roof far out over the walls, and across the gable a balcony full
/// of geraniums. The roof takes the tint.
pub fn chalet() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (11.5, 10.4, 5.1, 7.7, 1.35);
    let floor = 2.75;
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_SHINGLES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, BOARDS, 0.4, &stuff);
    m.beams(len, dep, wall, ridge, over, scale(BOARDS, 0.75));
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let d = hx + 0.1;
    m.mat = MAT_PLASTER;
    m.cuboid([-d, 0.55, -hz - 0.1], [d, floor, hz + 0.1], LIMEWASH);
    // Bare stone at its foot, and up its corners.
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [-d - 0.05, -FOUNDATION, -hz - 0.15],
        [d + 0.05, 0.55, hz + 0.15],
        FIELDSTONE,
    );
    for (x, z) in [(d, hz), (d, -hz), (-d, hz), (-d, -hz)] {
        let z = z + 0.1 * z.signum();
        for k in 0..6 {
            let (w, l) = if k % 2 == 0 { (0.5, 0.3) } else { (0.3, 0.5) };
            let y = 0.55 + 0.36 * k as f32;
            let (x0, z0) = (x - x.signum() * w, z - z.signum() * l);
            let (x1, z1) = (x + x.signum() * 0.03, z + z.signum() * 0.03);
            let tone = scale(FIELDSTONE, 0.95 + 0.4 * rnd(31, k, (x > 0.0) as u32));
            m.cuboid(
                [x0.min(x1), y, z0.min(z1)],
                [x0.max(x1), y + 0.33, z0.max(z1)],
                tone,
            );
        }
    }
    m.mat = MAT_MATT;
    // The beam the boards stand on.
    m.cuboid(
        [-d - 0.03, floor - 0.02, -hz - 0.13],
        [d + 0.03, floor + 0.16, hz + 0.13],
        scale(BOARDS, 0.6),
    );
    let shutters = Some([0.07, 0.2, 0.1]);
    // The gable to the road: door and windows below, a glazed row on to
    // the balcony, one more window under the ridge.
    m.door(Side::East, 0.0, 1.15, 2.15, d, scale(BOARDS, 0.8), false);
    for (k, u) in [-3.2f32, 3.2].into_iter().enumerate() {
        m.window(Side::East, u, 1.05, 1.0, 2.15, d, k == 0, shutters);
        m.flower_box(Side::East, u, 1.05, 0.86, d + 0.1, 3 * k as u32);
    }
    for (k, u) in [-3.1f32, 0.0, 3.1].into_iter().enumerate() {
        m.window(Side::East, u, 1.0, 3.25, 4.55, hx, k != 1, shutters);
    }
    m.window(Side::East, 0.0, 0.8, 5.75, 6.6, hx, true, None);
    let w = hz - 0.25;
    m.balcony(Side::East, (-w, w), floor, hx, BOARDS, true);
    // The long sides and the back.
    for side in [Side::Front, Side::Back] {
        for (k, u) in [-3.6f32, 0.0, 3.6].into_iter().enumerate() {
            m.window(side, u, 0.95, 1.0, 2.1, hz + 0.1, k == 1, shutters);
            m.window(side, u, 0.95, 3.3, 4.3, hz, k == 2, shutters);
        }
    }
    m.window(Side::West, 0.0, 1.0, 3.3, 4.4, hx, false, shutters);
    m.firewood(Side::Front, -hx + 0.3, -hx + 1.9, hz + 0.12);
    m.bench(Side::East, 1.75, d);
    m.lamp(Side::East, -0.95, 2.2, d);
    m.chimney(-1.6, 1.7, 5.4, 8.2);
    gable_to_front(&mut m);
    m
}

/// A log farmhouse: rubble below, great round logs above, crossed at the
/// corners, a gallery under the eaves along the road and boarded gables over
/// the hay. Its long side faces the road; the roof takes the tint.
pub fn log_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (13.0, 8.8, 5.15, 7.9, 1.2);
    let floor = 2.45;
    let logs = [0.2, 0.115, 0.06];
    let stuff = Stuff {
        walls: MAT_LOGS,
        roof: MAT_SHINGLES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, logs, floor, &stuff);
    m.beams(len, dep, wall, ridge, over, scale(logs, 0.7));
    m.roof_stones(len, dep, wall, ridge);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    // The logs' ends, crossed at the corners.
    for k in 0..9 {
        let y = floor + 0.02 + 0.3 * k as f32;
        let tone = scale(logs, 0.8 + 0.5 * rnd(37, k, 1));
        for (x, z) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let (a, b) = if k % 2 == 0 {
                (
                    [x * (hx - 0.05), z * hz],
                    [x * (hx + 0.26), z * (hz - 0.24)],
                )
            } else {
                (
                    [x * hx, z * (hz - 0.05)],
                    [x * (hx - 0.24), z * (hz + 0.26)],
                )
            };
            m.cuboid(
                [a[0].min(b[0]), y, a[1].min(b[1])],
                [a[0].max(b[0]), y + 0.25, a[1].max(b[1])],
                tone,
            );
        }
    }
    // The gables, boarded, over a beam, each with a loft door.
    for side in [Side::East, Side::West] {
        let d = hx + 0.05;
        m.mat = MAT_BOARDS;
        let n = 8;
        for k in 0..n {
            let at = |k: usize| -hz + dep * k as f32 / n as f32;
            let top = |u: f32| wall + (ridge - wall) * (1.0 - u.abs() / hz);
            let (a, b) = (at(k), at(k + 1));
            let p = |u: f32, v: f32| match side {
                Side::East => [d, v, -u],
                _ => [-d, v, u],
            };
            m.quad(
                p(a, wall),
                p(b, wall),
                p(b, top(b)),
                p(a, top(a)),
                scale(BOARDS, 0.85),
            );
        }
        m.mat = MAT_MATT;
        let beam = scale(logs, 0.6);
        m.block(side, -hz, hz, wall - 0.12, wall + 0.1, hx, hx + 0.12, beam);
        m.panel(side, -0.6, 0.6, wall + 0.3, wall + 1.75, d + 0.04, beam);
        for u in [-0.3f32, 0.3] {
            let v = (wall + 0.36, wall + 1.69);
            m.panel(
                side,
                u - 0.26,
                u + 0.26,
                v.0,
                v.1,
                d + 0.08,
                scale(logs, 1.3),
            );
        }
        for (k, u) in [-2.3f32, 2.3].into_iter().enumerate() {
            m.window(side, u, 0.9, 3.35, 4.4, hx, k == 0, Some([0.3, 0.05, 0.04]));
            m.window(side, u, 0.7, 1.05, 1.75, hx + 0.06, k == 1, None);
        }
    }
    let red = Some([0.3, 0.05, 0.04]);
    let d = hz + 0.06;
    // The front: the stable's wide door and the house's, small windows in
    // the stone; above, windows on to the gallery.
    m.door(Side::Front, 1.0, 1.1, 2.05, d, scale(logs, 0.9), false);
    m.panel(
        Side::Front,
        -5.3,
        -2.9,
        0.0,
        2.1,
        d + 0.04,
        scale(logs, 0.5),
    );
    m.mat = MAT_BOARDS;
    for (a, b) in [(-5.2, -4.13), (-4.07, -3.0)] {
        m.panel(Side::Front, a, b, 0.05, 2.02, d + 0.08, scale(BOARDS, 1.1));
    }
    m.mat = MAT_MATT;
    for u in [-1.2f32, 3.3, 5.1] {
        m.window(Side::Front, u, 0.8, 1.1, 1.85, d, u > 4.0, None);
    }
    for (k, u) in [-4.6f32, -1.6, 1.6, 4.6].into_iter().enumerate() {
        m.window(Side::Front, u, 0.95, 3.3, 4.45, hz, k % 2 == 1, red);
        m.window(Side::Back, u, 0.95, 3.3, 4.45, hz, k == 2, red);
    }
    m.balcony(
        Side::Front,
        (-hx + 0.3, hx - 0.3),
        floor + 0.1,
        hz,
        logs,
        true,
    );
    // Posts from the gallery's rail up to the eaves.
    for k in 0..6 {
        let u = -hx + 0.37 + (len - 0.74) * k as f32 / 5.0;
        let v = (floor + 1.0, wall - 0.35);
        m.block(
            Side::Front,
            u - 0.07,
            u + 0.07,
            v.0,
            v.1,
            hz + 1.01,
            hz + 1.15,
            logs,
        );
    }
    m.bench(Side::Front, 2.45, d);
    m.lamp(Side::Front, 0.1, 2.05, d);
    m.firewood(Side::Back, -3.5, 1.5, d);
    m.chimney(2.6, -1.2, 6.0, 8.7);
    m
}

/// A stone house: rubble walls from the ground to a steep slate roof, small
/// blue-shuttered windows under timber lintels, and a boarded lean-to. Its
/// long side faces the road; the roof takes the tint.
pub fn stone_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (9.6, 7.2, 4.7, 8.2, 0.5);
    let stuff = Stuff {
        walls: MAT_RUBBLE,
        roof: MAT_SHINGLES,
        footing: (scale(FIELDSTONE, 0.85), MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, FIELDSTONE, 0.35, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let blue = Some([0.09, 0.19, 0.3]);
    let oak = [0.17, 0.115, 0.075];
    let hole = |m: &mut Mesh, side: Side, u: f32, w: f32, v0: f32, v1: f32, d: f32, lit: bool| {
        m.block(
            side,
            u - w,
            u + w,
            v1 + 0.1,
            v1 + 0.34,
            d - 0.05,
            d + 0.1,
            oak,
        );
        m.window(side, u, w, v0, v1, d, lit, blue);
    };
    for (k, u) in [-3.1f32, 3.1].into_iter().enumerate() {
        hole(&mut m, Side::Front, u, 0.95, 0.95, 2.1, hz, k == 0);
        m.flower_box(Side::Front, u, 0.95, 0.82, hz + 0.1, 2 + k as u32);
        hole(&mut m, Side::Back, u, 0.85, 1.0, 2.0, hz, k == 1);
    }
    for (k, u) in [-3.1f32, 0.0, 3.1].into_iter().enumerate() {
        hole(&mut m, Side::Front, u, 0.85, 3.05, 4.05, hz, k == 1);
        hole(&mut m, Side::Back, u, 0.85, 3.05, 4.05, hz, k == 0);
    }
    for side in [Side::East, Side::West] {
        hole(&mut m, side, 0.0, 0.75, 5.35, 6.25, hx, side == Side::East);
    }
    hole(&mut m, Side::East, 1.6, 0.85, 1.0, 2.05, hx, false);
    m.door(Side::Front, 0.0, 1.1, 2.15, hz, [0.09, 0.19, 0.3], true);
    // A lean-to of boards at the west end, wood stacked under its eaves.
    let x0 = -hx;
    m.mat = MAT_RUBBLE;
    m.cuboid([x0 - 2.7, -FOUNDATION, -2.6], [x0, 0.35, 2.2], FIELDSTONE);
    m.mat = MAT_BOARDS;
    m.cuboid([x0 - 2.6, 0.35, -2.5], [x0, 2.3, 2.1], BOARDS);
    for (z, s) in [(2.1f32, 1.0f32), (-2.5, -1.0)] {
        let (a, b, c) = ([x0 - 2.6, 2.3, z], [x0, 2.3, z], [x0, 3.25, z]);
        if s > 0.0 {
            m.tri(a, b, c, BOARDS);
        } else {
            m.tri(a, c, b, BOARDS);
        }
    }
    let lean = tinted([1.0, 1.0, 1.0]);
    let p = |out: bool, front: bool, dy: f32| {
        [
            if out { x0 - 3.0 } else { x0 },
            if out { 2.25 } else { 3.36 } + dy,
            if front { 2.5 } else { -2.9 },
        ]
    };
    m.mat = MAT_SHINGLES;
    m.quad(
        p(true, true, 0.12),
        p(false, true, 0.12),
        p(false, false, 0.12),
        p(true, false, 0.12),
        lean,
    );
    m.mat = MAT_MATT;
    m.quad(
        p(true, true, 0.0),
        p(true, false, 0.0),
        p(false, false, 0.0),
        p(false, true, 0.0),
        scale(lean, 0.4),
    );
    m.quad(
        p(true, true, 0.0),
        p(false, true, 0.0),
        p(false, true, 0.12),
        p(true, true, 0.12),
        oak,
    );
    m.quad(
        p(true, false, 0.0),
        p(true, true, 0.0),
        p(true, true, 0.12),
        p(true, false, 0.12),
        oak,
    );
    m.firewood(Side::Front, -hx - 2.4, -hx - 0.3, 2.1);
    m.bench(Side::Front, 1.75, hz);
    m.lamp(Side::Front, -0.95, 2.1, hz);
    // Its chimney is stone too, at the gable.
    m.mat = MAT_RUBBLE;
    m.cuboid([hx - 0.95, 6.0, -0.5], [hx - 0.05, 9.2, 0.5], FIELDSTONE);
    m.mat = MAT_MATT;
    m.cuboid([hx - 1.05, 9.2, -0.6], [hx + 0.05, 9.34, 0.6], RUBBLE);
    m.smoke([hx - 0.5, 9.5, 0.0]);
    m
}

/// A painted house: three storeys of ochre plaster, white surrounds painted
/// round its windows, a bay on the corner, a clay-tiled roof with its gable
/// to the road. The roof takes the tint.
pub fn painted_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (10.4, 9.0, 6.7, 9.7, 0.95);
    let stuff = Stuff {
        walls: MAT_PLASTER,
        roof: MAT_TILES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, OCHRE, 0.7, &stuff);
    let oak = [0.15, 0.085, 0.045];
    m.beams(len, dep, wall, ridge, over, oak);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let shutters = Some([0.2, 0.07, 0.035]);
    // White corners, and a band between the storeys.
    for side in [Side::Front, Side::Back, Side::East, Side::West] {
        let (half, d) = match side {
            Side::Front | Side::Back => (hx, hz),
            _ => (hz, hx),
        };
        let mat = MAT_PLASTER;
        let deep = (d - 0.05, d + 0.03);
        for u in [-half, half - 0.42] {
            let along = (u - 0.03, u + 0.45);
            m.block_of(mat, side, along, (0.7, wall - 0.05), deep, WHITE_TRIM);
        }
        let along = (-half + 0.42, half - 0.42);
        m.block_of(mat, side, along, (2.95, 3.13), deep, WHITE_TRIM);
    }
    // The gable to the road.
    m.surround(Side::East, 0.0, 1.3, 0.3, 2.3, hx, WHITE_TRIM);
    m.door(Side::East, 0.0, 1.2, 2.25, hx + 0.02, oak, false);
    for (k, u) in [-2.75f32, 2.75].into_iter().enumerate() {
        m.window(Side::East, u, 1.05, 1.1, 2.35, hx, k == 1, shutters);
        m.flower_box(Side::East, u, 1.05, 0.97, hx + 0.1, 5 * k as u32);
    }
    for (k, u) in [-1.1f32, 1.1].into_iter().enumerate() {
        m.window(Side::East, u, 0.9, 6.75, 7.85, hx, k == 0, None);
    }
    m.surround(Side::East, 0.0, 1.1, 3.85, 5.3, hx, WHITE_TRIM);
    m.window(Side::East, 0.0, 1.1, 3.85, 5.3, hx + 0.02, true, None);
    m.balcony(Side::East, (-1.6, 1.6), 3.35, hx, oak, true);
    // The bay on one side of it, the plain window on the other.
    let (b0, b1) = (-3.75, -2.05);
    let out = hx + 0.75;
    m.block_of(
        MAT_PLASTER,
        Side::East,
        (b0, b1),
        (3.3, 5.7),
        (hx - 0.05, out),
        scale(WHITE_TRIM, 0.95),
    );
    let foot = (b0 + 0.25, b1 - 0.25);
    m.block(Side::East, foot.0, foot.1, 3.0, 3.3, hx, out - 0.3, oak);
    m.block(
        Side::East,
        b0 - 0.12,
        b1 + 0.12,
        5.7,
        5.86,
        hx,
        out + 0.14,
        tinted([0.8, 0.8, 0.8]),
    );
    m.window(
        Side::East,
        (b0 + b1) / 2.0,
        1.05,
        3.95,
        5.3,
        out,
        true,
        None,
    );
    m.surround(Side::East, 2.9, 1.0, 3.95, 5.2, hx, WHITE_TRIM);
    m.window(Side::East, 2.9, 1.0, 3.95, 5.2, hx + 0.02, false, None);
    // The other sides.
    for side in [Side::Front, Side::Back] {
        for (k, u) in [-3.2f32, 0.0, 3.2].into_iter().enumerate() {
            m.window(side, u, 1.0, 1.15, 2.35, hz, k == 2, shutters);
            m.surround(side, u, 1.0, 4.0, 5.2, hz, WHITE_TRIM);
            m.window(side, u, 1.0, 4.0, 5.2, hz + 0.02, k == 0, None);
        }
    }
    for u in [-2.4f32, 2.4] {
        m.window(Side::West, u, 1.0, 4.0, 5.2, hx, u > 0.0, shutters);
        m.window(Side::West, u, 1.0, 1.15, 2.35, hx, false, shutters);
    }
    m.bench(Side::East, 1.55, hx);
    m.lamp(Side::East, -1.0, 2.3, hx);
    m.chimney(-2.0, 1.5, 7.6, 10.3);
    gable_to_front(&mut m);
    m
}

/// A hay hut: old dark logs on stones, hay behind its open boards, under a
/// wide roof of shingles (which takes the tint).
pub fn hay_hut() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (5.6, 4.6, 2.5, 3.9);
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_SHINGLES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, 0.75, OLD_LOGS, 0.25, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    // The logs, one over the other, their ends crossed at the corners.
    let mut y = 0.27;
    let mut k = 0;
    while y < wall - 0.1 {
        let tone = scale(OLD_LOGS, 0.8 + 0.6 * rnd(37, k, 0));
        let (long, short) = if k % 2 == 0 {
            (0.28, 0.06)
        } else {
            (0.06, 0.28)
        };
        for z in [-hz, hz] {
            m.cuboid(
                [-hx - long, y, z - 0.07],
                [hx + long, y + 0.2, z + 0.07],
                tone,
            );
        }
        for x in [-hx, hx] {
            m.cuboid(
                [x - 0.07, y, -hz - short],
                [x + 0.07, y + 0.2, hz + short],
                tone,
            );
        }
        y += 0.24;
        k += 1;
    }
    // The hatch, with hay showing in it.
    m.panel(
        Side::East,
        -0.75,
        0.75,
        0.5,
        2.3,
        hx + 0.09,
        scale(OLD_LOGS, 0.35),
    );
    m.panel(
        Side::East,
        -0.66,
        0.66,
        0.55,
        1.45,
        hx + 0.11,
        [0.42, 0.34, 0.14],
    );
    for u in [-0.8f32, 0.8] {
        m.block(
            Side::East,
            u - 0.07,
            u + 0.07,
            0.4,
            2.35,
            hx,
            hx + 0.16,
            OLD_LOGS,
        );
    }
    m.block(Side::East, -0.9, 0.9, 2.3, 2.44, hx, hx + 0.17, OLD_LOGS);
    m.roof_stones(len, dep, wall, ridge);
    gable_to_front(&mut m);
    m
}

/// A cow with a bell at her neck, 2.3 m long, facing +x: grazing, or with
/// her head up, watching the road. Her coat takes the tint.
fn cow_with(grazing: bool) -> Mesh {
    let mut m = Mesh::default();
    let coat = tinted([1.0, 1.0, 1.0]);
    let pale = tinted([1.6, 1.6, 1.6]);
    let level = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // The barrel, the shoulders and the rump, sharing one straight back.
    m.ellipsoid_in([-0.05, 0.98, 0.0], level, [0.82, 0.4, 0.36], 7, 10, coat);
    m.ellipsoid_in([0.55, 1.02, 0.0], level, [0.36, 0.38, 0.29], 6, 8, coat);
    m.ellipsoid_in([-0.68, 1.04, 0.0], level, [0.34, 0.35, 0.31], 6, 8, coat);
    m.ellipsoid_in(
        [-0.42, 0.62, 0.0],
        level,
        [0.2, 0.14, 0.16],
        5,
        7,
        [0.55, 0.36, 0.3],
    );
    // Legs, a little below the ground so she stands on a slope.
    for (x, z, swing) in [
        (0.62, 0.17, 0.05),
        (0.52, -0.17, -0.06),
        (-0.72, 0.18, -0.05),
        (-0.8, -0.18, 0.06),
    ] {
        m.tube(
            [x, 0.95, z],
            [x + swing * 0.5, 0.48, z],
            0.13,
            0.065,
            6,
            coat,
        );
        m.tube(
            [x + swing * 0.5, 0.48, z],
            [x + swing, 0.08, z],
            0.062,
            0.048,
            6,
            pale,
        );
        m.tube(
            [x + swing, 0.1, z],
            [x + swing, -0.3, z],
            0.062,
            0.07,
            6,
            [0.05, 0.045, 0.04],
        );
    }
    // Neck and head: the head's own axes, its nose along the first.
    let (poll, nose): (V3, V3) = if grazing {
        ([1.18, 0.6, 0.0], [1.36, 0.14, 0.03])
    } else {
        ([1.12, 1.5, 0.0], [1.52, 1.3, 0.12])
    };
    m.tube([0.62, 1.1, 0.0], poll, 0.27, 0.14, 8, coat);
    let along = norm(sub(nose, poll));
    let side = norm(cross(along, [0.0, 1.0, 0.0]));
    let brow = cross(side, along);
    let axes = [along, brow, side];
    let put = |f: f32, u: f32, s: f32| {
        add(
            add(add(poll, scale(along, f)), scale(brow, u)),
            scale(side, s),
        )
    };
    m.ellipsoid_in(put(0.12, 0.0, 0.0), axes, [0.25, 0.14, 0.125], 6, 8, coat);
    m.ellipsoid_in(
        put(0.34, -0.02, 0.0),
        axes,
        [0.15, 0.095, 0.095],
        5,
        8,
        pale,
    );
    m.ellipsoid_in(
        put(0.44, -0.02, 0.0),
        axes,
        [0.06, 0.07, 0.08],
        4,
        7,
        [0.09, 0.07, 0.07],
    );
    for s in [-1.0f32, 1.0] {
        m.ellipsoid_in(
            put(-0.02, 0.05, s * 0.2),
            axes,
            [0.05, 0.035, 0.11],
            4,
            6,
            coat,
        );
        m.tube(
            put(-0.04, 0.1, s * 0.09),
            put(-0.02, 0.2, s * 0.2),
            0.026,
            0.018,
            5,
            [0.6, 0.56, 0.46],
        );
        m.tube(
            put(-0.02, 0.2, s * 0.2),
            put(0.03, 0.3, s * 0.19),
            0.018,
            0.004,
            5,
            [0.2, 0.17, 0.14],
        );
        m.ellipsoid_in(
            put(0.1, 0.06, s * 0.105),
            axes,
            [0.025, 0.022, 0.018],
            3,
            5,
            [0.015, 0.012, 0.01],
        );
    }
    // Collar and bell.
    let throat = add([0.62, 1.1, 0.0], scale(sub(poll, [0.62, 1.1, 0.0]), 0.62));
    let neck = norm(sub(poll, [0.62, 1.1, 0.0]));
    m.torus(throat, neck, 0.19, 0.028, 10, 4, [0.3, 0.05, 0.03]);
    m.mat = MAT_GLOSS;
    let hang = add(throat, [0.0, -0.25, 0.0]);
    m.tube(
        hang,
        add(hang, [0.0, -0.17, 0.0]),
        0.05,
        0.095,
        8,
        [0.62, 0.42, 0.12],
    );
    m.disc(hang, 0.05, [0.0, 1.0, 0.0], 8, [0.62, 0.42, 0.12]);
    m.mat = MAT_MATT;
    // The tail.
    m.tube([-0.99, 1.2, 0.0], [-1.06, 0.62, 0.03], 0.032, 0.02, 5, coat);
    m.ellipsoid_in(
        [-1.06, 0.52, 0.03],
        level,
        [0.045, 0.13, 0.045],
        4,
        6,
        [0.07, 0.05, 0.04],
    );
    m
}

pub fn cow_grazing() -> Mesh {
    cow_with(true)
}

pub fn cow_watching() -> Mesh {
    cow_with(false)
}

#[cfg(test)]
mod tests {
    use super::super::mesh::VERTEX_STRIDE;
    use super::*;

    #[test]
    fn models_are_whole_and_the_right_size() {
        let size = |m: &Mesh| {
            assert_eq!(m.v.len() % (VERTEX_STRIDE * 3), 0);
            assert!(m.v.iter().all(|v| v.is_finite()));
            let all = |k: usize| {
                let c =
                    m.v.chunks(VERTEX_STRIDE)
                        .filter(|v| v[9] < 7.5)
                        .map(move |v| v[k]);
                c.fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            [all(0), all(1), all(2)]
        };
        let [x, y, z] = size(&larch());
        assert!(y.0 >= 0.0 && (0.98..1.02).contains(&y.1));
        assert!(x.1.max(z.1).max(-x.0).max(-z.0) < 0.5);
        for (m, reach, high) in [
            (chalet(), 8.0, 9.0),
            (hay_hut(), 4.0, 4.5),
            (log_house(), 8.6, 9.6),
            (stone_house(), 8.6, 10.0),
            (painted_house(), 8.0, 11.0),
        ] {
            println!("{} triangles", m.vertex_count() / 3);
            let [x, y, z] = size(&m);
            assert!(y.0 == -FOUNDATION && y.1 < high, "{y:?}");
            assert!(x.1.max(z.1).max(-x.0).max(-z.0) < reach, "{x:?} {z:?}");
        }
        for m in [cow_grazing(), cow_watching()] {
            let [x, y, _] = size(&m);
            assert!((2.2..2.9).contains(&(x.1 - x.0)), "{x:?}");
            assert!(y.0 > -0.35 && y.1 < 1.95, "{y:?}");
        }
    }
}
