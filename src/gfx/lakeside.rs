//! The Lakeside scenery's own things: an alpine lake in the first gold of
//! autumn. Its trees (lindens, weeping willows) and reeds; what stands in
//! and round the lake (an island with a church, wooded islets, boathouses on
//! stilts, jetties, rowing and sailing boats, swans, water lilies); the
//! timber gates that carry the kilometres and the lamps along the avenues;
//! where all of it goes along a route; and the colours its woods turn.
//!
//! It is drawn with Japan's shaders (`japan_shaders.rs`), with
//! `#define LAKESIDE` where the two differ, and its things as Otherworld's
//! and Japan's are (`wonders.rs`, which numbers the models).

use super::landmarks::{turned, Kind, Stretch};
use super::math::*;
use super::mesh::{
    self, hued, rnd, rough, tinted, Crown, Mesh, MAT_GLOSS, MAT_LAMP, MAT_LEAF, MAT_MATT,
    MAT_WINDOW, VERTEX_STRIDE,
};
use super::terrain::{self, RouteGeo};
use super::wonders::{self, Rng, Wonder};
use crate::route::Route;
use std::f64::consts::TAU;

// ---- the road's stretches ---------------------------------------------------

/// The route is told out in pieces this long, each with at most one avenue.
const PIECE: f64 = 1300.0;

/// Where the road runs between golden lindens: the ride sets out in the
/// open, the lake and the ranges before it, and comes to the first avenue
/// before its first kilometre is done.
pub fn stretches(route: &Route) -> Vec<Stretch> {
    (0..(route.length / PIECE) as i64)
        .filter_map(|k| {
            let mut rng = Rng::new(k, 5, route.seed + 611);
            if k > 0 && rng.next() > 0.8 {
                return None;
            }
            let long = 230.0 + 130.0 * rng.next();
            let from = k as f64 * PIECE + 640.0 + (PIECE - 640.0 - long - 40.0) * rng.next();
            Some(Stretch {
                kind: Kind::Lindens,
                from,
                to: from + long,
            })
        })
        .collect()
}

// ---- autumn -----------------------------------------------------------------

/// How an ordinary tree of `kind` has turned, as a tint on its green: `a`
/// picks which way, `b` how far (0 to 1 each). None for those that stay
/// green.
pub fn autumn(kind: usize, a: f32, b: f32) -> Option<[f32; 3]> {
    let to = |c: V3, share: f32| {
        let k = 0.82 + 0.36 * b;
        Some([0, 1, 2].map(|i| (1.0 + (c[i] - 1.0) * share) * k))
    };
    // (Tints: the turned colour over the kind's own green.)
    const GOLD: V3 = [5.6, 1.75, 0.8];
    const AMBER: V3 = [5.0, 1.15, 0.7];
    const RUST: V3 = [4.6, 0.62, 0.7];
    const OLIVE: V3 = [2.1, 1.2, 0.8];
    match kind {
        terrain::BIRCH => to(GOLD, if a < 0.85 { 0.75 + 0.25 * b } else { 0.25 }),
        terrain::MAPLE if a < 0.4 => to(RUST, 0.8 + 0.2 * b),
        terrain::MAPLE if a < 0.8 => to(AMBER, 0.75 + 0.25 * b),
        terrain::MAPLE => to(OLIVE, 1.0),
        terrain::OAK if a < 0.35 => to(AMBER, 0.45 + 0.3 * b),
        terrain::OAK => to(OLIVE, b),
        terrain::BROADLEAF if a < 0.3 => to(GOLD, 0.6 + 0.4 * b),
        terrain::BROADLEAF if a < 0.45 => to(AMBER, 0.6 + 0.4 * b),
        terrain::BROADLEAF => to(OLIVE, b),
        _ => None,
    }
}

// ---- trees and reeds --------------------------------------------------------

const BARK: V3 = [0.12, 0.1, 0.08];
/// Linden leaves in October.
const LINDEN: V3 = [0.5, 0.27, 0.03];
/// Willow leaves: a pale, yellowing green.
const WILLOW: V3 = [0.165, 0.2, 0.045];

/// Unit-height linden, golden all over: a straight trunk, limbs rising
/// steeply, and a tall, full oval crown of sprays.
pub fn linden() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.036),
            ([0.0, 0.03, 0.0], 0.025),
            ([0.004, 0.2, 0.002], 0.021),
            ([-0.002, 0.45, 0.0], 0.014),
            ([0.0, 0.88, 0.0], 0.003),
        ],
        8,
        rough(BARK, 5),
    );
    let whole = Crown {
        c: [0.0, 0.6, 0.0],
        r: 0.42,
    };
    let mut clouds: Vec<(V3, V3, usize)> = vec![([0.0, 0.87, 0.0], [0.13, 0.12, 0.13], 15)];
    for (tier, (y, out, r)) in [
        (0.36f32, 0.2f32, 0.14f32),
        (0.54, 0.22, 0.15),
        (0.71, 0.15, 0.14),
    ]
    .into_iter()
    .enumerate()
    {
        let n = if tier == 2 { 3 } else { 4 };
        for k in 0..n {
            let q = |i: u32| rnd(401 + tier as u32, k as u32, i);
            let a = (k as f32 + 0.5 * (tier % 2) as f32 + 0.3 * q(1)) / n as f32
                * std::f32::consts::TAU;
            let end = [a.cos() * out, y + 0.05 * (q(2) - 0.5), a.sin() * out];
            let from = [0.0, y - 0.17, 0.0];
            let mid = [end[0] * 0.5, y - 0.09, end[2] * 0.5];
            m.sweep(
                &[(from, 0.01), (mid, 0.007), (end, 0.003)],
                4,
                rough(BARK, 40 + k as u32),
            );
            clouds.push((end, [r, 0.115, r], 14));
        }
    }
    m.mat = MAT_LEAF;
    for (k, (c, r, cards)) in clouds.into_iter().enumerate() {
        m.spray_cloud(c, r, cards, 0.088, LINDEN, 0.42, 431 + k as u32, whole);
    }
    m
}

/// Unit-height weeping willow: a short, leaning trunk, boughs arching up and
/// out, and curtains of thin leaves hanging from them nearly to the ground.
pub fn willow() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.055),
            ([0.004, 0.04, 0.0], 0.04),
            ([0.02, 0.2, 0.006], 0.034),
            ([0.012, 0.42, 0.0], 0.022),
            ([0.0, 0.72, 0.0], 0.006),
        ],
        8,
        rough(BARK, 9),
    );
    let whole = Crown {
        c: [0.0, 0.6, 0.0],
        r: 0.5,
    };
    m.mat = MAT_LEAF;
    m.spray_cloud(
        [0.0, 0.85, 0.0],
        [0.24, 0.12, 0.24],
        26,
        0.095,
        WILLOW,
        0.35,
        461,
        whole,
    );
    for k in 0..11u32 {
        let q = |i: u32| rnd(467, k, i);
        let a = (k as f32 + 0.4 * q(1)) / 11.0 * std::f32::consts::TAU;
        let out = 0.27 + 0.2 * q(2);
        let top = 0.8 - 0.35 * (out - 0.27) + 0.08 * q(3);
        let end = [a.cos() * out * 0.85, top - 0.05, a.sin() * out * 0.85];
        m.mat = MAT_MATT;
        m.sweep(
            &[
                ([0.014, 0.36, 0.0], 0.014),
                (
                    [a.cos() * out * 0.45, top - 0.06, a.sin() * out * 0.45],
                    0.009,
                ),
                (end, 0.003),
            ],
            4,
            rough(BARK, 50 + k),
        );
        // Its curtains: strands of leaves side by side round the bough's
        // end, each a run of sprays that overlap, some long, some short.
        m.mat = MAT_LEAF;
        for s in 0..3u32 {
            let w = |i: u32| rnd(479, k * 3 + s, i);
            let b = a + (s as f32 - 1.0) * 0.2 + 0.12 * (w(1) - 0.5);
            let r = out * (0.86 + 0.22 * w(2));
            let drop = 0.34 + 0.34 * w(3);
            let n = (drop / 0.075).ceil() as u32;
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let y = top + 0.02 - drop * t;
                let c = [
                    b.cos() * r + 0.03 * (rnd(487, k * 3 + s, i) - 0.5),
                    y,
                    b.sin() * r + 0.03 * (rnd(488, k * 3 + s, i) - 0.5),
                ];
                let turn = b + 1.6 * (rnd(489, k * 3 + s, i) - 0.5);
                let face = norm([turn.cos(), 0.1, turn.sin()]);
                let lit = norm([b.cos(), 0.5 - 0.3 * t, b.sin()]);
                let col = hued(
                    WILLOW,
                    0.4 * (w(4) - 0.5) + 0.2 * (rnd(491, k * 3 + s, i) - 0.5),
                    1.1 - 0.4 * t,
                );
                let size = 0.098 - 0.03 * t;
                m.spray(c, face, lit, size, tinted(col), 7000 + (k * 3 + s) * 16 + i);
            }
        }
    }
    m
}

