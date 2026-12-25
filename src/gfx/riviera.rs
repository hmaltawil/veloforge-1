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
    hued, rnd, rough, tinted, Crown, Mesh, MAT_COAST_PLASTER, MAT_COAST_TILES, MAT_FABRIC,
    MAT_FLAGS, MAT_GLOSS, MAT_LAMP, MAT_LEAF, MAT_LIMESTONE, MAT_LOUVRE, MAT_MATT, MAT_PAINTED,
    MAT_WINDOW, VERTEX_STRIDE,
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
    flowering_bush(false)
}

/// The same bush from `OLEANDER_FAR_FROM` on: the same flowers, each one
/// triangle as big as its five petals, without the narrow leaves between.
pub fn oleander_far() -> Mesh {
    flowering_bush(true)
}

fn flowering_bush(far: bool) -> Mesh {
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
    let leaves: Vec<[V3; 3]> =
        m.v.chunks(3 * VERTEX_STRIDE)
            .map(|t| std::array::from_fn(|i| std::array::from_fn(|c| t[i * VERTEX_STRIDE + c])))
            .collect();
    let (spots, middle) = (outside(&leaves, 270, 331), whole.c);
    for (k, &(p, face)) in spots.iter().enumerate() {
        let q = |n: u32| rnd(333, k as u32, n);
        let d = norm(add(face, scale(norm(sub(p, middle)), 0.35)));
        let side = norm(cross(d, [0.31, 0.9, 0.2]));
        let up = cross(side, d);
        let spin = q(1) * TAU;
        let out = |a: f32, w: f32, lift: f32| {
            let (c, s) = ((a + spin).cos() * w, (a + spin).sin() * w);
            add(p, add(add(scale(side, c), scale(up, s)), scale(d, lift)))
        };
        if far {
            if k % 3 != 0 {
                let w = 1.27 * (0.021 + 0.011 * q(2));
                let n = norm(add(d, [0.0, 0.3, 0.0]));
                let col = tinted([0.93 * (0.85 + 0.3 * q(3)); 3]);
                for i in 0..3 {
                    m.push(out(i as f32 * TAU / 3.0, w, 0.01), n, col);
                }
            }
            continue;
        }
        if k % 3 == 0 {
            // A spray of narrow leaves, breaking the bush's outline.
            for i in 0..3 {
                let a = i as f32 * TAU / 3.0;
                let l = 0.075 + 0.04 * q(2 + i);
                let c = scale([0.05, 0.115, 0.035], 0.75 + 0.6 * q(5 + i));
                m.push(out(a - 0.9, 0.012, -0.004), d, c);
                m.push(out(a + 0.9, 0.012, -0.004), d, c);
                m.push(out(a, l, 0.035), d, scale(c, 1.35));
            }
            continue;
        }
        // A flower of five petals, its middle sunk in the leaves.
        let w = 0.021 + 0.011 * q(2);
        let n = norm(add(d, [0.0, 0.3, 0.0]));
        let col = 0.85 + 0.3 * q(3);
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0;
            m.push(p, n, tinted([0.72 * col; 3]));
            m.push(out(a - 0.5, w, 0.3 * w), n, tinted([col; 3]));
            m.push(out(a + 0.5, w, 0.3 * w), n, tinted([1.06 * col; 3]));
        }
    }
    m
}

/// The corners of each triangle of a mesh's vertices.
fn faces(v: &[f32]) -> Vec<[V3; 3]> {
    v.chunks(3 * VERTEX_STRIDE)
        .map(|t| std::array::from_fn(|i| std::array::from_fn(|c| t[i * VERTEX_STRIDE + c])))
        .collect()
}

/// Up to `n` spots on the outside of the triangles `faces`, spread evenly
/// over them, with the way each faces: none on a face hidden inside, so
/// what is set there neither floats nor is lost.
fn outside(faces: &[[V3; 3]], n: u32, seed: u32) -> Vec<(V3, V3)> {
    let area = |t: &[V3; 3]| len(cross(sub(t[1], t[0]), sub(t[2], t[0])));
    let total: f32 = faces.iter().map(area).sum();
    let middle = scale(
        faces.iter().flatten().fold([0.0; 3], |a, &p| add(a, p)),
        1.0 / (3 * faces.len()) as f32,
    );
    // Whether the ray from `p` along `d` meets any of them.
    let meets = |p: V3, d: V3| {
        faces.iter().any(|t| {
            let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
            let h = cross(d, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-9 {
                return false;
            }
            let s = sub(p, t[0]);
            let u = dot(s, h) / det;
            let q = cross(s, e1);
            let v = dot(d, q) / det;
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dot(e2, q) / det > 1e-4
        })
    };
    let mut out = Vec::new();
    for k in 0..n * 6 {
        if out.len() == n as usize {
            break;
        }
        let mut left = total * rnd(seed, k, 1);
        let Some(t) = faces.iter().find(|t| {
            left -= area(t);
            left <= 0.0
        }) else {
            continue;
        };
        let (mut u, mut v) = (rnd(seed, k, 2), rnd(seed, k, 3));
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
        let p = add(t[0], add(scale(e1, u), scale(e2, v)));
        let mut face = norm(cross(e1, e2));
        if dot(face, sub(p, middle)) < 0.0 {
            face = scale(face, -1.0);
        }
        // (None underneath, where nobody sees them.)
        if face[1] > -0.5 && !meets(p, face) {
            out.push((p, face));
        }
    }
    out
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
            m.mat = MAT_COAST_TILES;
            m.quad(lift(p), lift(q), r, t, shade(s as u32));
            m.mat = MAT_MATT;
            m.quad(p, q, lift(q), lift(p), scale(TERRACOTTA, 0.45));
        }
    }
}

/// The painted houses, in three shapes: a tall one, a wide one with a
/// loggia, and a small one with a terrace. Their walls take the tint.
pub fn villa(shape: u32) -> Mesh {
    house(shape, false)
}

/// The same house as seen from `HOUSE_FAR_FROM` on, of little over half the
/// triangles: what stands out by less than a pixel from there is drawn flat
/// on the wall, and flowers are fewer and bigger.
pub fn villa_far(shape: u32) -> Mesh {
    house(shape, true)
}

/// How far away houses, the front's orange trees, its stalls and oleanders
/// are drawn as their far models: where the two look the same.
pub const HOUSE_FAR_FROM: f32 = 85.0;
pub const ORANGE_FAR_FROM: f32 = 60.0;
pub const STALL_FAR_FROM: f32 = 60.0;
pub const OLEANDER_FAR_FROM: f32 = 70.0;

