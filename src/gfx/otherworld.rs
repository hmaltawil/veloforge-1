//! Otherworld: a moon of a ringed giant. What grows there (bell trees like
//! jellyfish, dandelion clocks as tall as houses, plate trees, curled fronds,
//! lantern reeds), what was built there (rings the road runs through, leaning
//! monoliths, one broken ring the size of a mountain), its floating islands
//! and stone spires, and the great creatures that swim over the road.
//!
//! Trees are one unit tall, like those in `mesh.rs`; the rings and monoliths
//! are in metres. No GL here: the Model Lab builds them too.

use super::math::*;
use super::mesh::{
    hued, rnd, rough, tinted, Mesh, MAT_CRYSTAL, MAT_FALL, MAT_FILM, MAT_LAMP, MAT_LEAF, MAT_MATT,
    MAT_STONE,
};
use std::f32::consts::{PI, TAU};

/// Pale, bone-like bark, a little lilac.
const BONE: V3 = [0.3, 0.25, 0.3];
/// The bells: coral, before each grove's own tint.
const BELL: V3 = [0.62, 0.17, 0.13];
const BELL_RIM: V3 = [0.8, 0.46, 0.32];
/// Plate trees: deep blue-green on top, violet at the rim.
const PLATE: V3 = [0.03, 0.17, 0.2];
const PLATE_RIM: V3 = [0.2, 0.15, 0.4];
/// Living light: bluish green and amber.
pub(super) const GLOW: V3 = [0.12, 0.75, 0.7];
pub(super) const EMBER: V3 = [0.95, 0.42, 0.1];
/// Stone: its colours come from the shader (`MAT_STONE`), this is only a shade.
const STONE: V3 = [1.0, 1.0, 1.0];

// ---- building blocks ---------------------------------------------------------

/// Smooth noise in space, about -1..1.
pub(super) fn noise3(p: V3, seed: u32) -> f32 {
    let i = [p[0].floor(), p[1].floor(), p[2].floor()];
    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]];
    let u = f.map(|t| t * t * (3.0 - 2.0 * t));
    let at = |dx: i32, dy: i32, dz: i32| {
        rnd(
            (i[0] as i32 + dx) as u32,
            (i[1] as i32 + dy) as u32 ^ seed.wrapping_mul(0x9E37),
            (i[2] as i32 + dz) as u32,
        )
    };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let y = |dz: i32| {
        l(
            l(at(0, 0, dz), at(1, 0, dz), u[0]),
            l(at(0, 1, dz), at(1, 1, dz), u[0]),
            u[1],
        )
    };
    l(y(0), y(1), u[2]) * 2.0 - 1.0
}

/// A surface from `at(i, j)`, `nu` cells round and `nv` along, smoothly lit;
/// `round` when the last column meets the first. Its colours come from
/// `col(i, j, point, normal)`; `flip` turns it inside out.
pub(super) fn sheet(
    m: &mut Mesh,
    (nu, nv): (usize, usize),
    round: bool,
    flip: bool,
    at: impl Fn(usize, usize) -> V3,
    col: impl Fn(usize, usize, V3, V3) -> V3,
) {
    let w = nu + 1;
    let p: Vec<V3> = (0..=nv)
        .flat_map(|j| (0..=nu).map(move |i| (i, j)))
        .map(|(i, j)| at(if round && i == nu { 0 } else { i }, j))
        .collect();
    let get = |i: usize, j: usize| p[j * w + i];
    let normal = |i: usize, j: usize| -> V3 {
        // Where the sheet closes to a point (a pole), its neighbours along
        // it stand in for the lost direction.
        let around = |i: usize, j: usize| {
            let (a, b) = if round {
                ((i + nu - 1) % nu, (i + 1) % nu)
            } else {
                (i.saturating_sub(1), (i + 1).min(nu))
            };
            sub(get(b, j), get(a, j))
        };
        let mut du = around(i, j);
        if len(du) < 1e-6 {
            du = around(i, if j == 0 { 1 } else { j.saturating_sub(1) });
        }
        let dv = sub(get(i, (j + 1).min(nv)), get(i, j.saturating_sub(1)));
        let n = cross(du, dv);
        if len(n) < 1e-12 {
            return [0.0, 1.0, 0.0];
        }
        norm(if flip { scale(n, -1.0) } else { n })
    };
    let n: Vec<V3> = (0..=nv)
        .flat_map(|j| (0..=nu).map(move |i| (i, j)))
        .map(|(i, j)| normal(if round && i == nu { 0 } else { i }, j))
        .collect();
    for j in 0..nv {
        for i in 0..nu {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                let k = (j + b) * w + i + a;
                let ci = if round && i + a == nu { 0 } else { i + a };
                m.push(p[k], n[k], col(ci, j + b, p[k], n[k]));
            }
        }
    }
}

/// A small bead of light: eight triangles.
pub(super) fn bead(m: &mut Mesh, c: V3, r: f32, col: V3) {
    m.mat = MAT_LAMP;
    let p = |x: f32, y: f32, z: f32| add(c, [x * r, y * r, z * r]);
    let ring = [
        p(1.0, 0.0, 0.0),
        p(0.0, 0.0, 1.0),
        p(-1.0, 0.0, 0.0),
        p(0.0, 0.0, -1.0),
    ];
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        for (top, y) in [(true, 1.25), (false, -1.25)] {
            let t = p(0.0, y, 0.0);
            let tri = if top { [a, t, b] } else { [a, b, t] };
            for q in tri {
                m.push(q, norm(sub(q, c)), col);
            }
        }
    }
}

/// A flat ribbon hanging or reaching along `path`, two triangles a piece.
pub(super) fn ribbon(m: &mut Mesh, path: &[(V3, f32)], side: V3, col: impl Fn(usize) -> V3) {
    for k in 0..path.len() - 1 {
        let ((a, ra), (b, rb)) = (path[k], path[k + 1]);
        let q = [
            (sub(a, scale(side, ra)), k),
            (add(a, scale(side, ra)), k),
            (add(b, scale(side, rb)), k + 1),
            (sub(b, scale(side, rb)), k + 1),
        ];
        let n = norm(cross(side, sub(b, a)));
        let n = if n[1] < 0.0 { scale(n, -1.0) } else { n };
        for i in [0, 1, 2, 0, 2, 3] {
            m.push(q[i].0, n, col(q[i].1));
        }
    }
}

