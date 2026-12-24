//! What stands in the farmland and hills scenery besides its farms: Lombardy
//! poplars, hedges, sheep and cows, windmills with turning sails, village
//! churches, and the hot-air balloons over it all.

use super::buildings::{FOUNDATION, STONE, TIMBER};
use super::math::*;
use super::mesh::{
    hued, rnd, tinted, Crown, Mesh, MAT_BALLOON, MAT_LEAF, MAT_MATT, MAT_SAIL, MAT_WINDOW,
};
use std::f32::consts::{PI, TAU};

/// Unit-height Lombardy poplar: one tall flame of leaves from near the
/// ground up, its branches all reaching for the sky.
pub fn poplar() -> Mesh {
    let mut m = Mesh::default();
    m.sweep(
        &[
            ([0.0, 0.0, 0.0], 0.1),
            ([0.0, 0.05, 0.0], 0.065),
            ([0.01, 0.5, 0.0], 0.045),
            ([0.0, 0.85, 0.01], 0.02),
        ],
        6,
        |_, _| [0.12, 0.1, 0.075],
    );
    m.mat = MAT_LEAF;
    // A core, and clumps of leaves climbing round it in a spiral.
    let crown = |y: f32| Crown {
        c: [0.0, y - 0.06, 0.0],
        r: 0.42,
    };
    let wide = |y: f32| {
        let t = ((y - 0.06) / 0.94).clamp(0.0, 1.0);
        0.4 * (t * PI).sin().powf(0.45) * (1.0 - 0.62 * t * t)
    };
    let leaf = [0.085, 0.165, 0.04];
    m.clump(
        [0.0, 0.5, 0.0],
        [0.24, 0.42, 0.24],
        7,
        7,
        tinted(scale(leaf, 0.75)),
        70,
        0.1,
        crown(0.5),
    );
    const CLUMPS: usize = 44;
    for k in 0..CLUMPS {
        let t = (k as f32 + 0.5) / CLUMPS as f32;
        let y = 0.1 + 0.87 * t;
        let a = k as f32 * 2.4;
        let r = wide(y);
        let q = rnd(77, k as u32, 1);
        let size = 0.05 + 0.32 * r * (0.85 + 0.3 * q);
        let out = (r - 0.6 * size).max(0.0);
        m.clump(
            [a.cos() * out, y, a.sin() * out],
            [size, 0.036 + 0.02 * q, size],
            3,
            5,
            tinted(hued(leaf, 0.4 * (q - 0.5), 0.92 + 0.16 * q)),
            100 + k as u32,
            0.22,
            crown(y),
        );
    }
    m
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
    m.sweep(
        &[([0.0, -FOUNDATION, 0.0], 3.75), ([0.0, 1.0, 0.0], 3.65)],
        16,
        |_, j| scale(STONE, if j % 2 == 0 { 1.0 } else { 0.86 }),
    );
    m.disc([0.0, 1.0, 0.0], 3.65, [0.0, 1.0, 0.0], 16, STONE);
    m.sweep(
        &[
            ([0.0, 0.9, 0.0], 3.4),
            ([0.0, 5.0, 0.0], 2.95),
            ([0.0, 12.2, 0.0], 2.2),
            ([0.0, 12.5, 0.0], 2.4),
            ([0.0, 12.8, 0.0], 2.4),
        ],
        16,
        |i, _| if i > 2 { wood } else { white },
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
        board(2.0, 9.9, 1.2, 1.3, 0.05, wood);
        for i in 0..9 {
            let u = 2.0 + 0.975 * i as f32;
            board(u, u + 0.1, -0.5, 1.87, 0.06, wood);
        }
        board(2.0, 9.9, -0.56, -0.46, 0.03, wood);
    }
    m
}

