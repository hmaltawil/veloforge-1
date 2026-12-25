//! The farmland's houses and farm buildings, in metres like the other farm
//! buildings (a building's front, +z, faces the road): the thatched
//! cottage, the brick farmhouse, the timbered inn, the oast house with its
//! white cowls, the weatherboarded barn and the cart lodge. Their bricks,
//! thatch, plaster and tiles are `house_stuff`'s.

use super::buildings::{at, gable_to_front, Side, Stuff, FOUNDATION};
use super::math::*;
use super::mesh::{
    rnd, tinted, Crown, Mesh, MAT_BOARDS, MAT_BRICK, MAT_LEAF, MAT_MATT, MAT_PLASTER, MAT_RUBBLE,
    MAT_THATCH, MAT_TILES, VERTEX_STRIDE,
};
use std::f32::consts::TAU;

const BRICK: V3 = [0.36, 0.135, 0.075];
const FLINT: V3 = [0.29, 0.275, 0.25];
const CREAM: V3 = [0.72, 0.65, 0.5];
const LIME: V3 = [0.72, 0.7, 0.64];
const OAK: V3 = [0.085, 0.055, 0.035];
/// The pale stone of lintels, sills and copings.
const DRESSED: V3 = [0.56, 0.51, 0.41];
/// Weatherboards under black tar.
const TARRED: V3 = [0.06, 0.054, 0.05];
const WHITE: V3 = [0.7, 0.69, 0.65];

