//! What stands in the farmland and hills scenery besides its farms: Lombardy
//! poplars, hedges, sheep and cows, windmills with turning sails, and the hot-air balloons over it all.

use super::buildings::{FOUNDATION, STONE, TIMBER};
use super::math::*;
use super::mesh::{
    hued, rnd, tinted, Crown, Mesh, MAT_BALLOON, MAT_LEAF, MAT_MATT, MAT_PLASTER, MAT_RUBBLE,
    MAT_SAIL, MAT_WINDOW,
};
use std::f32::consts::{PI, TAU};

/// A Lombardy poplar in full leaf, unit height: slender plumes of leaves,
/// each on a branch of its own, all reaching up beside the trunk.
pub fn poplar() -> Mesh {
    poplar_of(77, 1.0, 0.0)
}

/// An old one, its outline broken: a second head, gaps the wind has made,
/// branches standing out of it.
pub fn old_poplar() -> Mesh {
    poplar_of(1213, 1.3, 1.0)
}

/// A poplar `wide` times as broad as the slender one, and from whole (0) to
/// `broken` (1).
fn poplar_of(seed: u32, wide: f32, broken: f32) -> Mesh {
    let mut m = Mesh::default();
    let bark = [0.12, 0.1, 0.075];
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.1),
            ([0.0, 0.05, 0.0], 0.065),
            ([0.012, 0.5, 0.0], 0.045),
            ([0.0, 0.85, 0.01], 0.015),
        ],
        6,
        |_, j| scale(bark, if j % 2 == 0 { 1.1 } else { 0.85 }),
    );
    m.mat = MAT_LEAF;
    const PLUMES: u32 = 66;
    for k in 0..PLUMES {
        let q = |i: u32| rnd(seed, k, i);
        // From the lowest branches to the leader, the lower ones longest.
        let t = (k as f32 + 0.8 * q(1)) / PLUMES as f32;
        if broken > 0.0 && k > 12 && q(2) < 0.16 {
            continue;
        }
        let a = k as f32 * 2.399_963 + 0.9 * (q(3) - 0.5);
        let foot = 0.07 + 0.77 * t.powf(0.92);
        let long = (0.235 - 0.07 * t) * (0.7 + 0.65 * q(4));
        // How far its tip stands from the trunk: most below the middle.
        let belly = (0.35 + 1.5 * t).min(1.0) * (1.0 - t.powf(2.2)).max(0.05);
        let out = 0.33 * wide * belly * (0.72 + 0.56 * q(5)) * (1.0 + 0.35 * broken * (q(6) - 0.4));
        // The second head of an old one leans off to a side.
        let lean = broken * 0.13 * t * t * if k % 3 == 0 { 1.6 } else { -0.5 };
        let top = (foot + long).min(1.0 - 0.13 * (1.0 - t) * q(7));
        let dir = [a.cos(), 0.0, a.sin()];
        let from = [0.42 * out * dir[0] + 0.7 * lean, foot, 0.42 * out * dir[2]];
        let tip = [out * dir[0] + lean, top, out * dir[2]];
        let tone = hued(
            [0.088, 0.168, 0.042],
            0.5 * (q(8) - 0.5),
            (0.74 + 0.46 * q(9)) * (0.82 + 0.26 * t),
        );
        let r = (0.05 + 0.042 * belly) * (0.8 + 0.4 * q(10)) * wide.sqrt();
        m.plume(from, tip, r, tinted(tone), seed + 31 * k);
    }
    m
}

