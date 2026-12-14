// The helmet, made directly as a mesh rather than sculpted (the sculpted
// surface can't hold a vent's crisp edge): a shell fitted to the rider's
// own skull, its liner a few millimetres off the scalp and its outside
// 2.5 to 3 cm further out, cut by long vents with ribs between them; its
// rim low over the brow, arched over each ear and down over the back of
// the head. Its straps are flat webbing lying on the skin, meeting under
// each ear and running under the jaw to the buckle, and a cradle holds
// the back of the head.
//
// Shapes here are in the head's terms (`Face::local`: forward, up and
// right of `Joints::head`, at the size the head was drawn for) until
// they are placed.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// The shell's middle, from which it is measured round the head.
const C: V3 = [-0.006, -0.005, 0.0];
/// The liner's gap off the scalp, and the shell's thickness (a little
/// more over the crown).
const GAP: f32 = 0.005;
const THICK: f32 = 0.023;
const CROWN: f32 = 0.002;
/// How far above the rim the dark lower band reaches, and the liner
/// (which shows only under the rim: through the vents is the head).
const BAND: f32 = 0.011;
const LINER: f32 = 0.03;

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
const ACROSS: usize = 24;
const ALONG: usize = 30;

/// The straps: how wide, and how far off the skin (more than the skin
/// drifts from them as the head turns).
const WEB: f32 = 0.013;
const LIFT: f32 = 0.0044;
/// Each side, a strap from the shell in front of the ear and one from
/// behind it, meeting below the ear (where the one under the jaw to the
/// buckle starts); round the back of the head, the cradle, to its dial
/// in the middle.
const FRONT_STRAP: [V3; 4] = [
    [0.02, 0.034, 0.08],
    [0.014, -0.005, 0.08],
    [0.006, -0.042, 0.076],
    MEET,
];
const BACK_STRAP: [V3; 4] = [
    [-0.062, 0.022, 0.074],
    [-0.054, -0.012, 0.074],
    [-0.034, -0.05, 0.073],
    MEET,
];
const CHIN_STRAP: [V3; 4] = [
    MEET,
    [0.018, -0.096, 0.056],
    [0.038, -0.114, 0.03],
    [BUCKLE[0], BUCKLE[1], 0.008],
];
const MEET: V3 = [-0.004, -0.066, 0.07];
const BUCKLE: V3 = [0.05, -0.122, 0.0];
const CRADLE: [V3; 4] = [
    [-0.05, 0.012, 0.072],
    [-0.076, -0.022, 0.058],
    [-0.093, -0.041, 0.03],
    [-0.098, -0.046, 0.0],
];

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

