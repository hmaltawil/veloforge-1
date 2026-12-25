//! Japan's landmarks and where they stand along a route: the great gate in
//! the lake, the lane of gates the road runs through, the gates that carry
//! the kilometres, paper lanterns strung over the cherry avenues, islands
//! of pines, boats, lanterns set afloat after dark, and a white castle on
//! a rise. Placed once for the whole route (they are seen from kilometres
//! away), from its seed. They are drawn as Otherworld's great things are
//! (`wonders.rs`, which numbers the models).
//!
//! Also which stretches of the road run under cherries, between gates or
//! through bamboo (`stretches`).

use super::japanese::{self, DARK_WOOD, GOLD, PLASTER, STONE, TILE, VERMILION};
use super::math::*;
use super::mesh::{rnd, Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_PAPER, VERTEX_STRIDE};
use super::terrain::RouteGeo;
use super::wonders::{self, Rng, Wonder};
use crate::route::Route;
use std::f64::consts::TAU;

// ---- the road's stretches ---------------------------------------------------

/// What a stretch of a Japanese road runs through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Cherries both sides, meeting over the road.
    Cherries,
    /// Vermilion gates, one after another.
    Gates,
    /// Tall bamboo both sides.
    Bamboo,
    /// The Lakeside scenery's golden lindens (`lakeside.rs`).
    Lindens,
}

/// One stretch: from `from` to `to`, in metres along the route.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub kind: Kind,
    pub from: f64,
    pub to: f64,
}

impl Stretch {
    /// Whether it runs under trees that shed petals or leaves on the road.
    pub fn avenue(&self) -> bool {
        matches!(self.kind, Kind::Cherries | Kind::Lindens)
    }

    /// How far into it `d` is: 1 well inside, 0 outside, easing in and out
    /// over `ramp` metres.
    pub fn at(&self, d: f64, ramp: f64) -> f64 {
        ((d - self.from).min(self.to - d) / ramp).clamp(0.0, 1.0)
    }
}

/// The route is told out in pieces this long, each with at most one
/// stretch in it.
const PIECE: f64 = 800.0;
/// Metres between one gate of a lane and the next.
const LANE_STEP: f64 = 3.4;

/// The special stretches of `route`, in order: every ride sets out under
/// cherries, meets the lane of gates before long, and then cherries again
/// and again, with a bamboo grove here and there between.
pub fn stretches(route: &Route) -> Vec<Stretch> {
    let mut out = Vec::new();
    for k in 0..(route.length / PIECE) as i64 {
        let mut rng = Rng::new(k, 5, route.seed + 311);
        let start = k as f64 * PIECE;
        let pick = rng.next();
        let (kind, long) = match k % 9 {
            0 => (Kind::Cherries, 330.0),
            3 => (Kind::Gates, 190.0),
            5 => (Kind::Bamboo, 230.0 + 90.0 * rng.next()),
            _ if pick < 0.62 => (Kind::Cherries, 260.0 + 260.0 * rng.next()),
            _ if pick < 0.76 => (Kind::Bamboo, 180.0 + 120.0 * rng.next()),
            _ => continue,
        };
        let room = PIECE - long - 60.0;
        let from = match kind {
            // The first a little way from the start's gate.
            _ if k == 0 => 70.0,
            // Where the road bends least, and clear of a kilometre's gate.
            Kind::Gates => {
                let bend = |from: f64| {
                    let turn: f64 = (0..=9)
                        .map(|i| {
                            let s = from + long * i as f64 / 9.0;
                            wrap(route.at(s + 10.0).heading - route.at(s - 10.0).heading).abs()
                        })
                        .sum();
                    let km = (from / 1000.0).ceil() * 1000.0;
                    turn + if km < from + long + 15.0 || from - (km - 1000.0) < 15.0 {
                        10.0
                    } else {
                        0.0
                    }
                };
                (0..=10)
                    .map(|i| start + 30.0 + room * i as f64 / 10.0)
                    .min_by(|a, b| bend(*a).total_cmp(&bend(*b)))
                    .unwrap_or(start)
            }
            _ => start + 30.0 + room * rng.next(),
        };
        out.push(Stretch {
            kind,
            from,
            to: from + long,
        });
    }
    out
}

fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI
}

// ---- the models -------------------------------------------------------------

const BLACK: V3 = [0.022, 0.02, 0.02];
/// Castle roofs: grey tiles, a little blue.
const SLATE: V3 = [0.1, 0.115, 0.14];
const RED_PAPER: V3 = [0.62, 0.05, 0.025];
const CREAM_PAPER: V3 = [0.72, 0.5, 0.26];

/// Everything in `m` coloured afresh.
fn recolour(m: &mut Mesh, f: impl Fn(V3) -> V3) {
    for v in m.v.chunks_mut(VERTEX_STRIDE) {
        let c = f([v[6], v[7], v[8]]);
        v[6..9].copy_from_slice(&c);
    }
}

/// Everything in `m` turned about the y axis by `a`.
pub(super) fn turned(m: &Mesh, a: f32) -> Mesh {
    let (s, c) = a.sin_cos();
    let mut out = Mesh {
        mat: m.mat,
        ..Default::default()
    };
    out.v = m.v.clone();
    for v in out.v.chunks_mut(VERTEX_STRIDE) {
        for i in [0, 3] {
            let (x, z) = (v[i], v[i + 2]);
            v[i] = c * x + s * z;
            v[i + 2] = -s * x + c * z;
        }
    }
    out
}