/// `tree` with its clumps of leaf made of sprays: about `cards` of them,
/// each `size` across, spread evenly over the clumps, facing as they do and
/// in their colours.
fn sprayed(tree: &Mesh, cards: usize, size: f32, seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut leaves: Vec<(V3, V3, V3, f32)> = Vec::new();
    for t in tree.v.chunks(3 * VERTEX_STRIDE) {
        if t[9] != MAT_LEAF {
            m.v.extend_from_slice(t);
            continue;
        }
        let mean = |o: usize| {
            [0, 1, 2].map(|i| (0..3).map(|k| t[k * VERTEX_STRIDE + o + i]).sum::<f32>() / 3.0)
        };
        let p = |k: usize| [0, 1, 2].map(|i| t[k * VERTEX_STRIDE + i]);
        let area = len(cross(sub(p(1), p(0)), sub(p(2), p(0))));
        leaves.push((mean(0), norm(mean(3)), mean(6), area));
    }
    let step = leaves.iter().map(|l| l.3).sum::<f32>() / cards as f32;
    let mut due = 0.5 * step;
    let mut n_out = 0;
    m.mat = MAT_LEAF;
    for &(p, n, col, area) in &leaves {
        due -= area;
        while due < 0.0 {
            due += step;
            n_out += 1;
            let q = |i: u32| rnd(seed, n_out, i);
            let jitter = [q(1) - 0.5, q(2) - 0.5, q(3) - 0.5];
            let c = add(p, add(scale(n, -0.35 * size), scale(jitter, 0.7 * size)));
            let r = size * (0.8 + 0.4 * q(4));
            let col = scale(col, 0.88 + 0.24 * q(5));
            let face = norm(add(n, scale(jitter, 1.2)));
            m.spray(c, face, n, r, col, seed + n_out);
        }
    }
    m
}

/// The common broadleaves, their leaves in sprays.
pub fn birch() -> Mesh {
    let mut m = sprayed(&mesh::birch(), 92, 0.074, 7010);
    // Thin leaf all up the middle, between its clumps.
    let whole = Crown {
        c: [0.0, 0.64, 0.0],
        r: 0.34,
    };
    m.mat = MAT_LEAF;
    let leaf = [0.1, 0.18, 0.036];
    let (c, r) = ([0.004, 0.64, 0.0], [0.115, 0.27, 0.115]);
    m.spray_cloud(c, r, 34, 0.07, leaf, 0.3, 7110, whole);
    m
}

pub fn maple() -> Mesh {
    sprayed(&mesh::maple(), 130, 0.092, 7230)
}

pub fn oak() -> Mesh {
    sprayed(&mesh::oak(), 150, 0.098, 7450)
}

pub fn broadleaf() -> Mesh {
    sprayed(&mesh::broadleaf(), 130, 0.095, 7670)
}

/// The number of the tree of `kind` as it is drawn by the lake.
pub fn in_sprays(kind: usize) -> usize {
    match kind {
        terrain::BIRCH => terrain::LAKE_BIRCH,
        terrain::MAPLE => terrain::LAKE_MAPLE,
        terrain::OAK => terrain::LAKE_OAK,
        terrain::BROADLEAF => terrain::LAKE_BROADLEAF,
        k => k,
    }
}

/// A clump of reeds, unit height and about as wide: thin blades arching
/// over, some going straw-coloured, and brown bulrush heads standing up
/// among them.
pub fn reeds() -> Mesh {
    let mut m = Mesh {
        mat: MAT_LEAF,
        ..Default::default()
    };
    for k in 0..15u32 {
        let q = |i: u32| rnd(503, k, i);
        let a = k as f32 * 2.4;
        let r = 0.38 * ((k as f32 + 0.5) / 15.0).sqrt();
        let foot = [a.cos() * r, -0.04, a.sin() * r];
        let h = 0.62 + 0.38 * q(1);
        let b = a + 1.5 * q(2);
        let lean = 0.06 + 0.16 * q(3);
        let at = |t: f32, y: f32| add(foot, [b.cos() * lean * t, y, b.sin() * lean * t]);
        let bulrush = k % 4 == 1;
        let col = lerp([0.12, 0.16, 0.035], [0.34, 0.25, 0.08], q(4));
        let lean_t = if bulrush { 0.25 } else { 1.0 };
        let path = [
            (at(0.0, 0.0), 0.012),
            (at(0.3 * lean_t, h * 0.6), 0.01),
            (at(lean_t, h), 0.002),
        ];
        m.sweep(&path, 3, |i, _| tinted(scale(col, 0.55 + 0.3 * i as f32)));
        if bulrush {
            m.sweep(
                &[(at(0.2, h * 0.84), 0.021), (at(0.24, h * 0.97), 0.021)],
                5,
                |_, _| [0.09, 0.045, 0.02],
            );
        }
    }
    m
}

// ---- building blocks --------------------------------------------------------

const PLASTER: V3 = [0.72, 0.69, 0.62];
const STONE: V3 = [0.3, 0.285, 0.26];
const SHINGLE: V3 = [0.115, 0.068, 0.052];
const COPPER: V3 = [0.14, 0.3, 0.25];
const GOLD: V3 = [0.75, 0.52, 0.16];
/// Timber dark with age, and pale where it is new or worn.
const TIMBER: V3 = [0.12, 0.07, 0.042];
const PLANK: V3 = [0.27, 0.215, 0.16];
const GLASS: V3 = [0.05, 0.065, 0.08];
const IRON: V3 = [0.025, 0.027, 0.03];
const UP: V3 = [0.0, 1.0, 0.0];

