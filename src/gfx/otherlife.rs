//! More of Otherworld (`otherworld.rs`): what the wind and water made
//! beside the road and over it (arches of banded stone hung with threads of
//! light), willows of light, great lilies on the lake, and the jellies that
//! drift through the air. Placed by `wonders.rs`, as they stand clear of the
//! land's own planting. No GL here.

use super::math::*;
use super::mesh::{
    rnd, rough, tinted, Mesh, MAT_CRYSTAL, MAT_JELLY, MAT_LAMP, MAT_LEAF, MAT_MATT, MAT_STONE,
    MAT_VEIL_LEAF,
};
use super::otherworld::{bead, noise3, ribbon, sheet, EMBER, GLOW};
use std::f32::consts::{PI, TAU};

/// An arch's middle line: half its span across the road, and its height
/// (metres).
const ARCH_SPAN: f32 = 14.0;
const ARCH_HIGH: f32 = 14.6;
/// How far an arch reaches from the middle of the road.
pub const ARCH_REACH: f32 = 20.0;

/// An arch the road runs under (metres; the road along z, its middle at the
/// foot): one limb of banded stone, thick at its feet and thin at the crown,
/// a second springing from it, and threads of light hanging from both.
pub fn arch(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    // `t` 0..1 from one foot over to the other.
    let line = |t: f32, second: bool| -> V3 {
        let a = PI * (1.0 - t);
        let wob = |n: u32| noise3([t * 3.1, n as f32 * 7.3, 0.0], seed + n);
        let (wide, high, off) = if second {
            (ARCH_SPAN * 1.13, ARCH_HIGH * 1.22, 4.4 * (t * PI).sin())
        } else {
            (ARCH_SPAN, ARCH_HIGH, 0.0)
        };
        [
            a.cos() * wide,
            a.sin().max(0.0).powf(0.8) * high + 0.9 * wob(1) * (t * PI).sin(),
            off + 1.5 * wob(2) * (t * PI).sin(),
        ]
    };
    let thick = |t: f32, second: bool| {
        let foot = (2.0 * t - 1.0).abs();
        let k = 1.35 + 2.3 * foot * foot * foot;
        if second {
            0.62 * k
        } else {
            k
        }
    };
    let (nu, nv) = (14, 44);
    m.mat = MAT_STONE;
    for second in [false, true] {
        let at = |i: usize, j: usize| -> V3 {
            // The first and last rows go down into the ground.
            let t = ((j as f32 - 1.0) / (nv as f32 - 2.0)).clamp(0.0, 1.0);
            let c = line(t, second);
            let ahead = sub(
                line((t + 0.01).min(1.0), second),
                line((t - 0.01).max(0.0), second),
            );
            let along = norm(ahead);
            let side = [0.0, 0.0, 1.0];
            let up = norm(cross(side, along));
            let side = cross(along, up);
            let b = i as f32 / nu as f32 * TAU;
            let d = add(scale(up, b.sin()), scale(side, b.cos()));
            // Ledges where a hard layer stands out, and lumps.
            let q = add(c, scale(d, 1.6));
            let ledge = 0.07 * (q[1] * 1.05 + noise3(scale(q, 0.3), seed) * 1.4).sin();
            let lump = 0.2 * noise3(scale(q, 0.3), seed + 5);
            let r = thick(t, second) * (1.0 + ledge + lump);
            let mut p = add(c, scale(d, r));
            if j == 0 || j == nv {
                p[1] -= 4.0;
            }
            p
        };
        sheet(&mut m, (nu, nv), true, true, at, |i, j, _, _| {
            [0.86 + 0.24 * rnd(seed, i as u32, j as u32); 3]
        });
    }
    // Threads of light, longest over the verges, none low over the road.
    for k in 0..26u32 {
        let q = |n: u32| rnd(seed + 41, k, n);
        let second = k % 3 == 0;
        let t = 0.2 + 0.6 * q(1);
        let c = line(t, second);
        let from = add(c, [0.0, -0.8 * thick(t, second), (q(2) - 0.5) * 1.2]);
        let low = if from[0].abs() < 6.0 { 8.2 } else { 4.6 };
        let l = ((from[1] - low) * (0.35 + 0.65 * q(3))).max(0.4);
        let w = 0.028;
        m.mat = MAT_LEAF;
        let path = [
            (from, w),
            (add(from, [0.05, -0.5 * l, 0.03]), w),
            (add(from, [0.0, -l, 0.0]), w * 0.6),
        ];
        let vine = |i: usize| lerp([0.03, 0.16, 0.13], [0.16, 0.42, 0.36], i as f32 / 2.0);
        ribbon(&mut m, &path, [1.0, 0.0, 0.0], vine);
        ribbon(&mut m, &path, [0.0, 0.0, 1.0], vine);
        let col = if q(4) < 0.7 { GLOW } else { EMBER };
        bead(&mut m, add(from, [0.0, -l, 0.0]), 0.13 + 0.09 * q(5), col);
        if l > 2.0 {
            bead(&mut m, add(from, [0.05, -0.5 * l, 0.03]), 0.08, col);
        }
    }
    m
}