/// A bell as a jellyfish's: `r` across (radius), `h` tall, its top at
/// `top`, its rim in `lobes` scallops; ribs of light run up inside it, and
/// `threads` tendrils hang from the rim, each with a bead of light.
#[allow(clippy::too_many_arguments)]
fn bell(
    m: &mut Mesh,
    top: V3,
    (r, h): (f32, f32),
    lobes: usize,
    (per, rings): (usize, usize),
    threads: usize,
    (cap, rim): (V3, V3),
    seed: u32,
) {
    let nu = lobes * per;
    let surface = |i: usize, t: f32, lower: f32| -> V3 {
        let a = i as f32 / nu as f32 * TAU;
        let wave = (a * lobes as f32).cos();
        let k = r * (t * PI * 0.5).sin().powf(0.85) * (1.0 + 0.075 * wave * t * t);
        // Tucked in under the rim, as a bell closing on a stroke.
        let y = -h * (0.72 * t.powf(2.3) + 0.28 * t.powi(7)) + 0.16 * h * wave * t.powi(4);
        add(
            top,
            [
                a.cos() * k * (1.0 - 0.05 * lower),
                y - lower * h * 0.16 * (1.0 - t * t),
                a.sin() * k * (1.0 - 0.05 * lower),
            ],
        )
    };
    m.mat = MAT_LEAF;
    // Spots of paler colour, fewer towards the crown.
    let spots = |i: usize, j: usize| {
        let s = rnd(seed, i as u32, j as u32);
        if j > 1 && s > 0.8 {
            0.55
        } else {
            0.0
        }
    };
    sheet(
        m,
        (nu, rings),
        true,
        false,
        |i, j| surface(i, j as f32 / rings as f32, 0.0),
        |i, j, _, _| {
            let t = j as f32 / rings as f32;
            let c = lerp(cap, rim, (t.powi(3) * 0.9 + spots(i, j)).min(1.0));
            tinted(scale(c, 0.8 + 0.35 * t))
        },
    );
    // Inside, darker towards the middle, lit through from above.
    let under = (rings / 2).max(2);
    sheet(
        m,
        (nu, under),
        true,
        true,
        |i, j| surface(i, j as f32 / under as f32, 1.0),
        |_, j, _, _| {
            let t = j as f32 / under as f32;
            tinted(scale(lerp(cap, rim, 0.35), 0.4 + 0.45 * t))
        },
    );
    m.mat = MAT_LAMP;
    for k in 0..lobes {
        let i = k * per;
        let a = i as f32 / nu as f32 * TAU;
        let side = [-a.sin(), 0.0, a.cos()];
        let path: Vec<(V3, f32)> = [0.25f32, 0.55, 0.8, 0.97]
            .iter()
            .map(|&t| {
                let p = surface(i, t, 1.0);
                (add(p, [0.0, -0.012 * h, 0.0]), r * 0.016 * (1.2 - t * 0.7))
            })
            .collect();
        ribbon(m, &path, side, |_| tinted(scale(GLOW, 0.32)));
    }
    for k in 0..threads {
        let q = |n: u32| rnd(seed + 31, k as u32, n);
        let i = (k * nu / threads) % nu;
        let a = i as f32 / nu as f32 * TAU;
        let from = surface(i, 0.97, 0.5);
        let l = r * (0.45 + 0.75 * q(1) * q(2) + 0.2 * q(3));
        let drift = [a.cos() * 0.1 * l, 0.0, a.sin() * 0.1 * l];
        let wide = r * 0.008;
        m.mat = MAT_LEAF;
        let path = [
            (from, wide),
            (add(add(from, drift), [0.0, -l * 0.5, 0.0]), wide * 0.8),
            (add(from, [0.0, -l, 0.0]), wide * 0.6),
        ];
        ribbon(m, &path, norm([-a.sin(), 0.0, a.cos()]), |_| tinted(rim));
        ribbon(m, &path, norm([a.cos(), 0.0, a.sin()]), |_| tinted(rim));
        bead(
            m,
            add(from, [0.0, -l, 0.0]),
            r * (0.018 + 0.014 * q(4)),
            if q(5) < 0.75 { GLOW } else { EMBER },
        );
    }
}

// ---- what grows ---------------------------------------------------------------

/// Unit-height bell tree: a pale trunk on splayed roots, leaning a little,
/// under one broad scalloped bell with two smaller ones on side branches.
pub fn bell_tree() -> Mesh {
    let mut m = Mesh::default();
    let trunk = [
        ([0.0, -0.02, 0.0], 0.05),
        ([0.006, 0.05, 0.0], 0.034),
        ([0.03, 0.2, 0.012], 0.025),
        ([0.045, 0.4, 0.016], 0.021),
        ([0.03, 0.6, 0.006], 0.019),
        ([0.006, 0.76, 0.0], 0.023),
        ([0.0, 0.88, 0.0], 0.045),
    ];
    m.sweep(&trunk, 8, rough(BONE, 5));
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + 0.4;
        let (s, c) = a.sin_cos();
        m.sweep(
            &[
                ([c * 0.01, 0.11, s * 0.01], 0.014),
                ([c * 0.055, 0.035, s * 0.055], 0.012),
                ([c * 0.12, -0.02, s * 0.12], 0.005),
            ],
            4,
            rough(BONE, 9 + k),
        );
    }
    // Branches to the smaller bells.
    let small = [
        ([0.23f32, 0.62f32, 0.1f32], 0.17f32, 0.32f32),
        ([-0.2, 0.52, -0.13], 0.145, 0.24),
    ];
    for (k, &(at, _, from)) in small.iter().enumerate() {
        let base = [0.036, from, 0.014];
        m.mat = MAT_MATT;
        m.sweep(
            &[
                (base, 0.014),
                (
                    [at[0] * 0.75, from + 0.4 * (at[1] - from), at[2] * 0.75],
                    0.01,
                ),
                ([at[0], at[1] - 0.03, at[2]], 0.012),
            ],
            5,
            rough(BONE, 21 + k as u32),
        );
    }
    bell(
        &mut m,
        [0.0, 1.0, 0.0],
        (0.46, 0.2),
        9,
        (4, 8),
        15,
        (BELL, BELL_RIM),
        3,
    );
    for (k, &(at, r, _)) in small.iter().enumerate() {
        bell(
            &mut m,
            at,
            (r, r * 0.6),
            6,
            (3, 5),
            5,
            (BELL, BELL_RIM),
            50 + k as u32,
        );
    }
    m
}

