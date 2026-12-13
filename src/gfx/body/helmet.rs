// The helmet, made directly as a mesh rather than sculpted (the sculpted
// surface can't hold a vent's crisp edge): a shell fitted to the rider's
// own skull, its liner a few millimetres off the scalp and its outside
// 2.5 to 3 cm further out, cut by long vents with ribs between them; its
// rim low over the brow, arched over each ear and down over the back of
// the head. Its straps are flat webbing lying on the skin, meeting under
// each ear and running under the jaw to the buckle, and a cradle holds
// the back of the head.
//
// Everything here is in the head's terms (`Face::local`: forward, up and
// right of `Joints::head`, at the size the head was drawn for) until it
// is placed.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// The shell's middle, from which it is measured round the head.
const C: V3 = [-0.006, -0.005, 0.0];
/// The liner's gap off the scalp, and the shell's thickness (a little
/// more over the crown).
const GAP: f32 = 0.005;
const THICK: f32 = 0.023;
const CROWN: f32 = 0.002;
/// How far above the rim the dark lower band reaches.
const BAND: f32 = 0.011;

/// The rim's height by how far round the head it is (0 ahead, π behind):
/// just over the brow at the front, down to the temples, arched over the
/// ear, then down over the back of the skull.
const RIM: [(f32, f32); 8] = [
    (0.0, 0.033),
    (0.8, 0.03),
    (1.35, 0.024),
    (1.57, 0.03),
    (1.9, 0.027),
    (2.15, 0.008),
    (2.5, -0.01),
    (PI, -0.018),
];

/// Vents on each side of the solid middle ridge, in the shell's own
/// terms: across it (0 the middle, 1 the rim at the side) and along it
/// (0 the brow, 1 the back). Three rows, each in two or three, as a road
/// helmet has them: ports over the brow, long vents over the crown,
/// exhausts at the back.
const VENTS: [(f32, f32, f32, f32); 8] = [
    (0.09, 0.22, 0.1, 0.33),
    (0.09, 0.22, 0.39, 0.63),
    (0.09, 0.22, 0.69, 0.9),
    (0.29, 0.42, 0.09, 0.32),
    (0.29, 0.42, 0.38, 0.61),
    (0.29, 0.42, 0.67, 0.87),
    (0.5, 0.62, 0.13, 0.4),
    (0.5, 0.62, 0.47, 0.78),
];

/// How far back the vents' ends sweep towards the sides (in the shell's
/// terms along it, at the rim).
const SWEEP: f32 = 0.25;

/// Grid lines of the shell across and along it, besides the vents' edges.
const ACROSS: usize = 36;
const ALONG: usize = 48;

/// A direction from `C`: `th` round from straight ahead over the top to
/// behind (in the plane down the middle of the head), `ph` towards the
/// right.
fn dir(th: f32, ph: f32) -> V3 {
    [ph.cos() * th.cos(), ph.cos() * th.sin(), ph.sin()]
}

/// The angles of `q` as seen from `C` (`th` from -π/2, straight down, to
/// 3π/2, so the back of the head is not split).
fn angles(q: V3) -> (f32, f32) {
    let d = sub(q, C);
    let mut th = d[1].atan2(d[0]);
    if th < -FRAC_PI_2 {
        th += 2.0 * PI;
    }
    (th, (d[2] / len(d).max(1e-9)).clamp(-1.0, 1.0).asin())
}

/// The rim's height above the middle of the head where `q` is.
fn rim(q: V3) -> f32 {
    let psi = q[2].abs().atan2(q[0]);
    let n = RIM.len();
    let i = (1..n).find(|&i| RIM[i].0 >= psi).unwrap_or(n - 1);
    let (x0, y0) = RIM[i - 1];
    let (x1, y1) = RIM[i];
    // A smooth curve through the knots (Hermite, slopes from the
    // neighbours; level at the front and back).
    let slope = |k: usize| {
        if k == 0 || k == n - 1 {
            0.0
        } else {
            (RIM[k + 1].1 - RIM[k - 1].1) / (RIM[k + 1].0 - RIM[k - 1].0)
        }
    };
    let h = x1 - x0;
    let t = ((psi - x0) / h).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * h * slope(i - 1)
        + (-2.0 * t3 + 3.0 * t2) * y1
        + (t3 - t2) * h * slope(i)
}

/// How far `q` is above the rim.
fn above(q: V3) -> f32 {
    q[1] - rim(q)
}

/// Where the ray from `o` along `d` meets the triangle `t`.
fn ray_hit(o: V3, d: V3, t: &[V3; 3]) -> Option<f32> {
    ray_at(o, d, t).map(|x| x.0)
}