impl Mesh {
    /// A flat face, turned to look towards `out` whichever way round its
    /// corners are given.
    fn facing(&mut self, mut pts: Vec<V3>, out: V3, col: V3) {
        let n = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]));
        if dot(n, out) < 0.0 {
            pts.reverse();
        }
        for k in 1..pts.len() - 1 {
            let n = cross(sub(pts[k], pts[0]), sub(pts[k + 1], pts[0]));
            // (Nothing where corners meet, as at the head of a sail.)
            if len(n) > 1.0e-7 {
                self.tri(pts[0], pts[k], pts[k + 1], col);
            }
        }
    }

    /// A gabled roof along x over `x0..x1`, `half` out to its walls, from
    /// `y` up by `rise`, reaching `eave` beyond them; the gables below it
    /// filled with `gable`.
    #[allow(clippy::too_many_arguments)]
    fn shingled(
        &mut self,
        x0: f32,
        x1: f32,
        half: f32,
        y: f32,
        rise: f32,
        eave: f32,
        roof: V3,
        gable: V3,
    ) {
        let slope = rise / half;
        let (e, ye) = (half + eave, y - eave * slope);
        for (x, s) in [(x0, -1.0f32), (x1, 1.0)] {
            self.facing(
                vec![[x, y, -half], [x, y, half], [x, y + rise, 0.0]],
                [s, 0.0, 0.0],
                gable,
            );
        }
        let (a, b, t) = (x0 - eave, x1 + eave, 0.16);
        for s in [-1.0f32, 1.0] {
            let up = [0.0, half, s * rise];
            let (lo, hi) = ([ye, s * e], [y + rise, 0.0]);
            let p = |x: f32, q: [f32; 2], d: f32| [x, q[0] + d, q[1]];
            // Courses of shingles, each a little lighter or darker.
            let rows = 5;
            for r in 0..rows {
                let at = |t: f32| [lo[0] + (hi[0] - lo[0]) * t, lo[1] + (hi[1] - lo[1]) * t];
                let (u, v) = (at(r as f32 / rows as f32), at((r + 1) as f32 / rows as f32));
                let c = scale(roof, 0.82 + 0.4 * rnd(521, r, (x1 * 7.0) as u32));
                self.facing(vec![p(a, u, t), p(b, u, t), p(b, v, t), p(a, v, t)], up, c);
            }
            self.facing(
                vec![p(a, lo, 0.0), p(b, lo, 0.0), p(b, hi, 0.0), p(a, hi, 0.0)],
                scale(up, -1.0),
                scale(roof, 0.5),
            );
            self.facing(
                vec![p(a, lo, 0.0), p(b, lo, 0.0), p(b, lo, t), p(a, lo, t)],
                [0.0, 0.0, s],
                scale(roof, 0.7),
            );
            for (x, d) in [(a, -1.0f32), (b, 1.0)] {
                self.facing(
                    vec![p(x, lo, 0.0), p(x, hi, 0.0), p(x, hi, t), p(x, lo, t)],
                    [d, 0.0, 0.0],
                    scale(roof, 0.6),
                );
            }
        }
    }

    /// A tall window with a round head, `w` wide and `h` high, standing on
    /// `c`, in a wall that faces `out` (along x or z).
    fn arched_window(&mut self, c: V3, out: V3, w: f32, h: f32) {
        let side = [out[2].abs(), 0.0, out[0].abs()];
        for (grow, d, mat, col) in [
            (0.14f32, 0.03f32, MAT_MATT, scale(STONE, 1.5)),
            (0.0, 0.05, MAT_WINDOW, GLASS),
        ] {
            self.mat = mat;
            let (r, base) = (w / 2.0 + grow, add(c, scale(out, d)));
            let mut pts = vec![
                add(base, add(scale(side, -r), [0.0, -grow, 0.0])),
                add(base, add(scale(side, r), [0.0, -grow, 0.0])),
            ];
            for i in 0..=6 {
                let a = i as f32 / 6.0 * std::f32::consts::PI;
                pts.push(add(
                    base,
                    add(
                        scale(side, a.cos() * r),
                        [0.0, h - w / 2.0 + a.sin() * r, 0.0],
                    ),
                ));
            }
            self.facing(pts, out, col);
        }
        self.mat = MAT_MATT;
    }

    /// A wooden hull along x, `l` half its length, `w` half its beam, its
    /// sides from under the water up to `h`, rising to the bow (+x).
    fn hull(&mut self, l: f32, w: f32, h: f32, col: V3, rim: V3, inside: V3) {
        let n = 10;
        let st = |i: usize| {
            let t = -1.0 + 2.0 * i as f32 / n as f32;
            let wide = if t < 0.0 {
                1.0 - 0.38 * t * t
            } else {
                (1.0 - t.powf(2.3)).max(0.02)
            };
            (
                t * l,
                w * wide,
                h * (1.0 + 0.45 * t.max(0.0).powi(2) + 0.12 * t * t),
            )
        };
        for i in 0..n {
            let ((xa, wa, ya), (xb, wb, yb)) = (st(i), st(i + 1));
            for s in [-1.0f32, 1.0] {
                let out = [0.0, -0.2, s];
                self.facing(
                    vec![
                        [xa, -0.25, s * wa * 0.7],
                        [xb, -0.25, s * wb * 0.7],
                        [xb, yb, s * wb],
                        [xa, ya, s * wa],
                    ],
                    out,
                    col,
                );
                self.facing(
                    vec![
                        [xa, 0.1, s * wa * 0.75],
                        [xb, 0.1, s * wb * 0.75],
                        [xb, yb, s * wb * 0.95],
                        [xa, ya, s * wa * 0.95],
                    ],
                    [0.0, 0.2, -s],
                    inside,
                );
                self.facing(
                    vec![
                        [xa, ya + 0.02, s * wa * 0.92],
                        [xb, yb + 0.02, s * wb * 0.92],
                        [xb, yb + 0.02, s * (wb + 0.04)],
                        [xa, ya + 0.02, s * (wa + 0.04)],
                    ],
                    UP,
                    rim,
                );
                self.facing(
                    vec![
                        [xa, ya - 0.09, s * (wa + 0.03)],
                        [xb, yb - 0.09, s * (wb + 0.03)],
                        [xb, yb + 0.02, s * (wb + 0.04)],
                        [xa, ya + 0.02, s * (wa + 0.04)],
                    ],
                    [0.0, 0.0, s],
                    rim,
                );
            }
            self.facing(
                vec![
                    [xa, 0.1, -wa * 0.75],
                    [xb, 0.1, -wb * 0.75],
                    [xb, 0.1, wb * 0.75],
                    [xa, 0.1, wa * 0.75],
                ],
                UP,
                scale(inside, 0.8),
            );
        }
        // The flat stern.
        let (x, ws, ys) = st(0);
        self.facing(
            vec![
                [x, -0.25, -ws * 0.7],
                [x, -0.25, ws * 0.7],
                [x, ys, ws],
                [x, ys, -ws],
            ],
            [-1.0, 0.0, 0.0],
            col,
        );
    }

    /// A deck of planks across x, from `x0` to `x1`, its top at `y`, on
    /// posts that go down into the lake bed.
    fn deck(&mut self, x0: f32, x1: f32, half: f32, y: f32, z: f32) {
        let n = ((x1 - x0) / 0.42) as usize;
        let step = (x1 - x0) / n as f32;
        for k in 0..n {
            let x = x0 + k as f32 * step;
            let own = scale(
                PLANK,
                0.78 + 0.4 * rnd(541, k as u32, (z * 9.0 + 50.0) as u32),
            );
            self.cuboid(
                [x + 0.02, y - 0.07, z - half],
                [x + step - 0.02, y, z + half],
                own,
            );
        }
        for s in [-1.0f32, 1.0] {
            let e = z + s * (half - 0.12);
            self.cuboid(
                [x0, y - 0.24, e - 0.06],
                [x1, y - 0.07, e + 0.06],
                scale(PLANK, 0.55),
            );
            let posts = ((x1 - x0) / 3.4).ceil() as usize;
            for k in 0..=posts {
                let x = x0 + 0.2 + (x1 - x0 - 0.4) * k as f32 / posts as f32;
                self.tube(
                    [x, -5.0, z + s * half],
                    [x, y + 0.32, z + s * half],
                    0.09,
                    0.085,
                    6,
                    scale(PLANK, 0.6),
                );
            }
        }
    }

    /// A lantern hung or set at `c`: glass lit after dark in an iron frame.
    fn lantern(&mut self, c: V3, r: f32) {
        let [x, y, z] = c;
        self.mat = MAT_LAMP;
        self.prism(
            [x, z],
            y - r,
            y + r,
            r * 0.55,
            r * 0.8,
            6,
            0.0,
            [0.62, 0.36, 0.13],
        );
        self.mat = MAT_MATT;
        self.prism([x, z], y + r, y + r * 1.75, r * 1.05, r * 0.1, 6, 0.0, IRON);
        self.prism([x, z], y - r * 1.2, y - r, r * 0.35, r * 0.62, 6, 0.0, IRON);
    }
}

/// `tree`, its leaves tinted, with its parts laid down as they are.
fn turned_tree(tree: &Mesh, turn: f32, tint: V3) -> Mesh {
    let mut m = turned(tree, turn);
    for v in m.v.chunks_mut(VERTEX_STRIDE) {
        if v[6] < 0.0 {
            for i in 0..3 {
                v[6 + i] *= tint[i];
            }
        }
    }
    m
}

// ---- what stands in and round the lake --------------------------------------