/// Unit-height dandelion clock: a slender curved stem and a globe of fine
/// rays, every one tipped with a star of down and a seed of light.
pub fn clock_tree() -> Mesh {
    let mut m = Mesh::default();
    let stem = [0.10f32, 0.21, 0.15];
    let head = [0.0f32, 0.68, 0.0];
    m.sweep(
        &[
            ([-0.05, -0.02, 0.0], 0.026),
            ([-0.062, 0.12, 0.004], 0.016),
            ([-0.05, 0.32, 0.01], 0.012),
            ([-0.02, 0.5, 0.006], 0.011),
            (head, 0.014),
        ],
        6,
        rough(stem, 3),
    );
    // Long leaves round its foot.
    m.mat = MAT_LEAF;
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.3;
        let l = 0.16 + 0.1 * rnd(4, k, 1);
        let at = |t: f32, y: f32| [a.cos() * l * t - 0.05, y, a.sin() * l * t];
        ribbon(
            &mut m,
            &[
                (at(0.0, 0.0), 0.012),
                (at(0.45, l * 0.75), 0.022),
                (at(0.85, l * 0.7), 0.014),
                (at(1.05, l * 0.45), 0.001),
            ],
            [-a.sin(), 0.0, a.cos()],
            |_| tinted([0.05, 0.2, 0.16]),
        );
    }
    bead(&mut m, head, 0.032, EMBER);
    let golden = PI * (3.0 - 5f32.sqrt());
    let rays = 132;
    for k in 0..rays {
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / rays as f32;
        let s = (1.0 - y * y).sqrt();
        let a = k as f32 * golden;
        let d = [a.cos() * s, y, a.sin() * s];
        let r = 0.27 + 0.05 * rnd(8, k, 1);
        let tip = add(head, scale(d, r));
        let side = norm(cross(
            d,
            if d[1].abs() < 0.9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            },
        ));
        let up = cross(side, d);
        m.mat = MAT_LEAF;
        let pale = tinted([0.62, 0.56, 0.5]);
        let from = add(head, scale(d, 0.03));
        for w in [side, up] {
            let e = scale(w, 0.0022);
            for p in [sub(from, e), add(from, e), tip] {
                m.push(p, d, pale);
            }
        }
        // The down: a six-pointed star, a little cupped.
        let q = 0.042 + 0.012 * rnd(8, k, 2);
        for j in 0..6 {
            let (sa, ca) = (j as f32 / 6.0 * TAU + k as f32).sin_cos();
            let out = add(scale(side, ca), scale(up, sa));
            let over = add(scale(side, -sa), scale(up, ca));
            let p = add(add(tip, scale(out, q)), scale(d, 0.018));
            let e = scale(over, 0.0034);
            for v in [sub(tip, e), add(tip, e), p] {
                m.push(v, d, tinted([0.8, 0.74, 0.66]));
            }
        }
        if k % 3 == 0 {
            bead(&mut m, tip, 0.0062, if k % 9 == 0 { EMBER } else { GLOW });
        }
    }
    m
}

/// Unit-height plate tree, the tall one of the woods: a straight dark stem
/// carrying seven broad plates like clouds, each turned from the last,
/// their undersides beaded with light along the rim.
pub fn plate_tree() -> Mesh {
    let mut m = Mesh::default();
    let bark = [0.12f32, 0.09, 0.15];
    let sway = |y: f32| {
        [
            0.018 * (y * 7.0).sin(),
            y,
            0.014 * (y * 5.0 + 1.0).cos() - 0.0075,
        ]
    };
    let path: Vec<(V3, f32)> = (0..=8)
        .map(|k| {
            let y = k as f32 / 8.0 * 0.97 - 0.01;
            (
                sway(y),
                0.026 * (1.0 - 0.75 * y) + 0.02 * (1.0 - y * 9.0).max(0.0),
            )
        })
        .collect();
    m.sweep(&path, 7, rough(bark, 11));
    for k in 0..7u32 {
        let q = |n: u32| rnd(77, k, n);
        let f = k as f32 / 6.0;
        let y = 0.36 + 0.62 * f.powf(0.9);
        let r = (0.2 - 0.12 * f) * (0.9 + 0.25 * q(1));
        let a = k as f32 * 2.4 + 0.5 * q(2);
        let off = (0.095 * (1.0 - f)) * (0.7 + 0.5 * q(3));
        let hub = sway(y);
        let c = add(hub, [a.cos() * off, 0.012, a.sin() * off]);
        m.mat = MAT_MATT;
        m.sweep(
            &[(sway(y - 0.07), 0.01), (add(c, [0.0, -0.014, 0.0]), 0.007)],
            4,
            rough(bark, 30 + k),
        );
        m.mat = MAT_LEAF;
        let nu = 18;
        let edge = move |i: usize| {
            let b = i as f32 / nu as f32 * TAU;
            1.0 + 0.13 * (b * 3.0 + k as f32).sin() + 0.08 * (b * 5.0 + 2.0 * k as f32).sin()
        };
        let at = move |i: usize, t: f32, y: f32| {
            let b = i as f32 / nu as f32 * TAU;
            let e = r * t * edge(i);
            add(c, [b.cos() * e, y, b.sin() * e])
        };
        let thick = r * 0.24;
        sheet(
            &mut m,
            (nu, 5),
            true,
            false,
            |i, j| {
                let t = [0.0f32, 0.4, 0.72, 0.93, 1.0, 0.94][j];
                let y = [1.0f32, 0.93, 0.7, 0.34, 0.0, -0.18][j];
                at(i, t, y * thick * (0.85 + 0.3 * rnd(k, i as u32, 5)))
            },
            |i, j, _, _| {
                let t = j as f32 / 5.0;
                let c = lerp(PLATE, PLATE_RIM, t.powi(2));
                tinted(hued(
                    scale(c, 0.75 + 0.5 * (1.0 - t)),
                    0.2 * (rnd(k, i as u32, 9) - 0.5),
                    1.0,
                ))
            },
        );
        sheet(
            &mut m,
            (nu, 2),
            true,
            true,
            |i, j| {
                at(
                    i,
                    j as f32 / 2.0 * 0.94,
                    -0.18 * thick - 0.02 * r * (2 - j) as f32,
                )
            },
            |_, j, _, _| tinted(scale(PLATE_RIM, 0.35 + 0.2 * j as f32)),
        );
        for b in 0..6 {
            let i = b * 3 + (k as usize % 3);
            let p = add(at(i, 0.9, -0.3 * thick), [0.0, -0.004, 0.0]);
            bead(&mut m, p, 0.0055, GLOW);
        }
    }
    m
}