/// Where the ray from `o` along `d` meets the triangle `t`: how far, and
/// where on the triangle (towards its second and third corners).
fn ray_at(o: V3, d: V3, t: &[V3; 3]) -> Option<(f32, f32, f32)> {
    let e1 = sub(t[1], t[0]);
    let e2 = sub(t[2], t[0]);
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = sub(o, t[0]);
    let u = dot(s, p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(d, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, q) * inv;
    (t > 0.0).then_some((t, u, v))
}

/// Bones and their weights.
type Bind = ([f32; 4], [f32; 4]);

/// The bones of the body's skin at a point of its triangle `t` (`u`, `v`
/// towards its second and third corners): its corners' bones, blended.
fn skin_bind(body: &[Vert], t: [u32; 3], u: f32, v: f32) -> Bind {
    let mut bw: Vec<(f32, f32)> = Vec::new();
    for (k, f) in [(0, 1.0 - u - v), (1, u), (2, v)] {
        let c = &body[t[k] as usize];
        for i in 0..4 {
            let w = c.weights[i] * f;
            if w <= 0.0 {
                continue;
            }
            match bw.iter_mut().find(|x| x.0 == c.bones[i]) {
                Some(x) => x.1 += w,
                None => bw.push((c.bones[i], w)),
            }
        }
    }
    bw.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.total_cmp(&y.0)));
    bw.truncate(4);
    let sum: f32 = bw.iter().map(|x| x.1).sum();
    let mut bind = ([0.0; 4], [0.0; 4]);
    for (i, (b, w)) in bw.into_iter().enumerate() {
        bind.0[i] = b;
        bind.1[i] = w / sum;
    }
    bind
}

/// Following the head alone.
const ON_HEAD: Bind = ([HEAD as f32, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);

/// A radius for each direction from `C`, on a grid of angles.
#[derive(Clone)]
struct Table {
    r: Vec<f32>,
}

const STEP: f32 = 0.02;
const TH0: f32 = -0.6;
const PH0: f32 = -1.45;
const NT: usize = 231;
const NP: usize = 146;

impl Table {
    fn angles(i: usize, k: usize) -> (f32, f32) {
        (TH0 + i as f32 * STEP, PH0 + k as f32 * STEP)
    }

    /// The skull's distance from `C` in each direction: the farthest of
    /// `tris` along it, the holes filled in from round them.
    fn skull(tris: &[[V3; 3]]) -> Table {
        let mut r = vec![f32::NAN; NT * NP];
        for t in tris {
            let a = t.map(angles);
            let (lo_t, hi_t) = a
                .iter()
                .fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x.0), m.1.max(x.0)));
            let (lo_p, hi_p) = a
                .iter()
                .fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x.1), m.1.max(x.1)));
            if hi_t - lo_t > 1.5 {
                continue;
            }
            let span = |lo: f32, hi: f32, o: f32, n: usize| {
                let a = (((lo - o) / STEP).floor() as i64 - 1).clamp(0, n as i64 - 1) as usize;
                let b = (((hi - o) / STEP).ceil() as i64 + 1).clamp(0, n as i64 - 1) as usize;
                a..=b
            };
            for i in span(lo_t, hi_t, TH0, NT) {
                for k in span(lo_p, hi_p, PH0, NP) {
                    let (th, ph) = Table::angles(i, k);
                    if let Some(d) = ray_hit(C, dir(th, ph), t) {
                        let x = &mut r[i * NP + k];
                        if x.is_nan() || d > *x {
                            *x = d;
                        }
                    }
                }
            }
        }
        // Fill the holes (round the ears, which are left out, and under
        // the head) from their edges inwards.
        loop {
            let holes: Vec<usize> = (0..r.len()).filter(|&x| r[x].is_nan()).collect();
            if holes.is_empty() {
                break;
            }
            let mut next = r.clone();
            for &x in &holes {
                let (i, k) = (x / NP, x % NP);
                let mut sum = 0.0;
                let mut n = 0;
                for (di, dk) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i64 + di, k as i64 + dk);
                    if a < 0 || b < 0 || a >= NT as i64 || b >= NP as i64 {
                        continue;
                    }
                    let v = r[a as usize * NP + b as usize];
                    if !v.is_nan() {
                        sum += v;
                        n += 1;
                    }
                }
                if n > 0 {
                    next[x] = sum / n as f32;
                }
            }
            if next.iter().filter(|v| v.is_nan()).count() == holes.len() {
                // Nothing to fill from at all.
                next.iter_mut()
                    .filter(|v| v.is_nan())
                    .for_each(|v| *v = 0.1);
            }
            r = next;
        }
        Table { r }
    }

    /// Smoothed `passes` times, each cell towards its neighbours.
    fn smoothed(&self, passes: usize) -> Table {
        let mut r = self.r.clone();
        for _ in 0..passes {
            let at = |i: i64, k: i64| {
                r[i.clamp(0, NT as i64 - 1) as usize * NP + k.clamp(0, NP as i64 - 1) as usize]
            };
            let next: Vec<f32> = (0..NT * NP)
                .map(|x| {
                    let (i, k) = ((x / NP) as i64, (x % NP) as i64);
                    0.5 * at(i, k)
                        + 0.125 * (at(i - 1, k) + at(i + 1, k) + at(i, k - 1) + at(i, k + 1))
                })
                .collect();
            r = next;
        }
        Table { r }
    }

    fn at(&self, th: f32, ph: f32) -> f32 {
        let x = ((th - TH0) / STEP).clamp(0.0, (NT - 1) as f32 - 1e-3);
        let y = ((ph - PH0) / STEP).clamp(0.0, (NP - 1) as f32 - 1e-3);
        let (i, k) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - k as f32);
        let r = |i: usize, k: usize| self.r[i * NP + k];
        let a = r(i, k) + (r(i, k + 1) - r(i, k)) * fy;
        let b = r(i + 1, k) + (r(i + 1, k + 1) - r(i + 1, k)) * fy;
        a + (b - a) * fx
    }
}

