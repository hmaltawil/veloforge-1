//! What stands along a Mediterranean coast road (the Coast scenery): the
//! umbrella pines, cypresses, olives, palms and oleanders, the painted
//! houses of its villages and their church, the low white parapet over the
//! sea, parasols on the beaches, and what is seen across the water: the
//! lighthouse, stacks and an arch of white limestone, and boats.
//!
//! Trees and bushes are one unit high; the rest is in metres, y up.
//! Placed by `coast.rs`.

use super::buildings::{self, Side};
use super::math::*;
use super::mesh::{
    hued, rnd, rough, tinted, Crown, Mesh, MAT_FABRIC, MAT_GLOSS, MAT_LAMP, MAT_LEAF, MAT_MATT,
    MAT_STONE, MAT_WINDOW, VERTEX_STRIDE,
};
use super::otherworld::{noise3, sheet};
use std::f32::consts::TAU;

const PINE_BARK: V3 = [0.17, 0.095, 0.06];
const OLIVE_BARK: V3 = [0.15, 0.13, 0.105];
const PALM_BARK: V3 = [0.17, 0.125, 0.085];
/// Sunlit limestone, the ochre that streaks it, and its foot, dark with
/// weed where the sea wets it.
const LIMESTONE: V3 = [0.56, 0.5, 0.41];
const OCHRE: V3 = [0.45, 0.29, 0.16];
const WET_ROCK: V3 = [0.09, 0.085, 0.065];
const MAQUIS: V3 = [0.075, 0.105, 0.035];
const TERRACOTTA: V3 = [0.5, 0.2, 0.105];
const WHITEWASH: V3 = [0.72, 0.7, 0.65];
/// How deep the villas' footings go: villages stand on slopes.
const FOOTING: f32 = 6.0;

// ---- trees ------------------------------------------------------------------

/// An umbrella pine: a tall bare trunk, a little bent by the wind, forking
/// high up into limbs that hold one wide, shallow, flat-bottomed crown.
pub fn umbrella_pine() -> Mesh {
    let mut m = Mesh::default();
    let trunk = [
        ([0.0, 0.0, 0.0], 0.042),
        ([0.006, 0.05, 0.0], 0.03),
        ([0.03, 0.3, 0.008], 0.025),
        ([0.035, 0.56, 0.004], 0.021),
        ([0.02, 0.68, 0.0], 0.018),
    ];
    m.sweep(&trunk, 7, rough(PINE_BARK, 211));
    let fork = trunk[4].0;
    let whole = Crown {
        c: [0.02, 0.8, 0.0],
        r: 0.46,
    };
    // Where each limb goes and the cushion of needles it holds.
    let limbs: [(f32, f32, f32, f32); 7] = [
        (0.3, 0.29, 0.83, 0.185),
        (1.25, 0.31, 0.845, 0.175),
        (2.15, 0.27, 0.83, 0.18),
        (3.05, 0.32, 0.85, 0.18),
        (3.95, 0.28, 0.835, 0.185),
        (4.8, 0.31, 0.84, 0.17),
        (5.6, 0.29, 0.85, 0.18),
    ];
    for (k, &(a, reach, y, _)) in limbs.iter().enumerate() {
        let end = [
            fork[0] + a.cos() * reach * 0.85,
            y - 0.03,
            a.sin() * reach * 0.85,
        ];
        let mid = [
            fork[0] + a.cos() * reach * 0.36,
            fork[1] + (y - fork[1]) * 0.5,
            a.sin() * reach * 0.36,
        ];
        let from = [fork[0], fork[1] - 0.03 * (k % 3) as f32, 0.0];
        m.sweep(
            &[(from, 0.013), (mid, 0.009), (end, 0.004)],
            4,
            rough(PINE_BARK, 221 + k as u32),
        );
    }
    m.mat = MAT_LEAF;
    let needles = [0.062, 0.112, 0.03];
    for (k, &(a, reach, y, r)) in limbs.iter().enumerate() {
        m.leaf_mass(
            [fork[0] + a.cos() * reach, y, a.sin() * reach],
            [r, 0.075, r],
            6,
            (0.062, 0.088),
            (0.7, 1.0),
            needles,
            231 + k as u32,
            whole,
            (4, 6),
        );
    }
    m.leaf_mass(
        [0.02, 0.9, 0.0],
        [0.24, 0.07, 0.24],
        8,
        (0.075, 0.1),
        (0.7, 1.0),
        needles,
        241,
        whole,
        (4, 6),
    );
    m
}

/// A cypress: a dark, close, pointed flame of foliage from the ground up.
/// Half a unit across at its widest (instances make it narrow).
pub fn cypress() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[([0.0, 0.0, 0.0], 0.09), ([0.0, 0.14, 0.0], 0.07)],
        5,
        rough(PINE_BARK, 251),
    );
    m.mat = MAT_LEAF;
    let leaf = [0.045, 0.082, 0.034];
    // A core, and round it upright plumes, each a slim spindle of its own.
    let mut plume = |at: V3, h: f32, r: f32, seed: u32, sides: usize, rings: usize| {
        let pt = |i: usize, j: usize| -> (V3, V3, V3) {
            let t = i as f32 / rings as f32;
            let a = ((j % sides) as f32 + 0.5 * (i % 2) as f32) / sides as f32 * TAU;
            let q = rnd(seed, i as u32, (j % sides) as u32);
            let w = r * (t * 3.0).min(1.0).powf(0.6) * (1.0 - t).powf(0.62) * (0.84 + 0.32 * q);
            let p = add(at, [a.cos() * w, h * t, a.sin() * w]);
            let out = norm([
                p[0] + a.cos() * 0.25,
                0.12 + 0.25 * t,
                p[2] + a.sin() * 0.25,
            ]);
            let c = scale(leaf, (0.6 + 0.6 * p[1]) * (0.8 + 0.45 * q));
            (p, out, tinted(c))
        };
        for i in 0..rings {
            for j in 0..sides {
                let quad = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                for k in [0, 1, 2, 0, 2, 3] {
                    let (p, n, c) = quad[k];
                    m.push(p, n, c);
                }
            }
        }
    };
    plume([0.0, 0.04, 0.0], 0.96, 0.44, 261, 9, 11);
    for k in 0..9u32 {
        let q = |n: u32| rnd(263, k, n);
        let a = k as f32 * 2.399_963;
        let y = 0.05 + 0.055 * k as f32;
        let r = 0.27 - 0.016 * k as f32;
        plume(
            [a.cos() * r, y, a.sin() * r],
            0.4 + 0.1 * q(1),
            0.2 + 0.05 * q(2),
            270 + k,
            6,
            5,
        );
    }
    m
}