/// Unit-height curled fronds, as a fern's before they open: spirals edged
/// with leaflets, a light in the eye of each.
pub fn curl() -> Mesh {
    let mut m = Mesh::default();
    for f in 0..4u32 {
        let q = |n: u32| rnd(61, f, n);
        let turn = f as f32 * 1.9 + q(1);
        let (s, c) = turn.sin_cos();
        let size = [1.0f32, 0.74, 0.58, 0.42][f as usize];
        let lean = 0.1 + 0.16 * q(2);
        // In the frond's own plane: up a stem, then round and in.
        let r0 = 0.2 * size;
        let centre = [r0 + lean * size * 0.5, size - r0];
        let mut path: Vec<([f32; 2], f32)> = vec![
            ([0.0, -0.03], 0.022 * size),
            ([0.02 * size, 0.25 * size], 0.02 * size),
            ([0.03 * size + 0.01, 0.55 * size], 0.018 * size),
        ];
        let n = 18;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let a = PI - t * 1.8 * TAU;
            let r = r0 * (1.0 - 0.86 * t);
            path.push((
                [centre[0] + a.cos() * r, centre[1] + a.sin() * r],
                0.017 * size * (1.0 - 0.62 * t),
            ));
        }
        let foot = [c * 0.05, 0.0, s * 0.05];
        let place = |p: [f32; 2], z: f32| add(foot, [c * p[0] - s * z, p[1], s * p[0] + c * z]);
        let stem: Vec<(V3, f32)> = path.iter().map(|&(p, r)| (place(p, 0.0), r)).collect();
        m.mat = MAT_LEAF;
        m.sweep(&stem, 5, |i, j| {
            let t = i as f32 / stem.len() as f32;
            let c = lerp([0.045, 0.2, 0.17], [0.42, 0.12, 0.36], t);
            tinted(scale(c, 0.75 + 0.35 * rnd(f, i as u32, j as u32)))
        });
        // Leaflets either side, outwards from the curl.
        for k in 1..path.len() - 3 {
            let ((a, _), (b, _)) = (path[k], path[k + 1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0].hypot(d[1]).max(1e-5);
            let out = [-(d[1] / l), d[0] / l];
            let t = k as f32 / path.len() as f32;
            let reach = size * 0.085 * (1.0 - 0.75 * t);
            for z in [-1.0f32, 1.0] {
                let tip = [a[0] + out[0] * reach * 0.8, a[1] + out[1] * reach * 0.8];
                let col = tinted(lerp([0.05, 0.26, 0.2], [0.6, 0.2, 0.42], t));
                let tri = [place(a, 0.0), place(b, 0.0), place(tip, z * reach)];
                let n = norm(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
                for p in tri {
                    m.push(p, n, col);
                }
            }
        }
        bead(&mut m, stem[stem.len() - 1].0, 0.026 * size, EMBER);
    }
    m
}

/// Unit-height lantern reeds: thin stalks bowed by a drop of light each.
pub fn reeds() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..9u32 {
        let q = |n: u32| rnd(91, k, n);
        let a = k as f32 * 2.4;
        let h = 0.45 + 0.55 * q(1);
        let out = 0.06 + 0.12 * q(2);
        let reach = 0.1 + 0.2 * q(3);
        let at = |r: f32, y: f32| [a.cos() * r, y, a.sin() * r];
        m.mat = MAT_LEAF;
        m.sweep(
            &[
                (at(out, -0.03), 0.011),
                (at(out * 1.1, h * 0.55), 0.008),
                (at(out + reach * 0.35, h * 0.92), 0.006),
                (at(out + reach * 0.8, h), 0.004),
                (at(out + reach, h * 0.93), 0.003),
            ],
            3,
            |i, _| tinted(lerp([0.03, 0.13, 0.12], [0.1, 0.3, 0.26], i as f32 / 4.0)),
        );
        // The drop.
        let c = at(out + reach, h * 0.93 - 0.05);
        let r = 0.026 + 0.016 * q(4);
        let light = if q(5) < 0.62 { GLOW } else { EMBER };
        m.mat = MAT_LAMP;
        sheet(
            &mut m,
            (6, 4),
            true,
            false,
            |i, j| {
                let t = j as f32 / 4.0;
                let b = i as f32 / 6.0 * TAU;
                let w = r * (t * PI).sin().max(0.0).powf(0.8) * (0.7 + 0.6 * t);
                add(c, [b.cos() * w, r * 1.9 * (1.0 - 2.0 * t), b.sin() * w])
            },
            |_, j, _, _| scale(light, 0.5 + 0.5 * j as f32 / 4.0),
        );
        // A blade or two of leaf at its foot.
        m.mat = MAT_LEAF;
        let l = h * 0.6;
        ribbon(
            &mut m,
            &[
                (at(out * 0.6, -0.02), 0.012),
                (at(out * 0.6 + l * 0.25, l * 0.7), 0.012),
                (at(out * 0.6 + l * 0.5, l), 0.001),
            ],
            [-a.sin(), 0.0, a.cos()],
            |i| tinted(lerp([0.02, 0.1, 0.1], [0.08, 0.25, 0.2], i as f32 / 2.0)),
        );
    }
    m
}

/// Unit-height cluster of crystal: six-sided points, leaning out from one
/// foot, clear violet at the root to pale blue-green at the tips.
pub fn crystal() -> Mesh {
    let mut m = Mesh {
        mat: MAT_CRYSTAL,
        ..Default::default()
    };
    for k in 0..8u32 {
        let q = |n: u32| rnd(23, k, n);
        let first = k == 0;
        let a = k as f32 * 2.4 + q(1);
        let tilt = if first { 0.08 } else { 0.3 + 0.5 * q(2) };
        let h = if first { 1.05 } else { 0.35 + 0.45 * q(3) };
        let r = h * (0.11 + 0.05 * q(4));
        let up = norm([a.cos() * tilt, 1.0, a.sin() * tilt]);
        let side = norm(cross(up, [0.3, 0.1, 1.0]));
        let other = cross(side, up);
        let foot = [a.cos() * 0.13, -0.12, a.sin() * 0.13];
        let foot = if first { [0.0, -0.12, 0.0] } else { foot };
        let ring = |y: f32, r: f32, i: usize| {
            let b = (i % 6) as f32 / 6.0 * TAU;
            // The six sides are never all alike.
            let r = r * (0.82 + 0.36 * rnd(k, (i % 6) as u32, 7));
            add(
                add(foot, scale(up, y)),
                add(scale(side, b.cos() * r), scale(other, b.sin() * r)),
            )
        };
        let tip = add(foot, scale(up, h + 0.12));
        let (low, high) = ([0.26, 0.05, 0.4], [0.16, 0.62, 0.66]);
        let shoulder = h * (0.72 + 0.14 * q(5)) + 0.1;
        for i in 0..6 {
            let (a0, b0) = (ring(0.0, r, i), ring(0.0, r, i + 1));
            let (a1, b1) = (ring(shoulder, r * 0.86, i), ring(shoulder, r * 0.86, i + 1));
            let n = norm(cross(sub(a1, a0), sub(b0, a0)));
            let shade = 0.8 + 0.4 * rnd(k, i as u32, 9);
            let c0 = scale(low, shade);
            let c1 = scale(lerp(low, high, 0.65), shade);
            for (p, c) in [(a0, c0), (b0, c0), (b1, c1), (a0, c0), (b1, c1), (a1, c1)] {
                m.push(p, n, c);
            }
            let n = norm(cross(sub(tip, a1), sub(b1, a1)));
            for (p, c) in [(a1, c1), (b1, c1), (tip, scale(high, shade * 1.15))] {
                m.push(p, n, c);
            }
        }
    }
    m
}

// ---- what was built -------------------------------------------------------------