/// The shell: its outside and its liner, each a radius in every direction.
struct Shell {
    outer: Table,
    inner: Table,
}

impl Shell {
    fn new(tris: &[[V3; 3]]) -> Shell {
        let skull = Table::skull(tris);
        let inner = skull.smoothed(3);
        let round = skull.smoothed(24);
        let mut outer = round.clone();
        let mut liner = inner.clone();
        for i in 0..NT {
            for k in 0..NP {
                let x = i * NP + k;
                let (th, ph) = Table::angles(i, k);
                let d = dir(th, ph);
                // Thicker over the crown; drawn out a little at the back,
                // and a lip over the brow.
                // Thinner towards the rim, so the shell tucks in round
                // the temples rather than flaring out there.
                let low = smoothstep(-0.005, 0.045, above(add(C, scale(d, skull.r[x]))));
                let thick = THICK * (0.62 + 0.38 * low)
                    + CROWN * d[1].max(0.0)
                    + 0.006 * smoothstep(2.5, 3.3, th)
                    + 0.003 * (1.0 - smoothstep(0.15, 0.6, th));
                outer.r[x] = (round.r[x] + GAP + thick).max(skull.r[x] + GAP + 0.016);
                liner.r[x] = (inner.r[x] + GAP).max(skull.r[x] + 0.6 * GAP);
            }
        }
        Shell {
            outer,
            inner: liner,
        }
    }

    fn point(t: &Table, th: f32, ph: f32) -> V3 {
        add(C, scale(dir(th, ph), t.at(th, ph)))
    }

    /// The surface's normal at `th`, `ph`, facing away from `C`.
    fn normal(t: &Table, th: f32, ph: f32) -> V3 {
        let e = 0.004;
        let a = sub(Shell::point(t, th + e, ph), Shell::point(t, th - e, ph));
        let b = sub(Shell::point(t, th, ph + e), Shell::point(t, th, ph - e));
        let n = norm(cross(a, b));
        if dot(n, dir(th, ph)) < 0.0 {
            scale(n, -1.0)
        } else {
            n
        }
    }

    /// Along the line `ph` across, where the outside rises above the rim
    /// and where it comes back down (the longest stretch above it).
    fn span(&self, ph: f32) -> Option<(f32, f32)> {
        let up = |th: f32| above(Shell::point(&self.outer, th, ph)) > 0.0;
        const N: usize = 450;
        let (lo, hi) = (-0.55f32, 3.95f32);
        let at = |i: usize| lo + (hi - lo) * i as f32 / N as f32;
        let mut best: Option<(usize, usize)> = None;
        let mut start = None;
        for i in 0..=N {
            match (up(at(i)), start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    if best.is_none_or(|b| i - s > b.1 - b.0) {
                        best = Some((s, i));
                    }
                    start = None;
                }
                _ => {}
            }
        }
        let (s, e) = best?;
        let edge = |mut a: f32, mut b: f32| {
            // `a` below the rim, `b` above it.
            for _ in 0..24 {
                let m = 0.5 * (a + b);
                if up(m) {
                    b = m;
                } else {
                    a = m;
                }
            }
            0.5 * (a + b)
        };
        Some((edge(at(s.saturating_sub(1)), at(s)), edge(at(e), at(e - 1))))
    }
}