/// An olive: a short, gnarled trunk that splits low, and an open, silvery
/// crown of loose masses.
pub fn olive() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.13),
            ([0.015, 0.05, 0.01], 0.085),
            ([-0.012, 0.15, 0.015], 0.075),
            ([0.01, 0.27, 0.0], 0.07),
        ],
        8,
        rough(OLIVE_BARK, 281),
    );
    let whole = Crown {
        c: [0.0, 0.66, 0.0],
        r: 0.5,
    };
    let limbs: [(f32, f32, f32, f32); 6] = [
        (0.4, 0.27, 0.6, 0.19),
        (1.5, 0.24, 0.69, 0.18),
        (2.5, 0.28, 0.58, 0.18),
        (3.6, 0.25, 0.67, 0.19),
        (4.6, 0.28, 0.6, 0.18),
        (5.6, 0.22, 0.74, 0.17),
    ];
    for (k, &(a, reach, y, _)) in limbs.iter().enumerate() {
        let end = [a.cos() * reach, y, a.sin() * reach];
        let mid = [
            a.cos() * reach * 0.6,
            0.27 + (y - 0.27) * 0.42,
            a.sin() * reach * 0.6,
        ];
        m.sweep(
            &[([0.008, 0.23, 0.0], 0.042), (mid, 0.024), (end, 0.008)],
            5,
            rough(OLIVE_BARK, 283 + k as u32),
        );
    }
    m.mat = MAT_LEAF;
    let leaf = [0.15, 0.18, 0.105];
    for (k, &(a, reach, y, r)) in limbs.iter().enumerate() {
        m.leaf_mass(
            [a.cos() * reach, y + 0.04, a.sin() * reach],
            [r, r * 0.82, r],
            5,
            (0.075, 0.115),
            (0.72, 1.05),
            leaf,
            291 + k as u32,
            whole,
            (4, 6),
        );
    }
    m.leaf_mass(
        [0.0, 0.86, 0.02],
        [0.19, 0.13, 0.19],
        5,
        (0.08, 0.11),
        (0.7, 1.05),
        leaf,
        299,
        whole,
        (4, 6),
    );
    m
}

/// A date palm: a slender ringed trunk and a fountain of arching fronds.
pub fn palm() -> Mesh {
    let mut m = Mesh::default();
    let path: Vec<(V3, f32)> = (0..9)
        .map(|k| {
            let t = k as f32 / 8.0;
            let lean = 0.045 * (t * t);
            let r = 0.03 - 0.009 * t + if k == 0 { 0.012 } else { 0.0 };
            ([lean, 0.76 * t, 0.012 * (t * 5.0).sin()], r)
        })
        .collect();
    m.sweep(&path, 7, |i, j| {
        scale(
            PALM_BARK,
            if i % 2 == 0 { 0.75 } else { 1.1 } * (0.9 + 0.2 * rnd(301, i as u32, j as u32)),
        )
    });
    let top = path[8].0;
    m.mat = MAT_LEAF;
    // The old leaves' boots below the crown.
    m.sweep(
        &[
            (add(top, [0.0, -0.05, 0.0]), 0.022),
            (add(top, [0.0, 0.0, 0.0]), 0.045),
            (add(top, [0.0, 0.05, 0.0]), 0.02),
        ],
        7,
        |_, _| [0.12, 0.09, 0.04],
    );
    let green = [0.062, 0.118, 0.04];
    for k in 0..30u32 {
        let q = |n: u32| rnd(311, k, n);
        let a = k as f32 * 2.399_963 + 0.3 * q(1);
        // From nearly upright in the middle to hanging outside.
        let age = k as f32 / 29.0;
        let rise = 1.2 - 1.45 * age;
        let long = 0.38 + 0.06 * q(2);
        let (dx, dz) = (a.cos(), a.sin());
        let point = |t: f32| -> V3 {
            let up = rise * t - (0.95 + 0.35 * age) * t * t;
            let out = t * (1.0 - 0.14 * age * t);
            add(top, [dx * long * out, 0.02 + long * up, dz * long * out])
        };
        // Leaflets off both sides of the rib, each a slim blade swept
        // towards the tip and drooping, longest in the middle.
        let n = 15;
        for i in 0..n {
            let t = 0.1 + 0.88 * i as f32 / n as f32;
            let (root, next) = (point(t), point((t + 0.052).min(1.0)));
            let along = norm(sub(point((t + 0.05).min(1.0)), point(t - 0.05)));
            let l = 0.115 * (std::f32::consts::PI * (0.12 + 0.8 * t)).sin().max(0.2);
            for s in [-1.0f32, 1.0] {
                let side = [-dz * s, 0.0, dx * s];
                let droop = 0.42 + 0.35 * age + 0.2 * rnd(313, k * 40 + i as u32, (s + 2.0) as u32);
                let tip = add(
                    root,
                    add(
                        scale(side, l * 0.82),
                        add(scale(along, l * 0.62), [0.0, -l * droop, 0.0]),
                    ),
                );
                let nn = norm([side[0] * 0.4, 1.0, side[2] * 0.4]);
                let c = hued(green, 0.7 * age - 0.1, (0.7 + 0.5 * t) * (1.1 - 0.3 * age));
                m.push(root, nn, tinted(scale(c, 0.8)));
                m.push(next, nn, tinted(scale(c, 0.8)));
                m.push(tip, nn, tinted(scale(c, 1.3)));
            }
        }
    }
    m
}

/// An oleander: an upright, rounded evergreen bush covered in flowers,
/// which take the instance's tint.
pub fn oleander() -> Mesh {
    let mut m = Mesh {
        mat: MAT_LEAF,
        ..Default::default()
    };
    let whole = Crown {
        c: [0.0, 0.45, 0.0],
        r: 0.6,
    };
    let masses: [(V3, V3); 4] = [
        ([0.0, 0.62, 0.0], [0.27, 0.27, 0.27]),
        ([0.25, 0.42, 0.1], [0.23, 0.32, 0.23]),
        ([-0.22, 0.45, 0.14], [0.22, 0.32, 0.23]),
        ([0.0, 0.4, -0.25], [0.24, 0.32, 0.22]),
    ];
    for (k, &(c, r)) in masses.iter().enumerate() {
        m.leaf_mass(
            c,
            r,
            4,
            (0.12, 0.16),
            (0.65, 0.9),
            [0.05, 0.115, 0.035],
            321 + k as u32,
            whole,
            (3, 5),
        );
    }
    // The leaves keep their own green.
    for v in m.v.chunks_mut(VERTEX_STRIDE) {
        for c in &mut v[6..9] {
            *c = c.abs();
        }
    }
    for k in 0..150u32 {
        let q = |n: u32| rnd(331, k, n);
        let (c, r) = masses[(k % 4) as usize];
        let (a, u) = (q(1) * TAU, 1.0 - 1.25 * q(2));
        let s = (1.0 - u * u).max(0.0).sqrt();
        let d = norm([a.cos() * s, u, a.sin() * s]);
        let p = add(c, [d[0] * r[0] * 1.2, d[1] * r[1] * 1.2, d[2] * r[2] * 1.2]);
        let side = norm(cross(d, [0.31, 0.9, 0.2]));
        let up = cross(side, d);
        let w = 0.02 + 0.017 * q(3);
        let col = tinted(scale([1.0; 3], 0.8 + 0.35 * q(4)));
        // A small, shallow cup of three petals.
        let tip = add(p, scale(d, w * 0.55));
        let n = norm(add(d, [0.0, 0.3, 0.0]));
        let ring: Vec<V3> = (0..3)
            .map(|i| {
                let b = i as f32 / 3.0 * TAU + q(5) * 6.0;
                add(p, add(scale(side, b.cos() * w), scale(up, b.sin() * w)))
            })
            .collect();
        for i in 0..3 {
            for v in [tip, ring[i], ring[(i + 1) % 3]] {
                m.push(v, n, col);
            }
        }
    }
    m
}

// ---- the road's edge and the beach --------------------------------------------