/// One block of a ring: between angles `a0` and `a1` (from +x, up through
/// +y), `r0` to `r1` from its middle, `half` thick either side; moved by
/// `off`. A band of light runs round its inner face, `glyphs` marks on its
/// front and back.
fn ring_block(
    m: &mut Mesh,
    (a0, a1): (f32, f32),
    (r0, r1): (f32, f32),
    half: f32,
    off: V3,
    seed: u32,
    glyphs: bool,
) {
    let at = |a: f32, r: f32, z: f32| add(off, [a.cos() * r, a.sin() * r, z]);
    let n_of = |a: f32| [a.cos(), a.sin(), 0.0];
    let steps = 2;
    let bevel = (r1 - r0) * 0.12;
    // Its outline across: a square with its corners cut.
    let outline = [
        (r0, -half + bevel),
        (r0, half - bevel),
        (r0 + bevel, half),
        (r1 - bevel, half),
        (r1, half - bevel),
        (r1, -half + bevel),
        (r1 - bevel, -half),
        (r0 + bevel, -half),
    ];
    m.mat = MAT_STONE;
    let shade = scale(STONE, 0.82 + 0.3 * rnd(seed, 1, 1));
    for s in 0..steps {
        let (b0, b1) = (
            a0 + (a1 - a0) * s as f32 / steps as f32,
            a0 + (a1 - a0) * (s + 1) as f32 / steps as f32,
        );
        for k in 0..8 {
            let ((ra, za), (rb, zb)) = (outline[k], outline[(k + 1) % 8]);
            let q = [
                at(b0, ra, za),
                at(b0, rb, zb),
                at(b1, rb, zb),
                at(b1, ra, za),
            ];
            let mid = 0.5 * (b0 + b1);
            // Out of the block: along the outline's own normal.
            let (dr, dz) = (rb - ra, zb - za);
            let l = dr.hypot(dz);
            let n = norm(add(scale(n_of(mid), -dz / l), [0.0, 0.0, dr / l]));
            for i in [0, 1, 2, 0, 2, 3] {
                m.push(q[i], n, shade);
            }
        }
    }
    for (a, sign) in [(a0, -1.0f32), (a1, 1.0)] {
        let n = scale([-a.sin(), a.cos(), 0.0], sign);
        let c = at(a, 0.5 * (r0 + r1), 0.0);
        for k in 0..8 {
            let ((ra, za), (rb, zb)) = (outline[k], outline[(k + 1) % 8]);
            for p in [c, at(a, ra, za), at(a, rb, zb)] {
                m.push(p, n, scale(shade, 0.8));
            }
        }
    }
    m.mat = MAT_LAMP;
    let lift = (r1 - r0) * 0.012;
    let (g0, g1) = (a0 + (a1 - a0) * 0.12, a1 - (a1 - a0) * 0.12);
    // Round the inside.
    let w = half * 0.1;
    let q = [
        at(g0, r0 - lift, -w),
        at(g0, r0 - lift, w),
        at(g1, r0 - lift, w),
        at(g1, r0 - lift, -w),
    ];
    for i in [0, 1, 2, 0, 2, 3] {
        m.push(q[i], scale(n_of(0.5 * (g0 + g1)), -1.0), GLOW);
    }
    if !glyphs {
        return;
    }
    // The marks: arcs, bars and dots, no two blocks alike.
    let span = r1 - r0;
    let mark = |m: &mut Mesh, (u0, u1): (f32, f32), (v0, v1): (f32, f32)| {
        for z in [-half - lift, half + lift] {
            let p = |u: f32, v: f32| at(a0 + (a1 - a0) * u, r0 + span * v, z);
            let q = [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)];
            for i in [0, 1, 2, 0, 2, 3] {
                m.push(q[i], [0.0, 0.0, z.signum()], GLOW);
            }
        }
    };
    let r = |n: u32| rnd(seed, 7, n);
    mark(m, (0.12, 0.88), (0.2, 0.235));
    let kind = (r(1) * 4.0) as u32;
    let x = 0.25 + 0.3 * r(2);
    mark(m, (x, x + 0.06), (0.32, 0.8));
    if kind != 0 {
        mark(m, (x + 0.06, x + 0.34), (0.74, 0.8));
    }
    if kind != 1 {
        mark(m, (x + 0.06, x + 0.22), (0.5, 0.56));
    }
    if kind != 2 {
        mark(m, (x + 0.2, x + 0.28), (0.34, 0.46));
    }
}

/// A great ring of blocks, `r0` to `r1` from its middle: whole, but for
/// `broken` (angles, from +x up) where blocks are missing or have drifted
/// off, `drift` at most.
#[allow(clippy::too_many_arguments)]
fn ring(
    m: &mut Mesh,
    blocks: u32,
    (r0, r1): (f32, f32),
    half: f32,
    broken: (f32, f32),
    drift: f32,
    seed: u32,
    glyphs: bool,
) {
    let step = TAU / blocks as f32;
    for k in 0..blocks {
        let a = k as f32 * step;
        let q = |n: u32| rnd(seed, k, n);
        // Deep under the ground nothing shows.
        if (a + 0.5 * step).sin() * r1 < -0.86 * r1 {
            continue;
        }
        let gap = step * 0.018;
        let mid = a + 0.5 * step;
        let mut off = [0.0, 0.0, (q(1) - 0.5) * half * 0.12];
        let t = (mid - broken.0) / (broken.1 - broken.0);
        if (0.0..1.0).contains(&t) {
            if q(2) < 0.3 {
                continue;
            }
            // Furthest off in the middle of the break.
            let k = drift * (t * PI).sin() * (0.35 + 0.65 * q(3));
            off = add(
                off,
                [
                    mid.cos() * k + (q(4) - 0.5) * k * 0.5,
                    mid.sin() * k + 0.3 * k,
                    (q(5) - 0.5) * k * 1.1,
                ],
            );
        }
        ring_block(
            m,
            (a + gap, a + step - gap),
            (r0, r1 * (0.985 + 0.03 * q(6))),
            half,
            off,
            seed * 131 + k,
            glyphs,
        );
    }
}

/// The ring's middle above the road, and how far it reaches (metres).
pub const GATE_ABOVE: f32 = 5.2;
pub const GATE_REACH: f32 = 12.6;

/// A ring the road runs through (metres; its middle over the road at the
/// foot, the road along z): old stone, some of its upper blocks adrift, and
/// a thin film of light across it.
pub fn gate() -> Mesh {
    let mut whole = Mesh::default();
    ring(
        &mut whole,
        26,
        (9.4, 11.7),
        1.05,
        (0.62, 1.72),
        2.2,
        5,
        true,
    );
    for v in whole.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        v[1] += GATE_ABOVE;
    }
    whole
}