impl Mesh {
    /// A plume of leaves from `from` up to `tip`, `r` at its thickest:
    /// bowed outwards, darker towards its foot and the trunk (the y axis),
    /// with sprigs that break its outline.
    fn plume(&mut self, from: V3, tip: V3, r: f32, col: V3, seed: u32) {
        const RINGS: usize = 4;
        const SIDES: usize = 4;
        let along = sub(tip, from);
        // It stands out from the trunk early, then climbs.
        let axis = |t: f32| {
            let s = 1.0 - (1.0 - t) * (1.0 - t);
            [
                from[0] + along[0] * s,
                from[1] + along[1] * t,
                from[2] + along[2] * s,
            ]
        };
        let girth = |t: f32| r * (t * PI).sin().max(0.0).powf(0.6) * (1.25 - 0.6 * t);
        // Lit as part of the whole tree, a little as a thing of its own.
        let light = |p: V3, own: V3| {
            let whole = norm([p[0], 0.1, p[2]]);
            norm(add(
                add(scale(whole, 0.65), scale(own, 0.5)),
                [0.0, 0.18, 0.0],
            ))
        };
        let shade = |p: V3, t: f32| (0.5 + 0.62 * t) * (0.72 + 1.0 * p[0].hypot(p[2])).min(1.12);
        let pt = |i: usize, j: usize| {
            let t = i as f32 / RINGS as f32;
            let c = axis(t);
            let j = if i == 0 || i == RINGS { 0 } else { j % SIDES };
            let a = (j as f32 + 0.5 * (i % 2) as f32 + 0.6 * (rnd(seed, i as u32, 7) - 0.5))
                / SIDES as f32
                * TAU;
            let g = girth(t) * (0.72 + 0.56 * rnd(seed, i as u32, j as u32 + 20));
            let own = [a.cos(), 0.0, a.sin()];
            // (Leaning, so that no ring shows as a level line.)
            let p = add(
                c,
                [
                    own[0] * g,
                    0.5 * g * (rnd(seed, 40 + i as u32, j as u32) - 0.5),
                    own[2] * g,
                ],
            );
            (p, light(p, own), scale(col, shade(p, t)))
        };
        for i in 0..RINGS {
            for j in 0..SIDES {
                let quad = [pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)];
                let turns: &[usize] = if i == 0 {
                    &[0, 3, 2]
                } else if i + 1 == RINGS {
                    &[0, 3, 1]
                } else {
                    &[0, 2, 1, 0, 3, 2]
                };
                for &idx in turns {
                    let (p, n, c) = quad[idx];
                    self.push(p, n, c);
                }
            }
        }
        // Sprigs, pointing up and out, seen from both sides.
        for k in 0..9 {
            let q = |i: u32| rnd(seed + 5, k, i);
            let t = 0.12 + 0.86 * (k as f32 + q(1)) / 9.0;
            let c = axis(t);
            let a = k as f32 * 2.4 + q(2);
            let own = [a.cos(), 0.0, a.sin()];
            let side = [-own[2], 0.0, own[0]];
            let g = girth(t) * 0.8;
            let (w, h) = (0.017 + 0.014 * q(3), 0.026 + 0.026 * q(4));
            let root = add(c, scale(own, g));
            let (p0, p1) = (add(root, scale(side, w)), sub(root, scale(side, w)));
            let end = add(
                root,
                [
                    own[0] * (0.03 + 0.03 * q(5)),
                    h,
                    own[2] * (0.03 + 0.03 * q(5)),
                ],
            );
            let n = light(root, own);
            let c0 = scale(col, shade(root, t) * 0.9);
            let c1 = scale(col, shade(end, t) * (1.1 + 0.2 * q(6)));
            for tri in [
                [(p0, c0), (p1, c0), (end, c1)],
                [(p1, c0), (p0, c0), (end, c1)],
            ] {
                for (p, c) in tri {
                    self.push(p, n, c);
                }
            }
        }
    }
}

/// How long a piece of hedge is, from the middle of one to the next (m).
pub const HEDGE_PIECE: f64 = 4.4;

/// A piece of hedge along x, in metres: about 1.7 m high, uneven, with
/// taller shoots here and there; its ends reach into the next pieces.
pub fn hedge() -> Mesh {
    let mut m = Mesh {
        mat: MAT_LEAF,
        ..Default::default()
    };
    let leaf = [0.05, 0.108, 0.03];
    for (k, (x, z, w, h)) in [
        (-1.55, 0.06, 1.15, 1.55),
        (-0.1, -0.1, 1.1, 1.85),
        (1.4, 0.05, 1.2, 1.5),
    ]
    .into_iter()
    .enumerate()
    {
        m.clump(
            [x, h * 0.42, z],
            [w, h * 0.6, 0.72],
            4,
            7,
            tinted(hued(leaf, 0.12 * (k as f32 - 1.0), 1.0)),
            83 + k as u32,
            0.2,
            Crown {
                c: [x, 0.5, 0.0],
                r: 1.25,
            },
        );
    }
    m
}