/// Unit-height willow of light: a pale twisted trunk, boughs arching out of
/// it, and curtains of fine leaf hanging from them nearly to the ground, a
/// light at the end of many. `detail` for close by.
pub fn willow(detail: bool) -> Mesh {
    let mut m = Mesh::default();
    let bark = [0.27, 0.22, 0.3];
    let sides = if detail { 7 } else { 4 };
    // Two stems wound round each other.
    for s in 0..if detail { 2 } else { 1 } {
        let path: Vec<(V3, f32)> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                let a = s as f32 * PI + t * 3.4;
                let r = if detail { 0.022 + 0.016 * t } else { 0.0 };
                (
                    [a.cos() * r, -0.02 + 0.66 * t, a.sin() * r],
                    0.034 * (1.0 - 0.5 * t) + 0.02 * (1.0 - t).powi(6),
                )
            })
            .collect();
        m.sweep(&path, sides, rough(bark, 71 + s));
    }
    let boughs = 9u32;
    for b in 0..boughs {
        let q = |n: u32| rnd(83, b, n);
        let a = b as f32 / boughs as f32 * TAU + 0.5 * q(1);
        let reach = 0.3 + 0.14 * q(2);
        let top = 0.84 + 0.14 * q(3);
        let from = 0.46 + 0.16 * q(4);
        let (sn, cs) = a.sin_cos();
        // Up and over, as a fountain.
        let bough = |t: f32| -> V3 {
            let r = reach * (t * 1.25).min(1.0 + 0.25 * t);
            let y = from + (top - from) * (1.0 - (1.0 - (t * 1.7).min(1.0)).powi(2))
                - 0.13 * (t - 0.55).max(0.0).powi(2) * 4.0;
            [cs * r, y, sn * r]
        };
        let path: Vec<(V3, f32)> = (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                (bough(t), 0.013 * (1.0 - 0.78 * t))
            })
            .collect();
        m.mat = MAT_MATT;
        if detail {
            m.sweep(&path, 4, rough(bark, 90 + b));
        }
        let strands = if detail { 36 } else { 10 };
        for k in 0..strands {
            let q = |n: u32| rnd(97 + b, k, n);
            let t = 0.22 + 0.78 * (k as f32 + q(1)) / strands as f32;
            let off = (q(2) - 0.5) * (0.06 + 0.2 * t);
            let p = add(bough(t), [-sn * off, -0.005, cs * off]);
            // To between knee height and head height over the ground.
            let l = (p[1] - 0.1 - 0.2 * q(3)) * (0.55 + 0.45 * q(4));
            let swing = 0.05 + 0.05 * q(5);
            let w = if detail { 0.0039 } else { 0.0145 };
            let pieces = if detail { 3 } else { 2 };
            let hang: Vec<(V3, f32)> = (0..=pieces)
                .map(|j| {
                    let u = j as f32 / pieces as f32;
                    let out = swing * (1.0 - (1.0 - u) * (1.0 - u));
                    (
                        add(p, [cs * out, -l * u, sn * out]),
                        // Leaves thickest halfway down.
                        w * (0.35 + 1.1 * (u * PI).sin() + 0.12 * u),
                    )
                })
                .collect();
            m.mat = MAT_VEIL_LEAF;
            // Each hangs turned its own way.
            let (s2, c2) = (a + q(6) * PI).sin_cos();
            let shade = 0.75 + 0.5 * q(7);
            ribbon(&mut m, &hang, [-s2, 0.0, c2], |j| {
                let u = j as f32 / pieces as f32;
                tinted(scale(
                    lerp([0.3, 0.15, 0.46], [0.78, 0.5, 0.66], u),
                    shade * (0.8 + 0.3 * u),
                ))
            });
            if k % 3 == 0 {
                let c = if q(8) < 0.72 { GLOW } else { EMBER };
                let r = if detail { 0.0038 } else { 0.0055 };
                bead(&mut m, hang[pieces].0, r + 0.002 * q(9), c);
            }
        }
    }
    m
}