/// The great gate that stands in the lake: a shrine's gate with a pair of
/// lower posts before and behind each pillar, tied to it, to hold it
/// against the water. In a farm gate's metres (about 5.7 m tall): it is
/// drawn three times that.
pub fn great_torii() -> Mesh {
    let mut m = japanese::torii();
    m.mat = MAT_GLOSS;
    for s in [-1.0f32, 1.0] {
        for t in [-1.0f32, 1.0] {
            let (x, z) = (s * 1.79, t * 1.15);
            m.tube(
                [x, -3.5, z],
                [x * 0.985, 2.45, z * 0.97],
                0.13,
                0.115,
                10,
                VERMILION,
            );
            m.tube([x, -3.5, z], [x, 0.32, z], 0.15, 0.15, 10, BLACK);
            m.prism(
                [x * 0.985, z * 0.97],
                2.45,
                2.55,
                0.17,
                0.17,
                10,
                0.0,
                BLACK,
            );
        }
        for y in [1.05f32, 1.95] {
            let x = s * 1.77;
            m.cuboid([x - 0.05, y, -1.4], [x + 0.05, y + 0.17, 1.4], VERMILION);
        }
    }
    m.mat = MAT_MATT;
    m
}

/// A gate over the road: two posts on stone plinths, black at the foot and
/// leaning in a little, a tie beam through them held by wedges, and the two
/// great beams they carry, swept up at their ends. `half` out to the posts'
/// feet, `top` where the great beams begin in the middle, `tie` the tie
/// beam's underside; `fine` with all that only shows from near by.
fn gate(half: f32, top: f32, tie: f32, thick: f32, sides: usize, fine: bool) -> Mesh {
    let mut m = Mesh {
        mat: MAT_GLOSS,
        ..Default::default()
    };
    let hk = half + 1.35;
    let lower = move |x: f32| top + 0.16 + 0.42 * (x.abs() / hk).powf(2.6);
    let upper = move |x: f32| lower(x) + 0.34;
    // The posts end inside the lower great beam, which rises towards its
    // ends: worked out from its curve, so no light shows between them.
    let lean = 0.18;
    let head = lower(half - lean);
    let post_x = move |y: f32| half - lean * ((y - 0.7) / (head - 0.7)).clamp(0.0, 1.0);
    for s in [-1.0f32, 1.0] {
        m.tube(
            [s * half, -3.0, 0.0],
            [s * half, 0.75, 0.0],
            thick * 1.18,
            thick * 1.12,
            sides,
            BLACK,
        );
        m.tube(
            [s * half, 0.7, 0.0],
            [s * post_x(head), head, 0.0],
            thick,
            thick * 0.88,
            sides,
            VERMILION,
        );
        if !fine {
            continue;
        }
        m.mat = MAT_MATT;
        m.prism(
            [s * half, 0.0],
            -1.5,
            0.12,
            thick * 1.75,
            thick * 1.55,
            8,
            0.2,
            STONE,
        );
        m.mat = MAT_GLOSS;
        // A gilded ring where the black foot ends, and a black collar under
        // the great beams, with a wider pad for them to lie on.
        m.tube(
            [s * half, 0.72, 0.0],
            [s * half, 0.79, 0.0],
            thick * 1.16,
            thick * 1.16,
            sides,
            GOLD,
        );
        let y = head - 0.52;
        m.tube(
            [s * post_x(y), y, 0.0],
            [s * post_x(y), y + 0.2, 0.0],
            thick * 1.02,
            thick * 1.02,
            sides,
            BLACK,
        );
        m.tube(
            [s * post_x(y), y + 0.2, 0.0],
            [s * post_x(y), y + 0.36, 0.0],
            thick * 1.05,
            thick * 1.45,
            sides,
            VERMILION,
        );
        // Wedges, driven in above the tie beam on both sides of the post.
        for t in [-1.0f32, 1.0] {
            let x = s * post_x(tie) + t * (thick + 0.09);
            m.cuboid(
                [x - 0.1, tie + 0.4, -thick * 0.42],
                [x + 0.1, tie + 0.52, thick * 0.42],
                BLACK,
            );
        }
        // The tie beam's ends, capped.
        let (x0, x1) = (s * (half + 0.72), s * (half + 0.79));
        m.cuboid(
            [x0.min(x1), tie - 0.02, -thick * 0.54],
            [x0.max(x1), tie + 0.44, thick * 0.54],
            BLACK,
        );
    }
    m.cuboid(
        [-half - 0.75, tie, -thick * 0.5],
        [half + 0.75, tie + 0.42, thick * 0.5],
        VERMILION,
    );
    m.swept_beam(hk - 0.2, &lower, 0.36, thick * 1.7, 0.0, VERMILION);
    m.swept_beam(hk, &upper, 0.32, thick * 2.3, 0.0, BLACK);
    if fine {
        // A vermilion board between the two, standing out past the lower.
        let board = move |x: f32| lower(x) + 0.15;
        m.swept_beam(hk - 0.1, &board, 0.07, thick * 2.0, 0.0, VERMILION);
    }
    m.mat = MAT_MATT;
    m
}

/// The strut in the middle of a gate, from its tie beam (top at `y0`) to
/// the great beams (`y1`), with a black name board edged in gold on both
/// its faces.
fn name_board(m: &mut Mesh, y0: f32, y1: f32, thick: f32) {
    m.mat = MAT_GLOSS;
    let z = thick * 0.42;
    m.cuboid([-0.16, y0, -z], [0.16, y1, z], VERMILION);
    let (h0, h1) = (y0 - 0.3, y1 + 0.12);
    let w = (h1 - h0) * 0.38;
    for s in [-1.0f32, 1.0] {
        let mut slab = |w: f32, h0: f32, h1: f32, a: f32, b: f32, c: V3| {
            let (a, b) = (s * a, s * b);
            m.cuboid([-w, h0, a.min(b)], [w, h1, a.max(b)], c);
        };
        let front = thick * 1.0;
        slab(w, h0, h1, z, front, GOLD);
        slab(w - 0.06, h0 + 0.06, h1 - 0.06, z, front + 0.012, BLACK);
        // Its lettering, two characters one above the other.
        let size = (h1 - h0) * 0.38;
        for (k, strokes) in OFFERING.iter().enumerate() {
            let y = h1 - 0.1 - size * (k as f32 + 1.0) - 0.03 * k as f32;
            write(m, strokes, GOLD, |u, v| {
                [s * (u - 0.5) * size, y + v * size, s * (front + 0.022)]
            });
        }
    }
    m.mat = MAT_MATT;
}