/// Lines from 0 to 1 (or -1 to 1), `n` evenly, and through each of
/// `edges`: the even ones too near an edge are left out.
fn grid_lines(lo: f32, hi: f32, n: usize, edges: &[f32]) -> Vec<f32> {
    let gap = (hi - lo) / n as f32;
    let mut out: Vec<f32> = (0..=n)
        .map(|i| lo + gap * i as f32)
        .filter(|x| edges.iter().all(|e| (x - e).abs() > 0.35 * gap))
        .collect();
    out.extend_from_slice(edges);
    out.sort_by(f32::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    out
}

/// The helmet, its straps and cradle, round the head of `j`, fitted to
/// the skull of the body `body` (its vertices and triangles, as it sits).
pub(super) fn helmet(j: &Joints, body: &[Vert], tris: &[u32]) -> (Vec<Vert>, Vec<u32>) {
    let [hf, hu, hr] = j.head_axes;
    let place = |q: V3| {
        let q = scale(q, HEAD_SCALE);
        add(
            j.head,
            add(scale(hf, q[0]), add(scale(hu, q[1]), scale(hr, q[2]))),
        )
    };
    let turn = |n: V3| norm(add(scale(hf, n[0]), add(scale(hu, n[1]), scale(hr, n[2]))));
    let local: Vec<V3> = body.iter().map(|v| Face::local(j, v.p)).collect();
    let in_head = |q: V3, low: f32| q[1] > low && q[0].abs() < 0.15 && q[2].abs() < 0.12;
    let ear = |q: V3| q[2].abs() > 0.073 && q[1] < 0.03 && q[0] > -0.06 && q[0] < 0.03;
    let mut skull: Vec<[V3; 3]> = Vec::new();
    let mut face: Vec<([V3; 3], [u32; 3])> = Vec::new();
    for t in tris.chunks(3) {
        let q = [0, 1, 2].map(|k| local[t[k] as usize]);
        if q.iter().all(|&q| in_head(q, -0.07)) && !q.iter().any(|&q| ear(q)) {
            skull.push(q);
        }
        if q.iter().all(|&q| in_head(q, -0.17)) {
            face.push((q, [t[0], t[1], t[2]]));
        }
    }

    let mut verts: Vec<Vert> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let bound = |q: V3, n: V3, paint: Paint, ao: f32, (bones, weights): Bind| {
        let p = place(q);
        Vert {
            p,
            q: p,
            n: turn(n),
            ao,
            bones,
            weights,
            paint,
        }
    };
    let vert = |q: V3, n: V3, paint: Paint, ao: f32| bound(q, n, paint, ao, ON_HEAD);

    // --- the shell ------------------------------------------------------
    let shell = Shell::new(&skull);
    // How far to each side the shell reaches (where the rim over the ear
    // closes): the line across furthest out still rising above the rim.
    let reach = {
        let ok = |ph: f32| shell.span(ph).is_some_and(|(a, b)| b - a > 0.002);
        let mut lo = 0.0f32;
        while ok(lo + 0.02) && lo < 1.4 {
            lo += 0.02;
        }
        let mut hi = lo + 0.02;
        for _ in 0..20 {
            let m = 0.5 * (lo + hi);
            if ok(m) {
                lo = m;
            } else {
                hi = m;
            }
        }
        lo
    };
    let mut t_edges: Vec<f32> = Vec::new();
    let mut s_edges: Vec<f32> = Vec::new();
    for &(t0, t1, s0, s1) in &VENTS {
        t_edges.extend([t0, t1, -t0, -t1]);
        s_edges.extend([s0, s1]);
    }
    let across = grid_lines(-1.0, 1.0, ACROSS, &t_edges);
    let along = grid_lines(0.0, 1.0, ALONG, &s_edges);
    let (ni, nk) = (across.len(), along.len());
    let spans: Vec<(f32, f32)> = across
        .iter()
        .map(|&t| {
            shell
                .span(t * reach)
                .unwrap_or_else(|| shell.span(t.signum() * reach).unwrap_or((1.5, 1.5)))
        })
        .collect();
    // Swept back towards the sides, so the vents' ends slant as the
    // shell's ribs run back from the brow.
    let angles_at = |i: usize, k: usize| {
        let (a, b) = spans[i];
        let s = along[k] + SWEEP * across[i].abs() * (PI * along[k]).sin();
        (a + (b - a) * s, across[i] * reach)
    };
    let vented = |t: f32, s: f32| {
        VENTS
            .iter()
            .any(|&(t0, t1, s0, s1)| (t0..t1).contains(&t.abs()) && (s0..s1).contains(&s))
    };
    let solid = |i: usize, k: usize| {
        let t = 0.5 * (across[i] + across[i + 1]);
        let s = 0.5 * (along[k] + along[k + 1]);
        !vented(t, s)
    };
    let outer_paint = |q: V3| {
        if above(q) < BAND {
            Paint::Dial
        } else {
            Paint::Helmet
        }
    };

    // The outside and the liner, each a grid of points.
    let base_out = verts.len() as u32;
    for i in 0..ni {
        for k in 0..nk {
            let (th, ph) = angles_at(i, k);
            let q = Shell::point(&shell.outer, th, ph);
            verts.push(vert(
                q,
                Shell::normal(&shell.outer, th, ph),
                outer_paint(q),
                1.0,
            ));
        }
    }
    let base_in = verts.len() as u32;
    for i in 0..ni {
        for k in 0..nk {
            let (th, ph) = angles_at(i, k);
            let q = Shell::point(&shell.inner, th, ph);
            let n = scale(Shell::normal(&shell.inner, th, ph), -1.0);
            verts.push(vert(q, n, Paint::Vent, 0.55));
        }
    }
    let g = |i: usize, k: usize| (i * nk + k) as u32;
    let mut outside: Vec<[u32; 3]> = Vec::new();
    for i in 0..ni - 1 {
        for k in 0..nk - 1 {
            if !solid(i, k) {
                continue;
            }
            let quad = [g(i, k), g(i + 1, k), g(i + 1, k + 1), g(i, k + 1)];
            for (base, out) in [(base_out, 1.0f32), (base_in, -1.0)] {
                for t in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                    let t = t.map(|x| x + base);
                    let p = t.map(|x| verts[x as usize].p);
                    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                    if len(n) < 1e-12 {
                        continue;
                    }
                    let away = scale(sub(p[0], place(C)), out);
                    let t = if dot(n, away) < 0.0 {
                        [t[0], t[2], t[1]]
                    } else {
                        t
                    };
                    if out > 0.0 {
                        outside.push(t);
                    } else {
                        idx.extend(t);
                    }
                }
            }
        }
    }
    // The outside's paint cut crisply along the lower band's edge.
    {
        let paint_at = |_: &Vert, p: V3| outer_paint(Face::local(j, p));
        for t in outside {
            split(&paint_at, &mut verts, t, 0, &mut idx);
        }
    }
    // Walls round each vent and along the rim, from the outside in to
    // the liner, facing away from the shell beside them.
    let wall = |verts: &mut Vec<Vert>,
                idx: &mut Vec<u32>,
                a: (usize, usize),
                b: (usize, usize),
                centre: V3| {
        let (ta, pa) = angles_at(a.0, a.1);
        let (tb, pb) = angles_at(b.0, b.1);
        let o = [
            Shell::point(&shell.outer, ta, pa),
            Shell::point(&shell.outer, tb, pb),
        ];
        let n = [
            Shell::point(&shell.inner, ta, pa),
            Shell::point(&shell.inner, tb, pb),
        ];
        if len(sub(o[1], o[0])) < 1e-5 {
            return;
        }
        let mut nrm = norm(cross(sub(o[1], o[0]), sub(n[0], o[0])));
        let mid = scale(add(o[0], o[1]), 0.5);
        if dot(nrm, sub(mid, centre)) < 0.0 {
            nrm = scale(nrm, -1.0);
        }
        let b0 = verts.len() as u32;
        for q in [o[0], o[1], n[1], n[0]] {
            verts.push(vert(q, nrm, Paint::Liner, 0.8));
        }
        let p = [b0, b0 + 1, b0 + 2].map(|x| verts[x as usize].p);
        let face = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(face, turn(nrm)) >= 0.0 {
            idx.extend([b0, b0 + 1, b0 + 2, b0, b0 + 2, b0 + 3]);
        } else {
            idx.extend([b0, b0 + 2, b0 + 1, b0, b0 + 3, b0 + 2]);
        }
    };
    for i in 0..ni - 1 {
        for k in 0..nk - 1 {
            if !solid(i, k) {
                continue;
            }
            let (tc, pc) = {
                let (a, b) = angles_at(i, k);
                let (c, d) = angles_at(i + 1, k + 1);
                (0.5 * (a + c), 0.5 * (b + d))
            };
            let centre = Shell::point(&shell.outer, tc, pc);
            // Towards the brow, the back, and each side.
            if k == 0 || !solid(i, k - 1) {
                wall(&mut verts, &mut idx, (i, k), (i + 1, k), centre);
            }
            if k == nk - 2 || !solid(i, k + 1) {
                wall(&mut verts, &mut idx, (i, k + 1), (i + 1, k + 1), centre);
            }
            if i > 0 && !solid(i - 1, k) {
                wall(&mut verts, &mut idx, (i, k), (i, k + 1), centre);
            }
            if i < ni - 2 && !solid(i + 1, k) {
                wall(&mut verts, &mut idx, (i + 1, k), (i + 1, k + 1), centre);
            }
        }
    }

    // --- straps and cradle ------------------------------------------------
    // Laid on the skin: each point of a path is pushed out from inside
    // the head to where it leaves the skin, and bound to the skin's own
    // bones there, so it stays on the jaw and neck as they move.
    let from = [0.0, -0.03, 0.0];
    let onto = |q: V3, lift: f32| -> (V3, V3, Bind) {
        // (Of the skin the ray crosses, the nearest to `q`: not the mouth
        // or throat inside, nor the shoulders beyond.)
        let d = norm(sub(q, from));
        let reach = len(sub(q, from));
        let hit = face
            .iter()
            .filter_map(|(t, i)| ray_at(from, d, t).map(|h| (h, *i)))
            .min_by(|a, b| (a.0 .0 - reach).abs().total_cmp(&(b.0 .0 - reach).abs()));
        match hit {
            Some(((t, u, v), i)) => (add(from, scale(d, t + lift)), d, skin_bind(body, i, u, v)),
            None => (q, d, ON_HEAD),
        }
    };
    // A smooth path through `knots`, every few millimetres, on the skin.
    let path = |knots: &[V3], lift: f32| -> Vec<(V3, V3, Bind)> {
        let n = knots.len();
        let k = |i: i64| knots[i.clamp(0, n as i64 - 1) as usize];
        let mut pts = Vec::new();
        for i in 0..n - 1 {
            let (p0, p1, p2, p3) = (
                k(i as i64 - 1),
                k(i as i64),
                k(i as i64 + 1),
                k(i as i64 + 2),
            );
            let steps = (len(sub(p2, p1)) / 0.004).ceil().max(1.0) as usize;
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                let (t2, t3) = (t * t, t * t * t);
                let c = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                        + (3.0 * b - a - 3.0 * c + d) * t3)
                };
                pts.push([0, 1, 2].map(|x| c(p0[x], p1[x], p2[x], p3[x])));
            }
        }
        pts.push(knots[n - 1]);
        let mut on: Vec<(V3, V3, Bind)> = pts.iter().map(|&q| onto(q, lift)).collect();
        // Smoothed along, over the skin's facets.
        for _ in 0..3 {
            let prev = on.clone();
            for i in 1..on.len() - 1 {
                on[i].0 = scale(
                    add(add(prev[i - 1].0, prev[i + 1].0), scale(prev[i].0, 2.0)),
                    0.25,
                );
            }
        }
        on
    };
    // A flat strap `width` wide along `path`, facing out from the skin.
    let ribbon = |verts: &mut Vec<Vert>,
                  idx: &mut Vec<u32>,
                  path: &[(V3, V3, Bind)],
                  width: f32,
                  paint: Paint| {
        const T: f32 = 0.0014;
        let n = path.len();
        for face in [1.0f32, -1.0] {
            let b0 = verts.len() as u32;
            for i in 0..n {
                let (p, out, bind) = path[i];
                let a = path[i.saturating_sub(1)].0;
                let b = path[(i + 1).min(n - 1)].0;
                let along = norm(sub(b, a));
                let side = norm(cross(along, out));
                let up = norm(cross(side, along));
                let up = if dot(up, out) < 0.0 {
                    scale(up, -1.0)
                } else {
                    up
                };
                let c = add(p, scale(up, if face > 0.0 { T } else { 0.0 }));
                for s in [-0.5f32, 0.5] {
                    verts.push(bound(
                        add(c, scale(side, s * width)),
                        scale(up, face),
                        paint,
                        0.9,
                        bind,
                    ));
                }
            }
            for i in 0..n as u32 - 1 {
                let [a, b, c, d] = [b0 + 2 * i, b0 + 2 * i + 1, b0 + 2 * i + 3, b0 + 2 * i + 2];
                let p = [a, b, c].map(|x| verts[x as usize].p);
                let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                if dot(f, verts[a as usize].n) >= 0.0 {
                    idx.extend([a, b, c, a, c, d]);
                } else {
                    idx.extend([a, c, b, a, d, c]);
                }
            }
        }
    };
    // A small block (the strap divider, the buckle, the cradle's dial).
    let block = |verts: &mut Vec<Vert>,
                 idx: &mut Vec<u32>,
                 c: V3,
                 axes: [V3; 3],
                 half: V3,
                 paint: Paint,
                 bind: Bind| {
        for a in 0..3 {
            for s in [1.0f32, -1.0] {
                let n = scale(axes[a], s);
                let (u, v) = (axes[(a + 1) % 3], axes[(a + 2) % 3]);
                let (hu, hv) = (half[(a + 1) % 3], half[(a + 2) % 3]);
                let centre = add(c, scale(n, half[a]));
                let b0 = verts.len() as u32;
                for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let q = add(centre, add(scale(u, x * hu), scale(v, y * hv)));
                    verts.push(bound(q, n, paint, 0.85, bind));
                }
                let p = [b0, b0 + 1, b0 + 2].map(|x| verts[x as usize].p);
                let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                if dot(f, turn(n)) >= 0.0 {
                    idx.extend([b0, b0 + 1, b0 + 2, b0, b0 + 2, b0 + 3]);
                } else {
                    idx.extend([b0, b0 + 2, b0 + 1, b0, b0 + 3, b0 + 2]);
                }
            }
        }
    };
    const WEB: f32 = 0.013;
    // (Off the skin by more than its skinning drifts as the head turns.)
    const LIFT: f32 = 0.003;
    let buckle = [0.05, -0.122, 0.0];
    for s in [1.0f32, -1.0] {
        let m = |q: V3| [q[0], q[1], s * q[2]];
        let meet = m([-0.004, -0.066, 0.07]);
        // In front of the ear and behind it, from under the shell...
        let front = path(
            &[
                m([0.02, 0.034, 0.08]),
                m([0.014, -0.005, 0.08]),
                m([0.006, -0.042, 0.076]),
                meet,
            ],
            LIFT,
        );
        let back = path(
            &[
                m([-0.062, 0.022, 0.074]),
                m([-0.054, -0.012, 0.074]),
                m([-0.034, -0.05, 0.073]),
                meet,
            ],
            LIFT,
        );
        // ...meeting below it, then under the jaw to the buckle.
        let chin = path(
            &[
                meet,
                m([0.018, -0.096, 0.056]),
                m([0.038, -0.114, 0.03]),
                m([buckle[0], buckle[1], 0.008]),
            ],
            LIFT,
        );
        ribbon(&mut verts, &mut idx, &front, WEB, Paint::Strap);
        ribbon(&mut verts, &mut idx, &back, WEB, Paint::Strap);
        ribbon(&mut verts, &mut idx, &chin, WEB, Paint::Strap);
        // The divider where they meet.
        let (p, out, bind) = onto(meet, 0.004);
        let along = norm(sub(chin[chin.len().min(4) - 1].0, chin[0].0));
        let side = norm(cross(along, out));
        block(
            &mut verts,
            &mut idx,
            p,
            [out, along, side],
            [0.0025, 0.011, 0.0095],
            Paint::Buckle,
            bind,
        );
    }
    // The buckle under the chin.
    {
        let (p, out, bind) = onto(buckle, 0.004);
        let across = [0.0, 0.0, 1.0];
        let along = norm(cross(across, out));
        block(
            &mut verts,
            &mut idx,
            p,
            [out, along, across],
            [0.003, 0.009, 0.013],
            Paint::Buckle,
            bind,
        );
    }
    // The cradle round the back of the head, under the shell, and its dial.
    let cradle = path(
        &[
            [-0.05, 0.012, 0.072],
            [-0.076, -0.022, 0.058],
            [-0.093, -0.041, 0.03],
            [-0.098, -0.046, 0.0],
            [-0.093, -0.041, -0.03],
            [-0.076, -0.022, -0.058],
            [-0.05, 0.012, -0.072],
        ],
        0.003,
    );
    ribbon(&mut verts, &mut idx, &cradle, 0.011, Paint::Strap);
    {
        let (p, out, bind) = onto([-0.098, -0.046, 0.0], 0.008);
        let across = [0.0, 0.0, 1.0];
        let up = norm(cross(out, across));
        block(
            &mut verts,
            &mut idx,
            p,
            [out, up, across],
            [0.006, 0.01, 0.016],
            Paint::Dial,
            bind,
        );
    }
    (verts, idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helmet_sits_on_the_head_not_in_it() {
        let rest = joints(&rest_pose());
        let sculpt = sculpt(&rest);
        let (body, tris) = human_mesh(&rest, &sculpt);
        let (verts, idx) = helmet(&rest, &body, &tris);
        assert_eq!(idx.len() % 3, 0);
        assert!(idx.iter().all(|&i| (i as usize) < verts.len()));
        // The skull as the helmet was fitted to it.
        let local: Vec<V3> = body.iter().map(|v| Face::local(&rest, v.p)).collect();
        let skull: Vec<[V3; 3]> = tris
            .chunks(3)
            .map(|t| [0, 1, 2].map(|k| local[t[k] as usize]))
            .filter(|q| {
                q.iter().all(|q| {
                    q[1] > -0.07
                        && q[0].abs() < 0.15
                        && q[2].abs() < 0.12
                        && !(q[2].abs() > 0.073 && q[1] < 0.03 && q[0] > -0.06 && q[0] < 0.03)
                })
            })
            .collect();
        let table = Table::skull(&skull);
        let mut shell = 0;
        for v in &verts {
            if !matches!(
                v.paint,
                Paint::Helmet | Paint::Dial | Paint::Liner | Paint::Vent
            ) {
                continue;
            }
            let q = Face::local(&rest, v.p);
            // (Not the cradle's dial, under the rim at the back.)
            if above(q) < -0.003 {
                continue;
            }
            let (th, ph) = angles(q);
            let clear = len(sub(q, C)) - table.at(th, ph);
            assert!(clear > 0.002, "{q:?} only {clear} m off the skull");
            shell += 1;
        }
        assert!(shell > 2000, "{shell}");
        // Over the brow, the rim clears the glasses' top edge.
        let front = verts
            .iter()
            .filter(|v| v.paint == Paint::Dial)
            .map(|v| Face::local(&rest, v.p))
            .filter(|q| q[2].abs() < 0.02 && q[0] > 0.05)
            .fold(f32::MAX, |m, q| m.min(q[1]));
        assert!((0.028..0.04).contains(&front), "rim at the front {front}");
    }

    #[test]
    fn the_straps_stay_on_the_skin_as_the_head_turns() {
        let rest = joints(&rest_pose());
        let sculpt = sculpt(&rest);
        let (body, tris) = human_mesh(&rest, &sculpt);
        let (verts, _) = helmet(&rest, &body, &tris);
        let inverse = rest_inverse();
        let moved = |v: &Vert, m: &[M4; BONES]| {
            let (mut p, mut n) = ([0.0f32; 3], [0.0f32; 3]);
            for k in 0..4 {
                let b = &m[v.bones[k] as usize];
                let t = transform(b, [v.p[0], v.p[1], v.p[2], 1.0]);
                let r = transform(b, [v.n[0], v.n[1], v.n[2], 0.0]);
                p = add(p, scale([t[0], t[1], t[2]], v.weights[k]));
                n = add(n, scale([r[0], r[1], r[2]], v.weights[k]));
            }
            (p, norm(n))
        };
        // The skin round the jaw and neck, where the straps run.
        let near: Vec<&Vert> = body
            .iter()
            .filter(|v| {
                let q = Face::local(&rest, v.p);
                q[1] > -0.17 && q[1] < 0.03 && q[0].abs() < 0.13 && q[2].abs() < 0.11
            })
            .collect();
        // Glancing down at the computer, and over each shoulder.
        let mut times = Vec::new();
        for want in [0, 1, 2] {
            let t = (0..20000)
                .map(|i| i as f32 * 0.05)
                .find(|&t| {
                    let (down, turn) = super::super::super::mesh::glance(t);
                    match want {
                        0 => down > 0.37,
                        1 => turn > 0.49,
                        _ => turn < -0.49,
                    }
                })
                .expect("a glance");
            times.push(t);
        }
        // Each strap point's height over the skin beside it, as it sits
        // and as the head turns: the same, give or take less than the
        // strap's lift off the skin (the skin between its corners bends
        // a little differently from the corners).
        let straps: Vec<&Vert> = verts.iter().filter(|v| v.paint == Paint::Strap).collect();
        let still = skinning(&inverse, &rest);
        let skin: Vec<(V3, V3)> = near.iter().map(|v| moved(v, &still)).collect();
        let beside: Vec<(usize, f32)> = straps
            .iter()
            .map(|v| {
                let (p, _) = moved(v, &still);
                let (i, (s, n)) = skin
                    .iter()
                    .enumerate()
                    .min_by(|a, b| len(sub(a.1 .0, p)).total_cmp(&len(sub(b.1 .0, p))))
                    .unwrap();
                (i, dot(sub(p, *s), *n))
            })
            .collect();
        for time in times {
            let mut pose = rest_pose();
            pose.time = time;
            let m = skinning(&inverse, &joints(&pose));
            let mut worst = f32::MAX;
            for (v, &(i, was)) in straps.iter().zip(&beside) {
                let (p, _) = moved(v, &m);
                let (s, n) = moved(near[i], &m);
                worst = worst.min(dot(sub(p, s), n) - was);
            }
            assert!(
                worst > -0.0028,
                "at {time} s, a strap sinks {worst} m into the skin"
            );
        }
    }
}