/// A lily pad `r` across (radius) at `c`, turned `turn`: round but for its
/// notch, its rim turned up, its veins alight.
fn pad(m: &mut Mesh, c: V3, r: f32, turn: f32, detail: bool, seed: u32) {
    let n = if detail { 26 } else { 12 };
    let notch = 0.16;
    let ang = |i: usize| turn + notch + (TAU - 2.0 * notch) * i as f32 / n as f32;
    let rows: &[(f32, f32)] = if detail {
        &[
            (0.04, 0.0),
            (0.5, 0.012),
            (0.88, 0.02),
            (0.97, 0.07),
            (1.0, 0.13),
        ]
    } else {
        &[(0.04, 0.0), (0.93, 0.02), (1.0, 0.12)]
    };
    m.mat = MAT_LEAF;
    let top = [0.035, 0.2, 0.19];
    let rim = [0.42, 0.1, 0.26];
    let last = rows.len() - 1;
    sheet(
        m,
        (n, last),
        false,
        true,
        |i, j| {
            let (k, y) = rows[j];
            let a = ang(i);
            let wave = 1.0 + 0.03 * (a * 5.0 + seed as f32).sin();
            add(c, [a.cos() * k * r * wave, y * r, a.sin() * k * r * wave])
        },
        |i, j, _, _| {
            let k = rows[j].0;
            let s = 0.85 + 0.3 * rnd(seed, i as u32, j as u32);
            scale(lerp(top, rim, smoothstep(0.86, 0.98, k)), s)
        },
    );
    // The outside of the rim, rose.
    sheet(
        m,
        (n, 1),
        false,
        false,
        |i, j| {
            let (k, y) = if j == 0 { (0.985, -0.03) } else { (1.0, 0.13) };
            let a = ang(i);
            let wave = 1.0 + 0.03 * (a * 5.0 + seed as f32).sin();
            add(c, [a.cos() * k * r * wave, y * r, a.sin() * k * r * wave])
        },
        |_, j, _, _| scale(rim, 0.6 + 0.5 * j as f32),
    );
    if detail {
        m.mat = MAT_LAMP;
        for k in 0..9 {
            let a = turn + notch + (TAU - 2.0 * notch) * (k as f32 + 0.5) / 9.0;
            let (s, co) = a.sin_cos();
            let p = |t: f32| add(c, [co * r * t, r * (0.012 + 0.014 * t), s * r * t]);
            let path = [
                (p(0.08), 0.012 * r),
                (p(0.5), 0.009 * r),
                (p(0.86), 0.003 * r),
            ];
            ribbon(m, &path, [-s, 0.0, co], |_| scale(GLOW, 0.45));
        }
    }
}