/// Strokes from point to point, across and up in a unit square.
type Strokes = &'static [[f32; 4]];

/// "Offered" (hōnō), as it is written down the posts of gates given to a
/// shrine.
const OFFERING: [Strokes; 2] = [
    &[
        [0.15, 0.88, 0.85, 0.88],
        [0.2, 0.73, 0.8, 0.73],
        [0.06, 0.58, 0.94, 0.58],
        [0.5, 1.0, 0.4, 0.58],
        [0.4, 0.58, 0.06, 0.3],
        [0.58, 0.58, 0.95, 0.3],
        [0.3, 0.38, 0.7, 0.38],
        [0.2, 0.21, 0.8, 0.21],
        [0.5, 0.48, 0.5, 0.0],
    ],
    &[
        [0.24, 1.0, 0.08, 0.78],
        [0.38, 0.86, 0.08, 0.54],
        [0.08, 0.54, 0.42, 0.58],
        [0.25, 0.56, 0.25, 0.02],
        [0.12, 0.36, 0.04, 0.14],
        [0.36, 0.36, 0.43, 0.16],
        [0.54, 0.76, 0.54, 0.0],
        [0.54, 0.76, 0.96, 0.76],
        [0.96, 0.76, 0.96, 0.03],
        [0.96, 0.03, 0.84, 0.08],
        [0.74, 1.0, 0.74, 0.68],
        [0.74, 0.68, 0.6, 0.34],
        [0.74, 0.64, 0.89, 0.36],
    ],
];

/// `strokes` laid on a surface: `at` gives the place of a point across and
/// up. Long level strokes are bent in the middle, to follow a post.
fn write(m: &mut Mesh, strokes: Strokes, col: V3, at: impl Fn(f32, f32) -> V3) {
    const WIDE: f32 = 0.085;
    for &[x0, y0, x1, y1] in strokes {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l = dx.hypot(dy);
        let (nx, ny) = (-dy / l * WIDE * 0.5, dx / l * WIDE * 0.5);
        let parts = if dx.abs() > 0.3 { 3 } else { 1 };
        for k in 0..parts {
            let p = |t: f32| (x0 + dx * t, y0 + dy * t);
            let (a, b) = (p(k as f32 / parts as f32), p((k + 1) as f32 / parts as f32));
            m.quad(
                at(a.0 - nx, a.1 - ny),
                at(b.0 - nx, b.1 - ny),
                at(b.0 + nx, b.1 + ny),
                at(a.0 + nx, a.1 + ny),
                col,
            );
        }
    }
}

/// The gate that carries a kilometre over the road: a black lacquered
/// board edged in gold between its beams, the lettering set on it as it is
/// drawn (`BOARD_Y` up, `BOARD_Z` out).
pub fn road_gate() -> Mesh {
    let mut m = gate(5.75, 7.1, 5.0, 0.3, 14, true);
    m.mat = MAT_GLOSS;
    // Struts from beam to beam, the board's frame between them.
    for x in [-3.6f32, 0.0, 3.6] {
        m.cuboid([x - 0.14, 5.4, -0.11], [x + 0.14, 7.3, 0.11], VERMILION);
    }
    m.cuboid([-5.3, 5.4, -0.13], [5.3, 7.1, 0.13], GOLD);
    m.mat = MAT_MATT;
    m.cuboid([-5.22, 5.5, -0.15], [5.22, 7.0, 0.15], BLACK);
    m
}
pub const BOARD_Y: f64 = 6.24;
pub const BOARD_Z: f32 = 0.17;

const LANE: (f32, f32, f32, f32) = (4.55, 5.1, 4.1, 0.21);

/// One gate of the lane of gates, given to the shrine by someone: written
/// down its posts, for riders both ways.
pub fn lane_gate() -> Mesh {
    let (half, top, tie, thick) = LANE;
    let mut m = gate(half, top, tie, thick, 12, true);
    name_board(&mut m, tie + 0.42, top + 0.02, thick);
    for s in [-1.0f32, 1.0] {
        for face in [-1.0f32, 1.0] {
            for (k, strokes) in OFFERING.iter().enumerate() {
                let y = 3.0 - 0.42 * k as f32;
                write(&mut m, strokes, BLACK, |u, v| {
                    let up = y + 0.36 * v;
                    let r = thick * (1.0 - 0.12 * (up - 0.7) / (top - 0.7)) + 0.012;
                    let a = (u - 0.5) * 0.3 / r;
                    let x = s * (half - 0.18 * (up - 0.7) / (top - 0.5));
                    [x + face * r * a.sin(), up, face * r * a.cos()]
                });
            }
        }
    }
    m
}

/// The same from further off.
pub fn lane_gate_far() -> Mesh {
    let (half, top, tie, thick) = LANE;
    let mut m = gate(half, top, tie, thick, 7, false);
    m.cuboid([-0.28, tie + 0.2, -thick], [0.28, top + 0.1, thick], BLACK);
    m
}