fn house(shape: u32, far: bool) -> Mesh {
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
    m.mat = MAT_LIMESTONE;
    m.cuboid(
        [-hx - 0.05, -FOOTING, -hz - 0.05],
        [hx + 0.05, 0.35, hz + 0.05],
        [0.4, 0.35, 0.27],
    );
    m.mat = MAT_COAST_PLASTER;
    m.cuboid([-hx, 0.35, -hz], [hx, wall, hz], paint);
    m.mat = MAT_MATT;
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
    // Under the eaves, a cornice, and at a corner the rain's way down.
    m.cuboid(
        [-hx - 0.2, wall - 0.12, -hz - 0.2],
        [hx + 0.2, wall - 0.02, hz + 0.2],
        scale(trim, 0.85),
    );
    m.block(
        Side::Front,
        hx - 0.62,
        hx - 0.53,
        0.2,
        wall,
        hz,
        hz + 0.09,
        [0.26, 0.15, 0.09],
    );
    // Dressed stones up the corners, long and short in turn.
    if shape != 2 {
        let n = ((wall - 0.5) / 0.5) as usize;
        for k in 0..n {
            let (y0, y1) = (0.4 + 0.5 * k as f32, 0.86 + 0.5 * k as f32);
            let c = scale([0.58, 0.51, 0.4], 0.85 + 0.3 * rnd(345, k as u32, shape));
            for side in [Side::Front, Side::Back, Side::East, Side::West] {
                let long = matches!(side, Side::Front | Side::Back);
                let (half, d) = if long { (hx, hz) } else { (hz, hx) };
                let w = if (k % 2 == 0) == long { 0.62 } else { 0.34 };
                m.panel(side, -half - 0.03, w - half, y0, y1, d + 0.03, c);
                m.panel(side, half - w, half + 0.03, y0, y1, d + 0.03, c);
            }
        }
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
                    front_door(&mut m, u, d, shutters);
                    continue;
                }
                // One in seven has its shutters closed against the sun.
                let n = k + f * 2 + side as usize * 3;
                let light = if n % 7 == 4 { None } else { Some(n % 3 != 1) };
                pane(&mut m, side, u, v, d, light, shutters, far);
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
        blooms(m, [u, y + 0.75, hz + 1.12], w * 0.92, 0.34, 9, seed, far);
    };
    match shape {
        0 => {
            balcony(&mut m, 0.0, storey + 0.05, 1.1, 351);
            balcony(&mut m, 0.0, 2.0 * storey + 0.05, 1.1, 352);
            // A cafe: striped awnings, and tables out on the paving.
            for (k, u) in [-2.05f32, 2.05].into_iter().enumerate() {
                awning(&mut m, u, 2.75, hz, 1.0);
                table(&mut m, [u * 0.95, 0.0, hz + 1.75], k as u32);
            }
            washing(&mut m, 4.6, hx, 1.9);
        }
        1 => {
            // The loggia: three arches in shade in front of the ground floor.
            let (y0, y1) = (0.0, 2.75);
            let out = hz + 2.3;
            m.block(Side::Front, -hx, hx, y1, y1 + 0.22, hz, out, trim);
            // A balustrade round the terrace on top of it.
            let rail = y1 + 0.22;
            for (a, b, c, d) in [
                (-hx, hx, out - 0.2, out),
                (-hx, 0.2 - hx, hz, out),
                (hx - 0.2, hx, hz, out),
            ] {
                m.block(Side::Front, a, b, rail + 0.62, rail + 0.74, c, d, trim);
            }
            let posts = 22;
            for k in 0..=posts {
                let x = (hx - 0.1) * (2.0 * k as f32 / posts as f32 - 1.0);
                let w = if k % 11 == 0 { 0.12 } else { 0.055 };
                let (z0, z1) = (out - 0.1 - w, out - 0.1 + w);
                if far {
                    m.panel(Side::Front, x - w, x + w, rail, rail + 0.62, z1, trim);
                } else {
                    m.block(Side::Front, x - w, x + w, rail, rail + 0.62, z0, z1, trim);
                }
            }
            m.mat = MAT_LIMESTONE;
            m.block(
                Side::Front,
                -hx,
                hx,
                -FOOTING,
                0.1,
                hz,
                out,
                [0.46, 0.38, 0.28],
            );
            m.mat = MAT_MATT;
            m.block(
                Side::Front,
                -hx - 0.06,
                hx + 0.06,
                0.1,
                0.17,
                hz,
                out + 0.06,
                [0.42, 0.22, 0.13],
            );
            flowerpot(&mut m, -hx + 1.0, hz + 0.2, 1, far);
            flowerpot(&mut m, hx - 1.0, hz + 0.2, 2, far);
            m.mat = MAT_COAST_PLASTER;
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
            m.mat = MAT_MATT;
            // The columns' feet and heads.
            for x in [-hx + 0.2, -hx / 3.0, hx / 3.0, hx - 0.2] {
                for (y, h) in [(0.17, 0.2), (y1 - 1.0, 0.12)] {
                    let (z0, z1) = (out - 0.46, out + 0.06);
                    m.block(Side::Front, x - 0.26, x + 0.26, y, y + h, z0, z1, trim);
                }
            }
            blooms(&mut m, [-hx + 0.6, 2.7, out + 0.1], 1.2, 0.6, 26, 353, far);
            blooms(
                &mut m,
                [-hx + 0.2, 1.6, out + 0.12],
                0.35,
                1.3,
                16,
                354,
                far,
            );
        }
        _ => {
            balcony(&mut m, 2.05, storey + 0.05, 0.95, 355);
            // A bench and pots by the door, and washing out to dry.
            m.bench(Side::Front, 2.05, hz);
            flowerpot(&mut m, 0.95, hz + 0.1, 3, far);
            flowerpot(&mut m, -0.95, hz + 0.1, 4, far);
            washing(&mut m, 4.6, hx, 1.7);
            // Bougainvillea climbing the corner and over the door.
            blooms(&mut m, [-hx + 0.5, 1.5, hz + 0.18], 0.6, 1.5, 26, 356, far);
            blooms(&mut m, [-hx + 1.7, 2.95, hz + 0.2], 1.7, 0.4, 22, 357, far);
        }
    }
    // A chimney with a tiled cap.
    let (cx, cy) = (hx * 0.45, wall + if shape == 1 { 2.2 } else { 1.9 });
    m.mat = MAT_COAST_PLASTER;
    m.cuboid([cx - 0.3, wall, -1.1], [cx + 0.3, cy, -0.6], paint);
    m.mat = MAT_MATT;
    m.cuboid(
        [cx - 0.4, cy, -1.2],
        [cx + 0.4, cy + 0.14, -0.5],
        TERRACOTTA,
    );
    m
}