impl Mesh {
    /// A flat face through `pts` (convex, in order round it), turned to look
    /// away from `inside`.
    fn face(&mut self, pts: &[V3], inside: V3, col: V3) {
        let n = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]));
        let out = dot(n, sub(pts[0], inside)) > 0.0;
        for k in 1..pts.len() - 1 {
            if out {
                self.tri(pts[0], pts[k], pts[k + 1], col);
            } else {
                self.tri(pts[0], pts[k + 1], pts[k], col);
            }
        }
    }

    /// A round (or many-sided) tower about (`x`, `z`), flat-faced so that
    /// what it is built of lies along each face: `outline` is its height and
    /// radius from the foot up.
    pub(super) fn drum(&mut self, [x, z]: [f32; 2], outline: &[(f32, f32)], sides: usize, col: V3) {
        let p = |a: usize, (y, r): (f32, f32)| {
            let a = a as f32 / sides as f32 * TAU;
            [x + a.sin() * r, y, z + a.cos() * r]
        };
        for w in outline.windows(2) {
            for k in 0..sides {
                let (a, b) = (p(k, w[0]), p(k + 1, w[0]));
                let (c, d) = (p(k + 1, w[1]), p(k, w[1]));
                if w[1].1 < 0.01 {
                    self.tri(a, b, d, col);
                } else {
                    self.quad(a, b, c, d, col);
                }
            }
        }
    }

    /// Another mesh added to this one, moved by `by`.
    fn add_moved(&mut self, other: &Mesh, by: V3) {
        for v in other.v.chunks(VERTEX_STRIDE) {
            let from = self.v.len();
            self.v.extend_from_slice(v);
            for (k, d) in by.into_iter().enumerate() {
                self.v[from + k] += d;
            }
        }
    }

    /// Roses or ivy climbing a wall, from the ground at `u` up to `top`,
    /// spreading as they climb, with flowers of `bloom` in them.
    fn climber(&mut self, side: Side, u: f32, top: f32, d: f32, bloom: Option<V3>, seed: u32) {
        let n = (top * 5.0) as u32;
        for k in 0..n {
            let q = |i: u32| rnd(seed, k, i);
            let t = (k as f32 + q(1)) / n as f32;
            let wide = 0.25 + 1.0 * t * t;
            let (uu, v) = (u + (q(2) - 0.5) * 2.0 * wide, 0.15 + (top - 0.15) * t);
            let r = 0.2 + 0.16 * q(3);
            let c = at(side, uu, v, d + 0.05);
            let flat = |a: f32, b: f32| match side {
                Side::Front | Side::Back => [a, a, b],
                _ => [b, a, a],
            };
            self.mat = MAT_LEAF;
            self.clump(
                c,
                flat(r, 0.13),
                3,
                6,
                scale([0.055, 0.12, 0.03], 0.8 + 0.5 * q(4)),
                seed + k,
                0.3,
                Crown {
                    c: at(side, u, top * 0.5, d - 0.6),
                    r: top * 0.6,
                },
            );
            self.mat = MAT_MATT;
            if let (Some(col), true) = (bloom, t > 0.25) {
                for f in 0..3 {
                    let (a, b) = (uu + (q(5 + f) - 0.5) * r, v + (q(8 + f) - 0.5) * r * 1.4);
                    let s = 0.05;
                    self.panel(side, a - s, a + s, b - s, b + s, d + 0.2, col);
                }
            }
        }
    }

    /// Oak framing on a wall from `u0` to `u1` and `v0` to `v1`: posts, a
    /// rail half way and curved braces at the ends.
    #[allow(clippy::too_many_arguments)]
    fn framing(&mut self, side: Side, u0: f32, u1: f32, v0: f32, v1: f32, d: f32, posts: usize) {
        let d = d + 0.04;
        let w = 0.09;
        for k in 0..=posts {
            let u = u0 + (u1 - u0) * k as f32 / posts as f32;
            let u = u.clamp(u0 + w, u1 - w);
            self.panel(side, u - w, u + w, v0, v1, d, OAK);
        }
        for v in [v0 + 0.09, v0 + (v1 - v0) * 0.5, v1 - 0.09] {
            self.panel(side, u0, u1, v - 0.08, v + 0.08, d + 0.01, OAK);
        }
        let bay = (u1 - u0) / posts as f32;
        for (a, b) in [(u0 + 0.1, u0 + bay), (u1 - 0.1, u1 - bay)] {
            let mid = v0 + (v1 - v0) * 0.5;
            for (p, q) in [((a, v0), (b, mid)), ((b, mid), (a, v1))] {
                let s = 0.1;
                self.quad(
                    at(side, p.0 - s, p.1, d),
                    at(side, p.0 + s, p.1, d),
                    at(side, q.0 + s, q.1, d),
                    at(side, q.0 - s, q.1, d),
                    OAK,
                );
            }
        }
    }

    /// Framing in a gable `dep` wide, from `wall` up to `ridge`.
    fn gable_framing(&mut self, side: Side, dep: f32, wall: f32, ridge: f32, d: f32) {
        let d = d + 0.04;
        let hz = dep / 2.0;
        let top = |u: f32| wall + (ridge - wall) * (1.0 - u.abs() / hz) - 0.05;
        self.panel(side, -hz, hz, wall - 0.1, wall + 0.08, d + 0.01, OAK);
        let v = wall + (ridge - wall) * 0.45;
        let h = hz * 0.55 - 0.1;
        self.panel(side, -h, h, v - 0.07, v + 0.07, d + 0.01, OAK);
        for k in -3..=3 {
            let u = k as f32 * hz * 0.26;
            self.panel(side, u - 0.07, u + 0.07, wall, top(u.abs() + 0.07), d, OAK);
        }
    }

    /// A window under a lintel and over a sill of pale stone.
    #[allow(clippy::too_many_arguments)]
    fn dressed_window(&mut self, side: Side, u: f32, w: f32, v0: f32, v1: f32, d: f32, lit: bool) {
        let h = w / 2.0 + 0.2;
        self.block(
            side,
            u - h,
            u + h,
            v1 + 0.08,
            v1 + 0.36,
            d - 0.05,
            d + 0.07,
            DRESSED,
        );
        self.window(side, u, w, v0, v1, d, lit, None);
    }

    /// A brick chimney stack through the roof, corbelled out at its head,
    /// with two clay pots.
    fn stack(&mut self, x: f32, z: f32, from: f32, top: f32) {
        self.mat = MAT_BRICK;
        self.cuboid([x - 0.5, from, z - 0.36], [x + 0.5, top, z + 0.36], BRICK);
        self.cuboid(
            [x - 0.6, top - 0.35, z - 0.46],
            [x + 0.6, top - 0.12, z + 0.46],
            scale(BRICK, 0.85),
        );
        self.mat = MAT_MATT;
        for s in [-0.24f32, 0.24] {
            self.tube(
                [x + s, top - 0.05, z],
                [x + s, top + 0.45, z],
                0.15,
                0.12,
                8,
                [0.42, 0.17, 0.09],
            );
        }
        self.smoke([x, top + 0.6, z]);
    }

    /// A thick roof of thatch over walls `len` by `dep` and `wall` high,
    /// swept up to a rounded ridge at `ridge`, with a scalloped cap along it.
    /// Takes the tint.
    fn thatch(&mut self, len: f32, dep: f32, wall: f32, ridge: f32, over: f32) {
        let straw = tinted([1.0, 1.0, 1.0]);
        let (ex, hz) = (len / 2.0 + over, dep / 2.0);
        let slope = (ridge - wall) / hz;
        // Its outline across the house, from under the eaves to the ridge.
        let ez = hz + over;
        let ey = wall - over * slope;
        let line = [
            (hz - 0.05, wall + 0.02),
            (ez - 0.12, ey - 0.02),
            (ez + 0.1, ey + 0.16),
            (ez + 0.02, ey + 0.42),
            (hz * 0.42, wall + (ridge - wall) * 0.58 + 0.52),
            (hz * 0.12, ridge + 0.4),
            (0.0, ridge + 0.47),
        ];
        let inside = |s: f32| [0.0, ridge * 0.5 + ey * 0.5, s * hz * 0.4];
        self.mat = MAT_THATCH;
        for s in [1.0f32, -1.0] {
            for (k, w) in line.windows(2).enumerate() {
                let p = |x: f32, (z, y): (f32, f32)| [x, y, z * s];
                let col = scale(straw, [0.4, 0.55, 0.8, 1.0, 1.0, 1.0][k]);
                self.face(
                    &[p(-ex, w[0]), p(ex, w[0]), p(ex, w[1]), p(-ex, w[1])],
                    inside(s),
                    col,
                );
                // The cut ends of the straw at the gables.
                for x in [-ex, ex] {
                    let mid = [0.0, ridge - 0.1];
                    self.face(
                        &[[x, mid[1], 0.0], p(x, w[0]), p(x, w[1])],
                        [0.0, mid[1], 0.0],
                        scale(straw, 0.72),
                    );
                }
            }
            // The ridge's cap, cut in scallops.
            let n = (len / 0.9) as usize;
            let on = |z: f32| {
                let t = (z - hz * 0.12) / (hz * 0.42 - hz * 0.12);
                let hi = ridge + 0.4;
                hi + (wall + (ridge - wall) * 0.58 + 0.52 - hi) * t + 0.09
            };
            let w = 2.0 * ex / n as f32;
            for k in 0..n {
                let x = -ex + w * k as f32;
                let (z0, z1, z2) = (hz * 0.03, hz * 0.22, hz * 0.32);
                let p =
                    |x: f32, z: f32| [x, if z < hz * 0.1 { ridge + 0.55 } else { on(z) }, z * s];
                let col = scale(straw, 0.8 + 0.14 * rnd(5, k as u32, 1));
                let below = [x + w / 2.0, 0.0, 0.0];
                self.face(
                    &[p(x, z0), p(x + w, z0), p(x + w, z1), p(x, z1)],
                    below,
                    col,
                );
                self.face(&[p(x, z1), p(x + w, z1), p(x + w / 2.0, z2)], below, col);
            }
        }
        self.mat = MAT_MATT;
    }

    /// Walls of `mat` with their gables, on a rubble footing, for a roof
    /// that is made apart.
    #[allow(clippy::too_many_arguments)]
    fn walls(&mut self, len: f32, dep: f32, wall: f32, ridge: f32, plinth: f32, col: V3, mat: f32) {
        let (hx, hz) = (len / 2.0, dep / 2.0);
        self.mat = MAT_RUBBLE;
        self.cuboid(
            [-hx - 0.08, -FOUNDATION, -hz - 0.08],
            [hx + 0.08, plinth, hz + 0.08],
            FLINT,
        );
        self.mat = mat;
        self.cuboid([-hx, plinth, -hz], [hx, wall, hz], col);
        for x in [-hx, hx] {
            self.face(
                &[[x, wall, -hz], [x, wall, hz], [x, ridge, 0.0]],
                [0.0, wall, 0.0],
                col,
            );
        }
        self.mat = MAT_MATT;
    }

    /// A sign hanging from a post: a painted board in a frame.
    fn inn_sign(&mut self, x: f32, z: f32) {
        self.cuboid([x - 0.09, -1.0, z - 0.09], [x + 0.09, 4.3, z + 0.09], WHITE);
        self.cuboid([x, 4.0, z - 0.05], [x + 1.35, 4.12, z + 0.05], OAK);
        self.cuboid([x + 0.3, 2.65, z - 0.05], [x + 1.25, 3.85, z + 0.05], OAK);
        for s in [Side::Front, Side::Back] {
            let sg = if s == Side::Front { 1.0 } else { -1.0 };
            let mut board = |a: f32, b: f32, c: f32, d: f32, off: f32, col: V3| {
                let (u0, u1) = (sg * (x + a), sg * (x + b));
                self.panel(s, u0.min(u1), u0.max(u1), c, d, sg * z + off, col);
            };
            board(0.36, 1.19, 2.71, 3.79, 0.08, [0.03, 0.09, 0.2]);
            // A golden sheaf on it.
            board(0.66, 0.89, 2.95, 3.5, 0.11, [0.62, 0.42, 0.08]);
            board(0.56, 0.99, 3.3, 3.62, 0.12, [0.7, 0.5, 0.12]);
            board(0.6, 0.95, 3.12, 3.18, 0.14, [0.4, 0.1, 0.05]);
        }
    }

    /// A long table with its two benches.
    fn picnic_table(&mut self, x: f32, z: f32) {
        let wood = [0.33, 0.22, 0.12];
        self.cuboid([x - 0.9, 0.7, z - 0.38], [x + 0.9, 0.77, z + 0.38], wood);
        for s in [-1.0f32, 1.0] {
            self.cuboid(
                [x - 0.9, 0.42, z + s * 0.72 - 0.14],
                [x + 0.9, 0.47, z + s * 0.72 + 0.14],
                wood,
            );
            self.cuboid(
                [x + s * 0.65 - 0.05, 0.0, z - 0.75],
                [x + s * 0.65 + 0.05, 0.42, z + 0.75],
                scale(wood, 0.7),
            );
            self.cuboid(
                [x + s * 0.65 - 0.05, 0.4, z - 0.3],
                [x + s * 0.65 + 0.05, 0.7, z + 0.3],
                scale(wood, 0.7),
            );
        }
    }
}