/// The low parapet between the road and the sea: whitewashed blocks with
/// gaps between them, as along the old coast roads. One piece `len` long.
pub fn parapet() -> Mesh {
    let mut m = Mesh::default();
    let half = super::fields::WALL_PIECE / 2.0;
    let col = tinted(WHITEWASH);
    // A kerb of stone all along, and on it one long block.
    m.cuboid([-half, -1.6, -0.24], [half, 0.12, 0.24], [0.34, 0.31, 0.26]);
    let (x, z, y) = (half - 0.42, 0.16, 0.44);
    m.cuboid([-x, 0.12, -z], [x, y, z], col);
    // Its coping, a little wider and rounded by a bevel.
    let (cx, cz) = (x + 0.04, z + 0.05);
    m.cuboid(
        [-cx, y, -cz],
        [cx, y + 0.07, cz],
        tinted(scale(WHITEWASH, 1.05)),
    );
    m
}

/// A parasol on the sand (its cloth takes the tint, striped with white)
/// over two loungers and a towel.
pub fn parasol() -> Mesh {
    let mut m = Mesh::default();
    m.tube(
        [0.0, -0.3, 0.0],
        [0.0, 2.35, 0.0],
        0.03,
        0.03,
        5,
        [0.6, 0.58, 0.53],
    );
    m.mat = MAT_FABRIC;
    let n = 10;
    let rim = |k: usize, r: f32, y: f32| {
        let a = k as f32 / n as f32 * TAU;
        [a.cos() * r, y, a.sin() * r]
    };
    for k in 0..n {
        let col = if k % 2 == 0 {
            tinted([1.0; 3])
        } else {
            [0.74, 0.72, 0.67]
        };
        let apex = [0.0, 2.5, 0.0];
        let (a, b) = (rim(k, 0.85, 2.28), rim(k + 1, 0.85, 2.28));
        let (c, d) = (rim(k + 1, 1.45, 1.92), rim(k, 1.45, 1.92));
        m.tri(apex, b, a, col);
        m.quad(a, b, c, d, col);
        let down = [0.0, 1.76, 0.0];
        m.quad(
            d,
            c,
            add(rim(k + 1, 1.45, 0.0), down),
            add(rim(k, 1.45, 0.0), down),
            col,
        );
    }
    for x in [-0.95f32, 0.95] {
        m.mat = MAT_MATT;
        m.cuboid(
            [x - 0.3, 0.0, -0.9],
            [x + 0.3, 0.26, 0.55],
            [0.5, 0.42, 0.3],
        );
        m.mat = MAT_FABRIC;
        m.cuboid(
            [x - 0.28, 0.26, -0.88],
            [x + 0.28, 0.33, 0.5],
            tinted([0.9; 3]),
        );
        // The raised back.
        m.quad(
            [x - 0.3, 0.3, 0.45],
            [x + 0.3, 0.3, 0.45],
            [x + 0.3, 0.75, 0.95],
            [x - 0.3, 0.75, 0.95],
            tinted([1.0; 3]),
        );
    }
    m
}

// ---- the village --------------------------------------------------------------

/// A hipped roof of terracotta tiles in rows, over a box `hx` by `hz` with
/// its eaves at `y`, rising `rise`.
fn tiled_roof(m: &mut Mesh, (hx, hz): (f32, f32), y: f32, rise: f32) {
    let (ex, ez) = (hx + 0.45, hz + 0.45);
    let ridge = (ex - ez).max(0.0);
    // The dark underside of the eaves, and their edge.
    m.cuboid([-ex, y - 0.1, -ez], [ex, y + 0.06, ez], [0.36, 0.25, 0.17]);
    let rows = 7;
    let corner = |k: usize, sx: f32, sz: f32| {
        let t = k as f32 / rows as f32;
        [
            sx * (ex + (ridge - ex) * t),
            y + 0.06 + rise * t,
            sz * ez * (1.0 - t),
        ]
    };
    for k in 0..rows {
        // Each row a shade of its own, its lower edge standing proud.
        let shade = |s: u32| {
            hued(
                TERRACOTTA,
                0.5 * rnd(341, k as u32, s) - 0.2,
                0.82 + 0.4 * rnd(343, k as u32, s),
            )
        };
        let lift = |p: V3| [p[0], p[1] + 0.07, p[2]];
        for (s, (a, b)) in [
            ((-1.0, 1.0), (1.0, 1.0)),
            ((1.0, 1.0), (1.0, -1.0)),
            ((1.0, -1.0), (-1.0, -1.0)),
            ((-1.0, -1.0), (-1.0, 1.0)),
        ]
        .into_iter()
        .enumerate()
        {
            let (p, q) = (corner(k, a.0, a.1), corner(k, b.0, b.1));
            let (r, t) = (corner(k + 1, b.0, b.1), corner(k + 1, a.0, a.1));
            m.quad(lift(p), lift(q), r, t, shade(s as u32));
            m.quad(p, q, lift(q), lift(p), scale(TERRACOTTA, 0.45));
        }
    }
}