/// A lotus `r` across (radius) at `c`: rings of cupped petals, opening
/// outwards, round a heart of light.
fn lotus(m: &mut Mesh, c: V3, r: f32, detail: bool) {
    let rings: &[(usize, f32, f32)] = if detail {
        // How many petals, how far they lie open (radians from upright),
        // and how long.
        &[(9, 1.2, 1.0), (8, 0.82, 0.95), (6, 0.42, 0.8)]
    } else {
        &[(6, 1.05, 1.0), (4, 0.45, 0.85)]
    };
    m.mat = MAT_LEAF;
    for (n, &(count, open, long)) in rings.iter().enumerate() {
        for k in 0..count {
            let a = (k as f32 + 0.5 * n as f32) / count as f32 * TAU;
            let (s, co) = a.sin_cos();
            let l = r * long;
            let w = l * 0.27 * if detail { 1.0 } else { 1.5 };
            let (nu, nv) = if detail { (2, 4) } else { (2, 2) };
            let at = |i: usize, j: usize| -> V3 {
                let t = j as f32 / nv as f32;
                let x = i as f32 / nu as f32 * 2.0 - 1.0;
                // Curling back up towards its tip, cupped across.
                let lean = open * (1.0 - 0.3 * t);
                let out = l * (0.08 + t * lean.sin());
                let up = l * (t * lean.cos() + 0.1 * x * x * (t * PI).sin());
                let wide = w * x * (t * PI * 0.94 + 0.12).sin().max(0.0).powf(0.7);
                add(c, [co * out - s * wide, up, s * out + co * wide])
            };
            let col = |_: usize, j: usize, _: V3, _: V3| {
                let t = j as f32 / nv as f32;
                tinted(scale(
                    lerp([0.82, 0.72, 0.6], [0.8, 0.3, 0.5], t.powf(0.8)),
                    0.92 + 0.12 * n as f32,
                ))
            };
            sheet(m, (nu, nv), false, true, at, col);
        }
    }
    bead(m, add(c, [0.0, 0.24 * r, 0.0]), 0.15 * r, EMBER);
    if detail {
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            let p = [a.cos() * 0.2 * r, 0.42 * r, a.sin() * 0.2 * r];
            bead(m, add(c, p), 0.035 * r, scale(EMBER, 1.2));
        }
    }
}

/// A raft of lilies about one unit across (radius), afloat at 0: three
/// pads, one flower open among them and, close by, a bud.
pub fn lily(detail: bool) -> Mesh {
    let mut m = Mesh::default();
    for (k, (x, z, r)) in [(0.0, 0.0, 0.62), (0.78, 0.42, 0.33), (-0.3, 0.86, 0.26)]
        .into_iter()
        .enumerate()
    {
        let turn = 2.1 * k as f32 + 0.4;
        pad(&mut m, [x, 0.008, z], r, turn, detail, k as u32 + 1);
    }
    lotus(&mut m, [0.52, 0.03, -0.36], 0.36, detail);
    if detail {
        // The bud, on its stem.
        let (x, z) = (0.2, 0.74);
        m.mat = MAT_MATT;
        m.sweep(
            &[
                ([x, -0.05, z], 0.012),
                ([x + 0.02, 0.2, z], 0.01),
                ([x, 0.36, z + 0.02], 0.012),
            ],
            4,
            |_, _| [0.05, 0.16, 0.13],
        );
        m.mat = MAT_LEAF;
        sheet(
            &mut m,
            (7, 5),
            true,
            false,
            |i, j| {
                let t = j as f32 / 5.0;
                let a = i as f32 / 7.0 * TAU;
                let w = 0.062 * (t * PI).sin().max(0.0).powf(0.75) * (0.6 + 0.75 * t);
                [
                    x + a.cos() * w,
                    0.36 + 0.2 * (1.0 - t),
                    z + 0.02 + a.sin() * w,
                ]
            },
            |_, j, _, _| tinted(lerp([0.8, 0.3, 0.5], [0.3, 0.3, 0.24], j as f32 / 5.0)),
        );
    }
    m
}