/// A sheep about a metre long, facing +x, its head down to the grass.
pub fn sheep() -> Mesh {
    let mut m = Mesh::default();
    let wool = tinted([0.62, 0.59, 0.5]);
    let face = [0.07, 0.06, 0.055];
    let x = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.ellipsoid_in([0.0, 0.62, 0.0], x, [0.52, 0.31, 0.29], 5, 8, wool);
    m.ellipsoid_in([-0.3, 0.66, 0.0], x, [0.27, 0.27, 0.27], 4, 7, wool);
    // Neck and head, grazing.
    m.sweep(
        &[([0.38, 0.66, 0.0], 0.16), ([0.62, 0.44, 0.03], 0.1)],
        6,
        |_, _| wool,
    );
    m.sweep(
        &[
            ([0.58, 0.47, 0.03], 0.1),
            ([0.7, 0.26, 0.05], 0.075),
            ([0.76, 0.13, 0.06], 0.045),
        ],
        6,
        |_, _| face,
    );
    for s in [-1.0f32, 1.0] {
        m.tri(
            [0.6, 0.46, 0.03 + s * 0.08],
            [0.64, 0.4, 0.03 + s * 0.08],
            [0.55, 0.42, 0.03 + s * 0.21],
            face,
        );
    }
    legs(&mut m, 0.3, 0.14, 0.42, 0.04, |_| face);
    m
}

/// A black and white cow about 2.3 m long, facing +x, grazing.
pub fn cow() -> Mesh {
    let mut m = Mesh::default();
    // The instance's tint is its dark patches' colour.
    let (white, dark) = ([0.6, 0.57, 0.52], tinted([1.0, 1.0, 1.0]));
    let patch = |i: usize, j: usize| {
        if (i * 5 + j * 3 + i * j) % 7 < 3 {
            dark
        } else {
            white
        }
    };
    m.sweep(
        &[
            ([-1.02, 1.02, 0.0], 0.05),
            ([-0.98, 1.02, 0.0], 0.27),
            ([-0.7, 0.98, 0.0], 0.38),
            ([-0.2, 0.9, 0.0], 0.42),
            ([0.35, 0.93, 0.0], 0.4),
            ([0.75, 1.0, 0.0], 0.3),
            ([0.95, 1.0, 0.0], 0.17),
        ],
        9,
        patch,
    );
    // Neck and head, down to the grass.
    m.sweep(
        &[
            ([0.7, 1.05, 0.0], 0.25),
            ([1.1, 0.82, 0.03], 0.18),
            ([1.3, 0.55, 0.06], 0.15),
        ],
        7,
        |_, _| dark,
    );
    m.sweep(
        &[
            ([1.27, 0.62, 0.06], 0.15),
            ([1.42, 0.32, 0.08], 0.1),
            ([1.47, 0.14, 0.09], 0.085),
            ([1.48, 0.1, 0.09], 0.03),
        ],
        7,
        |i, _| if i < 2 { dark } else { [0.5, 0.36, 0.32] },
    );
    for s in [-1.0f32, 1.0] {
        m.tri(
            [1.26, 0.7, 0.06 + s * 0.1],
            [1.32, 0.6, 0.06 + s * 0.12],
            [1.2, 0.62, 0.06 + s * 0.34],
            dark,
        );
    }
    m.tube([-1.0, 1.1, 0.0], [-1.08, 0.45, 0.02], 0.03, 0.02, 4, dark);
    legs(&mut m, 0.72, 0.2, 0.75, 0.075, |k| {
        if k == 1 {
            dark
        } else {
            white
        }
    });
    m
}

/// Four legs `x` before and behind and `z` to either side, reaching into
/// the ground.
fn legs(m: &mut Mesh, x: f32, z: f32, top: f32, r: f32, col: impl Fn(usize) -> V3) {
    for (k, (sx, sz)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        let step = 0.12 * x * if k % 3 == 0 { 1.0 } else { -1.0 };
        m.tube(
            [sx * x + step, -0.12, sz * z],
            [sx * x, top, sz * z],
            r * 0.8,
            r * 1.4,
            5,
            col(k),
        );
    }
}

/// How high the windmill's sails turn (m; `SAIL_HUB` in `OBJECT_VS`).
const SAIL_HUB: f32 = 13.6;