/// The island: a wooded rock with a white church on it, its tower capped
/// in green copper, a wall round the churchyard and broad steps down to the
/// water. About 60 m long, the cross 40 m up. From far off (not `fine`)
/// its trees are simpler.
pub fn church_isle(fine: bool) -> Mesh {
    let mut m = Mesh::default();
    islet(&mut m, 31.0, 21.0, 5.2, 551, fine);
    let y = 4.6;
    // The churchyard's wall and its paving.
    m.prism([0.0, 0.0], 1.0, y, 16.8, 16.0, 14, 0.2, scale(STONE, 1.1));
    m.prism(
        [0.0, 0.0],
        y,
        y + 0.7,
        16.1,
        16.1,
        14,
        0.2,
        scale(STONE, 1.35),
    );
    m.prism(
        [0.0, 0.0],
        y + 0.7,
        y + 0.72,
        15.5,
        15.5,
        14,
        0.2,
        [0.1, 0.14, 0.045],
    );
    // The steps, down to a landing at the water on +z.
    for k in 0..16 {
        let t = k as f32;
        let top = y + 0.72 - 0.33 * t;
        m.cuboid(
            [-2.6, -2.0, 14.0 + 0.62 * t],
            [2.6, top, 14.0 + 0.62 * (t + 1.0)],
            scale(STONE, 1.35 + 0.18 * (k % 2) as f32),
        );
    }
    for s in [-1.0f32, 1.0] {
        m.cuboid(
            [s * 2.9 - 0.3, -2.0, 14.0],
            [s * 2.9 + 0.3, 1.1, 24.6],
            scale(STONE, 1.2),
        );
    }
    let base = y + 0.7;
    // Nave along x, a round-ended choir at its west, the tower at its east.
    let (hz, wall, x0, x1) = (4.3f32, 7.2f32, -8.0f32, 6.0f32);
    m.cuboid([x0, base - 0.4, -hz], [x1, base + wall, hz], PLASTER);
    m.cuboid(
        [x0 - 0.12, base - 0.4, -hz - 0.12],
        [x1, base + 0.7, hz + 0.12],
        scale(STONE, 1.2),
    );
    m.shingled(x0, x1, hz, base + wall, 5.0, 0.5, SHINGLE, PLASTER);
    m.prism(
        [x0, 0.0],
        base - 0.4,
        base + wall - 1.2,
        3.5,
        3.5,
        10,
        0.0,
        PLASTER,
    );
    m.prism(
        [x0, 0.0],
        base + wall - 1.35,
        base + wall + 1.9,
        3.95,
        0.1,
        10,
        0.0,
        SHINGLE,
    );
    for x in [-5.6f32, -2.4, 0.8, 3.8] {
        for s in [-1.0f32, 1.0] {
            m.arched_window([x, base + 2.4, s * hz], [0.0, 0.0, s], 1.05, 3.3);
        }
    }
    // The tower: white, banded in stone, a bell opening each way, a clock
    // below it, and over them the copper cap: a bulb, a lantern, a spire.
    let (tx, r, top) = (8.2f32, 2.7f32, base + 17.5);
    m.cuboid([tx - r, base - 0.4, -r], [tx + r, top, r], PLASTER);
    for (yb, h) in [
        (base - 0.4, 1.1),
        (base + 8.4, 0.35),
        (base + 12.1, 0.35),
        (top - 0.3, 0.55),
    ] {
        m.cuboid(
            [tx - r - 0.16, yb, -r - 0.16],
            [tx + r + 0.16, yb + h, r + 0.16],
            scale(STONE, 1.6),
        );
    }
    for (out, at) in [
        ([0.0, 0.0, 1.0], [tx, 0.0, r]),
        ([0.0, 0.0, -1.0], [tx, 0.0, -r]),
        ([1.0, 0.0, 0.0], [tx + r, 0.0, 0.0]),
        ([-1.0, 0.0, 0.0], [tx - r, 0.0, 0.0]),
    ] {
        m.arched_window(add(at, [0.0, base + 13.2, 0.0]), out, 1.3, 3.0);
        let c = add(add(at, scale(out, 0.04)), [0.0, base + 10.5, 0.0]);
        m.disc(c, 1.12, out, 16, GOLD);
        m.disc(add(c, scale(out, 0.02)), 0.95, out, 16, [0.03, 0.035, 0.05]);
        let side = [out[2].abs(), 0.0, out[0].abs()];
        let hand = add(c, scale(out, 0.04));
        for (dx, dy) in [(0.32f32, 0.38f32), (-0.1, 0.72)] {
            let tip = add(hand, add(scale(side, dx), [0.0, dy, 0.0]));
            m.tube(hand, tip, 0.05, 0.035, 4, GOLD);
        }
    }
    m.mat = MAT_GLOSS;
    let bulb = [
        (0.0f32, 3.1f32),
        (0.5, 2.9),
        (1.2, 3.05),
        (2.2, 2.75),
        (3.1, 1.75),
        (3.7, 1.1),
        (4.1, 1.05),
        (5.6, 1.0),
        (5.8, 1.35),
        (6.4, 1.1),
        (7.4, 0.42),
        (10.6, 0.07),
    ];
    for w in bulb.windows(2) {
        let c = scale(COPPER, 0.85 + 0.03 * w[0].0);
        m.prism(
            [tx, 0.0],
            top + 0.25 + w[0].0,
            top + 0.25 + w[1].0,
            w[0].1,
            w[1].1,
            10,
            0.0,
            c,
        );
    }
    let cross_y = top + 10.8;
    m.ellipsoid_in(
        [tx, cross_y + 0.1, 0.0],
        [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]],
        [0.26, 0.26, 0.26],
        4,
        6,
        GOLD,
    );
    m.cuboid(
        [tx - 0.07, cross_y, -0.07],
        [tx + 0.07, cross_y + 2.0, 0.07],
        GOLD,
    );
    m.cuboid(
        [tx - 0.07, cross_y + 1.25, -0.55],
        [tx + 0.07, cross_y + 1.4, 0.55],
        GOLD,
    );
    m.mat = MAT_MATT;
    // A low priest's house at the other end, and lanterns by the steps.
    m.cuboid(
        [-13.0, base - 0.4, -11.0],
        [-6.0, base + 3.4, -6.4],
        scale(PLASTER, 0.92),
    );
    let mut house = Mesh::default();
    house.shingled(
        -3.5,
        3.5,
        2.3,
        0.0,
        2.6,
        0.45,
        SHINGLE,
        scale(PLASTER, 0.92),
    );
    m.place(&house, [-9.5, base + 3.4, -8.7], 1.0);
    for x in [-11.4f32, -9.5, -7.6] {
        m.arched_window([x, base + 1.0, -6.4], [0.0, 0.0, 1.0], 0.8, 1.5);
    }
    for s in [-1.0f32, 1.0] {
        m.cuboid(
            [s * 2.9 - 0.2, 1.0, 24.0],
            [s * 2.9 + 0.2, 1.7, 24.4],
            scale(STONE, 1.5),
        );
        m.lantern([s * 2.9, 2.05, 24.2], 0.3);
    }
    // Trees round the churchyard, gold and green, clear of the steps.
    let spots = [
        (-22.0f32, 5.0f32, 13.0f32, 0),
        (-19.0, -8.5, 15.5, 1),
        (-24.5, -2.5, 10.5, 2),
        (-11.0, -15.0, 13.5, 0),
        (-2.0, -17.5, 14.5, 1),
        (8.0, -15.5, 12.5, 2),
        (17.5, -8.0, 14.0, 0),
        (22.5, 1.0, 11.5, 1),
        (16.0, 9.5, 11.0, 2),
        (-15.0, 11.5, 10.5, 1),
        (-8.0, 15.2, 8.5, 0),
        (9.5, 15.0, 8.0, 0),
    ];
    trees(&mut m, &spots, 2.4, fine);
    m
}

/// A small wooded islet, about 26 m across.
pub fn wood_isle(fine: bool) -> Mesh {
    let mut m = Mesh::default();
    islet(&mut m, 12.5, 9.0, 2.6, 577, fine);
    let spots = [
        (-4.5f32, -1.0f32, 14.0f32, 1),
        (1.5, 1.8, 11.0, 0),
        (5.5, -1.8, 12.5, 1),
        (-1.0, -4.2, 9.5, 2),
        (-8.0, 1.8, 7.5, 0),
    ];
    trees(&mut m, &spots, 1.0, fine);
    m
}