/// A jelly of the air, its bell one unit across (radius) with its rim at 0:
/// drawn see-through (`VEIL_FS`), and swimming (`OBJECT_VS`). Its colour
/// carries how far down it each point is (red: the bell 0 to 1, its frills
/// from 1 on), how far round (green), and what it is (blue: 0 bell, 1 its
/// heart, 2 tendrils).
pub fn jelly() -> Mesh {
    let mut m = Mesh {
        mat: MAT_JELLY,
        ..Default::default()
    };
    let (nu, nv) = (24, 9);
    let dome = |k: f32, h: f32| {
        move |i: usize, j: usize| -> V3 {
            let t = j as f32 / nv as f32;
            let a = i as f32 / nu as f32 * TAU;
            let lobes = 1.0 + 0.05 * (a * 8.0).cos() * t.powi(4);
            let r = k * (t * PI * 0.56).sin().powf(0.9) * lobes;
            [
                a.cos() * r,
                h * (1.0 - t.powf(2.2)) + 0.02 * (a * 8.0).cos() * t.powi(4),
                a.sin() * r,
            ]
        }
    };
    let carry = |what: f32| {
        move |i: usize, j: usize, _: V3, _: V3| [j as f32 / nv as f32, i as f32 / nu as f32, what]
    };
    sheet(&mut m, (nu, nv), true, false, dome(1.0, 0.86), carry(0.0));
    let heart = dome(0.42, 0.4);
    sheet(
        &mut m,
        (nu, nv),
        true,
        false,
        |i, j| add(heart(i, j), [0.0, 0.2, 0.0]),
        carry(1.0),
    );
    // Four broad frills from the middle, many fine tendrils from the rim.
    for k in 0..18u32 {
        let q = |n: u32| rnd(211, k, n);
        let frill = k < 4;
        let a = if frill {
            k as f32 / 4.0 * TAU + 0.4
        } else {
            k as f32 / 14.0 * TAU
        };
        let (r, l, w) = if frill {
            (0.2, 2.3 + 0.9 * q(1), 0.13)
        } else {
            (0.95, 1.5 + 2.1 * q(1), 0.022)
        };
        let n = 9;
        let side = [-a.sin(), 0.0, a.cos()];
        let at = |j: usize, e: f32| {
            let t = j as f32 / n as f32;
            let spin = if frill { t * 2.2 } else { 0.0 };
            let side = [
                side[0] * spin.cos() - side[2] * spin.sin(),
                0.0,
                side[0] * spin.sin() + side[2] * spin.cos(),
            ];
            let c = [
                a.cos() * r * (1.0 - 0.35 * t),
                0.05 - l * t,
                a.sin() * r * (1.0 - 0.35 * t),
            ];
            let wide = w
                * (1.0 - 0.8 * t)
                * if frill {
                    1.0 + 0.4 * (t * 19.0).sin()
                } else {
                    1.0
                };
            add(c, scale(side, e * wide))
        };
        for j in 0..n {
            for (jj, e) in [
                (j, -1.0f32),
                (j, 1.0),
                (j + 1, 1.0),
                (j, -1.0),
                (j + 1, 1.0),
                (j + 1, -1.0),
            ] {
                let t = jj as f32 / n as f32;
                m.push(
                    at(jj, e),
                    [a.cos(), 0.0, a.sin()],
                    [1.0 + t, 0.5 + 0.5 * e, 2.0],
                );
            }
        }
    }
    m
}