/// A thatched cottage: low cream walls framed in oak, small windows, roses
/// round the door, a picket fence before it. The thatch takes the tint.
pub fn cottage() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (11.6, 6.6, 2.95, 6.7);
    m.walls(len, dep, wall, ridge, 0.5, CREAM, MAT_PLASTER);
    m.thatch(len, dep, wall, ridge, 0.5);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    for side in [Side::Front, Side::Back] {
        m.framing(side, -hx, hx, 0.5, wall - 0.35, hz, 9);
    }
    for side in [Side::East, Side::West] {
        m.framing(side, -hz, hz, 0.5, wall, hx, 5);
        m.gable_framing(side, dep, wall, ridge, hx);
    }
    // (Windows stand just before the framing.)
    let d = hz + 0.05;
    for (k, u) in [-4.4f32, -2.2, 2.0, 4.3].into_iter().enumerate() {
        m.window(Side::Front, u, 0.95, 0.98, 2.05, d, k % 2 == 0, None);
        m.flower_box(Side::Front, u, 0.95, 0.88, d, k as u32);
        m.window(Side::Back, u, 0.85, 1.0, 2.05, d, k == 1, None);
    }
    for side in [Side::East, Side::West] {
        let lit = side == Side::West;
        m.window(side, 0.0, 0.8, 3.45, 4.35, hx + 0.05, lit, None);
        m.window(side, -1.2, 0.8, 1.0, 2.05, hx + 0.05, !lit, None);
    }
    m.door(Side::Front, 0.0, 1.0, 2.05, d, [0.09, 0.17, 0.2], false);
    m.climber(Side::Front, -0.95, 2.5, d, Some([0.68, 0.16, 0.24]), 301);
    m.climber(Side::Front, 0.95, 2.4, d, Some([0.68, 0.16, 0.24]), 331);
    m.bench(Side::Front, 3.2, d);
    m.pot(Side::Front, -3.3, d);
    m.front_garden(len, hz, 5.0, 0.0);
    m.stack(-3.6, 0.0, 5.5, 8.3);
    m
}