/// The gate at each end of the lane: taller, a thick rope of rice straw
/// hung across it with folded white papers, and a great red lantern.
pub fn lane_head() -> Mesh {
    let (half, top, tie, thick) = (5.2f32, 6.7f32, 5.5f32, 0.3f32);
    let mut m = gate(half, top, tie, thick, 14, true);
    name_board(&mut m, tie + 0.42, top + 0.02, thick);
    let straw = [0.36, 0.27, 0.12];
    let hang = |x: f32| tie - 0.08 - 0.62 * (1.0 - (x / half).powi(2));
    // Two strands wound round each other, thickest in the middle.
    let n = 48;
    for strand in 0..2 {
        let path: Vec<(V3, f32)> = (0..=n)
            .map(|i| {
                let x = (half - 0.2) * (-1.0 + 2.0 * i as f32 / n as f32);
                let fat = 0.05 + 0.075 * (1.0 - (x / half).powi(2));
                let a = x * 5.2 + strand as f32 * std::f32::consts::PI;
                (
                    [x, hang(x) + fat * 0.75 * a.sin(), fat * 0.75 * a.cos()],
                    fat,
                )
            })
            .collect();
        m.sweep(&path, 6, |_, _| scale(straw, 1.0 - 0.22 * strand as f32));
    }
    // The papers, folded in steps, and tassels of straw between them.
    let paper = [0.8, 0.79, 0.75];
    for x in [-3.6f32, -2.2, 2.2, 3.6] {
        let y = hang(x) - 0.08;
        for k in 0..4 {
            let (a, b) = (y - 0.2 * k as f32, y - 0.2 * (k + 1) as f32 - 0.05);
            let left = x - 0.15 + 0.09 * k as f32;
            let z = if k % 2 == 0 { 0.03 } else { -0.03 };
            m.cuboid([left, b, z - 0.006], [left + 0.17, a, z + 0.006], paper);
        }
    }
    for x in [-2.9f32, -1.5, 1.5, 2.9] {
        let y = hang(x);
        m.tube([x, y, 0.0], [x, y - 0.5, 0.0], 0.035, 0.085, 7, straw);
    }
    // (Its foot 3.6 m over the road.)
    let c = [0.0, hang(0.0) - 0.62, 0.0];
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.mat = MAT_LAMP;
    m.ellipsoid_in(c, axes, [0.46, 0.55, 0.46], 9, 16, RED_PAPER);
    m.mat = MAT_GLOSS;
    for t in [-1.0f32, 1.0] {
        let y = c[1] + t * 0.52;
        m.prism([0.0, 0.0], y - 0.06, y + 0.06, 0.27, 0.27, 12, 0.0, BLACK);
    }
    m.mat = MAT_MATT;
    m
}

/// A pair of stone lanterns, one outside each side of the lane.
pub fn lane_lamps() -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0f32, 1.0] {
        m.place(&japanese::toro(), [s * 5.75, 0.0, 0.0], 0.95);
        m.prism([s * 5.75, 0.0], -1.6, -0.2, 0.5, 0.5, 6, 0.5, STONE);
    }
    m
}

/// Paper lanterns strung over the road between two posts, red and cream by
/// turns, sagging a little: the avenue's, lit after dark.
pub fn festoon() -> Mesh {
    let mut m = Mesh::default();
    let (half, top) = (5.5f32, 5.0f32);
    for s in [-1.0f32, 1.0] {
        m.tube(
            [s * half, -2.0, 0.0],
            [s * half, top + 0.25, 0.0],
            0.075,
            0.06,
            7,
            DARK_WOOD,
        );
        m.prism(
            [s * half, 0.0],
            top + 0.25,
            top + 0.33,
            0.1,
            0.02,
            7,
            0.0,
            BLACK,
        );
    }
    let cord = |x: f32| top - 0.75 * (1.0 - (x / half).powi(2));
    let n = 10;
    let path: Vec<(V3, f32)> = (0..=n)
        .map(|i| {
            let x = -half + 2.0 * half * i as f32 / n as f32;
            ([x, cord(x), 0.0], 0.014)
        })
        .collect();
    m.sweep(&path, 3, |_, _| BLACK);
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for i in 0..9 {
        let x = -4.6 + 9.2 * i as f32 / 8.0;
        let c = [x, cord(x) - 0.34, 0.0];
        m.mat = MAT_LAMP;
        let paper = if i % 2 == 0 { RED_PAPER } else { CREAM_PAPER };
        m.ellipsoid_in(c, axes, [0.2, 0.25, 0.2], 5, 8, paper);
        m.mat = MAT_MATT;
        for t in [-1.0f32, 1.0] {
            let y = c[1] + t * 0.235;
            m.prism([x, 0.0], y - 0.025, y + 0.025, 0.11, 0.11, 6, 0.0, BLACK);
        }
    }
    m
}

/// A rocky islet in the lake, about 18 m across: grass and three old black
/// pines on it, a little shrine gate at the water and a stone lantern.
/// From far off (not `fine`), the same shapes with under a third of the
/// triangles.
pub fn pine_isle(fine: bool) -> Mesh {
    let mut m = Mesh::default();
    let rock = [0.15, 0.145, 0.135];
    for k in 0..13u32 {
        let q = |n: u32| rnd(211, k, n);
        let a = k as f32 * 0.483 + 0.3 * q(1);
        let r = 6.6 + 1.6 * q(2);
        let size = 1.5 + 1.5 * q(3);
        m.boulder(
            [a.cos() * r, -0.3 + 0.5 * q(4), a.sin() * r * 0.72],
            [size * 1.25, size * (0.7 + 0.5 * q(5)), size],
            if fine { 5 } else { 3 },
            if fine { 8 } else { 5 },
            scale(rock, 0.8 + 0.5 * q(6)),
            900 + k,
        );
    }
    m.boulder(
        [0.0, -0.4, 0.0],
        [7.4, 2.5, 5.4],
        if fine { 7 } else { 4 },
        if fine { 14 } else { 9 },
        [0.075, 0.115, 0.035],
        930,
    );
    m.boulder(
        [-1.6, 0.6, -0.8],
        [3.4, 2.4, 2.6],
        6,
        10,
        [0.07, 0.105, 0.033],
        931,
    );
    let pine = if fine {
        japanese::kuromatsu()
    } else {
        japanese::kuromatsu_far()
    };
    for (x, y, z, s, turn) in [
        (-1.9f32, 2.3f32, -0.9f32, 8.6f32, 0.4f32),
        (2.7, 1.3, 0.3, 6.4, 3.7),
        (-4.6, 0.9, 1.1, 4.8, 5.3),
    ] {
        m.place(&turned(&pine, turn), [x, y, z], s);
    }
    m.place(&japanese::torii(), [4.1, 0.75, 3.6], 0.62);
    if fine {
        m.place(&japanese::toro(), [1.2, 1.35, 3.1], 0.85);
    }
    m.mat = MAT_MATT;
    m
}