/// The painted houses, in three shapes: a tall one, a wide one with a
/// loggia, and a small one with a terrace. Their walls take the tint.
pub fn villa(shape: u32) -> Mesh {
    let mut m = Mesh::default();
    let (hx, hz, storeys) = match shape {
        0 => (3.6, 3.4, 3),
        1 => (5.4, 3.8, 2),
        _ => (3.9, 3.3, 2),
    };
    let storey = 2.95;
    let wall = storey * storeys as f32 + 0.35;
    let paint = tinted([1.0; 3]);
    let trim = [0.68, 0.65, 0.58];
    m.cuboid(
        [-hx - 0.05, -FOOTING, -hz - 0.05],
        [hx + 0.05, 0.35, hz + 0.05],
        [0.36, 0.32, 0.26],
    );
    m.cuboid([-hx, 0.35, -hz], [hx, wall, hz], paint);
    tiled_roof(&mut m, (hx, hz), wall, if shape == 1 { 1.9 } else { 1.6 });
    // Pale bands at each floor and under the eaves.
    for f in 1..=storeys {
        let y = storey * f as f32 + if f == storeys { 0.12 } else { 0.0 };
        m.cuboid(
            [-hx - 0.05, y, -hz - 0.05],
            [hx + 0.05, y + 0.14, hz + 0.05],
            trim,
        );
    }
    let shutters = match shape {
        0 => [0.07, 0.17, 0.1],
        1 => [0.08, 0.2, 0.28],
        _ => [0.12, 0.2, 0.12],
    };
    let cols: &[f32] = match shape {
        1 => &[-3.9, -1.35, 1.35, 3.9],
        _ => &[-2.05, 0.0, 2.05],
    };
    for side in [Side::Front, Side::Back, Side::East, Side::West] {
        let long = matches!(side, Side::Front | Side::Back);
        let d = if long { hz } else { hx };
        for f in 0..storeys {
            let v = storey * f as f32 + 1.05;
            let spots: &[f32] = if long { cols } else { &[-1.5, 1.5] };
            for (k, &u) in spots.iter().enumerate() {
                let door = side == Side::Front && f == 0 && k == spots.len() / 2;
                if door {
                    m.door(side, u, 1.15, 2.35, d, [0.13, 0.1, 0.07], false);
                    continue;
                }
                let lit = (k + f * 2 + side as usize) % 3 != 1;
                pane(&mut m, side, u, v, d, lit, shutters);
            }
        }
    }
    // Balconies with iron railings and flowers.
    let balcony = |m: &mut Mesh, u: f32, y: f32, w: f32, seed: u32| {
        m.block(Side::Front, u - w, u + w, y - 0.16, y, hz, hz + 1.05, trim);
        let iron = [0.03, 0.03, 0.035];
        m.block(
            Side::Front,
            u - w,
            u + w,
            y + 0.92,
            y + 0.98,
            hz + 0.98,
            hz + 1.03,
            iron,
        );
        let n = (w * 7.0) as i32;
        for i in 0..=n {
            let x = u - w + 2.0 * w * i as f32 / n as f32;
            m.panel(
                Side::Front,
                x - 0.015,
                x + 0.015,
                y,
                y + 0.94,
                hz + 1.0,
                iron,
            );
        }
        for s in [-1.0f32, 1.0] {
            let x = u + s * (w - 0.03);
            m.block(
                Side::Front,
                x - 0.025,
                x + 0.025,
                y,
                y + 0.96,
                hz,
                hz + 1.03,
                iron,
            );
        }
        blooms(m, [u, y + 0.75, hz + 1.12], w * 0.92, 0.34, 9, seed);
    };
    match shape {
        0 => {
            balcony(&mut m, 0.0, storey + 0.05, 1.1, 351);
            balcony(&mut m, 0.0, 2.0 * storey + 0.05, 1.1, 352);
        }
        1 => {
            // The loggia: three arches in shade in front of the ground floor.
            let (y0, y1) = (0.0, 2.75);
            let out = hz + 2.3;
            m.block(Side::Front, -hx, hx, y1, y1 + 0.22, hz, out, trim);
            m.block(
                Side::Front,
                -hx,
                hx,
                -FOOTING,
                0.1,
                hz,
                out,
                [0.4, 0.33, 0.26],
            );
            for x in [-hx + 0.2, -hx / 3.0, hx / 3.0, hx - 0.2] {
                m.block(Side::Front, x - 0.2, x + 0.2, y0, y1, out - 0.4, out, paint);
            }
            // The arches' curved heads.
            for k in 0..3 {
                let a = -hx + 0.2 + (hx - 0.2) * 2.0 / 3.0 * k as f32;
                let b = a + (hx - 0.2) * 2.0 / 3.0;
                let (c, r) = ((a + b) / 2.0, (b - a) / 2.0 - 0.2);
                let n = 8;
                for i in 0..n {
                    let at = |i: usize| {
                        let t = i as f32 / n as f32 * TAU / 2.0;
                        [c - r * t.cos(), y1 - 0.9 + 0.82 * t.sin(), out - 0.05]
                    };
                    let (p, q) = (at(i), at(i + 1));
                    m.quad(p, q, [q[0], y1, q[2]], [p[0], y1, p[2]], paint);
                }
            }
            blooms(&mut m, [-hx + 0.6, 2.7, out + 0.1], 1.2, 0.6, 26, 353);
            blooms(&mut m, [-hx + 0.2, 1.6, out + 0.12], 0.35, 1.3, 16, 354);
        }
        _ => {
            balcony(&mut m, 2.05, storey + 0.05, 0.95, 355);
            // Bougainvillea climbing the corner and over the door.
            blooms(&mut m, [-hx + 0.5, 1.5, hz + 0.18], 0.6, 1.5, 26, 356);
            blooms(&mut m, [-hx + 1.7, 2.95, hz + 0.2], 1.7, 0.4, 22, 357);
        }
    }
    // A chimney with a tiled cap.
    let (cx, cy) = (hx * 0.45, wall + if shape == 1 { 2.2 } else { 1.9 });
    m.cuboid([cx - 0.3, wall, -1.1], [cx + 0.3, cy, -0.6], paint);
    m.cuboid(
        [cx - 0.4, cy, -1.2],
        [cx + 0.4, cy + 0.14, -0.5],
        TERRACOTTA,
    );
    m
}

/// A window with its shutters open: fewer triangles than the farmhouses'
/// (a village has hundreds), its light warm after dark when `lit`.
fn pane(m: &mut Mesh, side: Side, u: f32, v: f32, d: f32, lit: bool, shutters: V3) {
    let (w, h) = (0.45, 1.35);
    m.panel(
        side,
        u - w - 0.1,
        u + w + 0.1,
        v - 0.1,
        v + h + 0.1,
        d + 0.04,
        [0.68, 0.65, 0.58],
    );
    m.mat = if lit { MAT_WINDOW } else { MAT_GLOSS };
    m.panel(side, u - w, u + w, v, v + h, d + 0.07, buildings::GLASS);
    m.mat = MAT_MATT;
    m.panel(
        side,
        u - 0.03,
        u + 0.03,
        v,
        v + h,
        d + 0.1,
        [0.68, 0.65, 0.58],
    );
    for s in [-1.0f32, 1.0] {
        let c = u + s * (w + 0.36);
        m.panel(
            side,
            c - 0.24,
            c + 0.24,
            v - 0.05,
            v + h + 0.05,
            d + 0.09,
            shutters,
        );
    }
}

/// A spill of bougainvillea: `n` tufts of magenta and green about `c`,
/// `w` and `h` either way, close against what is behind it.
fn blooms(m: &mut Mesh, c: V3, w: f32, h: f32, n: u32, seed: u32) {
    let was = m.mat;
    m.mat = MAT_LEAF;
    for k in 0..n {
        let q = |i: u32| rnd(seed, k, i);
        let p = [
            c[0] + w * (2.0 * q(1) - 1.0),
            c[1] + h * (2.0 * q(2) - 1.0) * (1.0 - 0.3 * q(3)),
            c[2] + 0.12 * (q(4) - 0.5),
        ];
        let r = 0.16 + 0.12 * q(5);
        let col = if q(6) < 0.3 {
            [0.06, 0.13, 0.035]
        } else {
            scale([0.56, 0.05, 0.26], 0.75 + 0.5 * q(7))
        };
        m.boulder(p, [r, r * 0.85, r * 0.7], 2, 5, col, seed + k);
    }
    m.mat = was;
}