/// The gate's film of light, drawn see-through.
pub fn gate_film() -> Mesh {
    let mut m = Mesh {
        mat: MAT_FILM,
        ..Default::default()
    };
    let n = 40;
    for k in 0..n {
        let p = |k: usize| {
            let a = k as f32 / n as f32 * TAU;
            [a.cos() * 9.4, a.sin() * 9.4 + GATE_ABOVE, 0.0]
        };
        // Its colour carries how far across the ring each point is.
        m.push([0.0, GATE_ABOVE, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]);
        m.push(p(k), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        m.push(p(k + 1), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    }
    m
}

/// A leaning monolith (metres, about 9 m tall): a split slab of the same
/// stone, a line of marks down its faces.
pub fn monolith() -> Mesh {
    let mut m = Mesh::default();
    let slab = |m: &mut Mesh, x: f32, w: f32, d: f32, h: f32, cut: f32, seed: u32| {
        m.mat = MAT_STONE;
        let lean = |p: V3| [p[0] + p[1] * 0.05, p[1], p[2] + p[1] * 0.03];
        let c = 0.16;
        let foot = [
            [-w + c, -d],
            [w - c, -d],
            [w, -d + c],
            [w, d - c],
            [w - c, d],
            [-w + c, d],
            [-w, d - c],
            [-w, -d + c],
        ];
        let top = |p: [f32; 2]| h + cut * p[0] / w;
        let levels = 5;
        for k in 0..8 {
            let (a, b) = (foot[k], foot[(k + 1) % 8]);
            for l in 0..levels {
                let (t0, t1) = (l as f32 / levels as f32, (l + 1) as f32 / levels as f32);
                let p = |q: [f32; 2], t: f32| {
                    let taper = 1.0 - 0.22 * t;
                    let y = -1.5 + (top(q) + 1.5) * t;
                    lean([x + q[0] * taper, y, q[1] * taper])
                };
                let shade = scale(STONE, 0.85 + 0.25 * rnd(seed, k as u32, l));
                m.quad(p(a, t0), p(a, t1), p(b, t1), p(b, t0), shade);
            }
        }
        for k in 0..8 {
            let p = |q: [f32; 2]| lean([x + q[0] * 0.78, top(q), q[1] * 0.78]);
            m.tri(lean([x, h, 0.0]), p(foot[(k + 1) % 8]), p(foot[k]), STONE);
        }
        m.mat = MAT_LAMP;
        for (sz, face) in [(-1.0f32, 3u32), (1.0, 5)] {
            let mut y = h * 0.16;
            let mut k = 0;
            while y < h * 0.86 {
                let q = |n: u32| rnd(seed + face, k, n);
                let tall = 0.12 + 0.5 * q(1) * q(1);
                let wide = w * (0.12 + 0.4 * q(2));
                let at = x + (q(3) - 0.5) * w * 0.5;
                let z = |y: f32| sz * (d * (1.0 - 0.22 * (y + 1.5) / (h + 1.5)) + 0.012);
                let p = |x: f32, y: f32| lean([x, y, z(y)]);
                let quad = [
                    p(at - wide, y),
                    p(at + wide, y),
                    p(at + wide, y + tall),
                    p(at - wide, y + tall),
                ];
                for i in [0, 1, 2, 0, 2, 3] {
                    m.push(quad[i], [0.0, 0.0, sz], GLOW);
                }
                y += tall + 0.16 + 0.2 * q(4);
                k += 1;
            }
        }
    };
    slab(&mut m, -0.62, 0.62, 0.5, 9.2, 0.7, 1);
    slab(&mut m, 0.78, 0.5, 0.42, 6.4, -0.9, 2);
    m
}

/// The ring in the lake, as big as a mountain: its radius to the middle of
/// its stone (metres), and how high its middle stands over the water.
pub const GREAT_RADIUS: f32 = 640.0;
pub const GREAT_ABOVE: f32 = 190.0;

/// The great ring, broken open at its shoulder, the blocks torn from it
/// hanging in the air where they came to rest (metres; it stands in the
/// x-y plane, its middle over the foot).
pub fn great_ring() -> Mesh {
    let mut m = Mesh::default();
    ring(
        &mut m,
        44,
        (GREAT_RADIUS - 46.0, GREAT_RADIUS + 46.0),
        38.0,
        (0.35, 1.25),
        210.0,
        9,
        true,
    );
    for v in m.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        v[1] += GREAT_ABOVE;
    }
    m
}

// ---- islands and spires ------------------------------------------------------------

/// A bell tree seen from far off, `h` tall at `at`.
fn far_bell(m: &mut Mesh, at: V3, h: f32, tint: V3, detail: bool, seed: u32) {
    m.mat = MAT_MATT;
    let top = add(at, [0.0, h, 0.0]);
    m.tube(
        add(at, [0.0, -h * 0.1, 0.0]),
        top,
        h * 0.03,
        h * 0.02,
        3,
        BONE,
    );
    let (r, d) = (h * (0.38 + 0.14 * rnd(seed, 2, 2)), h * 0.22);
    m.mat = MAT_LEAF;
    let nu = if detail { 9 } else { 6 };
    let p = |i: usize, t: f32| {
        let a = i as f32 / nu as f32 * TAU;
        let k = r * (t * PI * 0.5).sin();
        add(top, [a.cos() * k, d * (0.15 - t * t), a.sin() * k])
    };
    sheet(
        m,
        (nu, 2),
        true,
        false,
        |i, j| p(i, j as f32 / 2.0),
        |_, j, _, _| {
            let c = lerp(BELL, BELL_RIM, j as f32 / 2.0);
            [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2]]
        },
    );
}

/// The colours of the groves on an island or a spire, as on the land.
pub fn grove_tint(t: f32) -> V3 {
    let hues: [V3; 5] = [
        [1.0, 1.0, 1.0],   // coral
        [1.05, 0.75, 2.3], // magenta
        [1.15, 2.1, 0.75], // amber
        [0.62, 0.85, 3.6], // violet
        [1.1, 0.5, 0.9],   // crimson
    ];
    hues[((t * 5.0) as usize).min(4)]
}

/// How far down its underside reaches, for an island 1 across (radius).
pub const ISLE_DEPTH: f32 = 1.15;

/// How far out its rim is at the angle `a`.
fn rim_at(seed: u32, a: f32) -> f32 {
    let s = seed as f32 * 7.3;
    1.0 + 0.24 * noise3([a.cos() * 1.6 + s, a.sin() * 1.6, s], seed)
        + 0.1 * noise3([a.cos() * 4.0 + s, a.sin() * 4.0, 3.0], seed)
}

/// How far out its rim is where its water falls (+x).
pub fn island_rim(seed: u32) -> f32 {
    rim_at(seed, 0.0)
}

/// An island adrift in the sky, one unit across (radius), its meadow at 0:
/// a rough disc of land with a grove on it, and under it the torn root of
/// rock it came up with. `detail` for close by.
pub fn island(seed: u32, detail: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_STONE,
        ..Default::default()
    };
    let (nu, up, down) = if detail { (44, 7, 16) } else { (20, 3, 7) };
    let s = seed as f32 * 7.3;
    let rim = move |a: f32| rim_at(seed, a);
    let meadow = move |x: f32, z: f32, t: f32| {
        // A hill to one side, down to the rim.
        let hill = 0.24
            * (1.0 - ((x - 0.25).powi(2) + (z + 0.2).powi(2)) * 1.7)
                .max(0.0)
                .powi(2);
        (hill + 0.05 * noise3([x * 3.0 + s, 1.0, z * 3.0], seed)) * (1.0 - t.powi(6))
    };
    sheet(
        &mut m,
        (nu, up),
        true,
        false,
        |i, j| {
            let a = i as f32 / nu as f32 * TAU;
            let t = (j as f32 / up as f32).powf(0.8);
            let r = rim(a) * t;
            let (x, z) = (a.cos() * r, a.sin() * r);
            [x, meadow(x, z, t), z]
        },
        |_, _, _, _| STONE,
    );
    sheet(
        &mut m,
        (nu, down),
        true,
        false,
        |i, j| {
            let a = i as f32 / nu as f32 * TAU;
            let t = 1.0 - j as f32 / down as f32;
            // Ledges and hanging points below.
            let r = rim(a) * t;
            let q = [a.cos() * r, 0.0, a.sin() * r];
            let taper = 1.0 - t.powf(1.5);
            let spikes = noise3([q[0] * 4.5 + s, 0.0, q[2] * 4.5], seed + 3)
                .max(0.0)
                .powf(1.3);
            let steps = (taper * 5.0).floor() / 5.0 + ((taper * 5.0).fract()).powi(3) / 5.0;
            let deep = 0.68 * (0.45 * taper + 0.55 * steps) + 0.42 * spikes * taper.sqrt();
            let rough = 1.0 + 0.1 * noise3([q[0] * 6.0, deep * 7.0 + s, q[2] * 6.0], seed + 5);
            [q[0] * rough, -deep, q[2] * rough]
        },
        |_, _, _, _| STONE,
    );
    let trees = if detail { 20 } else { 12 };
    for k in 0..trees {
        let q = |n: u32| rnd(seed + 40, k, n);
        let (a, t) = (q(1) * TAU, q(2).sqrt() * 0.82);
        let r = rim(a) * t;
        let (x, z) = (a.cos() * r, a.sin() * r);
        let h = 0.1 + 0.17 * q(3) * q(3);
        far_bell(
            &mut m,
            [x, meadow(x, z, t) - 0.01, z],
            h,
            grove_tint((q(4) * 0.25 + rnd(seed, 1, 1)).fract()),
            detail,
            k,
        );
    }
    // Roots trailing below, each with its light.
    for k in 0..if detail { 16 } else { 7 } {
        let q = |n: u32| rnd(seed + 80, k, n);
        let a = q(1) * TAU;
        let r = 0.25 + 0.6 * q(2);
        let l = 0.35 + 0.6 * q(3);
        let top = [a.cos() * r, -0.3 * (1.2 - r), a.sin() * r];
        let end = add(top, [0.05 * a.cos(), -l - 0.25, 0.05 * a.sin()]);
        m.mat = MAT_MATT;
        m.tube(top, end, 0.008, 0.002, 3, [0.1, 0.09, 0.13]);
        bead(&mut m, end, 0.014, if k % 4 == 0 { EMBER } else { GLOW });
    }
    m
}