/// A pleasure boat: a long, low wooden hull rising at its bow, a roofed
/// cabin with paper screens and red lanterns along its eaves. 9 m long.
pub fn boat() -> Mesh {
    let mut m = Mesh::default();
    let n = 12;
    let wood = [0.2, 0.115, 0.06];
    let st = |i: usize| {
        let t = -1.0 + 2.0 * i as f32 / n as f32;
        let w = 1.05 * (1.0 - t.abs().powf(2.8)).max(0.06);
        let sheer = 0.5 + 0.75 * t.max(0.0).powi(3) + 0.3 * (-t).max(0.0).powi(3);
        (t * 4.5, w, sheer)
    };
    for i in 0..n {
        let ((xa, wa, ya), (xb, wb, yb)) = (st(i), st(i + 1));
        for s in [-1.0f32, 1.0] {
            let p = |x: f32, w: f32, y: f32| [x, y, s * w];
            let mut quad = |a: V3, b: V3, c: V3, d: V3, col: V3| {
                if s > 0.0 {
                    m.quad(a, b, c, d, col);
                } else {
                    m.quad(b, a, d, c, col);
                }
            };
            quad(
                p(xa, wa * 0.72, -0.4),
                p(xb, wb * 0.72, -0.4),
                p(xb, wb, yb),
                p(xa, wa, ya),
                wood,
            );
            quad(
                p(xa, wa + 0.03, ya - 0.13),
                p(xb, wb + 0.03, yb - 0.13),
                p(xb, wb + 0.03, yb),
                p(xa, wa + 0.03, ya),
                RED_PAPER,
            );
            quad(
                p(xa, wa, ya),
                p(xb, wb, yb),
                p(xb, 0.0, yb - 0.1),
                p(xa, 0.0, ya - 0.1),
                scale(wood, 1.3),
            );
        }
    }
    for x in [-2.9f32, -1.45, 0.0, 1.45] {
        for z in [-0.82f32, 0.82] {
            m.cuboid(
                [x - 0.05, 0.4, z - 0.05],
                [x + 0.05, 1.95, z + 0.05],
                DARK_WOOD,
            );
        }
    }
    m.mat = MAT_PAPER;
    m.cuboid([-2.85, 0.5, -0.76], [1.4, 1.45, 0.76], [0.66, 0.6, 0.48]);
    m.mat = MAT_MATT;
    let roof = |x: f32| 2.02 + 0.03 * (x + 0.7).powi(2);
    for i in 0..6 {
        let (xa, xb) = (-3.4 + 0.9 * i as f32, -2.5 + 0.9 * i as f32);
        for s in [-1.0f32, 1.0] {
            let p = |x: f32, z: f32, y: f32| [x, roof(x) + y, s * z];
            let (a, b, c, d) = (
                p(xa, 1.18, -0.12),
                p(xb, 1.18, -0.12),
                p(xb, 0.0, 0.28),
                p(xa, 0.0, 0.28),
            );
            if s > 0.0 {
                m.quad(a, b, c, d, SLATE);
                m.quad(b, a, d, c, scale(SLATE, 0.6));
            } else {
                m.quad(b, a, d, c, SLATE);
                m.quad(a, b, c, d, scale(SLATE, 0.6));
            }
        }
    }
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m.mat = MAT_LAMP;
    for k in 0..6 {
        let x = -3.1 + 0.88 * k as f32;
        for z in [-1.16f32, 1.16] {
            m.ellipsoid_in(
                [x, roof(x) - 0.34, z],
                axes,
                [0.13, 0.17, 0.13],
                4,
                6,
                RED_PAPER,
            );
        }
    }
    m.mat = MAT_MATT;
    m
}

/// Paper lanterns set afloat on the lake, a score of them drifting apart
/// over 60 m of water: each a lit paper box on a little raft.
pub fn floating_lanterns() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..20u32 {
        let q = |n: u32| rnd(307, k, n);
        let a = k as f32 * 2.399_963;
        let r = 29.0 * ((k as f32 + 0.5 * q(1)) / 20.0).sqrt();
        let (x, z) = (a.cos() * r + 3.0 * q(2), a.sin() * r + 3.0 * q(3));
        let (w, h) = (0.2 + 0.05 * q(4), 0.46 + 0.12 * q(5));
        m.cuboid(
            [x - w * 1.5, -0.04, z - w * 1.5],
            [x + w * 1.5, 0.05, z + w * 1.5],
            DARK_WOOD,
        );
        m.mat = MAT_LAMP;
        let glow = if q(6) < 0.25 {
            [0.6, 0.12, 0.05]
        } else {
            [0.62, 0.3, 0.085]
        };
        m.cuboid([x - w, 0.05, z - w], [x + w, h, z + w], glow);
        m.mat = MAT_MATT;
    }
    m
}