/// The village church: a plain whitewashed nave with a round window, and
/// beside it a square bell tower, open at the bells, under a tiled cap.
pub fn church() -> Mesh {
    let mut m = Mesh::default();
    let wash = [0.7, 0.64, 0.52];
    let trim = [0.72, 0.7, 0.64];
    let (hx, hz, wall) = (4.2, 8.0, 7.2);
    m.cuboid(
        [-hx - 0.1, -FOOTING, -hz - 0.1],
        [hx + 0.1, 0.5, hz + 0.1],
        [0.38, 0.34, 0.28],
    );
    m.cuboid([-hx, 0.5, -hz], [hx, wall, hz], wash);
    // The gabled front, taller than the roof behind it.
    let front = hz + 0.02;
    m.block(
        Side::Front,
        -hx - 0.15,
        hx + 0.15,
        wall - 0.1,
        wall + 0.12,
        hz - 0.3,
        front + 0.12,
        trim,
    );
    m.tri(
        [-hx, wall + 0.1, front],
        [hx, wall + 0.1, front],
        [0.0, wall + 2.7, front],
        wash,
    );
    for (s, x) in [(1.0f32, hx + 0.5), (-1.0, -hx - 0.5)] {
        for k in 0..6 {
            let at = |k: usize| {
                let t = k as f32 / 6.0;
                [x * (1.0 - t), wall - 0.15 + 2.75 * t]
            };
            let (a, b) = (at(k), at(k + 1));
            let c = scale(TERRACOTTA, 0.85 + 0.3 * rnd(361, k as u32, s as i32 as u32));
            m.quad(
                [a[0], a[1], -hz - 0.3],
                [a[0], a[1], hz + 0.1],
                [b[0], b[1], hz + 0.1],
                [b[0], b[1], -hz - 0.3],
                c,
            );
        }
    }
    m.tri(
        [-hx, wall, -hz],
        [hx, wall, -hz],
        [0.0, wall + 2.6, -hz],
        wash,
    );
    m.door(Side::Front, 0.0, 1.9, 3.3, front, [0.16, 0.08, 0.05], false);
    m.mat = MAT_WINDOW;
    m.disc(
        [0.0, 5.6, front + 0.09],
        0.75,
        [0.0, 0.0, 1.0],
        14,
        [0.05, 0.06, 0.1],
    );
    m.mat = MAT_MATT;
    m.disc([0.0, 5.6, front + 0.05], 0.98, [0.0, 0.0, 1.0], 14, trim);
    for side in [Side::East, Side::West] {
        for u in [-5.0f32, -1.7, 1.7, 5.0] {
            m.mat = MAT_WINDOW;
            m.panel(
                side,
                u - 0.4,
                u + 0.4,
                2.8,
                5.0,
                hx + 0.05,
                buildings::GLASS,
            );
            m.mat = MAT_MATT;
        }
    }
    // The bell tower.
    let (tx, tz, t) = (hx + 1.9, hz - 2.4, 1.75);
    let body = |m: &mut Mesh, y0: f32, y1: f32, r: f32, c: V3| {
        m.cuboid([tx - r, y0, tz - r], [tx + r, y1, tz + r], c);
    };
    body(&mut m, -FOOTING, 13.0, t, wash);
    for y in [4.4f32, 8.8, 13.0] {
        body(&mut m, y, y + 0.28, t + 0.16, trim);
    }
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, z) = (tx + sx * (t - 0.32), tz + sz * (t - 0.32));
        m.cuboid(
            [x - 0.32, 13.28, z - 0.32],
            [x + 0.32, 16.2, z + 0.32],
            wash,
        );
    }
    body(&mut m, 16.2, 16.55, t + 0.18, trim);
    m.tube(
        [tx, 14.0, tz],
        [tx, 15.3, tz],
        0.62,
        0.3,
        9,
        [0.2, 0.13, 0.05],
    );
    let apex = [tx, 19.4, tz];
    let r = t + 0.25;
    let c = [
        [tx - r, 16.55, tz + r],
        [tx + r, 16.55, tz + r],
        [tx + r, 16.55, tz - r],
        [tx - r, 16.55, tz - r],
    ];
    for k in 0..4 {
        m.tri(
            c[k],
            c[(k + 1) % 4],
            apex,
            scale(TERRACOTTA, 0.9 + 0.1 * (k % 2) as f32),
        );
    }
    m.cuboid(
        [tx - 0.05, 19.3, tz - 0.05],
        [tx + 0.05, 20.7, tz + 0.05],
        [0.05, 0.05, 0.05],
    );
    m.cuboid(
        [tx - 0.36, 20.1, tz - 0.05],
        [tx + 0.36, 20.2, tz + 0.05],
        [0.05, 0.05, 0.05],
    );
    // Its face lit from below after dark.
    m.mat = MAT_LAMP;
    for x in [-hx + 0.3, hx - 0.3] {
        m.cuboid(
            [x - 0.1, 2.6, front + 0.05],
            [x + 0.1, 2.95, front + 0.25],
            [0.3, 0.2, 0.1],
        );
    }
    m.mat = MAT_MATT;
    m
}

/// A street lamp of the village's front: a green iron post, a warm globe.
pub fn street_lamp() -> Mesh {
    let mut m = Mesh::default();
    let iron = [0.03, 0.05, 0.045];
    m.tube([0.0, -0.4, 0.0], [0.0, 0.5, 0.0], 0.12, 0.09, 7, iron);
    m.tube([0.0, 0.5, 0.0], [0.0, 3.6, 0.0], 0.05, 0.04, 6, iron);
    m.tube([0.0, 3.55, 0.0], [0.0, 3.66, 0.0], 0.17, 0.17, 7, iron);
    m.mat = MAT_LAMP;
    m.ellipsoid_in(
        [0.0, 3.88, 0.0],
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [0.21, 0.23, 0.21],
        5,
        8,
        [0.3, 0.22, 0.12],
    );
    m.mat = MAT_MATT;
    m.tube([0.0, 4.08, 0.0], [0.0, 4.2, 0.0], 0.1, 0.02, 6, iron);
    m
}

// ---- across the water ------------------------------------------------------------

/// How high the lighthouse's light stands (m).
pub const LIGHT_AT: f32 = 25.4;