/// A brick farmhouse of two storeys: tall white windows under stone
/// lintels, stone corners, ivy at one end, a bay each side of the door and a
/// chimney at each gable. The tiled roof takes the tint.
pub fn brick_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (11.4, 7.6, 5.5, 8.9);
    let stuff = Stuff {
        walls: MAT_BRICK,
        roof: MAT_TILES,
        footing: (FLINT, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, 0.35, BRICK, 0.45, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    // Stone corners, long and short in turn, and a band between the floors.
    for k in 0..14 {
        let v = 0.45 + 0.36 * k as f32;
        let (a, b) = if k % 2 == 0 { (0.5, 0.3) } else { (0.3, 0.5) };
        for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let (x0, x1) = (sx * (hx - a), sx * (hx + 0.04));
            let (z0, z1) = (sz * (hz - b), sz * (hz + 0.04));
            m.cuboid(
                [x0.min(x1), v, z0.min(z1)],
                [x0.max(x1), v + 0.32, z0.max(z1)],
                scale(DRESSED, 0.86 + 0.2 * rnd(41, k, 1)),
            );
        }
    }
    m.cuboid(
        [-hx - 0.06, 2.92, -hz - 0.06],
        [hx + 0.06, 3.08, hz + 0.06],
        DRESSED,
    );
    for (k, u) in [-4.0f32, -1.95, 0.0, 1.95, 4.0].into_iter().enumerate() {
        m.dressed_window(Side::Front, u, 0.95, 3.5, 4.9, hz, k % 3 == 1);
        if k != 2 {
            m.dressed_window(Side::Back, u, 0.95, 0.95, 2.35, hz, k == 0);
        }
        m.dressed_window(Side::Back, u, 0.95, 3.5, 4.9, hz, k == 3);
    }
    m.door(Side::Back, 0.0, 1.0, 2.1, hz, [0.05, 0.13, 0.09], false);
    // The bays, tiled, with windows on their three sides.
    for (k, u) in [-3.0f32, 3.0].into_iter().enumerate() {
        let (w, out) = (1.35, 0.75);
        m.mat = MAT_BRICK;
        m.block(
            Side::Front,
            u - w,
            u + w,
            -FOUNDATION,
            0.95,
            hz,
            hz + out,
            BRICK,
        );
        m.mat = MAT_MATT;
        m.block(Side::Front, u - w, u + w, 0.95, 2.55, hz, hz + out, WHITE);
        m.window(
            Side::Front,
            u - 0.62,
            0.95,
            1.05,
            2.4,
            hz + out,
            k == 0,
            None,
        );
        m.window(
            Side::Front,
            u + 0.62,
            0.95,
            1.05,
            2.4,
            hz + out,
            k == 0,
            None,
        );
        m.mat = MAT_TILES;
        let p = |x: f32, y: f32, z: f32| [u + x, y, hz + z];
        let (o, roof) = (0.15, tinted([1.0, 1.0, 1.0]));
        let mid = p(0.0, 2.5, 0.2);
        m.face(
            &[
                p(-w - o, 2.5, out + o),
                p(w + o, 2.5, out + o),
                p(w - 0.35, 3.2, 0.02),
                p(-w + 0.35, 3.2, 0.02),
            ],
            mid,
            roof,
        );
        for s in [-1.0f32, 1.0] {
            m.face(
                &[
                    p(s * (w + o), 2.5, out + o),
                    p(s * (w + o), 2.5, 0.0),
                    p(s * (w - 0.35), 3.2, 0.02),
                ],
                mid,
                roof,
            );
        }
        m.mat = MAT_MATT;
    }
    m.door(Side::Front, 0.0, 1.1, 2.2, hz, [0.05, 0.13, 0.09], true);
    for u in [-0.85f32, 0.85] {
        m.block(
            Side::Front,
            u - 0.07,
            u + 0.07,
            0.0,
            2.45,
            hz + 0.68,
            hz + 0.82,
            WHITE,
        );
    }
    m.lamp(Side::Front, 0.95, 2.05, hz);
    for side in [Side::East, Side::West] {
        m.dressed_window(side, 0.0, 0.8, 6.1, 7.1, hx, side == Side::East);
        m.dressed_window(side, 1.7, 0.95, 3.5, 4.9, hx, side == Side::West);
    }
    m.climber(Side::East, -1.6, 5.2, hx, None, 401);
    m.climber(Side::Front, 5.1, 3.4, hz, None, 451);
    m.pot(Side::Front, -1.35, hz);
    m.front_garden(len, hz, 5.5, 0.0);
    m.stack(hx - 0.6, 0.0, 7.6, 10.4);
    m.stack(-hx + 0.6, 0.0, 7.6, 10.4);
    m
}