/// Where the water leaves the island's rim, and the fall's own shape: a
/// curved sheet from there down (a unit tall), thinning to mist, its colour
/// carrying how far down (red) and across (green) each point is.
pub fn fall() -> Mesh {
    let mut m = Mesh {
        mat: MAT_FALL,
        ..Default::default()
    };
    let (nu, nv) = (8, 14);
    let at = |i: usize, j: usize| {
        let (u, t) = (i as f32 / nu as f32 * 2.0 - 1.0, j as f32 / nv as f32);
        let wide = 0.055 + 0.05 * t;
        [
            0.03 + 0.11 * (1.0 - (-3.0 * t).exp()) + 0.02 * (1.0 - u * u),
            -t,
            u * wide,
        ]
    };
    for j in 0..nv {
        for i in 0..nu {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                let c = [
                    (j + b) as f32 / nv as f32,
                    (i + a) as f32 / nu as f32 * 2.0 - 1.0,
                    0.0,
                ];
                m.push(at(i + a, j + b), [1.0, 0.0, 0.0], c);
            }
        }
    }
    m
}

/// A stone spire, one unit tall and about 0.32 across: bands of hard and
/// soft rock worn to ledges, necks and overhangs, trees on its head.
pub fn spire(seed: u32, detail: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_STONE,
        ..Default::default()
    };
    let (nu, nv) = if detail { (30, 44) } else { (12, 14) };
    let s = seed as f32 * 5.1;
    let width = move |y: f32| {
        // Wide at the foot, a neck, and a broader head.
        let foot = 0.1 * (1.0 - smoothstep(-0.2, 0.3, y));
        let head = 0.035 * smoothstep(0.62, 0.85, y);
        let bands =
            0.022 * noise3([s, y * 17.0, 0.5], seed) + 0.02 * noise3([s, y * 6.0, 2.5], seed);
        0.105 + foot + head + bands
    };
    let bend = move |y: f32| {
        [
            0.05 * noise3([s, y * 2.0, 0.0], seed + 1) * y.max(0.0),
            0.05 * noise3([s, y * 2.0, 9.0], seed + 2) * y.max(0.0),
        ]
    };
    let side = move |a: f32, y: f32| {
        let n = [a.cos() * 1.5 + s, y * 4.0, a.sin() * 1.5];
        1.0 + 0.3 * noise3(n, seed + 4) + 0.13 * noise3([n[0] * 2.7, y * 5.0, n[2] * 2.7], seed + 5)
    };
    let at = |i: usize, j: usize| {
        let a = i as f32 / nu as f32 * TAU;
        let caps = if detail { 4 } else { 2 };
        let b = bend(0.95);
        if j <= caps {
            // The head's rounded top.
            let t = j as f32 / caps as f32;
            let r = width(0.95) * side(a, 0.95) * t;
            return [
                a.cos() * r + b[0],
                0.95 + 0.04 * (1.0 - t * t)
                    + 0.012 * noise3([a.cos() * t * 3.0, s, a.sin() * t * 3.0], 3),
                a.sin() * r + b[1],
            ];
        }
        let y = 0.95 - 1.2 * (j - caps) as f32 / (nv - caps) as f32;
        let r = width(y) * side(a, y);
        let b = bend(y);
        [a.cos() * r + b[0], y, a.sin() * r + b[1]]
    };
    sheet(&mut m, (nu, nv), true, false, at, |_, _, _, _| STONE);
    let b = bend(0.95);
    for k in 0..if detail { 8 } else { 5 } {
        let q = |n: u32| rnd(seed + 60, k, n);
        let (a, r) = (q(1) * TAU, 0.095 * q(2).sqrt());
        far_bell(
            &mut m,
            [a.cos() * r + b[0], 0.965, a.sin() * r + b[1]],
            0.05 + 0.065 * q(3),
            grove_tint((q(4) * 0.2 + rnd(seed, 2, 2)).fract()),
            detail,
            k,
        );
    }
    m
}

// ---- the leviathans --------------------------------------------------------------------