/// The lighthouse: a white tower banded in red, its gallery and lantern
/// room, and the keepers' low house at its foot behind a white wall.
pub fn lighthouse() -> Mesh {
    let mut m = Mesh::default();
    let red = [0.5, 0.035, 0.025];
    let white = [0.78, 0.77, 0.73];
    // The rock it stands on, levelled off.
    m.tube(
        [0.0, -7.0, 0.0],
        [0.0, 0.3, 0.0],
        5.6,
        4.6,
        18,
        [0.42, 0.38, 0.31],
    );
    m.disc([0.0, 0.3, 0.0], 4.6, [0.0, 1.0, 0.0], 18, [0.5, 0.46, 0.38]);
    let r = |y: f32| 3.0 - 1.15 * (y / 23.0) + 0.5 * (1.0 - (y / 3.0).min(1.0)).powi(2);
    let marks = [0.3, 1.2, 2.4, 6.4, 10.4, 14.4, 18.4, 22.6];
    for (k, w) in marks.windows(2).enumerate() {
        let col = if k >= 2 && k % 2 == 1 { red } else { white };
        m.tube(
            [0.0, w[0], 0.0],
            [0.0, w[1], 0.0],
            r(w[0]),
            r(w[1]),
            22,
            col,
        );
    }
    // Windows up the stair, and the door.
    m.mat = MAT_WINDOW;
    for (k, y) in [5.0f32, 9.0, 13.0, 17.0].into_iter().enumerate() {
        let a = k as f32 * 1.9 + 0.4;
        let c = [a.cos() * r(y), y, a.sin() * r(y)];
        let (ux, uz) = (-a.sin() * 0.3, a.cos() * 0.3);
        let o = [a.cos() * 0.12, 0.0, a.sin() * 0.12];
        let p = |s: f32, dy: f32| add(add(c, o), [s * ux, dy, s * uz]);
        m.quad(
            p(-1.0, 0.0),
            p(1.0, 0.0),
            p(1.0, 1.1),
            p(-1.0, 1.1),
            [0.04, 0.05, 0.07],
        );
    }
    m.mat = MAT_MATT;
    // The gallery on its flare, with its railing.
    m.tube([0.0, 21.9, 0.0], [0.0, 23.0, 0.0], 1.9, 3.0, 22, white);
    m.tube(
        [0.0, 23.0, 0.0],
        [0.0, 23.25, 0.0],
        3.05,
        3.05,
        22,
        [0.62, 0.6, 0.55],
    );
    m.disc(
        [0.0, 23.25, 0.0],
        3.05,
        [0.0, 1.0, 0.0],
        22,
        [0.4, 0.38, 0.35],
    );
    for k in 0..22 {
        let at = |k: i32, y: f32| {
            let a = k as f32 / 22.0 * TAU;
            [a.cos() * 2.95, y, a.sin() * 2.95]
        };
        m.tube(at(k, 23.25), at(k, 24.3), 0.03, 0.03, 3, red);
        m.tube(at(k, 24.3), at(k + 1, 24.3), 0.035, 0.035, 3, red);
    }
    // The lantern room: glass round the lamp under a red dome.
    m.tube([0.0, 23.25, 0.0], [0.0, 24.2, 0.0], 1.55, 1.55, 16, white);
    m.mat = MAT_GLOSS;
    m.tube(
        [0.0, 24.2, 0.0],
        [0.0, 26.5, 0.0],
        1.42,
        1.42,
        16,
        [0.1, 0.14, 0.17],
    );
    m.mat = MAT_LAMP;
    m.tube(
        [0.0, 24.5, 0.0],
        [0.0, 26.2, 0.0],
        1.46,
        1.46,
        16,
        [0.42, 0.33, 0.17],
    );
    m.mat = MAT_MATT;
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let (x, z) = (a.cos() * 1.5, a.sin() * 1.5);
        m.tube([x, 24.2, z], [x, 26.5, z], 0.05, 0.05, 4, red);
    }
    m.tube([0.0, 26.5, 0.0], [0.0, 26.7, 0.0], 1.85, 1.8, 18, red);
    m.tube([0.0, 26.7, 0.0], [0.0, 27.5, 0.0], 1.75, 1.15, 18, red);
    m.tube([0.0, 27.5, 0.0], [0.0, 28.0, 0.0], 1.15, 0.25, 18, red);
    m.tube(
        [0.0, 28.0, 0.0],
        [0.0, 29.6, 0.0],
        0.1,
        0.02,
        5,
        [0.05, 0.05, 0.05],
    );
    // The keepers' house, joined to the tower.
    let mut house = Mesh::default();
    house.cuboid([-5.5, -6.0, -2.9], [5.5, 0.3, 2.9], [0.4, 0.36, 0.3]);
    house.cuboid([-5.2, 0.3, -2.6], [5.2, 3.4, 2.6], WHITEWASH);
    tiled_roof(&mut house, (5.2, 2.6), 3.4, 1.3);
    for side in [Side::Front, Side::Back] {
        for u in [-3.6f32, -1.2, 1.2, 3.6] {
            pane(&mut house, side, u, 1.1, 2.6, true, [0.06, 0.14, 0.26]);
        }
    }
    m.append(&house, [-8.2, 0.0, 0.0], 0.0);
    m
}

/// How far limestone stands out at height `y` (m) of a face: beds of
/// harder and softer rock, notched where the waves cut it.
fn beds(y: f32, seed: u32) -> f32 {
    let s = seed as f32 * 3.7;
    let band = 0.6 * noise3([s, y * 0.33, 1.5], seed) + 0.4 * noise3([s, y * 0.9, 7.5], seed + 1);
    let notch = 0.12 * (1.0 - ((y - 0.9) / 1.4).powi(2)).max(0.0);
    1.0 + 0.1 * band - notch
}

/// Limestone's colour at `p` with normal `n`: pale, streaked with ochre
/// down the faces, dark where the sea wets it, green where it lies level
/// high up.
fn rock_colour(p: V3, n: V3, seed: u32, top: f32) -> V3 {
    let streak = noise3([p[0] * 0.28, p[1] * 0.05, p[2] * 0.28], seed + 5);
    let bed = noise3([0.0, p[1] * 0.8, 3.0], seed + 6);
    let speck = noise3(scale(p, 0.9), seed + 7);
    let mut c = lerp(LIMESTONE, OCHRE, smoothstep(0.1, 0.75, streak) * 0.75);
    c = scale(c, 0.92 + 0.16 * bed + 0.12 * speck);
    let wet = 1.0 - smoothstep(0.7, 2.3, p[1] + 0.7 * speck);
    c = lerp(c, WET_ROCK, wet);
    let green =
        smoothstep(0.62, 0.82, n[1] + 0.12 * speck) * smoothstep(0.25 * top, 0.5 * top, p[1]);
    lerp(c, scale(MAQUIS, 0.85 + 0.4 * speck), green)
}

/// A stack of limestone standing in the sea, `top` metres high: near,
/// or with fewer triangles from far off. y = 0 is the sea's level.
pub fn stack(shape: u32, detail: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_STONE,
        ..Default::default()
    };
    let (top, wide) = match shape {
        0 => (31.0f32, 8.5f32),
        1 => (19.0, 11.5),
        _ => (44.0, 13.0),
    };
    let seed = 371 + shape * 17;
    let (nu, nv) = if detail { (30, 30) } else { (12, 10) };
    let s = seed as f32;
    let side = move |a: f32, y: f32| {
        let q = [a.cos() * 1.3 + s, y * 0.045, a.sin() * 1.3];
        1.0 + 0.36 * noise3(q, seed) + 0.15 * noise3([q[0] * 2.6, y * 0.1, q[2] * 2.6], seed + 2)
    };
    let radius = move |y: f32| {
        let t = (y / top).clamp(0.0, 1.0);
        let taper = 1.0 - 0.45 * t.powf(1.3);
        // A skirt of fallen rock below the water.
        wide * (taper + 0.55 * smoothstep(0.5, -4.0, y)) * beds(y, seed)
    };
    let lean = 0.07 * top * (rnd(seed, 1, 1) - 0.5);
    let at = |i: usize, j: usize| {
        let a = i as f32 / nu as f32 * TAU;
        let caps = if detail { 5 } else { 2 };
        if j <= caps {
            let t = j as f32 / caps as f32;
            let r = radius(top * 0.96) * side(a, top) * t;
            let dome = top * (0.96 + 0.05 * (1.0 - t * t))
                + 0.5 * noise3([a.cos() * t * 2.0, s, a.sin() * t * 2.0], 3);
            return [a.cos() * r + lean, dome, a.sin() * r];
        }
        let t = (j - caps) as f32 / (nv - caps) as f32;
        let y = top * 0.96 - (top * 0.96 + 6.0) * t;
        let r = radius(y) * side(a, y);
        [a.cos() * r + lean * (y / top).max(0.0), y, a.sin() * r]
    };
    sheet(&mut m, (nu, nv), true, false, at, |_, _, p, n| {
        rock_colour(p, n, seed, top)
    });
    // Pines that found a hold on the top.
    if shape != 0 {
        for k in 0..if shape == 1 { 5 } else { 4 } {
            let q = |n: u32| rnd(seed + 9, k, n);
            let (a, r) = (q(1) * TAU, wide * 0.42 * q(2).sqrt());
            let h = 4.0 + 3.0 * q(3);
            let foot = [a.cos() * r + lean, top * 0.97, a.sin() * r];
            small_pine(&mut m, foot, h, detail, seed + 20 + k);
        }
    }
    m
}