/// The village inn: brick below, plaster and oak above, a gabled wing coming
/// forward at one end, a painted sign on its post and tables outside. The
/// tiled roof takes the tint.
pub fn inn() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (15.4, 8.2, 5.6, 9.5, 0.55);
    let floor = 2.85;
    let stuff = Stuff {
        walls: MAT_PLASTER,
        roof: MAT_TILES,
        footing: (BRICK, MAT_BRICK),
    };
    // The wing first, on its own, its gable to the front.
    let (wl, wd, wr) = (5.6, 5.0, 9.0);
    let mut wing = Mesh::default();
    wing.gabled_in(wl, wd, wall, wr, 0.45, LIME, floor, &stuff);
    let end = wl / 2.0;
    wing.framing(Side::East, -wd / 2.0, wd / 2.0, floor, wall, end, 5);
    wing.gable_framing(Side::East, wd, wall, wr, end);
    for side in [Side::Front, Side::Back] {
        wing.framing(side, -end, end, floor, wall, wd / 2.0, 5);
    }
    let d = end + 0.06;
    wing.window(Side::East, 0.0, 1.9, 3.55, 4.95, d, true, None);
    wing.window(Side::East, 0.0, 0.8, 6.2, 7.1, d, false, None);
    wing.dressed_window(Side::East, -1.2, 1.2, 0.95, 2.3, d, true);
    wing.dressed_window(Side::East, 1.2, 1.2, 0.95, 2.3, d, true);
    wing.flower_box(Side::East, 0.0, 1.9, 3.45, d, 3);
    gable_to_front(&mut wing);

    m.gabled_in(len, dep, wall, ridge, over, LIME, floor, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    for side in [Side::Front, Side::Back] {
        m.framing(side, -hx, hx, floor, wall, hz, 13);
    }
    for side in [Side::East, Side::West] {
        m.framing(side, -hz, hz, floor, wall, hx, 7);
        m.gable_framing(side, dep, wall, ridge, hx);
        m.window(
            side,
            1.7,
            1.0,
            3.5,
            4.85,
            hx + 0.06,
            side == Side::East,
            None,
        );
        m.dressed_window(side, -1.6, 1.1, 0.95, 2.25, hx + 0.06, side == Side::West);
    }
    m.add_moved(&wing, [-4.6, 0.0, hz + 1.5 - end]);
    let d = hz + 0.06;
    for (k, u) in [-0.9f32, 1.5, 3.9, 6.3].into_iter().enumerate() {
        m.window(Side::Front, u, 1.0, 3.5, 4.8, d, k != 1, None);
        m.flower_box(Side::Front, u, 1.0, 3.4, d, k as u32);
        m.window(Side::Back, u, 1.0, 3.5, 4.8, d, k == 2, None);
        m.dressed_window(Side::Back, u, 1.0, 0.95, 2.25, d, k == 1);
        if k != 1 {
            m.dressed_window(Side::Front, u, 1.25, 0.95, 2.3, d, true);
        }
    }
    m.door(Side::Front, 1.5, 1.3, 2.2, d, [0.22, 0.05, 0.035], true);
    m.lamp(Side::Front, 0.55, 2.1, d);
    m.lamp(Side::Front, 2.45, 2.1, d);
    m.pot(Side::Front, 0.35, d);
    m.pot(Side::Front, 2.65, d);
    m.climber(Side::Front, 7.3, 4.6, d, None, 501);
    for (x, z) in [(-0.8f32, 3.8f32), (4.3, 3.4), (6.9, 4.2)] {
        m.picnic_table(x, hz + z);
    }
    m.garden_table(-5.0, hz + 4.6);
    m.inn_sign(1.6, hz + 6.6);
    m.stack(4.9, -0.9, 7.6, 11.0);
    m.stack(-1.4, 0.0, 8.6, 11.0);
    m
}