/// A window with louvred shutters, its stone surround and its sill: fewer
/// triangles than the farmhouses' (a village has hundreds). `light` is
/// whether it is lit after dark, or none with its shutters closed; `far`,
/// as seen from far off, flat on the wall.
#[allow(clippy::too_many_arguments)]
fn pane(
    m: &mut Mesh,
    side: Side,
    u: f32,
    v: f32,
    d: f32,
    light: Option<bool>,
    shutters: V3,
    far: bool,
) {
    let (w, h) = (0.45, 1.35);
    let trim = [0.68, 0.65, 0.58];
    let (a, b) = (u - w - 0.1, u + w + 0.1);
    if far {
        m.panel(side, a, b, v - 0.16, v + h + 0.17, d + 0.05, trim);
        let part = |m: &mut Mesh, mat: f32, x0: f32, x1: f32, out: f32, col: V3| {
            m.mat = mat;
            m.panel(side, x0, x1, v, v + h, d + out, col);
            m.mat = MAT_MATT;
        };
        let leaf = scale(shutters, 0.95);
        let Some(lit) = light else {
            part(m, MAT_LOUVRE, u - w, u + w, 0.12, leaf);
            return;
        };
        let glass = if lit { MAT_WINDOW } else { MAT_GLOSS };
        part(m, glass, u - w, u + w, 0.12, buildings::GLASS);
        m.panel(side, u - 0.03, u + 0.03, v, v + h, d + 0.15, trim);
        for y in [v + 0.45, v + 0.9] {
            m.panel(side, u - w, u + w, y - 0.018, y + 0.018, d + 0.14, trim);
        }
        for s in [-1.0f32, 1.0] {
            let c = u + s * (w + 0.36);
            part(m, MAT_LOUVRE, c - 0.24, c + 0.24, 0.12, leaf);
        }
        return;
    }
    m.panel(side, a, b, v - 0.1, v + h + 0.1, d + 0.04, trim);
    // The sill, and a lintel that throws a little shade.
    m.block(
        side,
        a - 0.05,
        b + 0.05,
        v - 0.16,
        v - 0.06,
        d,
        d + 0.17,
        trim,
    );
    m.block(
        side,
        a - 0.04,
        b + 0.04,
        v + h + 0.06,
        v + h + 0.17,
        d,
        d + 0.11,
        trim,
    );
    let leaf = |m: &mut Mesh, c: f32, half: f32, out: f32| {
        let (y0, y1) = (v - 0.03, v + h + 0.04);
        m.panel(
            side,
            c - half,
            c + half,
            y0,
            y1,
            d + out,
            scale(shutters, 0.8),
        );
        let mid = (y0 + y1) / 2.0;
        m.mat = MAT_LOUVRE;
        for (p, q) in [(y0 + 0.07, mid - 0.035), (mid + 0.035, y1 - 0.07)] {
            let r = half - 0.05;
            m.panel(side, c - r, c + r, p, q, d + out + 0.015, shutters);
        }
        m.mat = MAT_MATT;
    };
    let Some(lit) = light else {
        leaf(m, u - w / 2.0, w / 2.0 - 0.01, 0.07);
        leaf(m, u + w / 2.0, w / 2.0 - 0.01, 0.07);
        return;
    };
    m.mat = if lit { MAT_WINDOW } else { MAT_GLOSS };
    m.panel(side, u - w, u + w, v, v + h, d + 0.07, buildings::GLASS);
    m.mat = MAT_MATT;
    // The frame's upright and two bars.
    m.panel(side, u - 0.03, u + 0.03, v, v + h, d + 0.1, trim);
    for y in [v + 0.45, v + 0.9] {
        m.panel(side, u - w, u + w, y - 0.018, y + 0.018, d + 0.09, trim);
    }
    for s in [-1.0f32, 1.0] {
        leaf(m, u + s * (w + 0.36), 0.24, 0.09);
    }
}

/// A house's front door: panelled, in a stone surround under a round head
/// with a light in it, a step before it and a lamp beside it.
fn front_door(m: &mut Mesh, u: f32, d: f32, paint: V3) {
    let side = Side::Front;
    let stone = [0.6, 0.53, 0.42];
    let (w, h) = (0.56, 2.05);
    let front = d + 0.12;
    for s in [-1.0f32, 1.0] {
        let x = u + s * (w + 0.11);
        m.block(side, x - 0.12, x + 0.12, 0.0, h, d, front, stone);
    }
    m.panel(side, u - w, u + w, 0.0, h, d + 0.05, paint);
    for (y0, y1) in [(0.22, 0.95), (1.08, 1.92)] {
        for s in [-1.0f32, 1.0] {
            let x = u + s * 0.27;
            m.panel(side, x - 0.2, x + 0.2, y0, y1, d + 0.07, scale(paint, 1.5));
        }
    }
    let n = 8;
    let at = |k: usize, r: f32, z: f32| {
        let a = k as f32 / n as f32 * TAU / 2.0;
        [u + a.cos() * r, h + a.sin() * r * 0.8, z]
    };
    for k in 0..n {
        let (p, q) = (at(k, w, front), at(k + 1, w, front));
        let (r, s) = (at(k + 1, w + 0.22, front), at(k, w + 0.22, front));
        m.quad(p, s, r, q, scale(stone, 0.9 + 0.2 * (k % 2) as f32));
        m.mat = MAT_WINDOW;
        m.tri(
            [u, h, d + 0.06],
            at(k, w, d + 0.06),
            at(k + 1, w, d + 0.06),
            buildings::GLASS,
        );
        m.mat = MAT_MATT;
    }
    m.block(side, u - 0.95, u + 0.95, 0.0, 0.16, d, d + 0.55, stone);
    m.lamp(side, u + 0.95, 2.0, d);
}

/// A striped awning over a window: `half` its half width, its back edge at
/// `y` on the front wall at `d`. Its stripes take the tint.
fn awning(m: &mut Mesh, u: f32, y: f32, d: f32, half: f32) {
    m.mat = MAT_FABRIC;
    let n = 7;
    let (back, front) = (d + 0.05, d + 1.25);
    for k in 0..n {
        let x = |k: usize| u + half * (2.0 * k as f32 / n as f32 - 1.0);
        let (a, b) = (x(k), x(k + 1));
        let col = if k % 2 == 0 {
            tinted([0.95; 3])
        } else {
            [0.74, 0.71, 0.64]
        };
        m.quad(
            [a, y - 0.5, front],
            [b, y - 0.5, front],
            [b, y, back],
            [a, y, back],
            col,
        );
        m.quad(
            [a, y - 0.72, front],
            [b, y - 0.72, front],
            [b, y - 0.5, front],
            [a, y - 0.5, front],
            scale(col, 0.9),
        );
    }
    m.mat = MAT_MATT;
}

/// A cafe table with its cloth and two chairs, standing at `p`.
fn table(m: &mut Mesh, p: V3, seed: u32) {
    let iron = [0.04, 0.045, 0.05];
    let o = |x: f32, y: f32, z: f32| add(p, [x, y, z]);
    m.tube(o(0.0, 0.0, 0.0), o(0.0, 0.72, 0.0), 0.035, 0.035, 4, iron);
    m.disc(o(0.0, 0.02, 0.0), 0.24, [0.0, 1.0, 0.0], 8, iron);
    m.mat = MAT_FABRIC;
    let cloth = [0.72, 0.7, 0.64];
    m.disc(o(0.0, 0.76, 0.0), 0.42, [0.0, 1.0, 0.0], 10, cloth);
    m.tube(o(0.0, 0.6, 0.0), o(0.0, 0.76, 0.0), 0.44, 0.42, 10, cloth);
    m.mat = MAT_MATT;
    let wood = [[0.09, 0.2, 0.27], [0.36, 0.2, 0.09]][(seed % 2) as usize];
    for s in [-1.0f32, 1.0] {
        let x = s * 0.78;
        let c = |x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32| {
            (o(x + s * x0, y0, z0), o(x + s * x1, y1, z1))
        };
        let mut part = |(a, b): (V3, V3)| {
            m.cuboid(
                [a[0].min(b[0]), a[1], a[2]],
                [a[0].max(b[0]), b[1], b[2]],
                wood,
            )
        };
        part(c(-0.2, 0.42, -0.2, 0.2, 0.47, 0.2));
        part(c(0.16, 0.62, -0.2, 0.2, 0.92, 0.2));
        for z in [-0.18f32, 0.14] {
            part(c(-0.18, 0.0, z, -0.14, 0.42, z + 0.04));
            part(c(0.16, 0.0, z, 0.2, 0.9, z + 0.04));
        }
    }
}