/// A pine for the top of a stack, `h` high: a stem and two flat clouds.
fn small_pine(m: &mut Mesh, foot: V3, h: f32, detail: bool, seed: u32) {
    let crown = add(foot, [0.12 * h, 0.8 * h, 0.04 * h]);
    m.mat = MAT_MATT;
    m.tube(foot, crown, 0.035 * h, 0.018 * h, 4, PINE_BARK);
    m.mat = MAT_LEAF;
    let (rings, segs) = if detail { (4, 8) } else { (2, 5) };
    m.boulder(
        crown,
        [0.42 * h, 0.15 * h, 0.4 * h],
        rings,
        segs,
        [0.05, 0.095, 0.03],
        seed,
    );
    if detail {
        m.boulder(
            add(crown, [-0.2 * h, -0.13 * h, 0.12 * h]),
            [0.24 * h, 0.1 * h, 0.24 * h],
            3,
            6,
            [0.045, 0.085, 0.028],
            seed + 1,
        );
    }
    m.mat = MAT_MATT;
}

/// A great arch of limestone, its feet in the sea 38 m apart.
pub fn arch(detail: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_STONE,
        ..Default::default()
    };
    let seed = 431;
    let (nu, nv) = if detail { (22, 46) } else { (9, 16) };
    let at = |i: usize, j: usize| {
        // Along the arch from one foot, over the top, to the other.
        let t = j as f32 / nv as f32;
        let a = (t * 1.24 - 0.12) * TAU / 2.0;
        let c = [-21.0 * a.cos(), 25.0 * a.sin(), 0.0];
        let dir = norm([21.0 * a.sin(), 25.0 * a.cos(), 0.0]);
        let across = [dir[1], -dir[0], 0.0];
        let b = i as f32 / nu as f32 * TAU;
        // Thick legs, one thicker, and a thinner span.
        let leg = 1.0 - a.sin().max(0.0);
        let r = 5.2 + (if t < 0.5 { 6.5 } else { 3.6 }) * leg * leg + 2.4 * leg;
        let q = [
            c[0] * 0.09 + b.cos() * 0.9,
            c[1] * 0.09 + b.sin() * 0.9,
            t * 3.0,
        ];
        let k = 1.0 + 0.3 * noise3(q, seed) + 0.14 * noise3(scale(q, 2.7), seed + 1);
        let p = add(
            c,
            add(
                scale(across, b.cos() * r * k),
                [0.0, 0.0, b.sin() * r * 0.95 * k],
            ),
        );
        let bed = beds(p[1], seed);
        // Flat-topped, as the land it was cut from.
        let y = if p[1] > 27.5 {
            27.5 + 0.25 * (p[1] - 27.5)
        } else {
            p[1]
        };
        [c[0] + (p[0] - c[0]) * bed, y, p[2] * bed]
    };
    sheet(&mut m, (nu, nv), true, false, at, |_, _, p, n| {
        rock_colour(p, n, seed, 30.0)
    });
    for k in 0..5 {
        let q = |n: u32| rnd(seed + 9, k, n);
        let foot = [
            -13.0 + 6.0 * k as f32 + 2.0 * q(1),
            28.0,
            4.0 * (q(2) - 0.5),
        ];
        small_pine(&mut m, foot, 3.5 + 2.5 * q(3), detail, seed + 30 + k);
    }
    m
}

/// A hull `l` long and `b` wide, its sheer `h` above the water, coming to
/// a stem at +x.
fn hull(m: &mut Mesh, l: f32, b: f32, h: f32, side: V3, stripe: V3, deck: V3) {
    let n = 12;
    let half =
        |t: f32| b * 0.5 * (1.0 - (t.max(0.0)).powf(2.4)) * (1.0 - 0.28 * (-t).max(0.0).powi(2));
    let sheer = |t: f32| h * (1.0 + 0.32 * t.max(0.0).powi(2) + 0.1 * t.min(0.0).powi(2));
    let x = |t: f32, up: f32| l * 0.5 * t * (0.93 + 0.07 * up);
    let ring = |t: f32| {
        let (w, s) = (half(t), sheer(t));
        [
            [x(t, 0.0), -0.5 * h, w * 0.45],
            [x(t, 0.2), 0.12 * h, w * 0.86],
            [x(t, 0.8), 0.78 * s, w * 0.98],
            [x(t, 1.0), s, w],
        ]
    };
    for k in 0..n {
        let (t0, t1) = (
            2.0 * k as f32 / n as f32 - 1.0,
            2.0 * (k + 1) as f32 / n as f32 - 1.0,
        );
        let (a, b) = (ring(t0), ring(t1));
        for z in [1.0f32, -1.0] {
            let f = |p: V3| [p[0], p[1], p[2] * z];
            for i in 0..3 {
                let col = if i == 1 { side } else { stripe };
                let (p, q, r, s) = (f(a[i]), f(b[i]), f(b[i + 1]), f(a[i + 1]));
                if z > 0.0 {
                    m.quad(p, q, r, s, col);
                } else {
                    m.quad(q, p, s, r, col);
                }
            }
        }
        let d1 = 0.12 * h;
        let up = |p: V3, z: f32| [p[0], p[1] - d1, p[2] * z];
        m.quad(
            up(a[3], 1.0),
            up(b[3], 1.0),
            up(b[3], -1.0),
            up(a[3], -1.0),
            deck,
        );
    }
    // The transom.
    let a = ring(-1.0);
    for i in 0..3 {
        let f = |p: V3, z: f32| [p[0], p[1], p[2] * z];
        let col = if i == 1 { side } else { stripe };
        m.quad(
            f(a[i], -1.0),
            f(a[i], 1.0),
            f(a[i + 1], 1.0),
            f(a[i + 1], -1.0),
            col,
        );
    }
}

/// A sail from tack to clew to head, bellied to leeward (+z) by `belly`.
fn sail(m: &mut Mesh, tack: V3, clew: V3, head: V3, belly: f32, col: impl Fn(f32) -> V3) {
    m.mat = MAT_FABRIC;
    let n = 6;
    let at = |i: usize, j: usize| -> V3 {
        // j up the sail, i from luff to leech.
        let v = j as f32 / n as f32;
        let u = i as f32 / n as f32;
        let p = lerp(lerp(tack, clew, u), head, v);
        let b = belly * (u * std::f32::consts::PI).sin() * (1.0 - v) * (0.5 + v) * 1.4;
        add(p, [0.0, 0.0, b])
    };
    sheet(m, (n, n), false, false, at, |_, j, _, _| {
        col(j as f32 / n as f32)
    });
    m.mat = MAT_MATT;
}