/// An oast house, where hops were dried: a brick barn and two round kilns
/// whose tall tiled cones end in white cowls. The tiles take the tint.
pub fn oast_house() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (12.0, 7.0, 5.0, 8.6);
    let mut barn = Mesh::default();
    let stuff = Stuff {
        walls: MAT_BRICK,
        roof: MAT_TILES,
        footing: (FLINT, MAT_RUBBLE),
    };
    barn.gabled_in(len, dep, wall, ridge, 0.35, BRICK, 0.5, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    for (k, u) in [-1.4f32, 1.4, 4.2].into_iter().enumerate() {
        barn.dressed_window(Side::Front, u, 0.9, 3.3, 4.3, hz, k == 1);
        barn.dressed_window(Side::Back, u, 0.9, 1.1, 2.2, hz, k == 0);
        if k != 1 {
            barn.dressed_window(Side::Front, u, 0.9, 1.1, 2.2, hz, k == 2);
        }
    }
    barn.door(Side::Front, 1.4, 1.5, 2.3, hz, WHITE, false);
    // The loading door in the gable, and a door below.
    barn.mat = MAT_BOARDS;
    barn.panel(Side::East, -0.8, 0.8, 4.0, 6.1, hx + 0.05, WHITE);
    barn.mat = MAT_MATT;
    barn.block(Side::East, -0.09, 0.09, 6.5, 6.7, hx, hx + 1.2, OAK);
    barn.dressed_window(Side::East, -1.9, 0.9, 1.1, 2.2, hx, true);
    barn.dressed_window(Side::East, 1.9, 0.9, 1.1, 2.2, hx, false);
    m.add_moved(&barn, [3.2, 0.0, 0.0]);
    let roof = tinted([1.0, 1.0, 1.0]);
    for (k, (x, z)) in [(-4.9f32, 2.35f32), (-4.9, -2.75)].into_iter().enumerate() {
        m.mat = MAT_RUBBLE;
        m.drum([x, z], &[(-FOUNDATION, 2.6), (0.5, 2.6)], 20, FLINT);
        m.mat = MAT_BRICK;
        m.drum([x, z], &[(0.5, 2.5), (5.1, 2.5), (5.35, 2.66)], 20, BRICK);
        m.mat = MAT_TILES;
        m.drum([x, z], &[(5.15, 2.85), (10.6, 0.62)], 20, roof);
        m.mat = MAT_MATT;
        // The cowl: a white hood that leans back from the wind, open on
        // one side, with its vane.
        let lean = if k == 0 { 0.35 } else { 0.3 };
        m.sweep(
            &[
                ([x, 10.4, z], 0.72),
                ([x, 10.9, z], 0.7),
                ([x - lean * 0.5, 12.0, z], 0.45),
                ([x - lean, 13.1, z], 0.08),
            ],
            12,
            |i, j| {
                if i < 3 && (j == 0 || j == 11) {
                    [0.05, 0.05, 0.055]
                } else {
                    WHITE
                }
            },
        );
        m.cuboid([x + 0.5, 11.0, z - 0.04], [x + 1.7, 11.12, z + 0.04], WHITE);
        // A small window low in the kiln's front.
        if k == 0 {
            m.add_moved(
                &{
                    let mut w = Mesh::default();
                    w.dressed_window(Side::Front, 0.0, 0.7, 1.3, 2.3, 2.5, true);
                    w
                },
                [x, 0.0, z],
            );
        }
    }
    m
}