/// The rock and grass of an islet, `rx` by `rz` metres and `h` high.
fn islet(m: &mut Mesh, rx: f32, rz: f32, h: f32, seed: u32, fine: bool) {
    let n = (rx * 1.05) as u32 + 6;
    for k in 0..n {
        let q = |i: u32| rnd(seed, k, i);
        let a = (k as f32 + 0.5 * q(1)) / n as f32 * std::f32::consts::TAU;
        let size = (0.07 + 0.06 * q(2)) * rx + 0.6;
        m.boulder(
            [a.cos() * rx * 0.93, -0.2 + 0.4 * q(3), a.sin() * rz * 0.93],
            [size * 1.2, size * (0.5 + 0.4 * q(4)), size],
            if fine { 5 } else { 3 },
            if fine { 7 } else { 5 },
            scale(STONE, 0.55 + 0.35 * q(5)),
            seed + 100 + k,
        );
    }
    let (r, s) = if fine { (8, 20) } else { (5, 12) };
    m.boulder(
        [0.0, -0.6, 0.0],
        [rx, h, rz],
        r,
        s,
        [0.085, 0.13, 0.035],
        seed + 1,
    );
}

/// Trees at `spots` (x, z, height, kind: linden, pine, or birch turned
/// gold), their feet at `y`.
fn trees(m: &mut Mesh, spots: &[(f32, f32, f32, usize)], y: f32, fine: bool) {
    let kinds = if fine {
        [linden(), mesh::pine(), birch()]
    } else {
        [
            mesh::broadleaf_far(),
            mesh::pine_far(),
            mesh::broadleaf_far(),
        ]
    };
    for (i, &(x, z, h, kind)) in spots.iter().enumerate() {
        let b = rnd(587, i as u32, 0);
        let gold = [5.4, 1.65, 0.7];
        let tint = match (kind, fine) {
            (1, _) => [1.0; 3],
            (0, true) => [0.85 + 0.25 * b, 0.8 + 0.35 * b, 0.9],
            _ => scale(gold, 0.8 + 0.3 * b),
        };
        m.place(
            &turned_tree(&kinds[kind], b * 6.0, tint),
            [x, y - 0.6, z],
            h,
        );
    }
}

/// A boathouse on stilts, its foot at the water's edge and reaching out
/// (+x) over the lake: dark boards, a shingled roof, a balcony hung with
/// red geraniums over the open boat door, lit windows after dark, and a
/// rowing boat beside its landing.
pub fn boathouse() -> Mesh {
    let mut m = Mesh::default();
    let (x0, x1, hz, y, wall) = (1.0f32, 10.5f32, 3.1f32, 0.75f32, 3.5f32);
    m.deck(-4.5, 12.6, 1.0, y, hz + 1.0);
    for x in [x0 + 0.2, 4.2, 7.4, x1 - 0.2] {
        for z in [-hz + 0.2, hz - 0.2] {
            m.tube([x, -5.0, z], [x, y, z], 0.16, 0.15, 7, scale(TIMBER, 0.8));
        }
    }
    // Boards, each its own shade; the end towards the lake open below.
    let boards = |m: &mut Mesh, a: V3, b: V3, out: V3, y0: f32, y1: f32| {
        let l = len(sub(b, a));
        let n = (l / 0.42) as usize;
        for k in 0..n {
            let at = |i: usize| lerp(a, b, i as f32 / n as f32);
            let (p, q) = (at(k), at(k + 1));
            let c = scale(
                TIMBER,
                0.75 + 0.6 * rnd(601, k as u32, (y0 * 10.0 + a[2] * 3.0 + 40.0) as u32),
            );
            m.facing(
                vec![
                    [p[0], y0, p[2]],
                    [q[0], y0, q[2]],
                    [q[0], y1, q[2]],
                    [p[0], y1, p[2]],
                ],
                out,
                c,
            );
        }
    };
    let (yt, ym) = (y + wall, y + 1.0);
    for s in [-1.0f32, 1.0] {
        boards(
            &mut m,
            [x0, 0.0, s * hz],
            [x1, 0.0, s * hz],
            [0.0, 0.0, s],
            y - 0.25,
            yt,
        );
    }
    boards(
        &mut m,
        [x0, 0.0, -hz],
        [x0, 0.0, hz],
        [-1.0, 0.0, 0.0],
        y - 0.25,
        yt,
    );
    boards(
        &mut m,
        [x1, 0.0, -hz],
        [x1, 0.0, hz],
        [1.0, 0.0, 0.0],
        y + 2.3,
        yt,
    );
    for s in [-1.0f32, 1.0] {
        boards(
            &mut m,
            [x1, 0.0, s * hz],
            [x1, 0.0, s * 1.6],
            [1.0, 0.0, 0.0],
            y - 0.25,
            y + 2.3,
        );
    }
    // The dark inside, seen through the open door.
    m.facing(
        vec![
            [x1 - 1.2, 0.0, -hz],
            [x1 - 1.2, 0.0, hz],
            [x1 - 1.2, y + 2.3, hz],
            [x1 - 1.2, y + 2.3, -hz],
        ],
        [1.0, 0.0, 0.0],
        [0.012, 0.01, 0.009],
    );
    m.shingled(x0, x1, hz, yt, 3.0, 0.8, SHINGLE, scale(TIMBER, 1.2));
    // Windows: white frames, shutters, flowers.
    let window = |m: &mut Mesh, c: V3, out: V3| {
        let side = [out[2].abs(), 0.0, out[0].abs()];
        let rect = |m: &mut Mesh, off: f32, w: f32, h: f32, d: f32, col: V3| {
            let at = add(add(c, scale(out, d)), scale(side, off));
            m.facing(
                vec![
                    add(at, add(scale(side, -w), [0.0, -h, 0.0])),
                    add(at, add(scale(side, w), [0.0, -h, 0.0])),
                    add(at, add(scale(side, w), [0.0, h, 0.0])),
                    add(at, add(scale(side, -w), [0.0, h, 0.0])),
                ],
                out,
                col,
            );
        };
        rect(m, 0.0, 0.56, 0.66, 0.04, [0.68, 0.66, 0.6]);
        for s in [-1.0f32, 1.0] {
            rect(m, s * 0.83, 0.26, 0.64, 0.05, [0.05, 0.13, 0.075]);
        }
        m.mat = MAT_WINDOW;
        for s in [-1.0f32, 1.0] {
            rect(m, s * 0.25, 0.215, 0.56, 0.07, GLASS);
        }
        m.mat = MAT_MATT;
        geraniums(
            m,
            add(c, add(scale(out, 0.2), [0.0, -0.82, 0.0])),
            side,
            0.8,
        );
    };
    for x in [3.2f32, 6.8] {
        for s in [-1.0f32, 1.0] {
            window(&mut m, [x, ym + 1.0, s * hz], [0.0, 0.0, s]);
        }
    }
    window(&mut m, [x1, yt + 0.75, 0.0], [1.0, 0.0, 0.0]);
    // The balcony under it.
    let yb = y + 2.55;
    m.cuboid(
        [x1, yb - 0.12, -2.5],
        [x1 + 1.1, yb, 2.5],
        scale(TIMBER, 1.3),
    );
    m.cuboid(
        [x1 + 1.0, yb + 0.8, -2.5],
        [x1 + 1.1, yb + 0.9, 2.5],
        scale(TIMBER, 1.5),
    );
    for k in 0..=12 {
        let z = -2.45 + 4.9 * k as f32 / 12.0;
        m.cuboid(
            [x1 + 1.02, yb, z - 0.03],
            [x1 + 1.08, yb + 0.8, z + 0.03],
            scale(TIMBER, 1.5),
        );
    }
    geraniums(&mut m, [x1 + 1.2, yb + 0.55, 0.0], [0.0, 0.0, 1.0], 2.3);
    m.lantern([x1 + 0.35, y + 2.1, 2.2], 0.2);
    m.tube(
        [11.9, y, hz + 1.8],
        [11.9, y + 2.3, hz + 1.8],
        0.05,
        0.04,
        6,
        IRON,
    );
    m.lantern([11.9, y + 2.5, hz + 1.8], 0.2);
    m.place(&turned(&rowboat(), 0.12), [7.2, 0.0, hz + 3.1], 1.0);
    m
}