/// A tower mill, in metres, facing +z: a whitewashed tower on a stone foot,
/// a gallery round it, a boat-shaped cap, and four lattice sails that turn
/// (`MAT_SAIL`).
pub fn windmill() -> Mesh {
    let mut m = Mesh::default();
    let white = [0.68, 0.65, 0.57];
    let wood = [0.5, 0.47, 0.41];
    let cap = tinted([1.0, 1.0, 1.0]);
    m.mat = MAT_RUBBLE;
    m.drum(
        [0.0, 0.0],
        &[(-FOUNDATION, 3.75), (1.0, 3.65)],
        16,
        scale(STONE, 1.3),
    );
    m.mat = MAT_PLASTER;
    m.drum(
        [0.0, 0.0],
        &[(0.9, 3.4), (5.0, 2.95), (12.2, 2.2)],
        16,
        white,
    );
    m.mat = MAT_MATT;
    m.disc([0.0, 1.0, 0.0], 3.65, [0.0, 1.0, 0.0], 16, STONE);
    m.sweep(
        &[
            ([0.0, 12.2, 0.0], 2.2),
            ([0.0, 12.5, 0.0], 2.4),
            ([0.0, 12.8, 0.0], 2.4),
        ],
        16,
        |_, _| wood,
    );
    // The cap: a dome drawn out a little to front and back.
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.ellipsoid_in([0.0, 12.8, -0.1], axes, [2.3, 2.6, 2.65], 8, 14, cap);
    m.tube([0.0, 15.3, -0.1], [0.0, 16.1, -0.1], 0.1, 0.05, 6, wood);
    // The gallery, on struts.
    for k in 0..16 {
        let at = |a: f32, r: f32, y: f32| [a.sin() * r, y, a.cos() * r];
        let (a, b) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU);
        let (r0, r1) = (2.9, 4.2);
        m.quad(
            at(a, r0, 5.1),
            at(a, r1, 5.1),
            at(b, r1, 5.1),
            at(b, r0, 5.1),
            wood,
        );
        m.quad(
            at(a, r0, 4.95),
            at(b, r0, 4.95),
            at(b, r1, 4.95),
            at(a, r1, 4.95),
            scale(wood, 0.5),
        );
        m.quad(
            at(a, r1, 4.95),
            at(b, r1, 4.95),
            at(b, r1, 5.1),
            at(a, r1, 5.1),
            wood,
        );
        m.tube(at(a, 4.1, 5.0), at(a, 4.1, 6.05), 0.05, 0.05, 4, white);
        m.tube(at(a, 4.1, 6.05), at(b, 4.1, 6.05), 0.05, 0.05, 4, white);
        if k % 2 == 0 {
            m.tube(at(a, 3.1, 3.6), at(a, 4.0, 4.98), 0.07, 0.07, 4, TIMBER);
        }
    }
    // A door below the gallery, and small windows up the tower.
    let face = |y: f32| 3.4 - 0.11 * (y - 0.9);
    m.cuboid([-0.75, 0.9, 2.9], [0.75, 3.3, face(1.2) + 0.12], white);
    m.cuboid(
        [-0.6, 0.95, 2.9],
        [0.6, 3.15, face(1.2) + 0.17],
        [0.05, 0.13, 0.16],
    );
    for (y, a) in [
        (7.2, 0.5f32),
        (9.8, -0.55),
        (7.4, 3.4),
        (3.0, 1.7),
        (3.0, -1.7),
        (10.0, 2.5),
    ] {
        let out = [a.sin(), 0.0, a.cos()];
        let right = [a.cos(), 0.0, -a.sin()];
        let r = face(y) + 0.04;
        for (w, h, d, mat, col) in [
            (0.46, 0.62, 0.0, MAT_MATT, wood),
            (0.34, 0.5, 0.05, MAT_WINDOW, [0.03, 0.04, 0.055]),
        ] {
            m.mat = mat;
            let c = add([0.0, y, 0.0], scale(out, r + d));
            let p = |u: f32, v: f32| add(add(c, scale(right, u * w)), [0.0, v * h, 0.0]);
            m.quad(p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0), col);
        }
        m.mat = MAT_MATT;
    }
    // The windshaft, and the sails.
    let z = 3.25;
    m.tube(
        [0.0, SAIL_HUB, 1.5],
        [0.0, SAIL_HUB, z + 0.2],
        0.28,
        0.24,
        8,
        TIMBER,
    );
    m.mat = MAT_SAIL;
    let canvas = [0.74, 0.7, 0.6];
    for k in 0..4 {
        let a = k as f32 * PI / 2.0 + 0.5;
        let (along, across) = ([a.cos(), a.sin(), 0.0], [-a.sin(), a.cos(), 0.0]);
        // `u` along the sail, `v` across it, `d` before the hub; the sail is
        // twisted a little to catch the wind.
        let p = |u: f32, v: f32, d: f32| {
            add(
                add([0.0, SAIL_HUB, z + d + 0.16 * v], scale(along, u)),
                scale(across, v),
            )
        };
        let mut board = |u0: f32, u1: f32, v0: f32, v1: f32, d: f32, col: V3| {
            m.quad(p(u0, v0, d), p(u1, v0, d), p(u1, v1, d), p(u0, v1, d), col);
            m.quad(
                p(u0, v0, d - 0.05),
                p(u0, v1, d - 0.05),
                p(u1, v1, d - 0.05),
                p(u1, v0, d - 0.05),
                scale(col, 0.85),
            );
        };
        // The stock, the canvas along it, and the lattice.
        board(0.0, 10.2, -0.16, 0.16, 0.1, TIMBER);
        board(2.0, 9.8, 0.16, 1.25, 0.0, canvas);
        board(2.0, 9.9, 1.75, 1.87, 0.03, wood);
        board(2.0, 9.9, 1.2, 1.3, 0.07, wood);
        for i in 0..9 {
            let u = 2.0 + 0.975 * i as f32;
            board(u, u + 0.1, -0.5, 1.87, 0.06, wood);
        }
        board(2.0, 9.9, -0.56, -0.46, 0.03, wood);
    }
    m
}