/// A great crystal beside the road (metres at unit scale: about one tall),
/// clear points round a taller one, for companies of them among the lilies.
pub fn shards() -> Mesh {
    let mut m = Mesh {
        mat: MAT_CRYSTAL,
        ..Default::default()
    };
    for k in 0..6u32 {
        let q = |n: u32| rnd(307, k, n);
        let a = k as f32 / 5.0 * TAU + q(1);
        let first = k == 0;
        let h = if first { 1.0 } else { 0.32 + 0.4 * q(2) };
        let r = h * (0.085 + 0.03 * q(3));
        let lean = if first { 0.05 } else { 0.18 + 0.3 * q(4) };
        let out = if first { 0.0 } else { 0.16 };
        let up = norm([a.cos() * lean, 1.0, a.sin() * lean]);
        let s = norm(cross(up, [0.2, 0.0, 1.0]));
        let o = cross(s, up);
        let foot = [a.cos() * out, -0.25, a.sin() * out];
        let at = |y: f32, k: f32, i: usize| {
            let b = (i % 6) as f32 / 6.0 * TAU;
            let r = r * k * (0.85 + 0.3 * rnd(307 + i as u32 % 6, 1, 1));
            add(
                add(foot, scale(up, y)),
                add(scale(s, b.cos() * r), scale(o, b.sin() * r)),
            )
        };
        let tip = add(foot, scale(up, h + 0.25));
        let y = 0.25 + h * 0.78;
        let (low, high) = ([0.2, 0.03, 0.3], [0.05, 0.3, 0.36]);
        for i in 0..6 {
            let (a0, b0) = (at(0.0, 1.0, i), at(0.0, 1.0, i + 1));
            let (a1, b1) = (at(y, 0.9, i), at(y, 0.9, i + 1));
            let shade = 0.8 + 0.4 * q(10 + i as u32);
            let n = norm(cross(sub(a1, a0), sub(b0, a0)));
            let (c0, c1) = (scale(low, shade), scale(lerp(low, high, 0.7), shade));
            for (p, c) in [(a0, c0), (b0, c0), (b1, c1), (a0, c0), (b1, c1), (a1, c1)] {
                m.push(p, n, c);
            }
            let n = norm(cross(sub(tip, a1), sub(b1, a1)));
            for (p, c) in [(a1, c1), (b1, c1), (tip, scale(high, 1.15 * shade))] {
                m.push(p, n, c);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::super::mesh::VERTEX_STRIDE;
    use super::*;

    #[test]
    fn models_are_sound_and_cheap_enough() {
        for (name, m, budget) in [
            ("arch", arch(1), 3600),
            ("willow", willow(true), 4000),
            ("willow far", willow(false), 900),
            ("lily", lily(true), 1500),
            ("lily far", lily(false), 320),
            ("jelly", jelly(), 1400),
            ("shards", shards(), 120),
        ] {
            let tris = m.vertex_count() / 3;
            println!("{name}: {tris} triangles");
            assert!(tris > 0 && tris <= budget, "{name}: {tris} triangles");
            for v in m.v.chunks(VERTEX_STRIDE) {
                assert!(v.iter().all(|x| x.is_finite()), "{name}: not finite");
                let n = len([v[3], v[4], v[5]]);
                assert!((n - 1.0).abs() < 0.01, "{name}: a normal {n} long");
            }
        }
    }

    /// The road, and a rider on it, pass under every arch, its threads of
    /// light too.
    #[test]
    fn the_arches_leave_the_road_clear() {
        for seed in 1..=super::super::wonders::SHAPES as u32 {
            for v in arch(seed).v.chunks(VERTEX_STRIDE) {
                assert!(
                    !(v[0].abs() < 6.2 && (-0.5..7.0).contains(&v[1])),
                    "{seed}: stone at {:?}",
                    &v[..3]
                );
                assert!(v[0].abs() < ARCH_REACH, "{seed}: reaches {:?}", &v[..3]);
            }
        }
    }
}