/// A box of red geraniums, `half` long each way along `side`.
fn geraniums(m: &mut Mesh, c: V3, side: V3, half: f32) {
    let across = [side[2], 0.0, side[0]];
    let e = add(scale(side, half), scale(across, 0.1));
    m.cuboid(
        [c[0] - e[0], c[1] - 0.09, c[2] - e[2]],
        [c[0] + e[0], c[1] + 0.09, c[2] + e[2]],
        scale(TIMBER, 1.4),
    );
    let n = (half * 5.0).max(5.0) as u32;
    for k in 0..n {
        let t = -1.0 + 2.0 * (k as f32 + 0.5) / n as f32;
        let q = rnd(613, k, (half * 10.0) as u32);
        let col = if k % 3 == 1 {
            [0.05, 0.12, 0.03]
        } else {
            [0.6 + 0.2 * q, 0.03, 0.04]
        };
        m.boulder(
            add(c, add(scale(side, t * half), [0.0, 0.16 + 0.05 * q, 0.0])),
            [0.15, 0.14, 0.15],
            3,
            5,
            col,
            620 + k,
        );
    }
}

/// A jetty from the shore out over the water (+x), 15 m long, with a boat
/// either side, a bench and a lantern at its end.
pub fn jetty() -> Mesh {
    let mut m = Mesh::default();
    let y = 0.62;
    m.deck(-5.0, 13.0, 0.95, y, 0.0);
    m.deck(11.0, 14.6, 2.4, y + 0.01, 0.0);
    m.cuboid(
        [13.7, y + 0.42, -1.2],
        [14.15, y + 0.5, 1.2],
        scale(PLANK, 1.2),
    );
    for z in [-1.0f32, 1.0] {
        m.cuboid(
            [13.75, y, z - 0.05],
            [14.1, y + 0.42, z + 0.05],
            scale(PLANK, 0.8),
        );
    }
    m.tube([14.3, y, -2.1], [14.3, y + 2.2, -2.1], 0.05, 0.04, 6, IRON);
    m.lantern([14.3, y + 2.42, -2.1], 0.2);
    let boat = rowboat();
    m.place(&turned(&boat, 0.1), [6.4, 0.0, 2.1], 1.0);
    m.place(&turned(&boat, 3.0), [3.6, 0.0, -2.05], 0.95);
    m
}

/// A rowing boat, 4.6 m long, its oars shipped.
pub fn rowboat() -> Mesh {
    let mut m = Mesh::default();
    let wood = [0.34, 0.15, 0.06];
    m.mat = MAT_GLOSS;
    m.hull(2.3, 0.72, 0.42, wood, [0.5, 0.3, 0.13], scale(PLANK, 1.35));
    m.mat = MAT_MATT;
    for x in [-1.5f32, -0.2, 1.0] {
        let w = if x > 0.5 { 0.52 } else { 0.62 };
        m.cuboid([x - 0.15, 0.3, -w], [x + 0.15, 0.35, w], [0.42, 0.27, 0.13]);
    }
    for s in [-1.0f32, 1.0] {
        m.tube(
            [-1.7, 0.42, s * 0.3],
            [1.2, 0.5, s * 0.36],
            0.025,
            0.025,
            4,
            [0.5, 0.36, 0.2],
        );
    }
    m
}

/// A small sailing yacht, its white sails drawing: 8 m long, the mast 10 m.
pub fn sailboat() -> Mesh {
    let mut m = Mesh {
        mat: MAT_GLOSS,
        ..Default::default()
    };
    m.hull(
        4.0,
        1.15,
        0.85,
        [0.78, 0.78, 0.76],
        [0.04, 0.1, 0.24],
        [0.45, 0.28, 0.14],
    );
    m.cuboid([-0.4, 0.6, -0.62], [1.7, 1.3, 0.62], [0.72, 0.72, 0.7]);
    m.mat = MAT_MATT;
    m.tube(
        [0.6, 0.5, 0.0],
        [0.6, 10.4, 0.0],
        0.07,
        0.04,
        6,
        [0.5, 0.5, 0.5],
    );
    m.tube(
        [0.6, 1.65, 0.0],
        [-3.4, 1.6, 0.75],
        0.05,
        0.04,
        5,
        [0.5, 0.5, 0.5],
    );
    // Each sail bellies to leeward (+z): strips up it, both sides.
    let sail = |m: &mut Mesh, tack: V3, clew: V3, head: V3, belly: f32| {
        let n = 7;
        let p = |i: usize, j: usize| {
            let (u, t) = (i as f32 / 4.0, j as f32 / n as f32);
            let luff = lerp(tack, head, t);
            let leech = lerp(clew, head, t);
            let mut q = lerp(luff, leech, u);
            q[2] += belly * (u * (1.0 - u) * 4.0) * (1.0 - t) * (0.4 + 1.2 * t);
            q
        };
        for j in 0..n {
            for i in 0..4 {
                let quad = vec![p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
                m.facing(quad.clone(), [0.0, 0.0, 1.0], [0.84, 0.83, 0.79]);
                m.facing(quad, [0.0, 0.0, -1.0], [0.8, 0.8, 0.78]);
            }
        }
    };
    sail(
        &mut m,
        [0.5, 1.75, 0.0],
        [-3.3, 1.75, 0.75],
        [0.55, 10.2, 0.0],
        0.55,
    );
    sail(
        &mut m,
        [3.9, 1.35, 0.0],
        [0.3, 1.6, 0.85],
        [0.75, 9.0, 0.0],
        0.6,
    );
    m
}

/// A family of swans: two white ones and a pair of grey young behind them.
pub fn swans() -> Mesh {
    let mut m = Mesh::default();
    for (x, z, turn, s, white) in [
        (0.0f32, 0.0f32, 0.2f32, 1.0f32, true),
        (-1.9, 1.3, -0.15, 0.94, true),
        (-3.2, 0.1, 0.1, 0.62, false),
        (-4.1, 1.1, 0.35, 0.6, false),
    ] {
        m.place(&turned(&swan(white), turn), [x, 0.0, z], s);
    }
    m
}

/// One swan, swimming towards +x, its head about 0.95 m up.
fn swan(white: bool) -> Mesh {
    let mut m = Mesh::default();
    let c = if white {
        [0.86, 0.86, 0.84]
    } else {
        [0.36, 0.33, 0.3]
    };
    let axes = [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]];
    m.ellipsoid_in([0.0, 0.14, 0.0], axes, [0.56, 0.24, 0.29], 7, 12, c);
    // Wings folded over the back, lifted a little, meeting at the tail.
    for s in [-1.0f32, 1.0] {
        let out = norm([0.0, 1.0, s * 0.55]);
        let fwd = norm([1.0, -0.12, s * 0.12]);
        let side = cross(fwd, out);
        m.ellipsoid_in(
            [-0.12, 0.27, s * 0.13],
            [fwd, out, side],
            [0.47, 0.13, 0.17],
            5,
            9,
            c,
        );
    }
    m.ellipsoid_in(
        [-0.55, 0.28, 0.0],
        [
            norm([1.0, -0.5, 0.0]),
            norm([0.5, 1.0, 0.0]),
            [0.0, 0.0, 1.0],
        ],
        [0.2, 0.05, 0.1],
        4,
        7,
        c,
    );
    m.sweep(
        &[
            ([0.38, 0.18, 0.0], 0.115),
            ([0.55, 0.34, 0.0], 0.075),
            ([0.54, 0.56, 0.0], 0.053),
            ([0.48, 0.74, 0.0], 0.048),
            ([0.53, 0.89, 0.0], 0.05),
            ([0.62, 0.92, 0.0], 0.05),
        ],
        8,
        |_, _| c,
    );
    m.ellipsoid_in([0.64, 0.91, 0.0], axes, [0.095, 0.062, 0.055], 5, 8, c);
    let beak = if white {
        [0.75, 0.24, 0.03]
    } else {
        [0.12, 0.11, 0.11]
    };
    m.sweep(
        &[([0.71, 0.905, 0.0], 0.033), ([0.86, 0.865, 0.0], 0.014)],
        5,
        |_, _| beak,
    );
    m.ellipsoid_in(
        [0.72, 0.93, 0.0],
        axes,
        [0.03, 0.025, 0.045],
        3,
        6,
        [0.015, 0.015, 0.015],
    );
    m
}