/// The great barn: tarred weatherboards on a brick footing under a long
/// tiled roof, with a tall porch for the wagons and slits for the air. The
/// roof takes the tint.
pub fn great_barn() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (20.0, 9.6, 4.4, 10.0);
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_TILES,
        footing: (BRICK, MAT_BRICK),
    };
    m.gabled_in(len, dep, wall, ridge, 0.4, TARRED, 0.9, &stuff);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    // The wagon porch, its doors standing a little open on the dark.
    let mut porch = Mesh::default();
    let (pl, pd, pr) = (6.4, 5.4, 8.4);
    porch.gabled_in(pl, pd, 5.0, pr, 0.35, TARRED, 0.9, &stuff);
    let end = pl / 2.0;
    porch.panel(
        Side::East,
        -1.9,
        1.9,
        0.0,
        4.3,
        end + 0.1,
        [0.015, 0.013, 0.012],
    );
    porch.mat = MAT_BOARDS;
    for (a, b) in [(-1.9, -0.25), (0.25, 1.9)] {
        porch.panel(Side::East, a, b, 0.08, 4.2, end + 0.15, [0.2, 0.15, 0.1]);
    }
    porch.mat = MAT_MATT;
    for (a, b) in [(-1.9, -0.25), (0.25, 1.9)] {
        for v in [0.6f32, 2.2, 3.7] {
            porch.panel(
                Side::East,
                a + 0.06,
                b - 0.06,
                v - 0.1,
                v + 0.1,
                end + 0.2,
                OAK,
            );
        }
    }
    gable_to_front(&mut porch);
    m.add_moved(&porch, [-1.5, 0.0, hz + 1.2 - end]);
    for side in [Side::Front, Side::Back] {
        for u in [-8.4f32, -6.4, 3.6, 5.9, 8.2] {
            m.panel(
                side,
                u - 0.09,
                u + 0.09,
                1.9,
                3.3,
                hz + 0.05,
                [0.01, 0.01, 0.01],
            );
        }
    }
    for side in [Side::East, Side::West] {
        for (u, v) in [(-2.0f32, 2.0f32), (2.0, 2.0), (0.0, 5.6)] {
            m.panel(
                side,
                u - 0.09,
                u + 0.09,
                v,
                v + 1.5,
                hx + 0.05,
                [0.01, 0.01, 0.01],
            );
        }
        // An owl's hole under the ridge.
        m.panel(side, -0.2, 0.2, 8.3, 8.75, hx + 0.05, [0.01, 0.01, 0.01]);
    }
    m
}