/// The colours of the balloons: three to a balloon, in turn round it.
const BALLOONS: [[V3; 3]; 6] = [
    [[0.75, 0.05, 0.03], [0.85, 0.55, 0.04], [0.78, 0.74, 0.62]],
    [[0.03, 0.16, 0.5], [0.78, 0.76, 0.68], [0.75, 0.12, 0.05]],
    [[0.85, 0.42, 0.02], [0.7, 0.07, 0.04], [0.85, 0.6, 0.06]],
    [[0.02, 0.32, 0.34], [0.8, 0.77, 0.66], [0.85, 0.5, 0.04]],
    [[0.35, 0.05, 0.36], [0.8, 0.2, 0.32], [0.85, 0.62, 0.2]],
    [[0.05, 0.3, 0.09], [0.85, 0.66, 0.08], [0.78, 0.74, 0.62]],
];

/// A hot-air balloon added to `m`, its basket at `at` (m), `size` times
/// 21 m tall, turned by `turn`; its envelope glows after dark.
pub fn balloon(m: &mut Mesh, at: V3, size: f32, turn: f32, colours: usize) {
    const GORES: usize = 18;
    // The envelope's outline: height and radius, from the mouth up.
    const OUTLINE: [(f32, f32); 10] = [
        (5.0, 1.3),
        (6.6, 2.6),
        (8.8, 4.5),
        (11.2, 6.2),
        (13.8, 7.3),
        (16.2, 7.4),
        (18.4, 6.5),
        (20.1, 4.8),
        (21.2, 2.4),
        (21.5, 0.0),
    ];
    let set = BALLOONS[colours % BALLOONS.len()];
    let pt = |i: usize, j: usize| {
        let (y, r) = OUTLINE[i];
        let a = (j % GORES) as f32 / GORES as f32 * TAU + turn;
        let (y0, r0) = OUTLINE[i.saturating_sub(1)];
        let (y1, r1) = OUTLINE[(i + 1).min(OUTLINE.len() - 1)];
        let slope = norm([y1 - y0, r0 - r1, 0.0]);
        (
            add(at, scale([a.cos() * r, y, a.sin() * r], size)),
            norm([a.cos() * slope[0], slope[1], a.sin() * slope[0]]),
        )
    };
    m.mat = MAT_BALLOON;
    for i in 0..OUTLINE.len() - 1 {
        for j in 0..GORES {
            // Bands of colour climbing round it.
            let col = if i == 0 || i == 5 {
                set[2]
            } else {
                set[(j / 2 + usize::from(i > 5)) % 2]
            };
            let q = [pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)];
            for k in [0, 2, 1, 0, 3, 2] {
                m.push(q[k].0, q[k].1, col);
            }
        }
    }
    m.mat = MAT_MATT;
    let wicker = [0.2, 0.12, 0.05];
    let b = 0.75 * size;
    m.cuboid(add(at, [-b, 0.0, -b]), add(at, [b, 1.2 * size, b]), wicker);
    for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        m.tube(
            add(at, [sx * b, 1.2 * size, sz * b]),
            add(at, scale([sx * 0.9, 5.0, sz * 0.9], size)),
            0.05 * size,
            0.05 * size,
            3,
            wicker,
        );
    }
}