/// Water lilies: a drift of round leaves lying on the water, about 11 m
/// across, some reddening, with white and pink flowers among them.
pub fn lilies() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..62u32 {
        let q = |i: u32| rnd(641, k, i);
        let a = k as f32 * 2.399_963 + q(1);
        let r = 5.4 * ((k as f32 + 0.5) / 62.0).sqrt();
        let c = [a.cos() * r, 0.035 + 0.012 * q(2), a.sin() * r * 0.75];
        let size = 0.22 + 0.2 * q(3);
        let green = lerp([0.05, 0.13, 0.03], [0.2, 0.16, 0.035], q(4) * q(4));
        // A disc with its notch, tilted a hair.
        let turn = 6.3 * q(5);
        let n = 8;
        let rim = |i: usize| {
            let b = turn + 0.25 + (std::f32::consts::TAU - 0.5) * i as f32 / n as f32;
            add(c, [b.cos() * size, 0.02 * (b - turn).sin(), b.sin() * size])
        };
        for i in 0..n {
            m.facing(
                vec![c, rim(i), rim(i + 1)],
                UP,
                scale(green, 0.9 + 0.2 * (i % 2) as f32),
            );
        }
        if q(6) < 0.2 {
            let col = if q(7) < 0.6 {
                [0.82, 0.8, 0.76]
            } else {
                [0.75, 0.32, 0.45]
            };
            let f = add(c, [0.0, 0.05, 0.0]);
            for i in 0..12 {
                let ring = (i / 6) as f32;
                let b = (i as f32 + 0.5 * ring) * std::f32::consts::TAU / 6.0;
                let d = [b.cos(), 0.0, b.sin()];
                let s = [-b.sin() * 0.045, 0.0, b.cos() * 0.045];
                let mid = add(f, add(scale(d, 0.09), [0.0, 0.03 + 0.05 * ring, 0.0]));
                let tip = add(
                    f,
                    add(scale(d, 0.17 - 0.05 * ring), [0.0, 0.08 + 0.09 * ring, 0.0]),
                );
                m.facing(vec![f, add(mid, s), tip, sub(mid, s)], UP, col);
            }
            m.prism(
                [f[0], f[2]],
                f[1] + 0.02,
                f[1] + 0.09,
                0.04,
                0.03,
                5,
                0.0,
                [0.8, 0.5, 0.04],
            );
        }
    }
    m
}

/// The gate that carries a kilometre: two stout timber posts on stone
/// feet, braced to a beam under a little shingled roof, and a carved board
/// hung between them. The lettering goes where Japan's does
/// (`landmarks::BOARD_Y`, `BOARD_Z`).
pub fn timber_gate() -> Mesh {
    let mut m = Mesh::default();
    let post = scale(TIMBER, 1.5);
    for s in [-1.0f32, 1.0] {
        let x = s * 5.75;
        m.prism([x, 0.0], -3.0, 0.55, 0.5, 0.42, 8, 0.4, scale(STONE, 1.2));
        m.cuboid([x - 0.21, 0.5, -0.21], [x + 0.21, 7.5, 0.21], post);
        // The braces, from post to beam.
        for (dx, dy) in [(-s, 1.45f32), (s * 0.45, 0.7)] {
            m.tube(
                [x, 7.3 - dy, 0.0],
                [x + dx * 1.35, 7.35, 0.0],
                0.11,
                0.11,
                6,
                post,
            );
        }
        geraniums(&mut m, [x, 1.75, 0.34], [1.0, 0.0, 0.0], 0.42);
        // A lantern under the beam each side.
        m.tube(
            [s * 4.9, 5.4, 0.0],
            [s * 4.9, 5.1, 0.0],
            0.015,
            0.015,
            4,
            IRON,
        );
        m.lantern([s * 4.9, 4.72, 0.0], 0.2);
    }
    m.cuboid([-6.9, 7.3, -0.19], [6.9, 7.66, 0.19], post);
    m.shingled(-6.9, 6.9, 0.75, 7.66, 0.62, 0.22, SHINGLE, post);
    m.cuboid([-5.36, 5.36, -0.12], [5.36, 7.12, 0.12], scale(PLANK, 1.15));
    m.cuboid([-5.2, 5.5, -0.15], [5.2, 6.98, 0.15], scale(TIMBER, 0.7));
    for x in [-3.8f32, 0.0, 3.8] {
        m.cuboid([x - 0.05, 7.05, -0.05], [x + 0.05, 7.35, 0.05], IRON);
    }
    m
}

/// A pair of iron street lamps, one each side of the road.
pub fn lamps() -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0f32, 1.0] {
        let x = s * 5.3;
        m.prism([x, 0.0], -2.0, 0.5, 0.17, 0.12, 8, 0.0, IRON);
        m.tube([x, 0.45, 0.0], [x, 3.7, 0.0], 0.06, 0.045, 7, IRON);
        m.sweep(
            &[
                ([x, 3.45, 0.0], 0.035),
                ([x - s * 0.1, 3.95, 0.0], 0.03),
                ([x - s * 0.4, 4.15, 0.0], 0.027),
                ([x - s * 0.68, 4.05, 0.0], 0.024),
            ],
            5,
            |_, _| IRON,
        );
        m.lantern([x - s * 0.68, 3.68, 0.0], 0.21);
    }
    m
}

// ---- where they go ----------------------------------------------------------