/// A village church, in metres: a nave of golden stone with a slate roof
/// (the instance's tint), and a square tower with a spire at its west end,
/// its windows lit after dark.
pub fn church() -> Mesh {
    let mut m = Mesh::default();
    let stone = [0.44, 0.375, 0.27];
    let dressed = [0.56, 0.5, 0.39];
    let slate = tinted([1.0, 1.0, 1.0]);
    m.gabled(17.0, 8.4, 5.6, 10.4, 0.25, stone, 0.7);
    // The chancel, lower, at the east end; the porch on the front.
    m.cuboid([8.4, -FOUNDATION, -3.0], [13.6, 4.4, 3.0], stone);
    for s in [-1.0f32, 1.0] {
        let e = |x: f32| [x, 4.25, s * 3.3];
        let r = |x: f32| [x, 7.7, 0.0];
        if s > 0.0 {
            m.quad(e(8.4), e(13.9), r(13.9), r(8.4), slate);
        } else {
            m.quad(e(13.9), e(8.4), r(8.4), r(13.9), slate);
        }
    }
    m.tri([13.6, 4.4, 3.0], [13.6, 4.4, -3.0], [13.6, 7.6, 0.0], stone);
    // The tower.
    let (tx, hw) = (-10.6, 2.7);
    m.cuboid(
        [tx - hw - 0.15, -FOUNDATION, -hw - 0.15],
        [tx + hw + 0.15, 1.0, hw + 0.15],
        STONE,
    );
    m.cuboid([tx - hw, 1.0, -hw], [tx + hw, 15.0, hw], stone);
    for y in [5.6, 10.2, 14.8] {
        m.cuboid(
            [tx - hw - 0.12, y, -hw - 0.12],
            [tx + hw + 0.12, y + 0.28, hw + 0.12],
            dressed,
        );
    }
    // Buttresses, and pinnacles over them.
    for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (x, z) = (tx + sx * hw, sz * hw);
        m.cuboid(
            [x - 0.38, -1.0, z - 0.38],
            [x + 0.38, 15.7, z + 0.38],
            dressed,
        );
        m.tube([x, 15.6, z], [x, 17.4, z], 0.42, 0.0, 4, dressed);
    }
    // The spire: eight-sided, splayed at its foot.
    m.sweep(
        &[
            ([tx, 15.0, 0.0], 2.75),
            ([tx, 16.2, 0.0], 2.15),
            ([tx, 28.5, 0.0], 0.06),
        ],
        8,
        |_, _| slate,
    );
    m.tube(
        [tx, 28.3, 0.0],
        [tx, 29.6, 0.0],
        0.05,
        0.05,
        4,
        [0.5, 0.36, 0.08],
    );
    m.tube(
        [tx - 0.45, 29.1, 0.0],
        [tx + 0.45, 29.1, 0.0],
        0.05,
        0.05,
        4,
        [0.5, 0.36, 0.08],
    );
    // Pointed windows: along the nave and high in the tower.
    let mut lancet = |c: V3, out: V3, w: f32, h: f32| {
        let right = [out[2], 0.0, -out[0]];
        for (k, d, mat, col) in [
            (1.32, 0.03, MAT_MATT, dressed),
            (1.0, 0.07, MAT_WINDOW, [0.035, 0.04, 0.06]),
        ] {
            m.mat = mat;
            let p = |u: f32, v: f32| {
                add(
                    add(c, scale(out, d)),
                    add(
                        scale(right, u * w * k),
                        [0.0, v * h + (k - 1.0) * 0.4 * v.signum(), 0.0],
                    ),
                )
            };
            m.quad(
                p(-1.0, -1.0),
                p(1.0, -1.0),
                p(1.0, 0.55),
                p(-1.0, 0.55),
                col,
            );
            m.tri(p(-1.0, 0.55), p(1.0, 0.55), p(0.0, 1.25), col);
        }
        m.mat = MAT_MATT;
    };
    for s in [-1.0f32, 1.0] {
        for x in [-5.6, -2.4, 0.8, 4.0, 7.0] {
            // (The porch stands before one of them.)
            if s < 0.0 || x != -5.6 {
                lancet([x, 3.2, s * 4.2], [0.0, 0.0, s], 0.45, 1.3);
            }
        }
        lancet([11.0, 2.6, s * 3.0], [0.0, 0.0, s], 0.4, 1.0);
        lancet([tx, 12.5, s * hw], [0.0, 0.0, s], 0.7, 1.3);
        lancet([tx, 7.8, s * hw], [0.0, 0.0, s], 0.3, 0.8);
        lancet([tx + s * hw, 12.5, 0.0], [s, 0.0, 0.0], 0.7, 1.3);
    }
    lancet([13.6, 3.2, 0.0], [1.0, 0.0, 0.0], 0.9, 1.5);
    m.cuboid([-6.9, -FOUNDATION, 4.0], [-4.3, 2.7, 6.2], stone);
    m.quad(
        [-7.1, 2.6, 6.4],
        [-5.6, 4.2, 6.4],
        [-5.6, 4.2, 4.0],
        [-7.1, 2.6, 4.0],
        slate,
    );
    m.quad(
        [-4.1, 2.6, 6.4],
        [-4.1, 2.6, 4.0],
        [-5.6, 4.2, 4.0],
        [-5.6, 4.2, 6.4],
        slate,
    );
    m.tri([-6.9, 2.7, 6.2], [-4.3, 2.7, 6.2], [-5.6, 4.1, 6.2], stone);
    m.cuboid([-6.2, 0.1, 6.1], [-5.0, 2.3, 6.24], TIMBER);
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