/// How far `q` is above the rim: a smooth curve through the knots
/// (Hermite, slopes from the neighbours; level at the front and back).
fn above(q: V3) -> f32 {
    let psi = q[2].abs().atan2(q[0]);
    let n = RIM.len();
    let i = (1..n).find(|&i| RIM[i].0 >= psi).unwrap_or(n - 1);
    let ((x0, y0), (x1, y1)) = (RIM[i - 1], RIM[i]);
    let slope = |k: usize| match k {
        0 => 0.0,
        k if k == n - 1 => 0.0,
        k => (RIM[k + 1].1 - RIM[k - 1].1) / (RIM[k + 1].0 - RIM[k - 1].0),
    };
    let h = x1 - x0;
    let t = ((psi - x0) / h).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    q[1] - (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        - (t3 - 2.0 * t2 + t) * h * slope(i - 1)
        - (-2.0 * t3 + 3.0 * t2) * y1
        - (t3 - t2) * h * slope(i)
}

/// Between `a` (where `inside` holds) and `b` (where it doesn't), the
/// edge, found by halving.
fn edge(inside: impl Fn(f32) -> bool, mut a: f32, mut b: f32, steps: usize) -> f32 {
    for _ in 0..steps {
        let m = 0.5 * (a + b);
        if inside(m) {
            a = m;
        } else {
            b = m;
        }
    }
    a
}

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
    fn angles(x: usize) -> (f32, f32) {
        (TH0 + (x / NP) as f32 * STEP, PH0 + (x % NP) as f32 * STEP)
    }

    /// The skull's distance from `C` in each direction: the farthest of
    /// `tris` along it, the holes (round the ears, which are left out,
    /// and under the head) filled in from their edges inwards.
    fn skull(tris: &[[V3; 3]]) -> Table {
        let mut r = vec![f32::NAN; NT * NP];
        let cells = |lo: f32, hi: f32, o: f32, n: usize| {
            let at = |v: f32| (v as i64).clamp(0, n as i64 - 1) as usize;
            at(((lo - o) / STEP).floor() - 1.0)..=at(((hi - o) / STEP).ceil() + 1.0)
        };
        for t in tris {
            let a = t.map(angles);
            let lo = |k: usize| a.iter().map(|x| [x.0, x.1][k]).fold(f32::MAX, f32::min);
            let hi = |k: usize| a.iter().map(|x| [x.0, x.1][k]).fold(f32::MIN, f32::max);
            if hi(0) - lo(0) > 1.5 {
                continue;
            }
            for i in cells(lo(0), hi(0), TH0, NT) {
                for k in cells(lo(1), hi(1), PH0, NP) {
                    let (th, ph) = Table::angles(i * NP + k);
                    if let Some((d, ..)) = ray_at(C, dir(th, ph), t) {
                        let x = &mut r[i * NP + k];
                        *x = if x.is_nan() { d } else { x.max(d) };
                    }
                }
            }
        }
        while r.iter().any(|v| v.is_nan()) {
            let last = r.clone();
            for (x, v) in r.iter_mut().enumerate().filter(|(_, v)| v.is_nan()) {
                let (i, k) = (x / NP, x % NP);
                let near = [(i > 0, x.wrapping_sub(NP)), (i + 1 < NT, x + NP)]
                    .into_iter()
                    .chain([(k > 0, x.wrapping_sub(1)), (k + 1 < NP, x + 1)])
                    .filter(|&(ok, y)| ok && !last[y].is_nan())
                    .map(|(_, y)| last[y]);
                let (sum, n) = near.fold((0.0, 0), |(s, n), v| (s + v, n + 1));
                if n > 0 {
                    *v = sum / n as f32;
                }
            }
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
            r = (0..NT * NP)
                .map(|x| {
                    let (i, k) = ((x / NP) as i64, (x % NP) as i64);
                    0.5 * at(i, k)
                        + 0.125 * (at(i - 1, k) + at(i + 1, k) + at(i, k - 1) + at(i, k + 1))
                })
                .collect();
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

    fn point(&self, th: f32, ph: f32) -> V3 {
        add(C, scale(dir(th, ph), self.at(th, ph)))
    }

    /// The surface's normal at `th`, `ph`, facing away from `C`.
    fn normal(&self, th: f32, ph: f32) -> V3 {
        let e = 0.004;
        let a = sub(self.point(th + e, ph), self.point(th - e, ph));
        let b = sub(self.point(th, ph + e), self.point(th, ph - e));
        let n = norm(cross(a, b));
        scale(n, dot(n, dir(th, ph)).signum())
    }
}

/// The shell's outside and its liner, round the skull `skull`.
fn shell(skull: &Table) -> (Table, Table) {
    let (round, inner) = (skull.smoothed(24), skull.smoothed(3));
    let (mut outer, mut liner) = (round.clone(), inner.clone());
    for x in 0..NT * NP {
        let (th, ph) = Table::angles(x);
        let d = dir(th, ph);
        // Thinner towards the rim, so the shell tucks in round the temples
        // rather than flaring out there; thicker over the crown, drawn out
        // a little at the back, and a lip over the brow.
        let low = smoothstep(-0.005, 0.045, above(add(C, scale(d, skull.r[x]))));
        let thick = THICK * (0.62 + 0.38 * low)
            + CROWN * d[1].max(0.0)
            + 0.006 * smoothstep(2.5, 3.3, th)
            + 0.003 * (1.0 - smoothstep(0.15, 0.6, th));
        outer.r[x] = (round.r[x] + GAP + thick).max(skull.r[x] + GAP + 0.016);
        liner.r[x] = (inner.r[x] + GAP).max(skull.r[x] + 0.6 * GAP);
    }
    (outer, liner)
}

/// Along the line `ph` across the outside, where it rises above the rim
/// and where it comes back down (the longest stretch above it).
fn span(outer: &Table, ph: f32) -> Option<(f32, f32)> {
    let up = |th: f32| above(outer.point(th, ph)) > 0.0;
    const N: usize = 450;
    let at = |i: usize| -0.55 + 4.5 * i as f32 / N as f32;
    let (mut best, mut start) = ((0, 0), None);
    for i in 0..=N {
        match (up(at(i)), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                if i - s > best.1 - best.0 {
                    best = (s, i);
                }
                start = None;
            }
            _ => {}
        }
    }
    let (s, e) = best;
    (e > s).then(|| {
        (
            edge(|th| !up(th), at(s.saturating_sub(1)), at(s), 24),
            edge(|th| !up(th), at(e), at(e - 1), 24),
        )
    })
}

/// Lines from `lo` to `hi`, `n` evenly, and through each of `edges`: the
/// even ones too near an edge are left out.
fn grid_lines(lo: f32, hi: f32, n: usize, edges: &[f32]) -> Vec<f32> {
    let gap = (hi - lo) / n as f32;
    let mut out: Vec<f32> = (0..=n)
        .map(|i| lo + gap * i as f32)
        .filter(|x| edges.iter().all(|e| (x - e).abs() > 0.35 * gap))
        .chain(edges.iter().copied())
        .collect();
    out.sort_by(f32::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    out
}

/// Bones and their weights.
type Bind = ([f32; 4], [f32; 4]);

/// Following the head alone.
const ON_HEAD: Bind = ([HEAD as f32, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);

/// The helmet's mesh as it is made, in place (not the head's terms).
#[derive(Default)]
struct Out {
    v: Vec<Vert>,
    i: Vec<u32>,
}

impl Out {
    fn vert(&mut self, p: V3, n: V3, paint: Paint, ao: f32, (bones, weights): Bind) -> u32 {
        self.v.push(Vert {
            p,
            q: p,
            n,
            ao,
            bones,
            weights,
            paint,
        });
        self.v.len() as u32 - 1
    }

    /// The quad `q`, its front towards `toward`.
    fn quad(&mut self, q: [u32; 4], toward: V3) {
        let p = q.map(|x| self.v[x as usize].p);
        let [a, b, c, d] = if dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), toward) >= 0.0 {
            q
        } else {
            [q[0], q[3], q[2], q[1]]
        };
        self.i.extend([a, b, c, a, c, d]);
    }

    /// A flat strap `width` wide (in the head's terms) along `path`
    /// (points, the way out of the skin, and the skin's bones there).
    fn ribbon(&mut self, path: &[(V3, V3, Bind)], width: f32) {
        let width = width * HEAD_SCALE;
        let n = path.len();
        let mut last: Option<[u32; 2]> = None;
        for (i, &(p, out, bind)) in path.iter().enumerate() {
            let along = norm(sub(path[(i + 1).min(n - 1)].0, path[i.saturating_sub(1)].0));
            let side = norm(cross(along, out));
            let up = norm(cross(side, along));
            let e = [-0.5f32, 0.5].map(|s| {
                let q = add(p, scale(side, s * width));
                self.vert(q, up, Paint::Strap, 0.9, bind)
            });
            if let Some(l) = last {
                self.quad([l[0], l[1], e[1], e[0]], up);
            }
            last = Some(e);
        }
    }

    /// A small block (the strap divider, the buckle, the cradle's dial),
    /// `half` its half size in the head's terms.
    fn block(&mut self, c: V3, axes: [V3; 3], half: V3, paint: Paint, bind: Bind) {
        let half = half.map(|x| x * HEAD_SCALE);
        for a in 0..3 {
            for s in [1.0f32, -1.0] {
                let n = scale(axes[a], s);
                let (u, v) = (axes[(a + 1) % 3], axes[(a + 2) % 3]);
                let (hu, hv) = (half[(a + 1) % 3], half[(a + 2) % 3]);
                let centre = add(c, scale(n, half[a]));
                let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
                    let p = add(centre, add(scale(u, x * hu), scale(v, y * hv)));
                    self.vert(p, n, paint, 0.85, bind)
                });
                self.quad(q, n);
            }
        }
    }
}