/// Washing on a line along a side wall at height `y`, `half` each way.
fn washing(m: &mut Mesh, y: f32, d: f32, half: f32) {
    let out = d + 0.42;
    let side = Side::West;
    m.block(side, -half, half, y, y + 0.015, out, out + 0.015, [0.5; 3]);
    for u in [-half, half] {
        m.block(
            side,
            u - 0.02,
            u + 0.02,
            y - 0.02,
            y + 0.02,
            d,
            out,
            [0.05; 3],
        );
    }
    m.mat = MAT_FABRIC;
    let mut u = -half + 0.12;
    for k in 0..6u32 {
        let (w, h) = (0.34 + 0.32 * rnd(347, k, 1), 0.5 + 0.45 * rnd(347, k, 2));
        if u + w > half {
            break;
        }
        let col = [
            [0.74, 0.73, 0.7],
            [0.2, 0.34, 0.5],
            [0.72, 0.7, 0.62],
            [0.6, 0.16, 0.12],
            [0.7, 0.55, 0.22],
            [0.73, 0.73, 0.72],
        ][k as usize];
        m.panel(side, u, u + w, y - h, y, out + 0.01, col);
        u += w + 0.1;
    }
    m.mat = MAT_MATT;
}

/// A spill of bougainvillea: `n` tufts of magenta and green about `c`,
/// `w` and `h` either way, close against what is behind it (`far`: see
/// [`tuft`]).
#[allow(clippy::too_many_arguments)]
fn blooms(m: &mut Mesh, c: V3, w: f32, h: f32, n: u32, seed: u32, far: bool) {
    for k in 0..n {
        let q = |i: u32| rnd(seed, k, i);
        let p = [
            c[0] + w * (2.0 * q(1) - 1.0),
            c[1] + h * (2.0 * q(2) - 1.0) * (1.0 - 0.3 * q(3)),
            c[2] + 0.12 * (q(4) - 0.5),
        ];
        let col = scale([0.56, 0.05, 0.26], 0.75 + 0.5 * q(7));
        tuft(m, p, 0.19 + 0.1 * q(5), 18, col, 0.3, seed + k, far);
    }
}

/// A loose ball of `n` small leaves and flowers `r` across the middle, a
/// `green` part of them leaves and the rest `col`. `far`, from far off, a
/// third of the same leaves, each as big as three.
#[allow(clippy::too_many_arguments)]
fn tuft(m: &mut Mesh, c: V3, r: f32, n: u32, col: V3, green: f32, seed: u32, far: bool) {
    let was = m.mat;
    m.mat = MAT_LEAF;
    let (step, grown) = if far { (3, 1.7) } else { (1, 1.0) };
    for k in (0..n).skip(step / 2).step_by(step) {
        let q = |i: u32| rnd(seed + 7000, k, i);
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
        let a = k as f32 * 2.399_963 + q(1);
        let s = (1.0 - y * y).sqrt();
        let d = [a.cos() * s, y, a.sin() * s];
        let p = add(c, scale(d, r * (0.55 + 0.45 * q(2))));
        // Lying across the ball, tipped every way.
        let side = norm(add(cross(d, [0.3, 0.9, 0.2]), scale(d, 0.8 * (q(3) - 0.5))));
        let up = norm(add(cross(side, d), scale(d, 0.8 * (q(4) - 0.5))));
        let l = grown * r * (0.42 + 0.25 * q(5));
        let t = if q(6) < green {
            scale([0.06, 0.13, 0.035], 0.7 + 0.7 * q(7))
        } else {
            scale(col, 0.75 + 0.5 * q(7))
        };
        let n = norm(add(d, [0.0, 0.25, 0.0]));
        m.push(add(p, scale(side, -l)), n, t);
        m.push(add(p, scale(side, l)), n, t);
        m.push(add(p, scale(up, 1.5 * l)), n, scale(t, 1.2));
    }
    m.mat = was;
}