/// Everything along the route `geo` is.
pub fn place(geo: &RouteGeo, side: f64) -> Vec<Wonder> {
    let route = &geo.route;
    let seed = route.seed;
    let mut out: Vec<Wonder> = Vec::new();
    for s in &geo.stretches {
        let n = ((s.to - s.from) / 44.0) as usize;
        for k in 0..n {
            let d = s.from + (k as f64 + 0.5) * 44.0;
            // Not at a kilometre's gate.
            if (d / 1000.0 - (d / 1000.0).round()).abs() < 0.012 {
                continue;
            }
            let p = route.at(d);
            out.push(Wonder {
                model: wonders::STREET_LAMPS,
                at: [p.x, p.ele, p.z],
                rot: -p.heading as f32,
                scale: [1.0; 2],
                reach: 6.5,
            });
        }
    }
    let Some(level) = geo.water_level else {
        return out;
    };
    let beside = |d: f64, off: f64| {
        let p = route.at(d);
        (
            p.x + side * off * p.heading.cos(),
            p.z - side * off * p.heading.sin(),
        )
    };
    let wet = |d: f64, off: f64| {
        let (x, z) = beside(d, off);
        geo.sample(x, z).water
    };
    // The water's edge beside the road at `d`: how far off it is.
    let shore = |d: f64| {
        (18..70)
            .map(|k| k as f64 * 0.5)
            .find(|&o| wet(d, o) && wet(d, o + 5.0) && wet(d, o + 16.0))
    };
    let facing = |d: f64| {
        let turn = if side < 0.0 {
            std::f64::consts::PI
        } else {
            0.0
        };
        (turn - route.at(d).heading) as f32
    };
    let clear = |out: &[Wonder], x: f64, z: f64, r: f64| {
        out.iter()
            .all(|w| (x - w.at[0]).hypot(z - w.at[2]) > r + w.reach as f64)
    };
    // The church's island: ahead across the water as the ride sets out, and
    // again every six kilometres or so.
    let mut d = 330.0;
    while d < route.length - 300.0 {
        let spot = (0..14).find_map(|ahead| {
            [185.0, 215.0, 250.0, 150.0].into_iter().find_map(|off| {
                let at = d + 45.0 * ahead as f64;
                let (x, z) = beside(at, off);
                (geo.sample(x, z).water && geo.nearest(x, z).dist > 120.0).then_some((at, x, z))
            })
        });
        if let Some((at, x, z)) = spot {
            out.push(Wonder {
                model: wonders::CHURCH_ISLE,
                at: [x, level, z],
                // The steps towards the road, a little turned.
                rot: facing(at) - std::f32::consts::FRAC_PI_2 + 0.35,
                scale: [1.0; 2],
                reach: 44.0,
            });
        }
        d += 5600.0 + 900.0 * Rng::new(d as i64, 3, seed + 641).next();
    }
    // Along the shore: boathouses, jetties, swans, and lilies in the quiet
    // water. (Between the avenues' trees they would hardly be seen.)
    for (model, step, share, off, reach, apart) in [
        (wonders::BOATHOUSE, 640.0, 0.62, 0.0, 14.0, 60.0),
        (wonders::JETTY, 310.0, 0.55, 0.0, 15.0, 35.0),
        (wonders::SWANS, 240.0, 0.6, 9.0, 5.0, 4.0),
        (wonders::LILIES, 90.0, 0.55, 8.0, 6.0, 1.0),
    ] {
        for k in 0..(route.length / step) as i64 {
            let mut rng = Rng::new(k, model as i64, seed + 653);
            // One of each soon after the start.
            if rng.next() > share && k > 0 {
                continue;
            }
            let d = (k as f64 + 0.2 + 0.6 * rng.next()) * step;
            if geo.stretches.iter().any(|s| s.at(d, 1.0) > 0.0) && off == 0.0 {
                continue;
            }
            let Some(edge) = shore(d) else { continue };
            let (far, turn) = (rng.next(), rng.next());
            let o = if off > 0.0 {
                edge + off + 9.0 * far
            } else {
                edge
            };
            let (x, z) = beside(d, o);
            if !geo.sample(beside(d, o + 1.0).0, beside(d, o + 1.0).1).water
                || geo.nearest(x, z).dist < 0.85 * o
                || !clear(&out, x, z, apart)
            {
                continue;
            }
            out.push(Wonder {
                model,
                at: [x, level, z],
                rot: if off > 0.0 {
                    (turn * TAU) as f32
                } else {
                    facing(d)
                },
                scale: [1.0; 2],
                reach,
            });
        }
    }
    // Out on the lake, a cell of it each: islets, sails, rowing boats.
    for (model, size, share, near, far, reach, apart) in [
        (wonders::WOOD_ISLE, 520.0, 0.5, 130.0, 1700.0, 16.0, 60.0),
        (wonders::SAILBOAT, 300.0, 0.34, 90.0, 1500.0, 10.0, 30.0),
        (wonders::ROWBOAT, 230.0, 0.3, 45.0, 500.0, 3.0, 12.0),
    ] {
        let mut seen = std::collections::HashSet::new();
        let mut d = 0.0;
        while d < route.length {
            let mut off = near;
            while off < far {
                let (x, z) = beside(d, off);
                let cell = ((x / size).floor() as i64, (z / size).floor() as i64);
                off += size * 0.5;
                if !seen.insert(cell) {
                    continue;
                }
                let mut rng = Rng::new(cell.0, cell.1, seed + 670 + model as u64);
                if rng.next() > share {
                    continue;
                }
                let x = (cell.0 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let z = (cell.1 as f64 + 0.15 + 0.7 * rng.next()) * size;
                let dist = geo.nearest(x, z).dist;
                if dist < near
                    || dist > far + size
                    || !geo.sample(x, z).water
                    || !clear(&out, x, z, apart)
                {
                    continue;
                }
                let s = if model == wonders::WOOD_ISLE {
                    0.8 + 0.9 * rng.next() as f32
                } else {
                    1.0
                };
                out.push(Wonder {
                    model,
                    at: [x, level, z],
                    rot: (rng.next() * TAU) as f32,
                    scale: [s; 2],
                    reach: reach * s,
                });
            }
            d += 60.0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Scenery;
    use crate::routegen::{Hills, RandomRoute};

    fn routes() -> Vec<Route> {
        let mut routes: Vec<Route> = crate::route::builtin()
            .into_iter()
            .filter(|r| r.scenery == Scenery::Lake)
            .collect();
        for shape in crate::route::Shape::ALL {
            for (seed, km) in [(1, 5), (2, 15), (4, 30)] {
                let r = RandomRoute {
                    seed,
                    scenery: Scenery::Lake,
                    km,
                    hills: Hills::Hilly,
                    shape,
                }
                .route();
                routes.extend([r.reversed(), r]);
            }
        }
        routes
    }

    /// The built-in route has all of them, and no more than can be drawn.
    #[test]
    fn the_lake_route_has_its_things() {
        let geo = RouteGeo::new(&routes()[0]);
        for (model, lo, hi) in [
            (wonders::CHURCH_ISLE, 2, 4),
            (wonders::WOOD_ISLE, 4, 40),
            (wonders::BOATHOUSE, 4, 25),
            (wonders::JETTY, 6, 50),
            (wonders::ROWBOAT, 5, 80),
            (wonders::SAILBOAT, 5, 100),
            (wonders::SWANS, 10, 70),
            (wonders::LILIES, 20, 180),
            (wonders::STREET_LAMPS, 20, 120),
        ] {
            let all: Vec<_> = geo.wonders.iter().filter(|w| w.model == model).collect();
            let at: Vec<i64> = all
                .iter()
                .map(|w| geo.nearest(w.at[0], w.at[2]).d as i64)
                .take(12)
                .collect();
            println!("model {model}: {} near {at:?}", all.len());
            assert!(
                (lo..=hi).contains(&all.len()),
                "model {model}: {}",
                all.len()
            );
        }
        for s in &geo.stretches {
            println!("{:?} {:.0} to {:.0}", s.kind, s.from, s.to);
        }
    }

    /// Nothing stands on any stretch of road but the lamps beside it.
    #[test]
    fn the_road_is_clear() {
        for r in routes() {
            let geo = RouteGeo::new(&r);
            for w in geo.wonders.iter() {
                for p in r.points() {
                    let (dx, dz) = (p.x - w.at[0], p.z - w.at[2]);
                    let ok = if w.model == wonders::STREET_LAMPS {
                        let (s, c) = (-w.rot as f64).sin_cos();
                        let (across, along) = (dx * c - dz * s, dx * s + dz * c);
                        along.abs() > 2.0 || !(1.2..7.5).contains(&across.abs())
                    } else if [wonders::BOATHOUSE, wonders::JETTY].contains(&w.model) {
                        // (Their feet are on the bank; the rest reaches out.)
                        dx.hypot(dz) > 7.5
                    } else {
                        dx.hypot(dz) > 4.0 + w.reach as f64
                    };
                    assert!(ok, "{}: {w:?}, {:.0} m from the road", r.name, dx.hypot(dz));
                }
            }
        }
    }

    #[test]
    fn models_are_well_formed_and_within_budget() {
        for (name, m, budget) in [
            ("linden", linden(), 1700),
            ("willow", willow(), 2200),
            ("reeds", reeds(), 400),
            ("birch", birch(), 900),
            ("maple", maple(), 1100),
            ("oak", oak(), 1500),
            ("broadleaf", broadleaf(), 1100),
            ("church isle", church_isle(true), 24000),
            ("church isle far off", church_isle(false), 6500),
            ("wooded isle", wood_isle(true), 9000),
            ("wooded isle far off", wood_isle(false), 2000),
            ("boathouse", boathouse(), 5500),
            ("jetty", jetty(), 2600),
            ("rowing boat", rowboat(), 500),
            ("sailing boat", sailboat(), 500),
            ("swans", swans(), 2600),
            ("lilies", lilies(), 1200),
            ("timber gate", timber_gate(), 1300),
            ("lamps", lamps(), 500),
        ] {
            let tris = m.vertex_count() / 3;
            println!("{name}: {tris} triangles");
            assert!(tris <= budget, "{name}: {tris} triangles");
            for v in m.v.chunks(VERTEX_STRIDE) {
                assert!(v.iter().all(|x| x.is_finite()), "{name}");
                let l = len([v[3], v[4], v[5]]);
                assert!((l - 1.0).abs() < 0.01, "{name}: normal {l}");
            }
        }
    }
}