/// The castle's keep: a great battered stone base, its courses showing, and
/// on it five white storeys, each smaller than the one below, under grey
/// tiled roofs with swept eaves, gables in the broad roofs, dark windows
/// lit after dark, and a pair of gilded fish on the topmost ridge. About
/// 42 m from the grass to the ridge, and as wide again at its foot.
pub fn castle() -> Mesh {
    let mut m = Mesh::default();
    // The base, curving steeper as it rises.
    let (y0, y1, r0, r1) = (-16.0f32, 11.0f32, 25.0f32, 12.4f32);
    let courses = 18;
    let across = 14;
    let out = |t: f32| r1 + (r0 - r1) * (1.0 - t).powf(1.7);
    for (n, (dx, dz)) in [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        let p = |u: f32, t: f32| {
            let r = out(t);
            [dx * r - dz * u * r, y0 + (y1 - y0) * t, dz * r + dx * u * r]
        };
        for j in 0..courses {
            let (t0, t1) = (j as f32 / courses as f32, (j + 1) as f32 / courses as f32);
            let shift = 0.5 * (j % 2) as f32;
            for i in 0..=across {
                let u = |i: f32| (-1.0 + 2.0 * (i - shift) / across as f32).clamp(-1.0, 1.0);
                let (a, b) = (u(i as f32), u(i as f32 + 1.0));
                if b - a < 1e-3 {
                    continue;
                }
                let v = 0.72 + 0.62 * rnd(401 + n as u32, j as u32, i as u32);
                let warm = 0.94 + 0.12 * rnd(409 + n as u32, j as u32, i as u32);
                let c = [
                    STONE[0] * v * 1.25 * warm,
                    STONE[1] * v * 1.22,
                    STONE[2] * v * 1.18,
                ];
                m.quad(p(b, t0), p(a, t0), p(a, t1), p(b, t1), c);
            }
        }
    }
    m.cuboid([-r1, y1 - 0.3, -r1], [r1, y1 + 0.02, r1], scale(STONE, 1.2));
    let white = [0.74, 0.73, 0.7];
    let mut roofs = Mesh::default();
    let mut y = y1;
    let storeys = [
        (10.4f32, 4.2f32),
        (8.9, 3.5),
        (7.3, 3.2),
        (5.7, 3.0),
        (4.2, 3.1),
    ];
    for (k, &(b, h)) in storeys.iter().enumerate() {
        m.mat = MAT_MATT;
        m.cuboid([-b, y, -b], [b, y + h, b], white);
        // Boarded dark along the foot of the walls.
        m.cuboid(
            [-b - 0.06, y, -b - 0.06],
            [b + 0.06, y + h * 0.3, b + 0.06],
            [0.06, 0.055, 0.05],
        );
        // Windows in pairs behind upright bars.
        let pairs = (b / 2.1) as i32;
        for i in 0..pairs {
            let u = (i as f32 - (pairs - 1) as f32 / 2.0) * 2.0 * b / pairs as f32;
            for e in [-0.5f32, 0.5] {
                let c = u + e;
                let (w0, w1) = (y + h * 0.42, y + h * 0.78);
                m.mat = MAT_PAPER;
                let glass = [0.05, 0.045, 0.04];
                m.cuboid([c - 0.33, w0, -b - 0.05], [c + 0.33, w1, b + 0.05], glass);
                m.cuboid([-b - 0.05, w0, c - 0.33], [b + 0.05, w1, c + 0.33], glass);
                m.mat = MAT_MATT;
                m.cuboid([c - 0.05, w0, -b - 0.09], [c + 0.05, w1, b + 0.09], white);
                m.cuboid([-b - 0.09, w0, c - 0.05], [b + 0.09, w1, c + 0.05], white);
            }
        }
        let last = k + 1 == storeys.len();
        let next = if last { 1.5 } else { storeys[k + 1].0 };
        let eave = y + h - 0.1;
        let top = eave + if last { 2.5 } else { 1.9 };
        roofs.temple_roof(eave, b + 1.75, top, next, 0.75, 0.6, 0.4);
        // Gables rising out of the broad roofs, on two sides or all four.
        if k == 0 || k == 2 {
            for q in 0..4 {
                if k == 2 && q % 2 == 1 {
                    continue;
                }
                let (w, t) = (b * 0.46, 3.1 + 0.3 * b * 0.3);
                let front = b + 1.1;
                let mut g = Mesh::default();
                let (l, r, a) = (
                    [-w, eave + 0.55, front],
                    [w, eave + 0.55, front],
                    [0.0, eave + 0.55 + t, front],
                );
                g.tri(l, r, a, white);
                let back = |p: V3| [p[0], p[1], next - 0.4];
                let lift = |p: V3, dx: f32, dz: f32| [p[0] + dx, p[1] - 0.12, p[2] + dz];
                let (l2, r2, a2) = (
                    lift(l, -0.7, 0.55),
                    lift(r, 0.7, 0.55),
                    [0.0, a[1] + 0.32, front + 0.55],
                );
                g.mat = MAT_GLOSS;
                g.quad(l2, a2, back(a2), back(l2), SLATE);
                g.quad(a2, r2, back(r2), back(a2), scale(SLATE, 0.9));
                g.quad(a2, l2, back(l2), back(a2), scale(SLATE, 0.5));
                g.quad(r2, a2, back(a2), back(r2), scale(SLATE, 0.5));
                for (p, s) in [(l2, 1.0f32), (r2, -1.0)] {
                    // White barge boards along the gable's edges.
                    g.mat = MAT_MATT;
                    let d = [0.0, -0.36, 0.0];
                    if s > 0.0 {
                        g.quad(add(p, d), add(a2, d), a2, p, PLASTER);
                    } else {
                        g.quad(add(a2, d), add(p, d), p, a2, PLASTER);
                    }
                }
                m.place(
                    &turned(&g, q as f32 * std::f32::consts::FRAC_PI_2),
                    [0.0; 3],
                    1.0,
                );
            }
        }
        y = top - 0.35;
    }
    // The temple's colours made the castle's: tiles grey, all that was
    // vermilion white, the undersides pale.
    recolour(&mut roofs, |c| {
        if c[0] > 2.4 * c[1] {
            let k = if c[0] > 0.3 { 0.95 } else { 0.42 };
            scale(PLASTER, k)
        } else if c[1] > 1.6 * c[0] {
            scale(SLATE, c[1] / TILE[1])
        } else {
            c
        }
    });
    m.v.extend(roofs.v);
    // The topmost ridge, with a gable at each end, and the fish on it.
    m.mat = MAT_GLOSS;
    let (ry, hx) = (y + 0.3, 3.0f32);
    for s in [-1.0f32, 1.0] {
        let (a, b, c, d) = (
            [-hx, ry, s * 1.6],
            [hx, ry, s * 1.6],
            [hx, ry + 1.7, 0.0],
            [-hx, ry + 1.7, 0.0],
        );
        if s > 0.0 {
            m.quad(a, b, c, d, SLATE);
        } else {
            m.quad(b, a, d, c, SLATE);
        }
        let x = s * (hx - 0.25);
        let (p, q, t) = ([x, ry, 1.5], [x, ry, -1.5], [x, ry + 1.6, 0.0]);
        if s > 0.0 {
            m.tri(p, q, t, white);
        } else {
            m.tri(q, p, t, white);
        }
        let f = s * (hx - 0.35);
        m.sweep(
            &[
                ([f, ry + 1.6, 0.0], 0.3),
                ([f - s * 0.05, ry + 2.1, 0.0], 0.26),
                ([f + s * 0.15, ry + 2.7, 0.0], 0.15),
                ([f - s * 0.25, ry + 3.3, 0.0], 0.03),
            ],
            6,
            |_, _| GOLD,
        );
    }
    m.cuboid(
        [-hx - 0.1, ry + 1.6, -0.2],
        [hx + 0.1, ry + 1.95, 0.2],
        scale(SLATE, 0.7),
    );
    m.mat = MAT_MATT;
    m
}