/// A clay pot of geraniums at `u` along the front and `d` out.
fn flowerpot(m: &mut Mesh, u: f32, d: f32, seed: u32, far: bool) {
    let z = d + 0.4;
    m.tube([u, 0.0, z], [u, 0.4, z], 0.17, 0.25, 9, [0.45, 0.2, 0.11]);
    m.tube([u, 0.38, z], [u, 0.47, z], 0.29, 0.29, 9, [0.5, 0.24, 0.14]);
    m.disc([u, 0.44, z], 0.27, [0.0, 1.0, 0.0], 9, [0.07, 0.05, 0.035]);
    for k in 0..3 {
        let a = k as f32 * 2.1 + seed as f32;
        let c = [
            u + 0.12 * a.cos(),
            0.62 + 0.09 * k as f32,
            z + 0.12 * a.sin(),
        ];
        tuft(m, c, 0.24, 26, [0.55, 0.05, 0.04], 0.72, seed * 5 + k, far);
    }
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
    m.mat = MAT_COAST_PLASTER;
    m.cuboid([-hx, 0.5, -hz], [hx, wall, hz], wash);
    m.mat = MAT_MATT;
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
            m.mat = MAT_COAST_TILES;
            m.quad(
                [a[0], a[1], -hz - 0.3],
                [a[0], a[1], hz + 0.1],
                [b[0], b[1], hz + 0.1],
                [b[0], b[1], -hz - 0.3],
                c,
            );
            m.mat = MAT_MATT;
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
    m.mat = MAT_COAST_PLASTER;
    body(&mut m, -FOOTING, 13.0, t, wash);
    m.mat = MAT_MATT;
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
    m.mat = MAT_COAST_TILES;
    for k in 0..4 {
        m.tri(
            c[k],
            c[(k + 1) % 4],
            apex,
            scale(TERRACOTTA, 0.9 + 0.1 * (k % 2) as f32),
        );
    }
    m.mat = MAT_MATT;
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

/// A piece of the villages' raised pavement along the road, `WALL_PIECE`
/// long: its kerb of pale granite at z = 0, a bollard, and its flagstones
/// behind (+z), `PAVEMENT` wide. y = 0 is the road's edge.
pub fn pavement() -> Mesh {
    let mut m = Mesh::default();
    let half = super::fields::WALL_PIECE / 2.0;
    let granite = [0.5, 0.48, 0.44];
    let top = PAVEMENT_TOP;
    m.cuboid(
        [-half, -1.2, 0.05],
        [half, top - 0.03, 0.3],
        scale(granite, 0.45),
    );
    for k in 0..3 {
        let x0 = -half + half * 2.0 / 3.0 * k as f32;
        let (a, b) = (x0 + 0.012, x0 + half * 2.0 / 3.0 - 0.012);
        let c = scale(granite, 0.86 + 0.28 * rnd(501, k, 1));
        // Its face, a worn edge, and its top.
        m.quad(
            [a, top - 0.05, 0.0],
            [b, top - 0.05, 0.0],
            [b, -0.4, 0.0],
            [a, -0.4, 0.0],
            c,
        );
        m.quad(
            [a, top, 0.05],
            [b, top, 0.05],
            [b, top - 0.05, 0.0],
            [a, top - 0.05, 0.0],
            scale(c, 1.12),
        );
        m.quad(
            [a, top, 0.32],
            [b, top, 0.32],
            [b, top, 0.05],
            [a, top, 0.05],
            c,
        );
    }
    m.mat = MAT_FLAGS;
    let y = top - 0.004;
    m.cuboid([-half, -1.2, 0.3], [half, y, PAVEMENT], [0.42, 0.36, 0.28]);
    m.mat = MAT_MATT;
    let iron = [0.03, 0.045, 0.045];
    m.tube([0.0, top, 0.55], [0.0, top + 0.1, 0.55], 0.1, 0.08, 7, iron);
    m.tube(
        [0.0, top + 0.1, 0.55],
        [0.0, top + 0.72, 0.55],
        0.055,
        0.05,
        7,
        iron,
    );
    m.tube(
        [0.0, top + 0.72, 0.55],
        [0.0, top + 0.78, 0.55],
        0.075,
        0.075,
        7,
        iron,
    );
    m.tube(
        [0.0, top + 0.78, 0.55],
        [0.0, top + 0.88, 0.55],
        0.06,
        0.015,
        7,
        iron,
    );
    m
}

/// How high the villages' pavement stands over the road's edge, and how
/// wide it is (m).
pub const PAVEMENT_TOP: f32 = 0.16;
pub const PAVEMENT: f32 = 3.2;

/// A clipped orange tree in fruit, in a square stone planter.
pub fn orange_tree() -> Mesh {
    orange(false)
}

/// The same tree from `ORANGE_FAR_FROM` on: the same leaves and fruit, each
/// of fewer triangles.
pub fn orange_tree_far() -> Mesh {
    orange(true)
}

fn orange(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let stone = [0.52, 0.46, 0.36];
    m.cuboid([-0.5, -0.1, -0.5], [0.5, 0.5, 0.5], stone);
    m.cuboid([-0.56, 0.5, -0.56], [0.56, 0.6, 0.56], scale(stone, 1.15));
    m.cuboid([-0.44, 0.6, -0.44], [0.44, 0.61, 0.44], [0.07, 0.05, 0.03]);
    m.sweep(
        &[
            ([0.0, 0.55, 0.0], 0.07),
            ([0.02, 1.2, 0.01], 0.055),
            ([0.0, 1.95, 0.0], 0.05),
        ],
        6,
        rough(OLIVE_BARK, 511),
    );
    let c = [0.0, 2.65, 0.0];
    let whole = Crown { c, r: 0.95 };
    m.mat = MAT_LEAF;
    let from = m.v.len();
    m.leaf_mass(
        c,
        [0.72, 0.7, 0.72],
        11,
        (0.34, 0.44),
        (0.72, 0.95),
        [0.045, 0.115, 0.03],
        513,
        whole,
        (4, 6),
    );
    for v in m.v[from..].chunks_mut(VERTEX_STRIDE) {
        for c in &mut v[6..9] {
            *c = c.abs();
        }
    }
    let leaves = faces(&m.v[from..]);
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (k, &(p, _)) in outside(&leaves, 90, 517).iter().enumerate() {
        let k = k as u32;
        if k.is_multiple_of(4) {
            m.mat = MAT_MATT;
            let col = scale([0.72, 0.25, 0.015], 0.85 + 0.3 * rnd(519, k, 1));
            let (rings, round) = if far { (2, 3) } else { (4, 6) };
            m.ellipsoid_in(p, axes, [0.062; 3], rings, round, col);
            m.mat = MAT_LEAF;
        } else {
            tuft(&mut m, p, 0.13, 4, [0.05, 0.13, 0.03], 1.0, 520 + k, far);
        }
    }
    m.mat = MAT_MATT;
    m
}

/// A bench of slats on iron legs, its seat towards -z.
pub fn sea_bench() -> Mesh {
    let mut m = Mesh::default();
    let wood = [0.3, 0.17, 0.08];
    let iron = [0.03, 0.045, 0.045];
    for (y, z) in [(0.44f32, -0.22f32), (0.45, -0.07), (0.45, 0.08)] {
        m.cuboid([-0.95, y, z - 0.06], [0.95, y + 0.04, z + 0.06], wood);
    }
    for (y, z) in [(0.58f32, 0.2f32), (0.74, 0.24), (0.9, 0.28)] {
        m.cuboid([-0.95, y, z], [0.95, y + 0.12, z + 0.035], wood);
    }
    for x in [-0.8f32, 0.8] {
        m.cuboid([x - 0.03, 0.0, -0.26], [x + 0.03, 0.44, -0.2], iron);
        m.cuboid([x - 0.03, 0.0, 0.18], [x + 0.03, 1.0, 0.24], iron);
        m.cuboid([x - 0.03, 0.62, -0.26], [x + 0.03, 0.66, 0.22], iron);
        m.cuboid([x - 0.03, 0.44, -0.26], [x + 0.03, 0.64, -0.22], iron);
    }
    m
}

/// A motor scooter on its stand, facing +x. Its bodywork takes the tint.
pub fn scooter() -> Mesh {
    let mut m = Mesh::default();
    let paint = tinted([1.0; 3]);
    let black = [0.025, 0.025, 0.028];
    let chrome = [0.5, 0.5, 0.52];
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for x in [-0.6f32, 0.62] {
        m.tube([x, 0.22, -0.05], [x, 0.22, 0.05], 0.22, 0.22, 14, black);
        for s in [-1.0f32, 1.0] {
            m.disc([x, 0.22, 0.052 * s], 0.22, [0.0, 0.0, s], 14, black);
            m.disc([x, 0.22, 0.056 * s], 0.12, [0.0, 0.0, s], 10, chrome);
        }
    }
    m.mat = MAT_GLOSS;
    // The tail over the back wheel, the footboard, the leg shield.
    m.ellipsoid_in([-0.52, 0.48, 0.0], axes, [0.42, 0.23, 0.2], 7, 12, paint);
    m.cuboid([-0.3, 0.24, -0.16], [0.3, 0.3, 0.16], paint);
    for (z0, z1) in [(-0.23f32, 0.0f32), (0.0, 0.23)] {
        let bow = |z: f32, y: f32| {
            [
                0.28 + 0.22 * (y - 0.27) + if z == 0.0 { 0.08 } else { 0.0 },
                y,
                z,
            ]
        };
        m.quad(
            bow(z0, 0.27),
            bow(z1, 0.27),
            bow(z1, 0.92),
            bow(z0, 0.92),
            paint,
        );
    }
    m.ellipsoid_in([0.62, 0.42, 0.0], axes, [0.25, 0.1, 0.1], 5, 9, paint);
    m.ellipsoid_in([0.46, 1.02, 0.0], axes, [0.15, 0.1, 0.12], 5, 9, paint);
    m.mat = MAT_MATT;
    m.tube([0.62, 0.24, 0.0], [0.44, 1.0, 0.0], 0.035, 0.035, 6, chrome);
    m.tube([0.4, 1.04, -0.32], [0.4, 1.04, 0.32], 0.02, 0.02, 5, black);
    m.disc(
        [0.6, 1.03, 0.0],
        0.075,
        [1.0, 0.0, 0.0],
        10,
        [0.7, 0.68, 0.6],
    );
    m.ellipsoid_in(
        [-0.38, 0.75, 0.0],
        axes,
        [0.36, 0.07, 0.14],
        5,
        10,
        [0.11, 0.06, 0.035],
    );
    m.tube(
        [-0.05, 0.24, 0.0],
        [-0.12, 0.0, 0.16],
        0.015,
        0.015,
        4,
        black,
    );
    m.tube(
        [-0.05, 0.24, 0.0],
        [-0.12, 0.0, -0.16],
        0.015,
        0.015,
        4,
        black,
    );
    m
}

/// A market stall: crates of fruit on a sloping counter, facing -z, under
/// a striped awning that takes the tint.
pub fn stall() -> Mesh {
    fruit_stall(false)
}

/// The same stall from `STALL_FAR_FROM` on, its fruit a heap in each crate.
pub fn stall_far() -> Mesh {
    fruit_stall(true)
}

fn fruit_stall(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let wood = [0.33, 0.2, 0.1];
    for x in [-1.25f32, 1.25] {
        for (z, h) in [(-0.62f32, 2.05f32), (0.62, 2.45)] {
            m.cuboid([x - 0.035, 0.0, z - 0.035], [x + 0.035, h, z + 0.035], wood);
        }
    }
    // The counter, with a cloth down its front.
    m.quad(
        [-1.2, 0.7, -0.6],
        [-1.2, 0.98, 0.35],
        [1.2, 0.98, 0.35],
        [1.2, 0.7, -0.6],
        wood,
    );
    m.mat = MAT_FABRIC;
    m.quad(
        [1.2, 0.05, -0.61],
        [-1.2, 0.05, -0.61],
        [-1.2, 0.7, -0.61],
        [1.2, 0.7, -0.61],
        [0.1, 0.2, 0.13],
    );
    for x in [-1.2f32, 1.2] {
        m.quad(
            [x, 0.05, -0.6],
            [x, 0.05, 0.35],
            [x, 0.98, 0.35],
            [x, 0.7, -0.6],
            [0.09, 0.18, 0.12],
        );
    }
    let n = 8;
    for k in 0..n {
        let x = |k: usize| -1.4 + 2.8 * k as f32 / n as f32;
        let (a, b) = (x(k), x(k + 1));
        let col = if k % 2 == 0 {
            tinted([1.0; 3])
        } else {
            [0.74, 0.71, 0.64]
        };
        m.quad(
            [a, 2.05, -0.95],
            [a, 2.5, 0.75],
            [b, 2.5, 0.75],
            [b, 2.05, -0.95],
            col,
        );
        m.quad(
            [b, 1.83, -0.95],
            [a, 1.83, -0.95],
            [a, 2.05, -0.95],
            [b, 2.05, -0.95],
            scale(col, 0.9),
        );
    }
    m.mat = MAT_MATT;
    let fruit = [
        [0.72, 0.26, 0.02],
        [0.7, 0.55, 0.05],
        [0.5, 0.03, 0.02],
        [0.17, 0.3, 0.04],
        [0.32, 0.04, 0.12],
        [0.62, 0.05, 0.02],
        [0.68, 0.4, 0.1],
        [0.12, 0.26, 0.04],
    ];
    for (k, col) in fruit.into_iter().enumerate() {
        let (i, j) = ((k % 4) as f32, (k / 4) as f32);
        let (x, z) = (-0.88 + 0.587 * i, -0.36 + 0.46 * j);
        let y = 0.77 + 0.135 * j;
        m.cuboid(
            [x - 0.27, y, z - 0.2],
            [x + 0.27, y + 0.14, z + 0.2],
            [0.42, 0.29, 0.15],
        );
        if far {
            m.cuboid(
                [x - 0.25, y + 0.1, z - 0.18],
                [x + 0.25, y + 0.2, z + 0.18],
                scale(col, 0.85),
            );
            continue;
        }
        for f in 0..12u32 {
            let p = [
                x - 0.18 + 0.12 * (f % 4) as f32,
                y + 0.15 + 0.03 * rnd(531, f, k as u32),
                z - 0.12 + 0.12 * (f / 4) as f32,
            ];
            let c = scale(col, 0.8 + 0.4 * rnd(533, f, k as u32));
            m.boulder(p, [0.075; 3], 3, 5, c, 535 + f);
        }
    }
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

/// The lighthouse: a tower banded in red and white on a foot of dressed
/// stone, its doorway and stair windows, the gallery on its brackets, the
/// lantern with its lens behind diagonal glazing, and round it the keepers'
/// yard: their house, a walled terrace, and a flight of steps.
pub fn lighthouse() -> Mesh {
    let mut m = Mesh::default();
    let red = [0.5, 0.035, 0.025];
    let white = [0.78, 0.77, 0.73];
    let stone = [0.52, 0.46, 0.36];
    let iron = [0.05, 0.05, 0.055];
    // A point at angle `a`, `r` out from the tower's middle and `y` up.
    let round = |a: f32, r: f32, y: f32| [a.cos() * r, y, a.sin() * r];
    // The rock it stands on, faced with stone, and its paved top.
    m.mat = MAT_LIMESTONE;
    m.tube([0.0, -7.0, 0.0], [0.0, 0.3, 0.0], 6.6, 5.8, 24, stone);
    m.disc([0.0, 0.3, 0.0], 5.8, [0.0, 1.0, 0.0], 24, stone);
    m.mat = MAT_MATT;
    // The yard's low wall and its coping, open towards the house.
    for k in 0..24 {
        let (a, b) = (k as f32 / 24.0 * TAU, (k + 1) as f32 / 24.0 * TAU);
        if (10..14).contains(&k) {
            continue;
        }
        m.mat = MAT_PAINTED;
        for (r, flip) in [(5.75f32, false), (5.45, true)] {
            let (p, q) = (round(a, r, 0.3), round(b, r, 0.3));
            let (s, t) = (round(b, r, 1.15), round(a, r, 1.15));
            if flip {
                m.quad(p, q, s, t, WHITEWASH);
            } else {
                m.quad(q, p, t, s, WHITEWASH);
            }
        }
        m.mat = MAT_MATT;
        let c = scale(stone, 1.1);
        let top = 1.27;
        m.quad(
            round(a, 5.4, top),
            round(b, 5.4, top),
            round(b, 5.82, top),
            round(a, 5.82, top),
            c,
        );
        m.quad(
            round(b, 5.82, 1.13),
            round(a, 5.82, 1.13),
            round(a, 5.82, top),
            round(b, 5.82, top),
            c,
        );
    }
    let r = |y: f32| 3.0 - 1.15 * (y / 23.0) + 0.5 * (1.0 - (y / 3.0).min(1.0)).powi(2);
    // Its foot: courses of dressed blocks, each stone a shade of its own.
    for c in 0..5 {
        let (y0, y1) = (0.3 + 0.42 * c as f32, 0.3 + 0.42 * (c + 1) as f32);
        let n = 16;
        for k in 0..n {
            let a = |k: usize, by: f32| ((k as f32) + 0.5 * (c % 2) as f32 + by) / n as f32 * TAU;
            let col = scale(stone, 0.78 + 0.42 * rnd(405, c as u32, k as u32));
            let (a0, a1) = (a(k, 0.035), a(k + 1, -0.035));
            let am = (a0 + a1) / 2.0;
            let (p0, p1) = (r(y0) + 0.1, r(y1) + 0.1);
            for (s, t) in [(a0, am), (am, a1)] {
                m.quad(
                    round(t, p0, y0 + 0.03),
                    round(s, p0, y0 + 0.03),
                    round(s, p1, y1),
                    round(t, p1, y1),
                    col,
                );
            }
        }
        m.tube(
            [0.0, y0, 0.0],
            [0.0, y1, 0.0],
            r(y0) + 0.05,
            r(y1) + 0.05,
            32,
            scale(stone, 0.4),
        );
    }
    m.tube(
        [0.0, 2.4, 0.0],
        [0.0, 2.62, 0.0],
        r(2.4) + 0.2,
        r(2.6) + 0.12,
        32,
        scale(stone, 1.2),
    );
    // The tower, painted, with an edge standing proud between the bands.
    m.mat = MAT_PAINTED;
    let marks = [2.4f32, 6.4, 10.4, 14.4, 18.4, 21.6];
    for (k, w) in marks.windows(2).enumerate() {
        let col = if k % 2 == 1 { red } else { white };
        m.tube(
            [0.0, w[0], 0.0],
            [0.0, w[1], 0.0],
            r(w[0]),
            r(w[1]),
            32,
            col,
        );
    }
    m.mat = MAT_MATT;
    for &y in &marks[1..5] {
        m.tube(
            [0.0, y - 0.09, 0.0],
            [0.0, y + 0.09, 0.0],
            r(y) + 0.06,
            r(y) + 0.06,
            32,
            white,
        );
    }
    // A thing set on the tower's side at angle `a`: from `w0` to `w1`
    // across, `y0` to `y1` up, standing `d0` to `d1` out from its face.
    let set = |m: &mut Mesh,
               a: f32,
               (w0, w1): (f32, f32),
               (y0, y1): (f32, f32),
               (d0, d1): (f32, f32),
               col: V3| {
        let base = r((y0 + y1) / 2.0);
        let p = |w: f32, y: f32, d: f32| {
            let out = base + d;
            [a.cos() * out - a.sin() * w, y, a.sin() * out + a.cos() * w]
        };
        m.quad(
            p(w0, y0, d1),
            p(w0, y1, d1),
            p(w1, y1, d1),
            p(w1, y0, d1),
            col,
        );
        if d1 - d0 > 0.03 {
            for w in [w0, w1] {
                m.quad(p(w, y0, d0), p(w, y0, d1), p(w, y1, d1), p(w, y1, d0), col);
            }
            for y in [y0, y1] {
                m.quad(p(w0, y, d0), p(w0, y, d1), p(w1, y, d1), p(w1, y, d0), col);
            }
        }
    };
    // Windows up the stair, winding round, each in its surround.
    for k in 0..7 {
        let y = 4.6 + 2.3 * k as f32;
        let a = k as f32 * 1.35 + 0.5;
        let frame = scale(stone, 1.25);
        set(
            &mut m,
            a,
            (-0.52, 0.52),
            (y - 0.2, y - 0.04),
            (-0.2, 0.26),
            frame,
        );
        set(
            &mut m,
            a,
            (-0.46, 0.46),
            (y + 1.2, y + 1.38),
            (-0.2, 0.2),
            frame,
        );
        for s in [-1.0f32, 1.0] {
            let w = (s * 0.38 - 0.08, s * 0.38 + 0.08);
            set(&mut m, a, w, (y - 0.04, y + 1.2), (-0.2, 0.15), frame);
        }
        m.mat = MAT_WINDOW;
        set(
            &mut m,
            a,
            (-0.32, 0.32),
            (y, y + 1.2),
            (0.0, 0.07),
            [0.04, 0.05, 0.07],
        );
        m.mat = MAT_MATT;
        set(&mut m, a, (-0.02, 0.02), (y, y + 1.2), (0.0, 0.09), white);
        set(
            &mut m,
            a,
            (-0.32, 0.32),
            (y + 0.58, y + 0.62),
            (0.0, 0.09),
            white,
        );
    }
    // The doorway, towards the land (-z) and the yard, up three steps.
    let land = -TAU / 4.0;
    for k in 0..3 {
        let (y, d) = (0.3 + 0.18 * k as f32, 1.7 - 0.4 * k as f32);
        set(
            &mut m,
            land,
            (-1.1, 1.1),
            (y, y + 0.18),
            (-0.6, d),
            scale(stone, 1.15),
        );
    }
    for s in [-1.0f32, 1.0] {
        let w = (s * 0.8 - 0.2, s * 0.8 + 0.2);
        set(&mut m, land, w, (0.8, 3.1), (-0.5, 0.5), scale(stone, 1.2));
    }
    set(
        &mut m,
        land,
        (-1.2, 1.2),
        (3.1, 3.45),
        (-0.5, 0.68),
        scale(stone, 1.3),
    );
    set(
        &mut m,
        land,
        (-0.62, 0.62),
        (0.8, 3.1),
        (0.0, 0.3),
        [0.05, 0.13, 0.24],
    );
    set(
        &mut m,
        land,
        (-0.03, 0.03),
        (0.85, 3.05),
        (0.0, 0.33),
        [0.02, 0.05, 0.1],
    );
    // The gallery: a flare, brackets under it, its floor and two rails.
    m.mat = MAT_PAINTED;
    m.tube([0.0, 21.6, 0.0], [0.0, 22.9, 0.0], r(21.6), 2.35, 32, white);
    m.mat = MAT_MATT;
    m.tube([0.0, 21.5, 0.0], [0.0, 21.72, 0.0], 2.1, 2.1, 32, red);
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let (s, c) = (a.sin() * 0.1, a.cos() * 0.1);
        let p = |r: f32, y: f32, w: f32| [a.cos() * r - s * w, y, a.sin() * r + c * w];
        for w in [-1.0f32, 1.0] {
            m.tri(p(1.95, 21.8, w), p(2.95, 23.0, w), p(1.95, 23.0, w), white);
        }
        m.quad(
            p(2.95, 23.0, -1.0),
            p(2.95, 23.0, 1.0),
            p(1.95, 21.8, 1.0),
            p(1.95, 21.8, -1.0),
            white,
        );
    }
    m.disc(
        [0.0, 23.0, 0.0],
        3.1,
        [0.0, -1.0, 0.0],
        32,
        [0.5, 0.48, 0.44],
    );
    m.tube([0.0, 23.0, 0.0], [0.0, 23.25, 0.0], 3.1, 3.1, 32, red);
    m.disc(
        [0.0, 23.25, 0.0],
        3.1,
        [0.0, 1.0, 0.0],
        32,
        [0.4, 0.38, 0.35],
    );
    for k in 0..32 {
        let a = |k: i32| k as f32 / 32.0 * TAU;
        let post = if k % 4 == 0 { 0.045 } else { 0.018 };
        m.tube(
            round(a(k), 3.0, 23.25),
            round(a(k), 3.0, 24.35),
            post,
            post,
            4,
            white,
        );
        for (y, w) in [(24.35f32, 0.04f32), (23.8, 0.02)] {
            m.tube(round(a(k), 3.0, y), round(a(k + 1), 3.0, y), w, w, 4, white);
        }
    }
    // The lantern room: its wall, the lens in brass rings, the diagonal
    // bars of its glazing, and over it the dome.
    m.tube([0.0, 23.25, 0.0], [0.0, 24.2, 0.0], 1.6, 1.6, 20, red);
    m.tube([0.0, 24.12, 0.0], [0.0, 24.26, 0.0], 1.72, 1.72, 20, white);
    m.disc([0.0, 24.26, 0.0], 1.72, [0.0, 1.0, 0.0], 20, white);
    let lens = [
        (24.35f32, 0.62f32),
        (24.75, 0.95),
        (25.4, 1.1),
        (26.05, 0.95),
        (26.45, 0.62),
    ];
    for w in lens.windows(2) {
        m.mat = MAT_LAMP;
        m.tube(
            [0.0, w[0].0, 0.0],
            [0.0, w[1].0, 0.0],
            w[0].1,
            w[1].1,
            16,
            [0.46, 0.38, 0.22],
        );
        m.mat = MAT_GLOSS;
        let y = w[1].0;
        m.tube(
            [0.0, y - 0.04, 0.0],
            [0.0, y + 0.04, 0.0],
            w[1].1 + 0.03,
            w[1].1 + 0.03,
            16,
            [0.42, 0.26, 0.08],
        );
    }
    m.mat = MAT_MATT;
    let n = 12;
    for k in 0..n {
        let a = |k: f32| k / n as f32 * TAU;
        let k = k as f32;
        for (from, to) in [(k, k + 1.0), (k + 1.0, k)] {
            for (y0, y1, f0, f1) in [(24.26f32, 25.4f32, 0.0f32, 0.5f32), (25.4, 26.55, 0.5, 1.0)] {
                let at = |f: f32, y: f32| round(a(from + (to - from) * f), 1.56, y);
                m.tube(at(f0, y0), at(f1, y1), 0.028, 0.028, 3, white);
            }
        }
    }
    for y in [25.4f32, 26.5] {
        m.tube(
            [0.0, y - 0.05, 0.0],
            [0.0, y + 0.05, 0.0],
            1.62,
            1.62,
            20,
            white,
        );
    }
    m.disc(
        [0.0, 26.54, 0.0],
        1.95,
        [0.0, -1.0, 0.0],
        20,
        scale(white, 0.6),
    );
    m.tube([0.0, 26.54, 0.0], [0.0, 26.74, 0.0], 1.95, 1.9, 20, white);
    let dome: Vec<(f32, f32)> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0 * TAU / 4.0;
            (26.74 + 1.35 * t.sin(), 1.8 * t.cos() + 0.16 * t.sin())
        })
        .collect();
    for w in dome.windows(2) {
        m.mat = MAT_GLOSS;
        m.tube(
            [0.0, w[0].0, 0.0],
            [0.0, w[1].0, 0.0],
            w[0].1,
            w[1].1,
            24,
            red,
        );
        m.mat = MAT_MATT;
        // The dome's ribs.
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU;
            m.tube(
                round(a, w[0].1 + 0.02, w[0].0),
                round(a, w[1].1 + 0.02, w[1].0),
                0.035,
                0.035,
                3,
                scale(red, 0.6),
            );
        }
    }
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.tube([0.0, 28.05, 0.0], [0.0, 28.25, 0.0], 0.2, 0.2, 10, red);
    m.ellipsoid_in([0.0, 28.42, 0.0], axes, [0.27, 0.24, 0.27], 5, 10, red);
    m.tube([0.0, 28.6, 0.0], [0.0, 30.6, 0.0], 0.05, 0.015, 5, iron);
    // The wind vane.
    m.cuboid([-0.6, 29.55, -0.02], [0.6, 29.6, 0.02], iron);
    m.tri(
        [0.6, 29.42, 0.0],
        [0.95, 29.575, 0.0],
        [0.6, 29.73, 0.0],
        iron,
    );
    m.quad(
        [-0.75, 29.35, 0.0],
        [-0.4, 29.5, 0.0],
        [-0.4, 29.65, 0.0],
        [-0.75, 29.8, 0.0],
        iron,
    );
    // The keepers' house, across the yard.
    let mut house = Mesh {
        mat: MAT_LIMESTONE,
        ..Default::default()
    };
    house.cuboid([-5.5, -6.0, -2.9], [5.5, 0.3, 2.9], stone);
    house.mat = MAT_COAST_PLASTER;
    house.cuboid([-5.2, 0.3, -2.6], [5.2, 3.4, 2.6], WHITEWASH);
    house.cuboid([2.6, 3.4, -0.5], [3.4, 5.3, 0.4], WHITEWASH);
    house.mat = MAT_MATT;
    house.cuboid([2.5, 5.3, -0.6], [3.5, 5.45, 0.5], TERRACOTTA);
    tiled_roof(&mut house, (5.2, 2.6), 3.4, 1.3);
    let blue = [0.06, 0.14, 0.26];
    // A blue band round its foot, as seamen's houses have.
    house.cuboid([-5.24, 0.3, -2.64], [5.24, 0.85, 2.64], blue);
    for side in [Side::Front, Side::Back] {
        for (k, u) in [-3.6f32, -1.3, 1.3, 3.6].into_iter().enumerate() {
            let light = if k == 3 { None } else { Some(true) };
            pane(&mut house, side, u, 1.15, 2.6, light, blue, false);
        }
        house.bench(side, 0.0, 2.6);
    }
    m.append(&house, [-10.8, 0.0, 0.0], 0.0);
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
        mat: MAT_LIMESTONE,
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
    m
}

/// A great arch of limestone, its feet in the sea 38 m apart.
pub fn arch(detail: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_LIMESTONE,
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
        // (Too narrow and dry a span for anything to grow on.)
        rock_colour(p, n, seed, 200.0)
    });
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