/// A cart lodge: three open bays on oak posts under a tiled roof, boarded
/// behind, with a trailer of straw and firewood in it. Takes the tint.
pub fn cart_lodge() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (8.4, 5.0, 2.5, 4.9);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [-hx - 0.1, -FOUNDATION, -hz - 0.1],
        [hx + 0.1, 0.06, hz + 0.1],
        FLINT,
    );
    // Boarded back and ends, thick enough to see from inside.
    m.mat = MAT_BOARDS;
    let boards = [0.15, 0.1, 0.065];
    m.cuboid([-hx, 0.0, -hz], [hx, wall, -hz + 0.12], boards);
    for x in [-hx, hx - 0.12] {
        m.cuboid([x, 0.0, -hz], [x + 0.12, wall, hz], boards);
        for xx in [x, x + 0.12] {
            m.face(
                &[[xx, wall, -hz], [xx, wall, hz], [xx, ridge, 0.0]],
                [x + 0.06, wall, 0.0],
                boards,
            );
        }
    }
    m.mat = MAT_MATT;
    for k in 0..4 {
        let x = -hx + 0.1 + (len - 0.2) * k as f32 / 3.0;
        m.cuboid(
            [x - 0.11, 0.0, hz - 0.24],
            [x + 0.11, wall, hz - 0.02],
            scale(OAK, 1.5),
        );
    }
    m.cuboid(
        [-hx - 0.015, wall - 0.24, hz - 0.24],
        [hx + 0.015, wall, hz + 0.015],
        scale(OAK, 1.5),
    );
    // The roof: two thick slabs.
    let (ex, ez) = (hx + 0.35, hz + 0.45);
    let ey = wall - 0.45 * (ridge - wall) / hz;
    let roof = tinted([1.0, 1.0, 1.0]);
    for s in [1.0f32, -1.0] {
        let p = |x: f32, up: f32, top: bool| {
            if top {
                [x, ridge + up, 0.0]
            } else {
                [x, ey + up, ez * s]
            }
        };
        let mid = [0.0, (ey + ridge) / 2.0 + 0.09, ez * s / 2.0];
        for (up, col, mat) in [(0.18, roof, MAT_TILES), (0.0, scale(OAK, 1.3), MAT_MATT)] {
            m.mat = mat;
            m.face(
                &[
                    p(-ex, up, false),
                    p(ex, up, false),
                    p(ex, up, true),
                    p(-ex, up, true),
                ],
                mid,
                col,
            );
        }
        m.face(
            &[
                p(-ex, 0.0, false),
                p(ex, 0.0, false),
                p(ex, 0.18, false),
                p(-ex, 0.18, false),
            ],
            mid,
            OAK,
        );
        for x in [-ex, ex] {
            m.face(
                &[
                    p(x, 0.0, false),
                    p(x, 0.0, true),
                    p(x, 0.18, true),
                    p(x, 0.18, false),
                ],
                mid,
                OAK,
            );
        }
    }
    // Straw bales on a flat trailer in one bay, logs in another.
    m.cuboid([-3.8, 0.55, -1.9], [-1.5, 0.7, 1.4], [0.3, 0.05, 0.03]);
    for (x, z) in [(-3.6, -1.2), (-3.6, 0.9), (-1.7, -1.2), (-1.7, 0.9)] {
        m.tube(
            [x - 0.1, 0.38, z],
            [x + 0.1, 0.38, z],
            0.36,
            0.36,
            10,
            [0.02, 0.02, 0.02],
        );
    }
    for (k, (x, y, z)) in [
        (-3.7f32, 0.7f32, -1.7f32),
        (-2.6, 0.7, -1.7),
        (-3.7, 0.7, 0.0),
        (-2.6, 0.7, 0.0),
        (-3.2, 1.25, -0.9),
    ]
    .into_iter()
    .enumerate()
    {
        let c = scale([0.55, 0.41, 0.16], 0.85 + 0.25 * rnd(61, k as u32, 1));
        m.cuboid([x, y, z], [x + 1.02, y + 0.52, z + 1.25], c);
    }
    for i in 0..5 {
        for j in 0..7 {
            let (x, y) = (1.65 + 0.33 * j as f32, 0.2 + 0.3 * i as f32);
            let c = scale([0.36, 0.23, 0.12], 0.7 + 0.6 * rnd(67, i * 9 + j, 1));
            m.tube([x, y, -2.2], [x, y, -0.9], 0.15, 0.15, 6, scale(c, 0.6));
            m.disc([x, y, -0.88], 0.14, [0.0, 0.0, 1.0], 6, c);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_whole_and_the_right_size() {
        for (name, m, tall, most) in [
            ("cottage", cottage(), 9.0, 9_000),
            ("brick house", brick_house(), 11.0, 9_000),
            ("inn", inn(), 11.6, 9_000),
            ("oast house", oast_house(), 13.2, 5_000),
            ("great barn", great_barn(), 10.4, 2_000),
            ("cart lodge", cart_lodge(), 5.3, 3_000),
        ] {
            assert!(m.v.iter().all(|x| x.is_finite()), "{name}");
            // (Smoke's vertices all sit where it leaves its chimney.)
            let top =
                m.v.chunks(VERTEX_STRIDE)
                    .filter(|v| v[9] < 7.5)
                    .map(|v| v[1])
                    .fold(0.0, f32::max);
            assert!((top - tall).abs() < 0.8, "{name}: {top} m tall");
            let tris = m.vertex_count() / 3;
            assert!(tris < most, "{name}: {tris} triangles");
        }
    }
}