/// The body's triangles round the skull the helmet is fitted to (in the
/// head's terms), and those of the whole head and neck the straps lie on
/// (with their corners).
#[allow(clippy::type_complexity)]
fn head(j: &Joints, body: &[Vert], tris: &[u32]) -> (Vec<[V3; 3]>, Vec<([V3; 3], [u32; 3])>) {
    let local: Vec<V3> = body.iter().map(|v| Face::local(j, v.p)).collect();
    let near = |q: &V3, low: f32| q[1] > low && q[0].abs() < 0.15 && q[2].abs() < 0.12;
    let ear = |q: &V3| q[2].abs() > 0.073 && q[1] < 0.03 && q[0] > -0.06 && q[0] < 0.03;
    let (mut skull, mut face) = (Vec::new(), Vec::new());
    for t in tris.chunks(3) {
        let q = [0, 1, 2].map(|k| local[t[k] as usize]);
        if q.iter().all(|q| near(q, -0.07) && !ear(q)) {
            skull.push(q);
        }
        if q.iter().all(|q| near(q, -0.17)) {
            face.push((q, [t[0], t[1], t[2]]));
        }
    }
    (skull, face)
}

/// The helmet, its straps and cradle, round the head of `j`, fitted to
/// the skull of the body `body` (its vertices and triangles, as it sits).
pub(super) fn helmet(j: &Joints, body: &[Vert], tris: &[u32]) -> (Vec<Vert>, Vec<u32>) {
    let [hf, hu, hr] = j.head_axes;
    let turn = |n: V3| add(scale(hf, n[0]), add(scale(hu, n[1]), scale(hr, n[2])));
    let place = |q: V3| add(j.head, scale(turn(q), HEAD_SCALE));
    let (skull, face) = head(j, body, tris);
    let mut out = Out::default();

    // --- the shell ------------------------------------------------------
    let (outer, liner) = shell(&Table::skull(&skull));
    // How far to each side the shell reaches (where the rim over the ear
    // closes): the line across furthest out still rising above the rim.
    let reach = {
        let ok = |ph: f32| span(&outer, ph).is_some_and(|(a, b)| b - a > 0.002);
        let mut lo = 0.0f32;
        while ok(lo + 0.02) && lo < 1.4 {
            lo += 0.02;
        }
        edge(ok, lo, lo + 0.02, 20)
    };
    let t_edges: Vec<f32> = VENTS.iter().flat_map(|v| [v.0, v.1, -v.0, -v.1]).collect();
    let s_edges: Vec<f32> = VENTS.iter().flat_map(|v| [v.2, v.3]).collect();
    let across = grid_lines(-1.0, 1.0, ACROSS, &t_edges);
    let along = grid_lines(0.0, 1.0, ALONG, &s_edges);
    let (ni, nk) = (across.len(), along.len());
    // Each point of the grid: its angles, swept back towards the sides so
    // the vents' ends slant as the shell's ribs run back from the brow.
    let grid: Vec<(f32, f32)> = across
        .iter()
        .flat_map(|&t| {
            let (a, b) = span(&outer, t * reach)
                .or_else(|| span(&outer, t.signum() * reach))
                .unwrap_or((1.5, 1.5));
            along.iter().map(move |&s| {
                let s = s + SWEEP * t.abs() * (PI * s).sin();
                (a + (b - a) * s, t * reach)
            })
        })
        .collect();
    let g = |i: usize, k: usize| i * nk + k;
    let solid = |i: usize, k: usize| {
        let (t, s) = (
            0.5 * (across[i] + across[i + 1]).abs(),
            0.5 * (along[k] + along[k + 1]),
        );
        !VENTS
            .iter()
            .any(|&(t0, t1, s0, s1)| (t0..t1).contains(&t) && (s0..s1).contains(&s))
    };
    let outer_paint = |q: V3| {
        if above(q) < BAND {
            Paint::Dial
        } else {
            Paint::Helmet
        }
    };
    // The outside and the liner, each a grid of points (in the head's
    // terms, and in place).
    let surface = |t: &Table, flip: f32, paint: &dyn Fn(V3) -> Paint, ao: f32, out: &mut Out| {
        let q: Vec<V3> = grid.iter().map(|&(th, ph)| t.point(th, ph)).collect();
        let base = out.v.len() as u32;
        for (&(th, ph), &q) in grid.iter().zip(&q) {
            let n = turn(scale(t.normal(th, ph), flip));
            out.vert(place(q), n, paint(q), ao, ON_HEAD);
        }
        (q, base)
    };
    let (qo, base_out) = surface(&outer, 1.0, &outer_paint, 1.0, &mut out);
    let (qi, base_in) = surface(&liner, -1.0, &|_| Paint::Vent, 0.55, &mut out);
    // Each piece of shell between the vents: its outside (kept to cut
    // along the band's edge), the liner under it near the rim, where the
    // liner shows (through the vents is the head), and walls round each
    // vent and along the rim, from the outside in to the liner, facing
    // away from the shell beside them.
    let centre = place(C);
    let mut outside: Vec<[u32; 3]> = Vec::new();
    for i in 0..ni - 1 {
        for k in 0..nk - 1 {
            if !solid(i, k) {
                continue;
            }
            let quad = [g(i, k), g(i + 1, k), g(i + 1, k + 1), g(i, k + 1)];
            let rim = quad.iter().any(|&x| above(qo[x]) < LINER);
            for (base, flip) in [(base_out, 1.0f32), (base_in, -1.0)] {
                for t in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                    let t = t.map(|x| x as u32 + base);
                    let p = t.map(|x| out.v[x as usize].p);
                    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                    let t = if dot(n, sub(p[0], centre)) * flip < 0.0 {
                        [t[0], t[2], t[1]]
                    } else {
                        t
                    };
                    match (len(n) < 1e-12, flip > 0.0) {
                        (false, true) => outside.push(t),
                        (false, false) if rim => out.i.extend(t),
                        _ => {}
                    }
                }
            }
            let mid = add(qo[quad[0]], qo[quad[2]]);
            // Towards the brow, the back, and each side.
            for (open, a, b) in [
                (k == 0 || !solid(i, k - 1), quad[0], quad[1]),
                (k == nk - 2 || !solid(i, k + 1), quad[3], quad[2]),
                (i > 0 && !solid(i - 1, k), quad[0], quad[3]),
                (i < ni - 2 && !solid(i + 1, k), quad[1], quad[2]),
            ] {
                if !open || len(sub(qo[b], qo[a])) < 1e-5 {
                    continue;
                }
                let n = norm(cross(sub(qo[b], qo[a]), sub(qi[a], qo[a])));
                let n = turn(scale(n, dot(n, sub(add(qo[a], qo[b]), mid)).signum()));
                let q = [qo[a], qo[b], qi[b], qi[a]]
                    .map(|q| out.vert(place(q), n, Paint::Liner, 0.8, ON_HEAD));
                out.quad(q, n);
            }
        }
    }
    // The outside's paint cut crisply along the lower band's edge.
    let paint_at = |_: &Vert, p: V3| outer_paint(Face::local(j, p));
    for t in outside {
        split(&paint_at, &mut out.v, t, 0, &mut out.i);
    }

    // --- straps and cradle ------------------------------------------------
    // Laid on the skin: each point of a path is pushed out from inside the
    // head to where it leaves the skin (of the skin the ray crosses, the
    // nearest to the point asked for: not the mouth or throat inside, nor
    // the shoulders beyond), and bound to the skin's own bones there, so
    // it stays on the jaw and neck as they move. In place.
    let from = [0.0, -0.03, 0.0];
    let onto = |q: V3, lift: f32| -> (V3, V3, Bind) {
        let (d, reach) = (norm(sub(q, from)), len(sub(q, from)));
        let hit = face
            .iter()
            .filter_map(|(t, i)| ray_at(from, d, t).map(|h| (h, *i)))
            .min_by(|a, b| (a.0 .0 - reach).abs().total_cmp(&(b.0 .0 - reach).abs()));
        let (at, bind) = match hit {
            Some(((t, u, v), [a, b, c])) => (
                add(from, scale(d, t + lift)),
                blend_bones(&[
                    (&body[a as usize], 1.0 - u - v),
                    (&body[b as usize], u),
                    (&body[c as usize], v),
                ]),
            ),
            None => (q, ON_HEAD),
        };
        (place(at), norm(turn(d)), bind)
    };
    // A smooth path through `knots`, every few millimetres, on the skin.
    let path = |knots: &[V3]| -> Vec<(V3, V3, Bind)> {
        let n = knots.len() as i64;
        let k = |i: i64| knots[i.clamp(0, n - 1) as usize];
        let mut pts = Vec::new();
        for i in 0..n - 1 {
            let [p0, p1, p2, p3] = [k(i - 1), k(i), k(i + 1), k(i + 2)];
            let steps = (len(sub(p2, p1)) / 0.004).ceil().max(1.0) as usize;
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                let c = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
                };
                pts.push([0, 1, 2].map(|x| c(p0[x], p1[x], p2[x], p3[x])));
            }
        }
        pts.push(k(n - 1));
        let mut on: Vec<(V3, V3, Bind)> = pts.iter().map(|&q| onto(q, LIFT)).collect();
        // Smoothed along, over the skin's facets.
        for _ in 0..3 {
            let last = on.clone();
            for i in 1..on.len() - 1 {
                on[i].0 = scale(
                    add(add(last[i - 1].0, last[i + 1].0), scale(last[i].0, 2.0)),
                    0.25,
                );
            }
        }
        on
    };
    let sideways = turn([0.0, 0.0, 1.0]);
    for s in [1.0f32, -1.0] {
        let m = |q: &V3| [q[0], q[1], s * q[2]];
        // In front of the ear and behind it, from under the shell, meeting
        // below it; then under the jaw to the buckle.
        let straps = [FRONT_STRAP, BACK_STRAP, CHIN_STRAP].map(|k| path(&k.map(|q| m(&q))));
        for strap in &straps {
            out.ribbon(strap, WEB);
        }
        // The divider where they meet.
        let (p, up, bind) = onto(m(&CHIN_STRAP[0]), 0.004);
        let along = norm(sub(straps[2][3].0, straps[2][0].0));
        let axes = [up, along, norm(cross(along, up))];
        out.block(p, axes, [0.0025, 0.011, 0.0095], Paint::Buckle, bind);
    }
    // The buckle under the chin.
    let (p, up, bind) = onto(BUCKLE, 0.004);
    let axes = [up, norm(cross(sideways, up)), sideways];
    out.block(p, axes, [0.003, 0.009, 0.013], Paint::Buckle, bind);
    // The cradle round the back of the head, under the shell, and its dial.
    let back: Vec<V3> = CRADLE.iter().rev().map(|q| [q[0], q[1], -q[2]]).collect();
    out.ribbon(&path(&[&CRADLE[..], &back[1..]].concat()), 0.011);
    let (p, back, bind) = onto(CRADLE[3], 0.008);
    let axes = [back, norm(cross(back, sideways)), sideways];
    out.block(p, axes, [0.006, 0.01, 0.016], Paint::Dial, bind);
    (out.v, out.i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helmet_sits_on_the_head_not_in_it() {
        let rest = joints(&rest_pose());
        let (body, tris) = human_mesh(&rest, &sculpt(&rest));
        let (verts, idx) = helmet(&rest, &body, &tris);
        assert_eq!(idx.len() % 3, 0);
        assert!(idx.iter().all(|&i| (i as usize) < verts.len()));
        // The skull as the helmet was fitted to it.
        let skull = Table::skull(&head(&rest, &body, &tris).0);
        let mut shell = 0;
        for v in &verts {
            let q = Face::local(&rest, v.p);
            // (Not the straps, nor the cradle's dial under the rim.)
            let on_shell = matches!(
                v.paint,
                Paint::Helmet | Paint::Dial | Paint::Liner | Paint::Vent
            );
            if !on_shell || above(q) < -0.003 {
                continue;
            }
            let (th, ph) = angles(q);
            let clear = len(sub(q, C)) - skull.at(th, ph);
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
        let (body, tris) = human_mesh(&rest, &sculpt(&rest));
        let (verts, _) = helmet(&rest, &body, &tris);
        let inverse = rest_inverse();
        let moved = |v: &Vert, m: &[M4; BONES]| bent(m, v.p, v.n, &v.bones, &v.weights);
        // The skin round the jaw and neck, where the straps run.
        let near: Vec<&Vert> = body
            .iter()
            .filter(|v| {
                let q = Face::local(&rest, v.p);
                q[1] > -0.17 && q[1] < 0.03 && q[0].abs() < 0.13 && q[2].abs() < 0.11
            })
            .collect();
        // Each strap point's height over the skin beside it, as it sits
        // and as the head turns (glancing down at the computer, and over
        // each shoulder): the same, give or take less than the strap's
        // lift off the skin (the skin between its corners bends a little
        // differently from the corners).
        let straps: Vec<&Vert> = verts.iter().filter(|v| v.paint == Paint::Strap).collect();
        let still = skinning(&inverse, &rest);
        let beside: Vec<(usize, f32)> = straps
            .iter()
            .map(|v| {
                let (p, _) = moved(v, &still);
                let height = |i: usize| {
                    let (s, n) = moved(near[i], &still);
                    (len(sub(s, p)), dot(sub(p, s), n))
                };
                let i = (0..near.len())
                    .min_by(|&a, &b| height(a).0.total_cmp(&height(b).0))
                    .unwrap();
                (i, height(i).1)
            })
            .collect();
        let glances: [fn((f32, f32)) -> bool; 3] =
            [|g| g.0 > 0.37, |g| g.1 > 0.49, |g| g.1 < -0.49];
        for glancing in glances {
            let time = (0..20000)
                .map(|i| i as f32 * 0.05)
                .find(|&t| glancing(super::super::super::mesh::glance(t)))
                .expect("a glance");
            let m = skinning(
                &inverse,
                &joints(&RiderPose {
                    time,
                    ..rest_pose()
                }),
            );
            for (v, &(i, was)) in straps.iter().zip(&beside) {
                let (p, _) = moved(v, &m);
                let (s, n) = moved(near[i], &m);
                let sink = was - dot(sub(p, s), n);
                assert!(
                    sink < 0.0028,
                    "at {time} s, a strap sinks {sink} m into the skin"
                );
            }
        }
    }
}