/// A sailing boat, 12 m long, heeled a little to leeward, under main and
/// jib; `gay`: with a striped spinnaker flying in front.
pub fn sailing_boat(gay: bool) -> Mesh {
    let mut m = Mesh::default();
    let white = [0.78, 0.78, 0.76];
    let stripe = if gay {
        [0.42, 0.06, 0.04]
    } else {
        [0.03, 0.09, 0.24]
    };
    hull(&mut m, 12.0, 3.5, 1.1, white, stripe, [0.4, 0.26, 0.13]);
    m.cuboid([-2.2, 0.95, -0.9], [2.0, 1.5, 0.9], white);
    m.mat = MAT_WINDOW;
    m.cuboid([-1.7, 1.12, -0.93], [1.5, 1.32, 0.93], [0.03, 0.04, 0.06]);
    m.mat = MAT_MATT;
    let spar = [0.6, 0.6, 0.58];
    m.tube([0.8, 1.0, 0.0], [0.8, 16.0, 0.0], 0.1, 0.06, 6, spar);
    m.tube([0.8, 2.3, 0.0], [-4.6, 2.2, 0.5], 0.08, 0.06, 5, spar);
    let cloth = [0.8, 0.78, 0.72];
    sail(
        &mut m,
        [0.7, 2.45, 0.0],
        [-4.5, 2.35, 0.5],
        [0.72, 15.7, 0.0],
        0.9,
        |_| cloth,
    );
    if gay {
        let bands = [[0.62, 0.05, 0.04], [0.8, 0.78, 0.72], [0.75, 0.33, 0.03]];
        sail(
            &mut m,
            [6.4, 2.0, 0.6],
            [1.4, 2.4, 2.4],
            [1.0, 14.8, 0.1],
            2.6,
            |v| bands[(v * 6.0) as usize % 3],
        );
    } else {
        sail(
            &mut m,
            [5.8, 1.7, 0.0],
            [0.2, 2.3, 0.9],
            [0.95, 14.0, 0.0],
            0.8,
            |_| scale(cloth, 0.96),
        );
    }
    // Two people aboard, and a lamp at the masthead after dark.
    for (x, z, c) in [
        (-3.4f32, 0.5f32, [0.5f32, 0.06, 0.05]),
        (-4.4, -0.4, [0.04, 0.14, 0.36]),
    ] {
        m.tube([x, 1.0, z], [x, 1.75, z], 0.2, 0.17, 6, c);
        m.tube([x, 1.78, z], [x, 2.05, z], 0.12, 0.1, 6, [0.36, 0.2, 0.13]);
    }
    m.mat = MAT_LAMP;
    m.cuboid([0.7, 16.0, -0.09], [0.9, 16.2, 0.09], [0.3, 0.26, 0.18]);
    m.cuboid([-1.0, 1.55, -0.08], [-0.8, 1.72, 0.08], [0.3, 0.2, 0.1]);
    // Heeled to leeward.
    let (s, c) = 0.13f32.sin_cos();
    for v in m.v.chunks_mut(VERTEX_STRIDE) {
        for i in [1, 4] {
            let (y, z) = (v[i], v[i + 1]);
            v[i] = c * y - s * z;
            v[i + 1] = s * y + c * z;
        }
    }
    m
}

/// A fisherman's open boat with a little wheelhouse, moored; blue and
/// white, or red and yellow.
pub fn fishing_boat(red: bool) -> Mesh {
    let mut m = Mesh::default();
    let (side, stripe) = if red {
        ([0.5, 0.06, 0.035], [0.7, 0.45, 0.06])
    } else {
        ([0.05, 0.24, 0.45], [0.74, 0.73, 0.69])
    };
    hull(&mut m, 6.8, 2.5, 0.95, side, stripe, [0.36, 0.24, 0.13]);
    m.cuboid([-1.6, 0.75, -0.7], [0.0, 2.35, 0.7], [0.74, 0.73, 0.69]);
    m.cuboid([-1.8, 2.35, -0.85], [0.2, 2.47, 0.85], side);
    m.mat = MAT_WINDOW;
    m.cuboid([-1.35, 1.55, -0.73], [0.03, 2.1, 0.73], [0.03, 0.04, 0.06]);
    m.mat = MAT_MATT;
    m.tube(
        [0.9, 0.8, 0.0],
        [0.9, 3.9, 0.0],
        0.05,
        0.035,
        5,
        [0.35, 0.22, 0.12],
    );
    m.mat = MAT_LAMP;
    m.cuboid([0.82, 3.9, -0.08], [0.98, 4.08, 0.08], [0.34, 0.24, 0.12]);
    m.mat = MAT_MATT;
    // Orange floats and a heap of net in the bow.
    m.boulder(
        [1.8, 0.95, 0.0],
        [0.65, 0.28, 0.5],
        3,
        7,
        [0.09, 0.2, 0.17],
        441,
    );
    for (x, z) in [(1.5f32, 0.4f32), (2.1, -0.2), (1.7, -0.35)] {
        m.boulder(
            [x, 1.2, z],
            [0.14, 0.14, 0.14],
            3,
            6,
            [0.62, 0.17, 0.03],
            443,
        );
    }
    m
}

/// A stone jetty out into the water, 34 m along +z from the shore, with
/// bollards, lamps and a red harbour light at its end.
pub fn jetty() -> Mesh {
    let mut m = Mesh::default();
    let stone = [0.44, 0.4, 0.33];
    for k in 0..9 {
        let z = k as f32 * 4.0 - 2.0;
        let c = scale(stone, 0.88 + 0.24 * rnd(451, k, 0));
        m.cuboid([-2.1, -7.0, z], [2.1, 1.3, z + 3.96], c);
        m.cuboid([-2.25, 1.3, z], [2.25, 1.5, z + 3.98], scale(c, 1.12));
    }
    for k in 0..4 {
        let z = 5.0 + 8.0 * k as f32;
        for x in [-1.9f32, 1.9] {
            m.tube([x, 1.5, z], [x, 2.0, z], 0.16, 0.2, 7, [0.06, 0.06, 0.06]);
        }
    }
    let end = 32.5;
    m.tube(
        [0.0, 1.5, end],
        [0.0, 5.4, end],
        0.5,
        0.34,
        10,
        [0.5, 0.05, 0.035],
    );
    m.tube(
        [0.0, 5.4, end],
        [0.0, 5.55, end],
        0.6,
        0.6,
        10,
        [0.7, 0.68, 0.63],
    );
    m.mat = MAT_LAMP;
    m.tube(
        [0.0, 5.55, end],
        [0.0, 6.15, end],
        0.26,
        0.26,
        8,
        [0.4, 0.06, 0.03],
    );
    m.mat = MAT_MATT;
    m.tube(
        [0.0, 6.15, end],
        [0.0, 6.5, end],
        0.36,
        0.04,
        8,
        [0.5, 0.05, 0.035],
    );
    let lamp = street_lamp();
    for z in [7.0, 19.0] {
        m.append(&lamp, [-1.6, 1.5, z], 0.0);
    }
    m
}

/// The lighthouse's two beams, along +x and -x from its light: a unit's
/// length each, brightness fading out along them (carried in the red).
pub fn beams() -> Mesh {
    let mut m = Mesh::default();
    let (nu, nv) = (10, 10);
    for s in [1.0f32, -1.0] {
        let at = |i: usize, j: usize| {
            let a = i as f32 / nu as f32 * TAU;
            let t = j as f32 / nv as f32;
            let r = 0.003 + 0.034 * t;
            [s * t, a.sin() * r, a.cos() * r]
        };
        sheet(&mut m, (nu, nv), true, false, at, |_, j, _, _| {
            [j as f32 / nv as f32, 0.0, 0.0]
        });
    }
    m
}

impl Mesh {
    /// `other` moved to `at` and turned by `a` about the y axis.
    fn append(&mut self, other: &Mesh, at: V3, a: f32) {
        let (s, c) = a.sin_cos();
        for v in other.v.chunks(VERTEX_STRIDE) {
            let turn = |x: f32, z: f32| (c * x + s * z, -s * x + c * z);
            let (x, z) = turn(v[0], v[2]);
            let (nx, nz) = turn(v[3], v[5]);
            self.v
                .extend_from_slice(&[x + at[0], v[1] + at[1], z + at[2], nx, v[4], nz]);
            self.v.extend_from_slice(&v[6..VERTEX_STRIDE]);
        }
    }
}