/// A leviathan swimming through the air, its middle at `f.pos`, `l` metres
/// long, `t` how far through its slow stroke (radians): a whale's length on
/// a manta's wings, dark above and pale below, lights along its sides and
/// two long streamers behind.
pub fn leviathan(m: &mut Mesh, f: &super::mesh::Frame, l: f32, t: f32) {
    let back = [0.028f32, 0.05, 0.085];
    let belly = [0.42f32, 0.4, 0.44];
    // Its spine rolls from head to tail, most at the tail.
    let spine = |s: f32| {
        let k = s * s;
        [(0.5 - s) * l, l * 0.05 * k * (t - s * 3.6).sin(), 0.0f32]
    };
    let girth = |s: f32| {
        let nose = (s / 0.16).min(1.0).powf(0.55);
        let tail = 1.0 - smoothstep(0.28, 1.0, s) * 0.95;
        l * 0.098 * nose * tail
    };
    let place = |p: V3| f.at(p[0], p[1], p[2]);
    let (nu, nv) = (18, 26);
    m.mat = MAT_FABRIC_SKIN;
    sheet(
        m,
        (nu, nv),
        true,
        false,
        |i, j| {
            let s = (j as f32 / nv as f32).powf(1.15);
            let a = i as f32 / nu as f32 * TAU;
            let g = girth(s);
            let c = spine(s);
            // Broader than deep, flat along the belly.
            let y = a.sin() * if a.sin() < 0.0 { 0.62 } else { 0.8 };
            place([c[0], c[1] + y * g, a.cos() * g * 1.12])
        },
        |i, j, _, _| {
            let a = i as f32 / nu as f32 * TAU;
            let s = j as f32 / nv as f32;
            // Grooves along the throat.
            let groove = if s < 0.45 && i % 2 == 0 { 0.72 } else { 1.0 };
            let k = smoothstep(-0.05, -0.45, a.sin());
            let c = lerp(back, scale(belly, groove), k);
            scale(c, 0.9 + 0.35 * rnd(3, i as u32, j as u32))
        },
    );
    // Wings: a slow beat, the tips trailing it.
    for side in [-1.0f32, 1.0] {
        sheet(
            m,
            (8, 10),
            false,
            side < 0.0,
            |i, j| {
                let (u, w) = (i as f32 / 8.0, j as f32 / 10.0);
                let chord = l * (0.3 * (1.0 - w).powf(0.7) + 0.016);
                let root = spine(0.26);
                let flap = (t - 1.1 * w).sin();
                let reach = l * 0.46 * w;
                place([
                    root[0] + l * 0.05 - l * 0.23 * w.powf(1.5) - chord * u,
                    root[1]
                        + l * (0.16 * flap * w.powf(1.5) + 0.02 * w)
                        + l * 0.012 * (1.0 - w) * (u * PI).sin(),
                    side * (girth(0.26) * 0.85 + reach * (1.0 - 0.1 * flap * flap * w)),
                ])
            },
            |i, j, _, _| {
                let edge = if i == 0 || i == 8 || j == 10 {
                    1.7
                } else {
                    1.0
                };
                scale(back, edge * (0.9 + 0.3 * rnd(5, i as u32, j as u32)))
            },
        );
        // Flukes.
        let end = spine(0.985);
        sheet(
            m,
            (3, 4),
            false,
            side < 0.0,
            |i, j| {
                let (u, w) = (i as f32 / 3.0, j as f32 / 4.0);
                let chord = l * (0.085 * (1.0 - w) + 0.012);
                place([
                    end[0] + l * 0.03 - l * 0.09 * w * w - chord * u,
                    end[1] + l * 0.03 * w * (t - 4.4).sin(),
                    side * l * 0.15 * w,
                ])
            },
            |_, _, _, _| scale(back, 1.3),
        );
        // Lights along its side, and at its wing's edge.
        for k in 0..11 {
            let s = 0.12 + 0.07 * k as f32;
            let c = spine(s);
            let g = girth(s);
            let p = place([c[0], c[1] - 0.06 * g, side * g * 1.125]);
            bead(m, p, l * 0.0042 * (1.2 - s * 0.6), GLOW);
        }
        for k in 1..6 {
            let w = k as f32 / 6.0;
            let flap = (t - 1.1 * w).sin();
            let root = spine(0.26);
            let p = place([
                root[0] + l * 0.05 - l * 0.23 * w.powf(1.5) - l * 0.012,
                root[1] + l * (0.16 * flap * w.powf(1.5) + 0.02 * w) + l * 0.004,
                side * (girth(0.26) * 0.85 + l * 0.46 * w * (1.0 - 0.1 * flap * flap * w)),
            ]);
            bead(m, p, l * 0.003, EMBER);
        }
        // Streamers.
        m.mat = MAT_FABRIC_SKIN;
        let path: Vec<(V3, f32)> = (0..=9)
            .map(|k| {
                let s = k as f32 / 9.0;
                let sway = (t * 1.0 - 4.4 - s * 3.0).sin();
                (
                    place([
                        end[0] - l * 0.5 * s,
                        end[1] + l * 0.05 * sway * (0.3 + s),
                        side * l * (0.012 + 0.03 * s) + l * 0.02 * (t * 0.7 - s * 4.0).cos() * s,
                    ]),
                    l * 0.0035 * (1.0 - 0.85 * s),
                )
            })
            .collect();
        ribbon(m, &path, f.up, |_| scale(back, 2.0));
        ribbon(m, &path, f.right, |_| scale(back, 2.0));
        bead(m, path[9].0, l * 0.005, GLOW);
    }
}

/// A creature's skin: as fabric, matt with a soft sheen at its edges.
const MAT_FABRIC_SKIN: f32 = super::mesh::MAT_FABRIC;

#[cfg(test)]
mod tests {
    use super::super::mesh::VERTEX_STRIDE;
    use super::*;

    fn models() -> Vec<(&'static str, Mesh, i32)> {
        let mut whale = Mesh::default();
        let f = super::super::mesh::Frame {
            pos: [0.0; 3],
            fwd: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            right: [0.0, 0.0, 1.0],
        };
        leviathan(&mut whale, &f, 60.0, 1.0);
        vec![
            ("bell tree", bell_tree(), 2400),
            ("clock tree", clock_tree(), 1700),
            ("plate tree", plate_tree(), 2400),
            ("curl", curl(), 1300),
            ("reeds", reeds(), 800),
            ("crystal", crystal(), 200),
            ("gate", gate(), 3500),
            ("gate film", gate_film(), 40),
            ("monolith", monolith(), 400),
            ("great ring", great_ring(), 5000),
            ("island", island(1, true), 3500),
            ("island far", island(1, false), 900),
            ("spire", spire(1, true), 3200),
            ("spire far", spire(1, false), 500),
            ("fall", fall(), 300),
            ("leviathan", whale, 2200),
        ]
    }

    #[test]
    fn models_are_sound_and_cheap_enough() {
        for (name, m, budget) in models() {
            let tris = m.vertex_count() / 3;
            println!("{name}: {tris} triangles");
            assert!(tris > 0 && tris <= budget, "{name}: {tris} triangles");
            assert!(m.v.iter().all(|v| v.is_finite()), "{name}: not finite");
            for v in m.v.chunks(VERTEX_STRIDE) {
                let n = len([v[3], v[4], v[5]]);
                assert!((n - 1.0).abs() < 0.01, "{name}: a normal {n} long");
            }
        }
    }

    /// Lit surfaces face outwards: seen from outside, most of each closed
    /// model's triangles have normals the way they are wound or away from
    /// its middle.
    #[test]
    fn surfaces_face_outwards() {
        for (name, m, least) in [
            ("spire", spire(2, true), 0.8),
            ("island", island(2, true), 0.8),
            // (A cluster: the inner sides of its outer ones face its middle.)
            ("crystal", crystal(), 0.6),
        ] {
            let mut out = 0.0;
            let mut n = 0.0;
            for v in m.v.chunks(VERTEX_STRIDE) {
                if v[9] != MAT_STONE && v[9] != MAT_CRYSTAL {
                    continue;
                }
                let d = norm([v[0], 0.0, v[2]]);
                if v[4].abs() < 0.5 {
                    n += 1.0;
                    out += f32::from(dot(d, [v[3], v[4], v[5]]) > 0.0);
                }
            }
            assert!(out / n > least, "{name}: {:.2} face outwards", out / n);
        }
    }

    /// The road, and a rider on it, pass through the ring.
    #[test]
    fn the_gate_leaves_the_road_clear() {
        for v in gate().v.chunks(VERTEX_STRIDE) {
            assert!(
                !(v[0].abs() < 5.8 && (0.0..6.0).contains(&v[1])),
                "stone at {:?}",
                &v[..3]
            );
        }
    }
}