// ---- where they stand -------------------------------------------------------

/// Every landmark of the route `geo` is.
pub fn place(geo: &RouteGeo, water_side: f64) -> Vec<Wonder> {
    let route = &geo.route;
    let seed = route.seed;
    let mut out: Vec<Wonder> = Vec::new();
    let beside = |d: f64, side: f64, off: f64| {
        let p = route.at(d);
        (
            p.x + side * off * p.heading.cos(),
            p.z - side * off * p.heading.sin(),
        )
    };
    for s in geo.stretches.iter() {
        let (model, step, reach) = match s.kind {
            Kind::Gates => (wonders::LANE_GATE, LANE_STEP, 7.0),
            Kind::Cherries => (wonders::FESTOON, 44.0, 6.5),
            Kind::Bamboo | Kind::Lindens => continue,
        };
        let n = ((s.to - s.from) / step) as usize;
        for k in 0..n {
            let d = s.from + (k as f64 + 0.5) * step;
            // The kilometres have gates of their own.
            if (d / 1000.0 - (d / 1000.0).round()).abs() < 0.012 {
                continue;
            }
            let p = route.at(d);
            out.push(Wonder {
                keep: 0.0,
                model,
                at: [p.x, p.ele, p.z],
                rot: -p.heading as f32,
                scale: [1.0; 2],
                reach,
            });
        }
    }
    for s in geo.stretches.iter().filter(|s| s.kind == Kind::Gates) {
        let mut stand = |model, d: f64, reach| {
            let p = route.at(d);
            out.push(Wonder {
                keep: 0.0,
                model,
                at: [p.x, p.ele, p.z],
                rot: -p.heading as f32,
                scale: [1.0; 2],
                reach,
            });
        };
        let n = ((s.to - s.from) / LANE_STEP) as usize;
        let ends = [s.from - 1.6, s.from + (n as f64) * LANE_STEP + 1.6];
        for d in ends {
            // (Not into a kilometre's gate.)
            if (d / 1000.0 - (d / 1000.0).round()).abs() > 0.012 {
                stand(wonders::LANE_HEAD, d, 8.5);
            }
        }
        for k in (2..n).step_by(4) {
            stand(wonders::LANE_LAMPS, s.from + k as f64 * LANE_STEP, 7.0);
        }
    }
    if let Some(level) = geo.water_level {
        // The great gates: off the shore, facing the road, one soon after
        // the first cherries and then one every five kilometres or so.
        let mut d = 620.0;
        while d < route.length - 200.0 {
            let mut spot = None;
            'look: for ahead in 0..12 {
                for off in [85.0, 100.0, 120.0, 70.0] {
                    let at = d + 40.0 * ahead as f64;
                    let (x, z) = beside(at, water_side, off);
                    if geo.sample(x, z).water && geo.nearest(x, z).dist > 60.0 {
                        spot = Some((at, x, z));
                        break 'look;
                    }
                }
            }
            if let Some((at, x, z)) = spot {
                out.push(Wonder {
                    keep: 0.0,
                    model: wonders::GREAT_TORII,
                    at: [x, level + 0.4, z],
                    rot: (std::f64::consts::FRAC_PI_2 - route.at(at).heading) as f32,
                    scale: [3.1; 2],
                    reach: 19.0,
                });
            }
            d += 4600.0 + 900.0 * Rng::new(d as i64, 3, seed + 41).next();
        }
        let clear_of_gates = |out: &[Wonder], x: f64, z: f64, r: f64| {
            out.iter()
                .filter(|w| w.model == wonders::GREAT_TORII)
                .all(|w| (x - w.at[0]).hypot(z - w.at[2]) > r)
        };
        // Islets, boats and floating lanterns, a cell of the lake each.
        for (model, size, share, near, far, reach, clear) in [
            (wonders::PINE_ISLE, 420.0, 0.62, 110.0, 1500.0, 13.0, 170.0),
            (wonders::BOAT, 260.0, 0.34, 45.0, 900.0, 5.0, 45.0),
            (wonders::LANTERNS, 80.0, 0.6, 38.0, 230.0, 34.0, 0.0),
        ] {
            let mut seen = std::collections::HashSet::new();
            let mut d = 0.0;
            while d < route.length {
                let mut off = near;
                while off < far {
                    let (x, z) = beside(d, water_side, off);
                    let cell = ((x / size).floor() as i64, (z / size).floor() as i64);
                    off += size * 0.5;
                    if !seen.insert(cell) {
                        continue;
                    }
                    let mut rng = Rng::new(cell.0, cell.1, seed + 50 + model as u64);
                    if rng.next() > share {
                        continue;
                    }
                    let x = (cell.0 as f64 + 0.15 + 0.7 * rng.next()) * size;
                    let z = (cell.1 as f64 + 0.15 + 0.7 * rng.next()) * size;
                    let dist = geo.nearest(x, z).dist;
                    if dist < near || dist > far + size || !geo.sample(x, z).water {
                        continue;
                    }
                    if !clear_of_gates(&out, x, z, clear) {
                        continue;
                    }
                    let s = if model == wonders::PINE_ISLE {
                        1.0 + 0.9 * rng.next() as f32
                    } else {
                        1.0
                    };
                    out.push(Wonder {
                        keep: 0.0,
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
    }
    // The castle: on the best rise near the road, looking down on it, well
    // back on the land's side; another on a long route, far from the first.
    let mut castles: Vec<[f64; 2]> = Vec::new();
    for _ in 0..(1 + (route.length / 16000.0) as usize).min(3) {
        let mut best: Option<(f64, [f64; 3])> = None;
        let mut d = 900.0;
        while d < route.length - 100.0 {
            for side in [-1.0, 1.0] {
                for off in [190.0, 250.0, 320.0] {
                    let (x, z) = beside(d, side, off);
                    let near = geo.nearest(x, z);
                    let smp = geo.sample(x, z);
                    if smp.water || near.dist < 0.85 * off {
                        continue;
                    }
                    if castles.iter().any(|c| (c[0] - x).hypot(c[1] - z) < 5000.0) {
                        continue;
                    }
                    // Its base takes up a slope, but not a cliff.
                    let round = (0..8).map(|k| {
                        let a = k as f64 * TAU / 8.0;
                        geo.sample(x + 32.0 * a.cos(), z + 32.0 * a.sin())
                    });
                    let (mut lo, mut hi, mut wet) = (smp.h, smp.h, false);
                    for g in round {
                        lo = lo.min(g.h);
                        hi = hi.max(g.h);
                        wet |= g.water;
                    }
                    if wet || hi - lo > 16.0 {
                        continue;
                    }
                    let rise = smp.h - route.at(d).ele;
                    let score = rise.min(45.0) - 0.8 * (hi - lo) - 0.02 * off;
                    if best.is_none_or(|b| score > b.0) {
                        best = Some((score, [x, hi, z]));
                    }
                }
            }
            d += 110.0;
        }
        let Some((_, at)) = best else { break };
        castles.push([at[0], at[2]]);
        let near = route.at(geo.nearest(at[0], at[2]).d);
        out.push(Wonder {
            keep: 0.0,
            model: wonders::CASTLE,
            at: [at[0], at[1] - 1.0, at[2]],
            rot: (std::f64::consts::FRAC_PI_2 - near.heading) as f32 + 0.35,
            scale: [1.45; 2],
            reach: 61.0,
        });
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
            .filter(|r| r.scenery == Scenery::Japan)
            .collect();
        for shape in crate::route::Shape::ALL {
            for (seed, km) in [(1, 5), (2, 15), (4, 30)] {
                let r = RandomRoute {
                    seed,
                    scenery: Scenery::Japan,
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
    fn the_lake_route_has_its_landmarks() {
        let geo = RouteGeo::new(&routes()[0]);
        for (model, lo, hi) in [
            (wonders::GREAT_TORII, 2, 4),
            (wonders::LANE_GATE, 40, 130),
            (wonders::FESTOON, 20, 120),
            (wonders::PINE_ISLE, 4, 40),
            (wonders::BOAT, 5, 80),
            (wonders::LANTERNS, 30, 500),
            (wonders::CASTLE, 1, 1),
        ] {
            let n = geo.wonders.iter().filter(|w| w.model == model).count();
            println!("model {model}: {n}");
            assert!((lo..=hi).contains(&n), "model {model}: {n}");
        }
        for s in geo.stretches.iter() {
            println!("{:?} {:.0} to {:.0}", s.kind, s.from, s.to);
        }
    }

    /// Nothing stands on any stretch of road but the gates and strings of
    /// lanterns it runs through, and those stand clear of it.
    #[test]
    fn the_road_is_clear() {
        for r in routes() {
            let geo = RouteGeo::new(&r);
            for w in geo.wonders.iter() {
                let over = [
                    wonders::LANE_GATE,
                    wonders::LANE_HEAD,
                    wonders::LANE_LAMPS,
                    wonders::FESTOON,
                ]
                .contains(&w.model);
                for p in r.points() {
                    let (dx, dz) = (p.x - w.at[0], p.z - w.at[2]);
                    let off = dx.hypot(dz);
                    let ok = if over {
                        // Its posts, `across` either side of the road it is on.
                        let (s, c) = (-w.rot as f64).sin_cos();
                        let (across, along) = (dx * c - dz * s, dx * s + dz * c);
                        along.abs() > 2.0 || !(1.2..7.5).contains(&across.abs())
                    } else {
                        off > 4.0 + 0.8 * w.reach as f64
                    };
                    assert!(ok, "{}: {w:?}, {off:.0} m from the road", r.name);
                }
            }
        }
    }

    #[test]
    fn models_are_well_formed_and_within_budget() {
        for (name, m, budget) in [
            ("great gate", great_torii(), 2200),
            ("road gate", road_gate(), 1100),
            ("lane gate", lane_gate(), 1800),
            ("lane gate far off", lane_gate_far(), 400),
            ("lane's end", lane_head(), 4600),
            ("lane lanterns", lane_lamps(), 1200),
            ("lanterns on a string", festoon(), 1500),
            ("pine isle", pine_isle(true), 12000),
            ("pine isle far off", pine_isle(false), 3600),
            ("boat", boat(), 900),
            ("floating lanterns", floating_lanterns(), 500),
            ("castle", castle(), 12000),
            ("bamboo", japanese::bamboo(), 2700),
            ("cherry", japanese::sakura(), 4000),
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
