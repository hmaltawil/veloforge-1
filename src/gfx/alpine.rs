//! The Mountains scenery's own models, in metres like the farm buildings
//! (a building's front, +z, faces the road): the chalet, the hay hut and
//! the chapel, the cows on the pastures; and the larch, unit height.

use super::buildings::{Side, FOUNDATION};
use super::math::*;
use super::mesh::{hued, rnd, tinted, Mesh, MAT_GLOSS, MAT_LEAF, MAT_MATT};

/// Spruce boards weathered by the sun, and in the shade of the eaves.
const BOARDS: V3 = [0.2, 0.105, 0.052];
const OLD_LOGS: V3 = [0.125, 0.085, 0.058];
const LIMEWASH: V3 = [0.7, 0.68, 0.63];
const RUBBLE: V3 = [0.3, 0.29, 0.27];
const LARCH_BARK: V3 = [0.13, 0.085, 0.06];
/// Needles turning in early autumn; each tree's tint takes it from green
/// gold to deep gold.
const LARCH_GOLD: V3 = [0.31, 0.17, 0.03];

/// A model built with its gable to the east (+x), turned so the gable
/// faces front (+z).
fn gable_to_front(m: &mut Mesh) {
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

/// A chalet: a limewashed ground floor with boards above, a low, broad roof
/// far out over the walls, and across the gable a balcony full of
/// geraniums. The roof takes the tint.
pub fn chalet() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (11.5, 10.4, 5.1, 7.7);
    let floor = 2.75;
    m.gabled(len, dep, wall, ridge, 1.35, BOARDS, 0.4);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    m.cuboid(
        [-hx - 0.1, 0.4, -hz - 0.1],
        [hx + 0.1, floor, hz + 0.1],
        LIMEWASH,
    );
    // The boards, a darker joint every 45 cm, up into the gables.
    let joint = scale(BOARDS, 0.55);
    for side in [Side::East, Side::West] {
        let mut u = -hz + 0.45;
        while u < hz - 0.1 {
            let top = wall + (ridge - wall) * (1.0 - u.abs() / hz) - 0.08;
            m.panel(side, u - 0.03, u + 0.03, floor, top, hx + 0.02, joint);
            u += 0.45;
        }
    }
    for side in [Side::Front, Side::Back] {
        let mut u = -hx + 0.45;
        while u < hx - 0.1 {
            m.panel(side, u - 0.03, u + 0.03, floor, wall, hz + 0.02, joint);
            u += 0.45;
        }
    }
    let shutters = Some([0.07, 0.2, 0.1]);
    // The gable to the road: door and windows below, a glazed row on to
    // the balcony, one more window under the ridge.
    let d = hx + 0.1;
    m.door(Side::East, 0.0, 1.15, 2.15, d, scale(BOARDS, 0.8), false);
    for (k, u) in [-3.2f32, 3.2].into_iter().enumerate() {
        m.window(Side::East, u, 1.05, 1.0, 2.15, d, k == 0, shutters);
        m.flower_box(Side::East, u, 1.05, 0.86, d + 0.1, 3 * k as u32);
    }
    for (k, u) in [-3.1f32, 0.0, 3.1].into_iter().enumerate() {
        m.window(Side::East, u, 1.0, 3.25, 4.55, hx, k != 1, shutters);
    }
    m.window(Side::East, 0.0, 0.8, 5.75, 6.6, hx, true, None);
    // The balcony: floor, posts, a railing of upright boards, and a
    // trough of red and pink geraniums all along it.
    let (b0, b1) = (hx, hx + 1.15);
    let w = hz - 0.25;
    m.block(
        Side::East,
        -w,
        w,
        floor - 0.12,
        floor + 0.04,
        b0,
        b1,
        scale(BOARDS, 0.7),
    );
    for u in [-w, -w / 3.0, w / 3.0, w] {
        let u = u.clamp(-w + 0.07, w - 0.07);
        m.block(
            Side::East,
            u - 0.07,
            u + 0.07,
            floor,
            floor + 1.0,
            b1 - 0.14,
            b1,
            BOARDS,
        );
    }
    m.block(
        Side::East,
        -w,
        w,
        floor + 0.93,
        floor + 1.02,
        b1 - 0.13,
        b1 + 0.02,
        BOARDS,
    );
    let mut u = -w + 0.2;
    while u < w - 0.1 {
        for (v, facing) in [(b1 - 0.02, true), (b1 - 0.06, false)] {
            let (a, b) = if facing {
                (u - 0.1, u + 0.1)
            } else {
                (u + 0.1, u - 0.1)
            };
            m.panel(
                Side::East,
                a,
                b,
                floor + 0.1,
                floor + 0.9,
                v,
                scale(BOARDS, 1.25),
            );
        }
        u += 0.27;
    }
    m.block(
        Side::East,
        -w,
        w,
        floor + 0.72,
        floor + 0.96,
        b1 + 0.02,
        b1 + 0.26,
        scale(BOARDS, 0.8),
    );
    let blooms = (2.0 * w / 0.3) as usize;
    for k in 0..blooms {
        let u = -w + 0.17 + k as f32 * (2.0 * w - 0.34) / (blooms - 1) as f32;
        let q = |n: u32| rnd(17, k as u32, n);
        let leaf = [0.05, 0.15, 0.035];
        m.block(
            Side::East,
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
        m.block(
            Side::East,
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
            m.block(
                Side::East,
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
    // The long sides and the back.
    for side in [Side::Front, Side::Back] {
        for (k, u) in [-3.6f32, 0.0, 3.6].into_iter().enumerate() {
            m.window(side, u, 0.95, 1.0, 2.1, hz + 0.1, k == 1, shutters);
            m.window(side, u, 0.95, 3.3, 4.3, hz, k == 2, shutters);
        }
    }
    m.window(Side::West, 0.0, 1.0, 3.3, 4.4, hx, false, shutters);
    // Firewood stacked along one side, and a bench by the door.
    let mut x = -hx + 0.3;
    let mut k = 0;
    while x < -hx + 3.0 {
        for row in 0..5 {
            let tone = 0.75 + 0.5 * rnd(29, k, row);
            let y = 0.05 + 0.2 * row as f32;
            m.cuboid(
                [x, y, hz + 0.14],
                [x + 0.19, y + 0.18, hz + 0.6],
                scale([0.34, 0.22, 0.12], tone),
            );
        }
        x += 0.21;
        k += 1;
    }
    m.bench(Side::East, 1.75, d);
    m.lamp(Side::East, -0.95, 2.2, d);
    m.chimney(-1.6, 1.7, 5.4, 8.2);
    gable_to_front(&mut m);
    m
}

/// A hay hut: old dark logs on stones, hay behind its open boards, under a
/// wide roof of shingles (which takes the tint).
pub fn hay_hut() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (5.6, 4.6, 2.5, 3.9);
    m.gabled(len, dep, wall, ridge, 0.75, OLD_LOGS, 0.25);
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
    // Stones along the roof's edges to hold the shingles down.
    for k in 0..12u32 {
        let q = |n: u32| rnd(43, k, n);
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let x = -hx - 0.4 + (k / 2) as f32 * (len + 0.8) / 5.0;
        let across = hz * 0.8;
        let top = wall + (ridge - wall) * (1.0 - across / hz) + 0.24;
        let r = 0.13 + 0.07 * q(1);
        m.boulder([x, top, s * across], [r, r * 0.7, r], 3, 5, RUBBLE, 60 + k);
    }
    gable_to_front(&mut m);
    m
}

/// A wayside chapel: white walls, a shingled roof, and over the door a
/// tower with a green onion dome and a gilt cross. The roof takes the tint.
pub fn chapel() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge) = (8.4, 5.8, 3.9, 7.0);
    m.gabled(len, dep, wall, ridge, 0.4, LIMEWASH, 0.45);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    for side in [Side::Front, Side::Back] {
        for u in [-2.2f32, 0.9] {
            m.window(side, u, 0.75, 1.5, 3.1, hz, true, None);
        }
    }
    // The tower, half out of the front wall.
    let (t, tx) = (1.35, hx + 0.35);
    let up = 8.6;
    m.cuboid(
        [tx - t - 0.08, -FOUNDATION, -t - 0.08],
        [tx + t + 0.08, 0.45, t + 0.08],
        RUBBLE,
    );
    m.cuboid([tx - t, 0.45, -t], [tx + t, up, t], LIMEWASH);
    for y in [4.9, up - 0.12] {
        m.cuboid(
            [tx - t - 0.1, y, -t - 0.1],
            [tx + t + 0.1, y + 0.2, t + 0.1],
            [0.55, 0.47, 0.34],
        );
    }
    m.door(Side::East, 0.0, 1.1, 2.3, tx + t, scale(BOARDS, 0.7), true);
    // A round window, and the belfry's openings on every side, louvred.
    m.disc([tx + t + 0.05, 3.9, 0.0], 0.42, [1.0, 0.0, 0.0], 12, RUBBLE);
    m.mat = MAT_GLOSS;
    m.disc(
        [tx + t + 0.08, 3.9, 0.0],
        0.32,
        [1.0, 0.0, 0.0],
        12,
        [0.04, 0.05, 0.08],
    );
    m.mat = MAT_MATT;
    let dark = [0.05, 0.045, 0.04];
    let (v0, v1, w) = (6.3, 7.8, 0.42);
    m.panel(Side::East, -w, w, v0, v1, tx + t + 0.04, dark);
    m.panel(Side::West, -w, w, v0, v1, t - tx + 0.04, dark);
    for (s, z) in [(1.0f32, t + 0.04), (-1.0, -t - 0.04)] {
        let (a, b) = (tx - w * s, tx + w * s);
        m.quad([a, v0, z], [b, v0, z], [b, v1, z], [a, v1, z], dark);
    }
    // The onion, in copper long gone green.
    let copper = [0.14, 0.3, 0.23];
    let profile = [
        (up + 0.05, 1.5),
        (up + 0.35, 1.2),
        (up + 0.6, 0.95),
        (up + 0.95, 1.18),
        (up + 1.4, 1.3),
        (up + 1.9, 1.05),
        (up + 2.35, 0.55),
        (up + 2.8, 0.22),
        (up + 3.6, 0.05),
    ];
    let sides = 12usize;
    let at = |k: usize, j: usize| -> (V3, V3) {
        let a = (j % sides) as f32 / sides as f32 * std::f32::consts::TAU;
        let (y, r) = profile[k];
        let (lo, hi) = (
            profile[k.saturating_sub(1)],
            profile[(k + 1).min(profile.len() - 1)],
        );
        let slope = (lo.1 - hi.1) / (hi.0 - lo.0);
        (
            [tx + a.cos() * r, y, a.sin() * r],
            norm([a.cos(), slope, a.sin()]),
        )
    };
    m.mat = MAT_GLOSS;
    for k in 0..profile.len() - 1 {
        for j in 0..sides {
            let col = scale(copper, if j % 2 == 0 { 1.1 } else { 0.92 });
            let (a, b, c, d) = (at(k, j), at(k, j + 1), at(k + 1, j + 1), at(k + 1, j));
            for (p, n) in [a, c, b, a, d, c] {
                m.push(p, n, col);
            }
        }
    }
    let gilt = [0.75, 0.5, 0.12];
    let top = up + 3.5;
    m.ellipsoid_in(
        [tx, top + 0.1, 0.0],
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [0.14, 0.14, 0.14],
        5,
        8,
        gilt,
    );
    m.cuboid(
        [tx - 0.035, top + 0.2, -0.035],
        [tx + 0.035, top + 1.15, 0.035],
        gilt,
    );
    m.cuboid(
        [tx - 0.035, top + 0.75, -0.27],
        [tx + 0.035, top + 0.82, 0.27],
        gilt,
    );
    m.mat = MAT_MATT;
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
            (chapel(), 7.0, 14.0),
        ] {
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
