//! The rider's body: made once and bent by a skeleton on the graphics card.
//!
//! The body and face are a real human's shape: MakeHuman's base mesh (CC0,
//! see `assets/rider/README.md`), shaped as a lean young man. It is bent
//! from standing into the riding pose with its own skin weights gathered
//! onto our 17 bones, and the kit is painted on as it stands (sleeve hems,
//! collar, zip, pockets, side panels, bib shorts and grippers, socks).
//! The shoes, gloved hands, helmet and its straps are sculpted as signed
//! distance fields and meshed with a surface net; the sunglasses are made
//! directly. Each frame only the 17 bones move, following the pose in
//! `mesh::joints`.

use super::math::*;
use super::mesh::{joints, Frame, Joints, RiderPose, MAT_GLOSS, SHOULDER_AT};

pub const BONES: usize = 17;
pub const PELVIS: usize = 0;
pub const SPINE: usize = 1;
pub const CHEST: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
/// Per side, right then left.
pub const THIGH: [usize; 2] = [5, 8];
pub const SHIN: [usize; 2] = [6, 9];
pub const FOOT: [usize; 2] = [7, 10];
pub const UPPER_ARM: [usize; 2] = [11, 14];
pub const FOREARM: [usize; 2] = [12, 15];
pub const HAND: [usize; 2] = [13, 16];

/// Skin and fabric get their own shading in `OBJECT_FS`.
pub const MAT_SKIN: f32 = 6.0;
pub const MAT_FABRIC: f32 = 7.0;
/// The shorts' Lycra: fabric with a satin sheen.
pub const MAT_LYCRA: f32 = 7.25;

/// Floats per vertex: position, normal, colour, material, four bone
/// indices and four weights.
pub const STRIDE: usize = 18;

/// What a part of the body is covered in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    Skin,
    Hair,
    Jersey,
    JerseyDark,
    /// The kit's second colour (the helmet's): the jersey's shoulder
    /// panels and the stripe down the shorts.
    Panel,
    Accent,
    Zip,
    Shorts,
    Gripper,
    Sock,
    Shoe,
    Sole,
    Dial,
    Glove,
    Helmet,
    Vent,
    HelmetAccent,
    Lens,
    Lips,
    Strap,
    Buckle,
    EyeWhite,
    Iris,
    Frame,
}

/// The kit's colours the rider chooses: jersey, helmet, gloves, socks and
/// shoes (linear).
pub type Kit = [V3; 5];
pub const JERSEY: usize = 0;
pub const HELMET: usize = 1;
pub const GLOVES: usize = 2;
pub const SOCKS: usize = 3;
pub const SHOES: usize = 4;

/// The kit as it was before riders chose it (the jersey is filled in).
pub const DEFAULT_KIT: Kit = [
    [0.84, 0.33, 0.13],
    [0.86, 0.86, 0.88],
    [0.022, 0.022, 0.026],
    [0.82, 0.82, 0.82],
    [0.86, 0.86, 0.87],
];

/// A colour in the kit's slot `slot`, `share` of its brightness: kept in
/// the body's vertices as (-share, slot, 0) and filled in when drawn
/// (`kit_colour`, and the skinned shader).
const fn kit(slot: usize, share: f32) -> V3 {
    [-share, slot as f32, 0.0]
}

/// A body vertex's colour, with a kit colour filled in from `kit` (the
/// Model Lab's; the app's shader does the same).
#[allow(dead_code)]
pub fn kit_colour(col: V3, kit: &Kit) -> V3 {
    if col[0] < 0.0 {
        scale(kit[(col[1] + 0.5) as usize % 5], -col[0])
    } else {
        col
    }
}

impl Paint {
    /// Colour and material. Kit colours (the jersey, helmet, gloves, socks
    /// and shoes) are filled in when drawn: see `kit`.
    fn look(self) -> (V3, f32) {
        let fabric = MAT_FABRIC;
        match self {
            Paint::Skin => ([0.56, 0.34, 0.23], MAT_SKIN),
            Paint::Hair => ([0.045, 0.032, 0.024], fabric),
            Paint::Jersey => (kit(JERSEY, 1.0), fabric),
            Paint::JerseyDark => (kit(JERSEY, 0.42), fabric),
            Paint::Panel => (kit(HELMET, 1.0), fabric),
            Paint::Accent => ([0.82, 0.82, 0.82], fabric),
            Paint::Zip => ([0.03, 0.03, 0.035], MAT_GLOSS),
            Paint::Shorts => ([0.014, 0.014, 0.018], MAT_LYCRA),
            Paint::Gripper => ([0.06, 0.06, 0.066], MAT_LYCRA),
            Paint::Sock => (kit(SOCKS, 1.0), fabric),
            Paint::Shoe => (kit(SHOES, 1.0), MAT_GLOSS),
            Paint::Sole => ([0.02, 0.02, 0.022], 0.0),
            Paint::Dial => ([0.03, 0.03, 0.034], MAT_GLOSS),
            Paint::Glove => (kit(GLOVES, 1.0), fabric),
            Paint::Helmet => (kit(HELMET, 1.0), MAT_GLOSS),
            Paint::Vent => ([0.02, 0.02, 0.024], 0.0),
            // A darker shade of the helmet down its middle ridge.
            Paint::HelmetAccent => (kit(HELMET, 0.6), MAT_GLOSS),
            // Mirrored lenses with a cool blue tint, in a black frame.
            Paint::Lens => ([0.05, 0.08, 0.15], MAT_GLOSS),
            Paint::Frame => ([0.012, 0.012, 0.014], MAT_GLOSS),
            Paint::Lips => ([0.52, 0.28, 0.21], MAT_SKIN),
            Paint::Strap => ([0.028, 0.028, 0.032], fabric),
            Paint::Buckle => ([0.035, 0.035, 0.04], MAT_GLOSS),
            Paint::EyeWhite => ([0.62, 0.6, 0.56], MAT_SKIN),
            // The iris and pupil, dark brown.
            Paint::Iris => ([0.035, 0.022, 0.014], MAT_GLOSS),
        }
    }
}

// ---------------------------------------------------------------------
// Shapes

#[derive(Debug, Clone, Copy)]
enum Shape {
    /// A rounded cone from `a` (radius `ra`) to `b` (radius `rb`).
    Cone {
        a: V3,
        b: V3,
        ra: f32,
        rb: f32,
    },
    Ellipsoid {
        c: V3,
        axes: [V3; 3],
        r: V3,
    },
    /// A box with rounded edges.
    Box {
        c: V3,
        axes: [V3; 3],
        half: V3,
        round: f32,
    },
    /// A slot cut a few millimetres into an ellipsoidal shell: between the
    /// ellipsoids `outer` and `inner` (same centre and axes), within `w`
    /// of the plane `side` across, and from `from` to `to` along the first
    /// axis.
    Slot {
        c: V3,
        axes: [V3; 3],
        outer: V3,
        inner: V3,
        side: f32,
        w: f32,
        from: f32,
        to: f32,
    },
}

/// The approximate distance to an ellipsoid with radii `r`, from `q` in
/// its own axes.
fn ellipsoid_dist(q: V3, r: V3) -> f32 {
    let q0 = [q[0] / r[0], q[1] / r[1], q[2] / r[2]];
    let q1 = [q0[0] / r[0], q0[1] / r[1], q0[2] / r[2]];
    let k0 = len(q0);
    let k1 = len(q1).max(1e-9);
    k0 * (k0 - 1.0) / k1
}

fn local(p: V3, c: V3, axes: &[V3; 3]) -> V3 {
    let d = sub(p, c);
    [dot(d, axes[0]), dot(d, axes[1]), dot(d, axes[2])]
}

impl Shape {
    fn dist(&self, p: V3) -> f32 {
        match *self {
            Shape::Cone { a, b, ra, rb } => {
                let ba = sub(b, a);
                let t = (dot(sub(p, a), ba) / dot(ba, ba).max(1e-9)).clamp(0.0, 1.0);
                len(sub(p, add(a, scale(ba, t)))) - (ra + (rb - ra) * t)
            }
            Shape::Ellipsoid { c, axes, r } => ellipsoid_dist(local(p, c, &axes), r),
            Shape::Slot {
                c,
                axes,
                outer,
                inner,
                side,
                w,
                from,
                to,
            } => {
                let q = local(p, c, &axes);
                let band = ellipsoid_dist(q, outer).max(-ellipsoid_dist(q, inner));
                band.max((q[2] - side).abs() - w)
                    .max(from - q[0])
                    .max(q[0] - to)
            }
            Shape::Box {
                c,
                axes,
                half,
                round,
            } => {
                let q = local(p, c, &axes);
                let d = [
                    q[0].abs() - half[0],
                    q[1].abs() - half[1],
                    q[2].abs() - half[2],
                ];
                let out = len([d[0].max(0.0), d[1].max(0.0), d[2].max(0.0)]);
                out + d[0].max(d[1]).max(d[2]).min(0.0) - round
            }
        }
    }

    /// A box around the shape, grown by `m`.
    fn bounds(&self, m: f32) -> (V3, V3) {
        let (c, r) = match *self {
            Shape::Cone { a, b, ra, rb } => {
                let r = ra.max(rb);
                let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
                let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
                return (
                    [lo[0] - r - m, lo[1] - r - m, lo[2] - r - m],
                    [hi[0] + r + m, hi[1] + r + m, hi[2] + r + m],
                );
            }
            Shape::Ellipsoid { c, r, .. } => (c, r[0].max(r[1]).max(r[2])),
            Shape::Box { c, half, round, .. } => (c, len(half) + round),
            Shape::Slot { c, outer, .. } => (c, outer[0].max(outer[1]).max(outer[2])),
        };
        let r = r + m;
        (
            [c[0] - r, c[1] - r, c[2] - r],
            [c[0] + r, c[1] + r, c[2] + r],
        )
    }
}

/// Polynomial smooth minimum: blends two surfaces within `k` of each other.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// How a shape's surface is painted, from a point on it.
type Painter = Box<dyn Fn(V3) -> Paint + Send + Sync>;

/// Bones a part may follow: limbs follow only their own chain, so the
/// right leg never pulls on the left.
type Region = &'static [usize];

struct Part {
    shape: Shape,
    /// Blend with the rest of its group within this distance.
    k: f32,
    paint: Painter,
    region: Region,
    /// Follow this one bone rigidly (shoes, gloves, head and helmet).
    rigid: Option<usize>,
    lo: V3,
    hi: V3,
}

/// Shapes blended together; groups are joined without blending (the
/// helmet sits on the head, it does not melt into it).
struct Group {
    parts: Vec<Part>,
    /// Grooves cut into the group (helmet vents).
    cuts: Vec<Shape>,
    /// Half-spaces the group is clipped to: keep where `dot(p - o, n) < 0`.
    clips: Vec<(V3, V3)>,
    /// Too finely shaped for the body's grid (the hands' fingers): made
    /// on a finer one of its own.
    fine: bool,
}

const FAR: f32 = 1.0;

impl Group {
    fn dist(&self, p: V3) -> (f32, usize, f32) {
        let mut d = FAR;
        let mut nearest = (usize::MAX, f32::MAX);
        for (i, part) in self.parts.iter().enumerate() {
            if p[0] < part.lo[0]
                || p[1] < part.lo[1]
                || p[2] < part.lo[2]
                || p[0] > part.hi[0]
                || p[1] > part.hi[1]
                || p[2] > part.hi[2]
            {
                continue;
            }
            let di = part.shape.dist(p);
            d = smin(d, di, part.k);
            if di.abs() < nearest.1 {
                nearest = (i, di.abs());
            }
        }
        for c in &self.cuts {
            d = d.max(-c.dist(p));
        }
        for (o, n) in &self.clips {
            d = d.max(dot(sub(p, *o), *n));
        }
        (d, nearest.0, nearest.1)
    }
}

/// The sculpture: its groups, and each bone's segment for weighting.
pub struct Sculpt {
    groups: Vec<Group>,
    bones: [(V3, V3); BONES],
    /// While the surface is made: only the fine groups (`Some(true)`), only
    /// the others (`Some(false)`), or all of them.
    pass: std::cell::Cell<Option<bool>>,
}

impl Sculpt {
    /// The groups in the pass being made.
    fn in_pass(&self) -> impl Iterator<Item = &Group> {
        let pass = self.pass.get();
        self.groups
            .iter()
            .filter(move |g| pass.is_none_or(|fine| g.fine == fine))
    }

    /// Distance to the body's surface (negative inside).
    pub fn dist(&self, p: V3) -> f32 {
        self.in_pass().map(|g| g.dist(p).0).fold(FAR, f32::min)
    }

    /// The part whose surface `p` lies on.
    fn part_at(&self, p: V3) -> Option<&Part> {
        let mut best: Option<(&Part, f32)> = None;
        for g in self.in_pass() {
            let (d, i, _) = g.dist(p);
            if i == usize::MAX {
                continue;
            }
            if best.is_none_or(|b| d.abs() < b.1) {
                best = Some((&g.parts[i], d.abs()));
            }
        }
        best.map(|b| b.0)
    }

    fn normal(&self, p: V3) -> V3 {
        let e = 0.0008;
        let d = |o: V3| self.dist(add(p, o));
        norm([
            d([e, 0.0, 0.0]) - d([-e, 0.0, 0.0]),
            d([0.0, e, 0.0]) - d([0.0, -e, 0.0]),
            d([0.0, 0.0, e]) - d([0.0, 0.0, -e]),
        ])
    }

    /// Soft shadowing from nearby surfaces: armpits, between the legs,
    /// under the helmet's rim.
    fn occlusion(&self, p: V3, n: V3) -> f32 {
        let mut occ = 0.0;
        let mut w = 1.0;
        for i in 1..=4 {
            let h = 0.012 * i as f32;
            // (From every group, whichever pass is being made: the chin
            // shades the neck, the collar the chin.)
            let q = add(p, scale(n, h));
            let d = self.groups.iter().map(|g| g.dist(q).0).fold(FAR, f32::min);
            occ += w * (h - d).max(0.0) / h;
            w *= 0.55;
        }
        (1.0 - 0.5 * occ).clamp(0.35, 1.0)
    }

    /// Bone indices and weights for a vertex of `part` at `p`.
    fn weights(&self, part: &Part, p: V3) -> ([f32; 4], [f32; 4]) {
        if let Some(b) = part.rigid {
            return ([b as f32, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
        }
        let mut near: Vec<(usize, f32)> = part
            .region
            .iter()
            .map(|&b| {
                let (a, c) = self.bones[b];
                let ba = sub(c, a);
                let along = dot(sub(p, a), ba) / dot(ba, ba).max(1e-9);
                let t = along.clamp(0.0, 1.0);
                let d = len(sub(p, add(a, scale(ba, t))));
                // Skin in front of the shoulder and hip joints (the top of
                // the shoulder, the side of the hip) belongs to the torso,
                // not to the limb: it must not swing with the arm or leg.
                let limb = UPPER_ARM.contains(&b) || THIGH.contains(&b);
                let behind = if limb {
                    (-along).max(0.0) * len(ba)
                } else {
                    0.0
                };
                (b, d + 1.5 * behind)
            })
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let d0 = near[0].1;
        // Blend over a few centimetres around each joint.
        let mut out: Vec<(usize, f32)> = near
            .iter()
            .take(4)
            .map(|&(b, d)| (b, (-(d - d0) / 0.022).exp()))
            .filter(|&(_, w)| w > 0.02)
            .collect();
        let sum: f32 = out.iter().map(|x| x.1).sum();
        for x in &mut out {
            x.1 /= sum;
        }
        let mut idx = [0.0; 4];
        let mut wt = [0.0; 4];
        for (i, (b, w)) in out.into_iter().enumerate() {
            idx[i] = b as f32;
            wt[i] = w;
        }
        (idx, wt)
    }
}

// ---------------------------------------------------------------------
// The skeleton

/// Each bone's segment (from its joint to the next) in the pose `j`, and
/// the direction its frame keeps to the side.
fn segments(j: &Joints) -> [(V3, V3, V3); BONES] {
    let side = j.body.right;
    let bike_side = j.bike.right;
    let [hf, hu, head_side] = j.head_axes;
    let toe = |k: usize| add(j.ball[k], scale(j.foot_fwd[k], 0.09));
    let mut s = [([0.0; 3], [0.0; 3], side); BONES];
    s[PELVIS] = (j.hips, j.spine(0.3), side);
    s[SPINE] = (j.spine(0.3), j.spine(0.62), side);
    s[CHEST] = (j.spine(0.62), j.shoulders, side);
    s[NECK] = (j.neck_base, sub(j.head, scale(hu, 0.05)), side);
    s[HEAD] = (j.head, add(j.head, scale(hf, 0.1)), head_side);
    for k in 0..2 {
        s[THIGH[k]] = (j.hip[k], j.knee[k], side);
        s[SHIN[k]] = (j.knee[k], j.ankle[k], side);
        s[FOOT[k]] = (j.ankle[k], toe(k), bike_side);
        s[UPPER_ARM[k]] = (j.shoulder[k], j.elbow[k], side);
        s[FOREARM[k]] = (j.elbow[k], j.wrist[k], side);
        s[HAND[k]] = (j.wrist[k], j.grip[k], j.hand_side[k]);
    }
    s
}

/// Each bone's frame in the pose `j`: origin at its joint, x along it.
/// The chest also breathes.
pub fn frames(j: &Joints) -> [M4; BONES] {
    let segs = segments(j);
    let mut out = [[0.0; 16]; BONES];
    for (b, &(a, c, side)) in segs.iter().enumerate() {
        let (x, y, z) = if b == HEAD {
            (j.head_axes[0], j.head_axes[1], j.head_axes[2])
        } else {
            let x = norm(sub(c, a));
            let z = norm(sub(side, scale(x, dot(side, x))));
            (x, cross(z, x), z)
        };
        let (sy, sz) = if b == CHEST {
            (j.chest, j.chest)
        } else {
            (1.0, 1.0)
        };
        out[b] = [
            x[0],
            x[1],
            x[2],
            0.0,
            y[0] * sy,
            y[1] * sy,
            y[2] * sy,
            0.0,
            z[0] * sz,
            z[1] * sz,
            z[2] * sz,
            0.0,
            a[0],
            a[1],
            a[2],
            1.0,
        ];
    }
    out
}

/// Inverse of a frame with orthonormal axes.
fn rigid_inverse(m: &M4) -> M4 {
    let x = [m[0], m[1], m[2]];
    let y = [m[4], m[5], m[6]];
    let z = [m[8], m[9], m[10]];
    let o = [m[12], m[13], m[14]];
    [
        x[0],
        y[0],
        z[0],
        0.0,
        x[1],
        y[1],
        z[1],
        0.0,
        x[2],
        y[2],
        z[2],
        0.0,
        -dot(x, o),
        -dot(y, o),
        -dot(z, o),
        1.0,
    ]
}

/// The pose the body is sculpted in: seated, pedals level, in the body's
/// own space (x forward, y up, z right, the ground under the bottom
/// bracket at the origin).
pub fn rest_pose() -> RiderPose {
    RiderPose {
        pos: [0.0; 3],
        fwd: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        right: [0.0, 0.0, 1.0],
        crank: std::f32::consts::FRAC_PI_2,
        wheel: 0.0,
        jersey: [1.0; 3],
        stand: 0.0,
        tuck: 0.0,
        effort: 0.0,
        time: 0.0,
        breath: 0.0,
    }
}

/// Each bone's rest frame, inverted (what `build` puts in `Skin`).
pub fn rest_inverse() -> [M4; BONES] {
    frames(&joints(&rest_pose())).map(|m| rigid_inverse(&m))
}

/// The matrices that bend the sculpted body into the pose `j`: each bone's
/// frame now, after the inverse of its frame at rest.
pub fn skinning(rest_inverse: &[M4; BONES], j: &Joints) -> [M4; BONES] {
    let now = frames(j);
    let mut out = [[0.0; 16]; BONES];
    for b in 0..BONES {
        out[b] = mul(&now[b], &rest_inverse[b]);
    }
    out
}

// ---------------------------------------------------------------------
// The sculpture

fn part(shape: Shape, k: f32, paint: Painter, region: Region) -> Part {
    let (lo, hi) = shape.bounds(k + 0.03);
    Part {
        shape,
        k,
        paint,
        region,
        rigid: None,
        lo,
        hi,
    }
}

fn rigid(shape: Shape, k: f32, paint: Painter, bone: usize) -> Part {
    Part {
        rigid: Some(bone),
        ..part(shape, k, paint, &[])
    }
}

fn solid(p: Paint) -> Painter {
    Box::new(move |_| p)
}

fn cone(a: V3, b: V3, ra: f32, rb: f32) -> Shape {
    Shape::Cone { a, b, ra, rb }
}

fn ell(c: V3, axes: [V3; 3], r: V3) -> Shape {
    Shape::Ellipsoid { c, axes, r }
}

/// The rider sculpted in the pose `j`.
pub fn sculpt(j: &Joints) -> Sculpt {
    const ARM: [&[usize]; 2] = [&[CHEST, 11, 12, 13], &[CHEST, 14, 15, 16]];

    let mut groups = Vec::new();

    // --- hands (gloved, gripping the hoods) ----------------------------
    let bike = j.bike;
    let mut hands = Group {
        parts: Vec::new(),
        cuts: Vec::new(),
        clips: Vec::new(),
        fine: true,
    };
    for k in 0..2 {
        let s = if k == 0 { 1.0f32 } else { -1.0 };
        // The hand's own frame, as its bone has it: `reach` from the wrist
        // towards the bar, `back` out of the back of the hand, `side`
        // across it (index finger towards little finger on the right hand).
        let g = j.grip[k];
        let reach = norm(sub(g, j.wrist[k]));
        let side = j.hand_side[k];
        let side = norm(sub(side, scale(reach, dot(side, reach))));
        let back = cross(side, reach);
        // The bar runs slantwise across the palm (`mesh::GRIP_SLANT`), from
        // the index finger towards the heel of the hand; the fist closes
        // round it. `along` is the bar, `over` the way the fingers go over
        // it from the back of the hand.
        let (sin, cos) = super::mesh::GRIP_SLANT.sin_cos();
        let along = norm(sub(scale(side, s * cos), scale(reach, sin)));
        let over = norm(sub(reach, scale(along, dot(reach, along))));
        let ax = [reach, back, side];
        // A point of the fist: `o` over the bar, `b` out of the back of the
        // hand, `a` along the bar from the index finger towards the little
        // finger (`along` runs that way on either hand: the left's is the
        // right's mirrored).
        let at = |o: f32, b: f32, a: f32| {
            add(g, add(add(scale(over, o), scale(back, b)), scale(along, a)))
        };
        // The radius of the bar it closes round (the hood's, or the bar's
        // with its tape), glove included.
        let bar = 0.0165;
        // The back of the gloved hand, over the bar and back to the wrist:
        // flat, as a hand is (about 8 cm across the knuckles).
        hands.parts.push(rigid(
            ell(
                add(g, add(scale(back, bar + 0.006), scale(reach, -0.026))),
                ax,
                [0.044, 0.0095, 0.037],
            ),
            0.006,
            solid(Paint::Glove),
            HAND[k],
        ));
        // The heel of the hand, round the near side of the bar.
        hands.parts.push(rigid(
            ell(at(-bar - 0.005, 0.0, 0.014), ax, [0.011, 0.014, 0.02]),
            0.006,
            solid(Paint::Glove),
            HAND[k],
        ));
        // Four fingers over the bar: over its far side and hanging down in
        // front of it, curling in a little at the tips, as fingers drape
        // over a hood and the brake lever behind them (and hook round a
        // bar); gloved to the first joint, bare beyond (fingerless gloves).
        // Index finger first.
        // Each finger about 16 mm thick and the next 19 mm along, so they
        // read as four (the little finger thinner and shorter).
        for (i, (a, long)) in [
            (-0.0285f32, 0.95f32),
            (-0.0095, 1.0),
            (0.0095, 0.96),
            (0.0275, 0.8),
        ]
        .into_iter()
        .enumerate()
        {
            let r = [0.0082, 0.0084, 0.008, 0.0071][i];
            let ring = bar + r;
            let knuckle = at(0.003, bar + 0.005, a);
            let first = at(ring * 0.95, 0.002, a * 1.02);
            let second = at(ring * 1.05, -0.024 * long, a * 1.03);
            let tip = at(ring * 0.75, -0.044 * long, a * 1.03);
            for (p, q, ra, rb, paint) in [
                (knuckle, first, r, r * 0.95, Paint::Glove),
                (first, second, r * 0.95, r * 0.88, Paint::Skin),
                (second, tip, r * 0.88, r * 0.8, Paint::Skin),
            ] {
                hands
                    .parts
                    .push(rigid(cone(p, q, ra, rb), 0.002, solid(paint), HAND[k]));
            }
        }
        // The thumb, from the heel of the hand round the other way, under
        // the bar to meet the fingers.
        let root = at(-0.03, bar * 0.5, -0.036);
        let mid = at(-bar - 0.008, -0.004, -0.04);
        let tip = at(-0.006, -bar - 0.006, -0.036);
        hands.parts.push(rigid(
            cone(root, mid, 0.011, 0.0095),
            0.006,
            solid(Paint::Glove),
            HAND[k],
        ));
        hands.parts.push(rigid(
            cone(mid, tip, 0.0095, 0.008),
            0.004,
            solid(Paint::Skin),
            HAND[k],
        ));
        // The wrist, joining the forearm.
        hands.parts.push(part(
            cone(
                j.wrist[k],
                add(g, add(scale(back, bar + 0.006), scale(reach, -0.048))),
                0.024,
                0.021,
            ),
            0.02,
            solid(Paint::Glove),
            ARM[k],
        ));
    }
    groups.push(hands);

    // --- shoes ---------------------------------------------------------
    let mut shoes = Group {
        parts: Vec::new(),
        cuts: Vec::new(),
        clips: Vec::new(),
        fine: false,
    };
    for k in 0..2 {
        let (b, f, n) = (j.ball[k], j.foot_fwd[k], j.foot_up[k]);
        let s = if k == 0 { 1.0f32 } else { -1.0 };
        let ax = [f, n, bike.right];
        let on = |x: f32, y: f32, w: f32| {
            add(b, add(scale(f, x), add(scale(n, y), scale(bike.right, w))))
        };
        let shoe = |shape: Shape, k2: f32, p: Paint| rigid(shape, k2, solid(p), FOOT[k]);
        // White uppers with dark details.
        let upper = |shape: Shape, k2: f32| {
            let paint: Painter = Box::new(move |p| {
                let q = sub(p, b);
                let (x, y) = (dot(q, f), dot(q, n));
                // The rim of the ankle opening, and a strap across the
                // forefoot.
                if (x < -0.1 && y > 0.072 + (x + 0.1) * -0.25)
                    || ((-0.012..0.006).contains(&(x + 0.02 * y)) && y > 0.03)
                {
                    Paint::Dial
                } else {
                    Paint::Shoe
                }
            });
            rigid(shape, k2, paint, FOOT[k])
        };
        // Low, narrow toe; the forefoot over the cleat; the instep rising
        // to the ankle; the heel cup.
        shoes.parts.push(upper(
            ell(on(0.05, 0.019, 0.0), ax, [0.045, 0.019, 0.034]),
            0.02,
        ));
        shoes.parts.push(upper(
            ell(on(-0.01, 0.026, 0.0), ax, [0.062, 0.024, 0.039]),
            0.02,
        ));
        shoes.parts.push(upper(
            Shape::Box {
                c: on(-0.065, 0.03, 0.0),
                axes: ax,
                half: [0.065, 0.012, 0.019],
                round: 0.016,
            },
            0.02,
        ));
        shoes.parts.push(upper(
            ell(on(-0.085, 0.042, 0.0), ax, [0.058, 0.03, 0.034]),
            0.02,
        ));
        shoes.parts.push(upper(
            ell(on(-0.135, 0.043, 0.0), ax, [0.037, 0.04, 0.032]),
            0.02,
        ));
        shoes.parts.push(shoe(
            Shape::Box {
                c: on(-0.043, 0.003, 0.0),
                axes: ax,
                half: [0.112, 0.004, 0.033],
                round: 0.005,
            },
            0.004,
            Paint::Sole,
        ));
        // The dial on the instep and the heel tab.
        shoes.parts.push(shoe(
            ell(on(-0.075, 0.072, s * 0.012), ax, [0.013, 0.009, 0.013]),
            0.004,
            Paint::Dial,
        ));
        shoes.parts.push(shoe(
            Shape::Box {
                c: on(-0.172, 0.052, 0.0),
                axes: ax,
                half: [0.004, 0.022, 0.01],
                round: 0.003,
            },
            0.004,
            Paint::Dial,
        ));
    }
    groups.push(shoes);

    // --- head ----------------------------------------------------------
    let h = j.head;
    let hax = j.head_axes;
    let [hf, hu, hr] = hax;
    // (In the head's terms, at the size the helmet was drawn for.)
    let on = |f: f32, u: f32, r: f32| {
        let (f, u, r) = (f * HEAD_SCALE, u * HEAD_SCALE, r * HEAD_SCALE);
        add(h, add(scale(hf, f), add(scale(hu, u), scale(hr, r))))
    };

    // --- helmet: a shell with vents, the rim sloping down at the back ---
    let mut helmet = Group {
        parts: Vec::new(),
        cuts: Vec::new(),
        clips: Vec::new(),
        fine: true,
    };
    // A road helmet: longer than it is wide, coming low over the brow and
    // the back of the skull, with a short tail. Vents in three rows each
    // side of a solid middle ridge, following the shell's curve from the
    // brow to the back; each row in three, as a road helmet's are: ports
    // opening through the front edge, wide vents over the crown, exhausts
    // at the back.
    let shell_c = on(0.004, 0.022, 0.0);
    let shell_r = [0.124f32, 0.102, 0.1].map(|x| x * HEAD_SCALE);
    let vents: Vec<Shape> = [
        (
            0.022f32,
            0.0062,
            [(0.078f32, 0.135f32), (-0.025, 0.045), (-0.15, -0.075)],
        ),
        (
            0.047,
            0.0056,
            [(0.072, 0.125), (-0.02, 0.04), (-0.135, -0.068)],
        ),
        (
            0.07,
            0.0044,
            [(0.062, 0.105), (-0.012, 0.03), (-0.105, -0.058)],
        ),
    ]
    .iter()
    .flat_map(|&(r, w, spans)| {
        [r, -r].into_iter().flat_map(move |r| {
            spans.map(|(from, to)| Shape::Slot {
                c: shell_c,
                axes: hax,
                outer: [shell_r[0] + 0.02, shell_r[1] + 0.02, shell_r[2] + 0.02],
                inner: [shell_r[0] - 0.008, shell_r[1] - 0.008, shell_r[2] - 0.008],
                side: r * HEAD_SCALE,
                w: w * HEAD_SCALE,
                from: from * HEAD_SCALE,
                to: to * HEAD_SCALE,
            })
        })
    })
    .collect();
    // Over each ear the rim arches up, clear of it.
    let ears: Vec<Shape> = [1.0f32, -1.0]
        .map(|s| {
            ell(
                on(-0.012, -0.004, s * 0.1),
                hax,
                [0.042, 0.04, 0.05].map(|x| x * HEAD_SCALE),
            )
        })
        .to_vec();
    let vv = vents.clone();
    let ee = ears.clone();
    let hz = (h, hf, hu, hr);
    let helmet_paint: Painter = Box::new(move |p| {
        if vv.iter().any(|v| v.dist(p) < 0.002) {
            return Paint::Vent;
        }
        let (h, hf, hu, z) = hz;
        let q = scale(sub(p, h), 1.0 / HEAD_SCALE);
        if dot(q, z).abs() < 0.01 && dot(q, hu) > 0.08 && dot(q, hf) > -0.12 {
            return Paint::HelmetAccent;
        }
        // A dark band along the rim, and round the arch over each ear.
        let rim = RIM_UP + RIM_SLOPE * dot(q, hf);
        if dot(q, hu) - rim < 0.0045 || ee.iter().any(|e| e.dist(p) < 0.0045) {
            return Paint::Vent;
        }
        Paint::Helmet
    });
    let hp: std::sync::Arc<Painter> = std::sync::Arc::new(helmet_paint);
    let shared = |hp: &std::sync::Arc<Painter>| -> Painter {
        let hp = hp.clone();
        Box::new(move |p| hp(p))
    };
    helmet
        .parts
        .push(rigid(ell(shell_c, hax, shell_r), 0.03, shared(&hp), HEAD));
    // Fuller over the back of the head, drawn out into a short tail.
    helmet.parts.push(rigid(
        ell(
            on(-0.07, 0.02, 0.0),
            hax,
            [0.046, 0.06, 0.072].map(|x| x * HEAD_SCALE),
        ),
        0.03,
        shared(&hp),
        HEAD,
    ));
    helmet.cuts = vents;
    helmet.cuts.extend(ears);
    // Keep the shell above its rim: dot(p - o, n) < 0 with n pointing down.
    let rim_normal = norm(sub(scale(hf, RIM_SLOPE), hu));
    helmet.clips.push((on(0.0, RIM_UP, 0.0), rim_normal));
    groups.push(helmet);

    // --- the helmet's straps and cradle --------------------------------
    // Each side, a strap from the shell in front of the ear and one from
    // behind it meet below the ear, then run under the jaw to the buckle
    // beneath the chin; round the back of the head, the cradle and its
    // dial. (Their own group: the shell's rim clip would cut them away.)
    let mut straps = Group {
        parts: Vec::new(),
        cuts: Vec::new(),
        clips: Vec::new(),
        fine: true,
    };
    let strap = |a: V3, b: V3| rigid(cone(a, b, 0.0034, 0.0034), 0.004, solid(Paint::Strap), HEAD);
    for s in [1.0f32, -1.0] {
        let meet = on(0.0, -0.066, s * 0.068);
        let under = on(0.03, -0.1, s * 0.046);
        straps.parts.push(strap(on(0.034, 0.034, s * 0.09), meet));
        straps.parts.push(strap(on(-0.07, 0.0, s * 0.083), meet));
        straps.parts.push(strap(meet, under));
        straps
            .parts
            .push(strap(under, on(0.052, -0.119, s * 0.012)));
        // The cradle round the back of the head, on the hair line.
        let low = on(-0.085, -0.042, s * 0.03);
        straps.parts.push(rigid(
            cone(on(-0.068, -0.024, s * 0.06), low, 0.0045, 0.005),
            0.006,
            solid(Paint::Strap),
            HEAD,
        ));
        straps.parts.push(rigid(
            cone(low, on(-0.088, -0.045, 0.0), 0.005, 0.005),
            0.006,
            solid(Paint::Strap),
            HEAD,
        ));
    }
    straps
        .parts
        .push(strap(on(0.052, -0.119, 0.012), on(0.052, -0.119, -0.012)));
    // The buckle, and the cradle's dial.
    straps.parts.push(rigid(
        ell(on(0.054, -0.12, 0.008), hax, [0.009, 0.0055, 0.012]),
        0.003,
        solid(Paint::Buckle),
        HEAD,
    ));
    straps.parts.push(rigid(
        ell(on(-0.091, -0.044, 0.0), hax, [0.0065, 0.012, 0.016]),
        0.004,
        solid(Paint::Buckle),
        HEAD,
    ));
    groups.push(straps);

    Sculpt {
        groups,
        bones: segments(j).map(|(a, b, _)| (a, b)),
        pass: std::cell::Cell::new(None),
    }
}

/// The rider's head against the one the helmet, its straps, the glasses
/// and the face's paint are drawn round (in metres, from `Joints::head`):
/// the body is MakeHuman's made 1.85 m tall.
const HEAD_SCALE: f32 = 1.04;

/// The helmet's rim, in the head's terms (`Joints::head`): its height
/// over the middle of the head, and how much it rises for each metre
/// forward (above the brow at the front, down to the base of the skull
/// at the back).
const RIM_UP: f32 = 0.021;
const RIM_SLOPE: f32 = 0.15;

/// The kit down a thigh (from the hip to the knee): the shorts, their leg
/// gripper, then skin.
const THIGH_BANDS: &[(f32, Paint)] = &[
    (0.68, Paint::Shorts),
    (0.74, Paint::Gripper),
    (9.0, Paint::Skin),
];
/// Down a shin (from the knee to the ankle): skin, then the sock, two
/// stripes in the jersey's colour round its top.
const SHIN_BANDS: &[(f32, Paint)] = &[
    (0.58, Paint::Skin),
    (0.6, Paint::Sock),
    (0.615, Paint::Jersey),
    (0.63, Paint::Sock),
    (0.645, Paint::Jersey),
    (9.0, Paint::Sock),
];
/// Down an upper arm (from the shoulder to the elbow): the sleeve (split
/// along its length: see `sleeve_paint`), its cuff in the jersey's colour
/// with a light edge, then skin.
const UPPER_BANDS: &[(f32, Paint)] = &[
    (0.4, Paint::Panel),
    (0.47, Paint::Jersey),
    (0.49, Paint::Accent),
    (9.0, Paint::Skin),
];

/// The sleeve's paint at `p` on the upper arm `side` (the body standing,
/// its arms out and down): above the cuff, the kit's second colour along
/// the top of the arm and a light panel under it, as on raglan sleeves.
fn sleeve_paint(j: &Joints, side: usize, p: V3) -> Paint {
    // Over the shoulder and onto the back and chest (where the arm's bone
    // still carries much of the body), the torso's own panels.
    let (a, e) = (j.shoulder[side], j.elbow[side]);
    let t = dot(sub(p, a), sub(e, a)) / dot(sub(e, a), sub(e, a)).max(1e-9);
    if t < 0.1 {
        return torso_paint_fn(j, p);
    }
    let paint = band_at(a, e, p, UPPER_BANDS);
    if paint != Paint::Panel {
        return paint;
    }
    let axis = norm(sub(j.elbow[side], j.shoulder[side]));
    let r = sub(p, j.shoulder[side]);
    let r = norm(sub(r, scale(axis, dot(r, axis))));
    let up = norm(sub([0.0, 1.0, 0.0], scale(axis, axis[1])));
    if dot(r, up) > -0.15 {
        Paint::Panel
    } else {
        Paint::Accent
    }
}

/// The paint `p` has in `bands` along the bone from `a` to `b`.
fn band_at(a: V3, b: V3, p: V3, bands: &[(f32, Paint)]) -> Paint {
    let ba = sub(b, a);
    let t = dot(sub(p, a), ba) / dot(ba, ba).max(1e-9);
    bands
        .iter()
        .find(|(end, _)| t <= *end)
        .map(|x| x.1)
        .unwrap_or(bands[bands.len() - 1].1)
}

/// The shorts' paint at `p` on the thigh `side` (from the hip, `t` of the
/// way to the knee): black, with a stripe in the kit's second colour and a
/// light one beside it sweeping from the side of the hip round to the
/// front of the leg.
fn shorts_paint(j: &Joints, side: usize, p: V3) -> Paint {
    let (a, b) = (j.hip[side], j.knee[side]);
    let axis = norm(sub(b, a));
    let r = sub(p, a);
    let t = dot(r, axis) / len(sub(b, a)).max(1e-6);
    let r = norm(sub(r, scale(axis, dot(r, axis))));
    let out = [0.0, 0.0, if side == 0 { 1.0 } else { -1.0 }];
    let out = norm(sub(out, scale(axis, axis[2] * out[2])));
    let fwd = norm(cross(axis, out));
    let fwd = if fwd[0] < 0.0 { scale(fwd, -1.0) } else { fwd };
    // Round the leg from its outer side (0) towards the front.
    let round = dot(r, fwd).atan2(dot(r, out));
    let mid = -0.25 + 1.1 * (t / 0.68).clamp(0.0, 1.0);
    let off = round - mid;
    if off.abs() < 0.13 {
        Paint::Panel
    } else if (0.13..0.22).contains(&off) {
        Paint::Accent
    } else {
        Paint::Shorts
    }
}

/// The torso's and neck's paint at `p` on the body standing (`j` its
/// joints as it stands): the shorts, the jersey's hem, collar, raglan
/// shoulder panels, zip, pockets and light side panels, and the bare neck
/// above the collar.
fn torso_paint_fn(j: &Joints, p: V3) -> Paint {
    // Forward, up and across from between the hip joints; and up from the
    // shoulders, for what is drawn round them.
    let q = sub(p, j.hips);
    let (x, y, z) = (q[0], q[1], q[2]);
    let ys = y - (j.shoulders[1] - j.hips[1]);
    // The collar: a band round the bottom of the neck, its top edge lower
    // at the throat than at the nape; bare skin above it.
    let neck = ((x - NECK_X) * (x - NECK_X) + z * z).sqrt();
    let collar = COLLAR_Y - 0.25 * (x - NECK_X);
    if neck < 0.1 && ys > collar {
        return Paint::Skin;
    }
    if neck < 0.1 && ys > collar - 0.022 {
        return Paint::JerseyDark;
    }
    // The jersey's hem, longer at the back, over the shorts.
    let hem = HEM_Y + HEM_RISE * x;
    if y < hem {
        return Paint::Shorts;
    }
    if y < hem + 0.022 {
        return Paint::JerseyDark;
    }
    // Raglan shoulder panels in the kit's second colour, front and back:
    // beyond a seam running from the side of the collar down to the
    // armpit, piped in a light line.
    let az = z.abs();
    let seam = (0.095 * (ys - 0.029) + 0.18 * (az - 0.07)) / 0.2035;
    if ys > -0.211 && seam > -0.003 {
        return if seam < 0.003 {
            Paint::Accent
        } else {
            Paint::Panel
        };
    }
    // The zip, down the front.
    if x > 0.03 && z.abs() < 0.005 {
        return Paint::Zip;
    }
    // Three pockets across the lower back: their seams and top edge.
    if x < -0.03 && y < 0.24 && z.abs() < 0.168 {
        let seam = [0.055f32, 0.165]
            .iter()
            .any(|s| (z.abs() - s).abs() < 0.003);
        if seam || y > 0.226 {
            return Paint::JerseyDark;
        }
    }
    // Light panels down each side, from under the arm to the hem, a
    // stripe of the second colour along their front edge.
    let round = z.abs().atan2(x).to_degrees();
    if ys < -0.141 {
        if (82.0..104.0).contains(&round) {
            return Paint::Accent;
        }
        if (78.0..82.0).contains(&round) {
            return Paint::Panel;
        }
    }
    Paint::Jersey
}

/// The jersey's hem on the body standing: its height over the hip joints
/// at them, and how much it rises for each metre forward (it hangs lower at
/// the back).
const HEM_Y: f32 = 0.03;
const HEM_RISE: f32 = 0.3;

/// Where the neck is on the body standing: its middle (forward of the hip
/// joints), and the top edge of the collar at it (up from
/// `Joints::shoulders`).
const NECK_X: f32 = 0.029;
const COLLAR_Y: f32 = 0.08;

// ---------------------------------------------------------------------
// The body itself: MakeHuman's

/// The rider's body and face: MakeHuman's base mesh (CC0), shaped as a lean
/// young man, with the weights of its own skeleton gathered onto ours, and
/// the landmarks it is posed by. Made by `tools/rider-body/make_rider.py`.
const HUMAN: &[u8] = include_bytes!("../../assets/rider/body.bin");

/// The landmarks in `HUMAN`: these per side (right, then left)...
const M_HIP: usize = 0;
const M_KNEE: usize = 1;
const M_ANKLE: usize = 2;
const M_BALL: usize = 3;
const M_SHOULDER: usize = 4;
const M_ELBOW: usize = 5;
const M_WRIST: usize = 6;
const M_KNUCKLES: usize = 7;
const M_EYE: usize = 8;
const M_SIDE: usize = 9;
/// ...then these.
const M_UPPER_LIP: usize = 22;
const M_LOWER_LIP: usize = 23;

/// What a vertex of the human belongs to.
const PART_BODY: u8 = 0;

/// MakeHuman's body as made, standing (metres; x forward, y up, z right).
struct Human {
    pos: Vec<V3>,
    bones: Vec<[usize; 4]>,
    weights: Vec<[f32; 4]>,
    part: Vec<u8>,
    tris: Vec<[u32; 3]>,
    marks: Vec<V3>,
    /// Each triangle's corners: texture coordinates, and the skin's
    /// normal map there (in the texture's terms: across it, up it, out).
    corners: Vec<[Corner; 3]>,
}

/// A triangle corner's texture coordinates and the normal map there.
#[derive(Clone, Copy)]
struct Corner {
    uv: [f32; 2],
    normal: V3,
}

impl Human {
    fn load() -> Human {
        let d = HUMAN;
        let u32_at = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
        let f32_at = |o: usize| f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
        let v3_at = |o: usize| [f32_at(o), f32_at(o + 4), f32_at(o + 8)];
        assert_eq!(&d[..4], b"VFRB");
        assert_eq!(
            u32_at(4),
            2,
            "body.bin is format 2 (see assets/rider/README.md)"
        );
        let (n, nt, nm) = (u32_at(8), u32_at(12), u32_at(16));
        let mut o = 20;
        let pos = (0..n).map(|i| v3_at(o + 12 * i)).collect();
        o += 12 * n;
        let bones = (0..n)
            .map(|i| [0, 1, 2, 3].map(|k| d[o + 4 * i + k] as usize))
            .collect();
        o += 4 * n;
        let weights = (0..n)
            .map(|i| [0, 1, 2, 3].map(|k| d[o + 4 * i + k] as f32 / 255.0))
            .collect();
        o += 4 * n;
        let part = d[o..o + n].to_vec();
        o += n;
        let tris = (0..nt)
            .map(|i| {
                [0, 1, 2].map(|k| {
                    let at = o + 6 * i + 2 * k;
                    u16::from_le_bytes([d[at], d[at + 1]]) as u32
                })
            })
            .collect();
        o += 6 * nt;
        let marks = (0..nm).map(|i| v3_at(o + 12 * i)).collect();
        o += 12 * nm;
        let corners = (0..nt)
            .map(|i| {
                [0, 1, 2].map(|k| {
                    let at = o + 6 * (3 * i + k);
                    let unit = |b: usize| u16::from_le_bytes([d[b], d[b + 1]]) as f32 / 65535.0;
                    let (x, y) = (
                        d[at + 4] as i8 as f32 / 100.0,
                        d[at + 5] as i8 as f32 / 100.0,
                    );
                    Corner {
                        uv: [unit(at), unit(at + 2)],
                        normal: [x, y, (1.0 - x * x - y * y).max(0.0).sqrt()],
                    }
                })
            })
            .collect();
        Human {
            pos,
            bones,
            weights,
            part,
            tris,
            marks,
            corners,
        }
    }

    /// Landmark `m` on side `k` (0 right, 1 left).
    fn mark(&self, m: usize, k: usize) -> V3 {
        self.marks[m + M_SIDE * k]
    }

    /// The middle of the head, where `Joints::head` is: the helmet and
    /// glasses are made round it, so it is found from the back and the
    /// top of the skull as they have them.
    fn head_centre(&self) -> V3 {
        let (mut back, mut top) = (f32::MAX, f32::MIN);
        for (i, p) in self.pos.iter().enumerate() {
            if self.part[i] == PART_BODY && self.bones[i][0] == HEAD && self.weights[i][0] > 0.9 {
                back = back.min(p[0]);
                top = top.max(p[1]);
            }
        }
        [back + 0.108 * HEAD_SCALE, top - 0.116 * HEAD_SCALE, 0.0]
    }

    /// The body's joints as it stands, in the terms `joints` gives them
    /// riding, so the same bones carry it from one to the other.
    fn standing(&self) -> Joints {
        let frame = Frame {
            pos: [0.0; 3],
            fwd: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            right: [0.0, 0.0, 1.0],
        };
        let pair = |m: usize| [self.mark(m, 0), self.mark(m, 1)];
        let hip = pair(M_HIP);
        let shoulder = pair(M_SHOULDER);
        let hips = lerp(hip[0], hip[1], 0.5);
        let pelvis = add(hips, [-0.02, 0.0, 0.0]);
        let shoulders = sub(
            lerp(shoulder[0], shoulder[1], 0.5),
            [SHOULDER_AT[0], SHOULDER_AT[1], 0.0],
        );
        let back_dir = norm(sub(shoulders, pelvis));
        let arch = norm(cross(frame.right, back_dir));
        let ball = pair(M_BALL);
        Joints {
            body: frame,
            bike: frame,
            hip,
            knee: pair(M_KNEE),
            ankle: pair(M_ANKLE),
            ball,
            foot_fwd: [[1.0, 0.0, 0.0]; 2],
            foot_up: [[0.0, 1.0, 0.0]; 2],
            hips,
            pelvis,
            arch_ctrl: add(lerp(pelvis, shoulders, 0.5), scale(arch, 0.06)),
            shoulders,
            shoulder,
            elbow: pair(M_ELBOW),
            wrist: pair(M_WRIST),
            grip: pair(M_KNUCKLES),
            hand_side: [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            neck_base: add(shoulders, scale(back_dir, 0.02)),
            head: self.head_centre(),
            head_axes: [frame.fwd, frame.up, frame.right],
            chest: 1.0,
        }
    }
}

/// A rotation and a move, as a dual quaternion (real part, then dual).
type Dq = ([f32; 4], [f32; 4]);

/// The rotation and move of the rigid `m`, as a dual quaternion.
fn dual_quat(m: &M4) -> Dq {
    // The rotation's quaternion (x, y, z, w) from its matrix (by columns).
    let (m00, m11, m22) = (m[0], m[5], m[10]);
    let tr = m00 + m11 + m22;
    let q = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [
            (m[6] - m[9]) / s,
            (m[8] - m[2]) / s,
            (m[1] - m[4]) / s,
            0.25 * s,
        ]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [
            0.25 * s,
            (m[4] + m[1]) / s,
            (m[8] + m[2]) / s,
            (m[6] - m[9]) / s,
        ]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [
            (m[4] + m[1]) / s,
            0.25 * s,
            (m[9] + m[6]) / s,
            (m[8] - m[2]) / s,
        ]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [
            (m[8] + m[2]) / s,
            (m[9] + m[6]) / s,
            0.25 * s,
            (m[1] - m[4]) / s,
        ]
    };
    let t = [m[12], m[13], m[14]];
    // dual = 0.5 * (t, 0) * q
    let d = [
        0.5 * (t[0] * q[3] + t[1] * q[2] - t[2] * q[1]),
        0.5 * (-t[0] * q[2] + t[1] * q[3] + t[2] * q[0]),
        0.5 * (t[0] * q[1] - t[1] * q[0] + t[2] * q[3]),
        -0.5 * (t[0] * q[0] + t[1] * q[1] + t[2] * q[2]),
    ];
    (q, d)
}

/// `p` carried by the (normalised) dual quaternion `dq`.
fn dq_apply(dq: &Dq, p: V3) -> V3 {
    let (q, d) = dq;
    let r = [q[0], q[1], q[2]];
    let w = q[3];
    // Rotate: p + 2 r x (r x p + w p).
    let rot = add(p, scale(cross(r, add(cross(r, p), scale(p, w))), 2.0));
    // Move: 2 (w d.xyz - d.w r + r x d.xyz).
    let dv = [d[0], d[1], d[2]];
    let t = scale(add(sub(scale(dv, w), scale(r, d[3])), cross(r, dv)), 2.0);
    add(rot, t)
}

/// Rays from each vertex that something nearby stops: a uniform grid of
/// the triangles, walked along each ray.
struct Occluders<'a> {
    pos: &'a [V3],
    tris: &'a [[u32; 3]],
    lo: V3,
    cell: f32,
    n: [usize; 3],
    cells: Vec<Vec<u32>>,
}

impl<'a> Occluders<'a> {
    fn new(pos: &'a [V3], tris: &'a [[u32; 3]], cell: f32) -> Occluders<'a> {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for p in pos {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let n = [0, 1, 2].map(|a| ((hi[a] - lo[a]) / cell) as usize + 1);
        let mut cells = vec![Vec::new(); n[0] * n[1] * n[2]];
        for (t, tri) in tris.iter().enumerate() {
            let c = tri.map(|i| pos[i as usize]);
            let at = |a: usize, f: fn(f32, f32) -> f32| {
                let v = f(f(c[0][a], c[1][a]), c[2][a]);
                (((v - lo[a]) / cell) as usize).min(n[a] - 1)
            };
            let (a0, a1) = (at(0, f32::min), at(0, f32::max));
            let (b0, b1) = (at(1, f32::min), at(1, f32::max));
            let (c0, c1) = (at(2, f32::min), at(2, f32::max));
            for x in a0..=a1 {
                for y in b0..=b1 {
                    for z in c0..=c1 {
                        cells[(x * n[1] + y) * n[2] + z].push(t as u32);
                    }
                }
            }
        }
        Occluders {
            pos,
            tris,
            lo,
            cell,
            n,
            cells,
        }
    }

    /// Whether a triangle crosses the ray from `o` along unit `d` within `reach`.
    fn hit(&self, o: V3, d: V3, reach: f32) -> bool {
        let steps = (reach / (self.cell * 0.5)).ceil() as usize;
        let mut last = usize::MAX;
        for s in 0..=steps {
            let p = add(o, scale(d, reach * s as f32 / steps as f32));
            let mut idx = [0usize; 3];
            for a in 0..3 {
                let v = (p[a] - self.lo[a]) / self.cell;
                if v < 0.0 || v >= self.n[a] as f32 {
                    return false;
                }
                idx[a] = v as usize;
            }
            let c = (idx[0] * self.n[1] + idx[1]) * self.n[2] + idx[2];
            if c == last {
                continue;
            }
            last = c;
            for &t in &self.cells[c] {
                let [a, b, cc] = self.tris[t as usize].map(|i| self.pos[i as usize]);
                // Moller-Trumbore.
                let (e1, e2) = (sub(b, a), sub(cc, a));
                let h = cross(d, e2);
                let det = dot(e1, h);
                if det.abs() < 1e-9 {
                    continue;
                }
                let f = 1.0 / det;
                let s0 = sub(o, a);
                let u = f * dot(s0, h);
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = cross(s0, e1);
                let v = f * dot(d, q);
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = f * dot(e2, q);
                if t > 1e-4 && t < reach {
                    return true;
                }
            }
        }
        false
    }
}

/// The body's paint at `p` on the body standing (`j` its joints as it
/// stands), as the bone `region` has it.
fn human_paint(j: &Joints, face: &Face, region: usize, p: V3) -> Paint {
    let side = usize::from(matches!(region, 8..=10 | 14..=16));
    let band = |a: V3, b: V3, bands: &[(f32, Paint)]| band_at(a, b, p, bands);
    // Above the jersey's hem the torso's paint goes on, whichever bone
    // carries the place most (round the seat it is now one, now another).
    let q = sub(p, j.hips);
    let above_hem = q[1] >= HEM_Y + HEM_RISE * q[0];
    match region {
        PELVIS | SPINE | CHEST | NECK => torso_paint_fn(j, p),
        5 | 8 if above_hem => torso_paint_fn(j, p),
        5 | 8 => match band(j.hip[side], j.knee[side], THIGH_BANDS) {
            Paint::Shorts => shorts_paint(j, side, p),
            paint => paint,
        },
        6 | 9 => band(j.knee[side], j.ankle[side], SHIN_BANDS),
        7 | 10 => Paint::Sock,
        11 | 14 => sleeve_paint(j, side, p),
        HEAD => face.paint(j, p),
        _ => Paint::Skin,
    }
}

/// Where the face's features are, in the head's own terms (forward, up,
/// right of `Joints::head`), and how each is painted.
struct Face {
    eye: [V3; 2],
    mouth: V3,
}

impl Face {
    fn local(j: &Joints, p: V3) -> V3 {
        let q = scale(sub(p, j.head), 1.0 / HEAD_SCALE);
        [
            dot(q, j.head_axes[0]),
            dot(q, j.head_axes[1]),
            dot(q, j.head_axes[2]),
        ]
    }

    fn paint(&self, j: &Joints, p: V3) -> Paint {
        let [f, u, r] = Face::local(j, p);
        let ar = r.abs();
        // Short hair over the crown, back from the temples to above the
        // ears, and down the back of the head to the helmet's cradle (the
        // helmet hides most of it, the nape below is cropped short); not on
        // the ears.
        let temple = (0.012 + 1.5 * (f - 0.015).max(0.0)).min(0.085);
        let hair =
            u > 0.085 || (ar > 0.045 && u > temple) || (f < -0.04 && u > -0.03 + 0.25 * (f + 0.04));
        if hair && ar < 0.078 {
            return Paint::Hair;
        }
        // Eyebrows over the eyes: arched, full at the inner end and
        // thinning towards the temple.
        let e = self.eye[0];
        let along = ((ar - 0.012) / 0.044).clamp(0.0, 1.0);
        let arch = 1.0 - ((along - 0.45) / 0.55).powi(2);
        let brow = e[1] + 0.024 + 0.006 * arch;
        let thick = 0.0055 - 0.0035 * along;
        if f > e[0] - 0.015 && (0.012..0.056).contains(&ar) && (u - brow).abs() < thick {
            return Paint::Hair;
        }
        let m = self.mouth;
        let lips = 0.0085 * (1.0 - (ar / 0.026).powi(2)).max(0.0).sqrt();
        if f > m[0] - 0.012 && (u - m[1]).abs() < lips {
            return Paint::Lips;
        }
        Paint::Skin
    }

    /// An eyeball's paint: the iris and pupil looking forward, white round them.
    fn eye_paint(&self, j: &Joints, k: usize, p: V3) -> Paint {
        let q = sub(Face::local(j, p), self.eye[k]);
        if q[0] > 0.0 && (q[1] * q[1] + q[2] * q[2]).sqrt() < 0.0062 {
            Paint::Iris
        } else {
            Paint::EyeWhite
        }
    }
}

/// MakeHuman's body bent into the riding pose `rest`: its vertices (each
/// painted, weighted to our bones and shaded where the body hides it from
/// the sky) and triangles. The feet (in the shoes) and the hands (in the
/// gloves) are left out.
fn human_mesh(rest: &Joints, sculpt: &Sculpt) -> (Vec<Vert>, Vec<u32>) {
    let h = Human::load();
    let stand = h.standing();
    let bind = frames(&stand);
    let now = frames(rest);
    let (sb, sr) = (segments(&stand), segments(rest));
    let mut ratio = [1.0f32; BONES];
    for b in 0..BONES {
        if b != HEAD {
            ratio[b] = len(sub(sr[b].1, sr[b].0)) / len(sub(sb[b].1, sb[b].0)).max(1e-6);
        }
    }
    let unbind: Vec<M4> = bind.iter().map(rigid_inverse).collect();
    let moves: Vec<Dq> = (0..BONES)
        .map(|b| dual_quat(&mul(&now[b], &unbind[b])))
        .collect();
    let face = Face {
        eye: [0, 1].map(|k| Face::local(&stand, h.mark(M_EYE, k))),
        mouth: Face::local(
            &stand,
            lerp(h.marks[M_UPPER_LIP], h.marks[M_LOWER_LIP], 0.5),
        ),
    };

    // Which vertices stay: not the feet nor the hands.
    let mut keep = vec![u32::MAX; h.pos.len()];
    let mut verts: Vec<Vert> = Vec::new();
    let mut region = Vec::new();
    for i in 0..h.pos.len() {
        let mut bw: Vec<(usize, f32)> = (0..4)
            .filter(|&k| h.weights[i][k] > 0.0)
            .map(|k| (h.bones[i][k], h.weights[i][k]))
            .collect();
        let weight_of = |bs: [usize; 2], bw: &[(usize, f32)]| {
            bw.iter()
                .filter(|x| bs.contains(&x.0))
                .map(|x| x.1)
                .sum::<f32>()
        };
        if h.part[i] == PART_BODY && (weight_of(FOOT, &bw) > 0.45 || weight_of(HAND, &bw) > 0.45) {
            continue;
        }
        // What is left of a hand's weight goes to its forearm.
        for x in &mut bw {
            if let Some(k) = HAND.iter().position(|&b| b == x.0) {
                x.0 = FOREARM[k];
            }
        }
        let mut merged: Vec<(usize, f32)> = Vec::new();
        for (b, w) in bw {
            match merged.iter_mut().find(|m| m.0 == b) {
                Some(m) => m.1 += w,
                None => merged.push((b, w)),
            }
        }
        merged.sort_by(|a, b| b.1.total_cmp(&a.1));
        let total: f32 = merged.iter().map(|x| x.1).sum();
        // Stretched along its bones to our lengths, then carried by them,
        // their moves blended as dual quaternions (which keep the volume
        // at a bent joint).
        let p0 = h.pos[i];
        let mut ps = [0.0f32; 3];
        let mut q = [0.0f32; 4];
        let mut d = [0.0f32; 4];
        let first = moves[merged[0].0].0;
        for &(b, w) in &merged {
            let w = w / total;
            let local = transform(&unbind[b], [p0[0], p0[1], p0[2], 1.0]);
            let back = transform(&bind[b], [local[0] * ratio[b], local[1], local[2], 1.0]);
            ps = add(ps, scale([back[0], back[1], back[2]], w));
            let (mq, md) = moves[b];
            let s = if mq.iter().zip(first).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
                -w
            } else {
                w
            };
            for k in 0..4 {
                q[k] += mq[k] * s;
                d[k] += md[k] * s;
            }
        }
        let l = (q.iter().map(|x| x * x).sum::<f32>()).sqrt();
        let dq = (q.map(|x| x / l), d.map(|x| x / l));
        let p = dq_apply(&dq, ps);
        let mut bones = [0.0; 4];
        let mut weights = [0.0; 4];
        for (k, (b, w)) in merged.iter().take(4).enumerate() {
            bones[k] = *b as f32;
            weights[k] = w / total;
        }
        keep[i] = verts.len() as u32;
        region.push(merged[0].0);
        verts.push(Vert {
            p,
            q: p0,
            n: [0.0; 3],
            ao: 1.0,
            bones,
            weights,
            paint: Paint::Skin,
        });
    }
    let kept: Vec<usize> = (0..h.pos.len()).filter(|&i| keep[i] != u32::MAX).collect();
    let kept_tris: Vec<usize> = (0..h.tris.len())
        .filter(|&t| h.tris[t].iter().all(|&i| keep[i as usize] != u32::MAX))
        .collect();
    let tris: Vec<[u32; 3]> = kept_tris
        .iter()
        .map(|&t| h.tris[t].map(|i| keep[i as usize]))
        .collect();
    let corners: Vec<[Corner; 3]> = kept_tris.iter().map(|&t| h.corners[t]).collect();

    // Where the standing body is bent far (the hips most, the shoulders,
    // the neck), blending the bones' moves dents and bulges it. Smooth
    // the bent body, then put back the small shapes the standing body has
    // over its own smoothed self, each in its place's own frame ("delta
    // mush"): the bends come out as smooth as flesh, the face, hands and
    // muscles keep every detail, and parts that only turned are unchanged.
    let rest_pos: Vec<V3> = kept.iter().map(|&i| h.pos[i]).collect();
    let bent: Vec<V3> = verts.iter().map(|v| v.p).collect();
    let mushed = mush(&rest_pos, &bent, &tris);
    // The shorts and jersey stretched over it.
    let cloth: Vec<bool> = (0..verts.len())
        .map(|k| {
            h.part[kept[k]] == PART_BODY
                && matches!(
                    human_paint(&stand, &face, region[k], verts[k].q),
                    Paint::Shorts
                        | Paint::Gripper
                        | Paint::Jersey
                        | Paint::JerseyDark
                        | Paint::Panel
                        | Paint::Accent
                        | Paint::Zip
                )
        })
        .collect();
    let dressed = bridge(&mushed, &tris, &cloth);
    for (v, p) in verts.iter_mut().zip(dressed) {
        v.p = p;
    }

    // Smooth normals, from the faces round each vertex.
    let mut normals = vec![[0.0f32; 3]; verts.len()];
    for t in &tris {
        let [a, b, c] = t.map(|i| verts[i as usize].p);
        let n = cross(sub(b, a), sub(c, a));
        for &i in t {
            normals[i as usize] = add(normals[i as usize], n);
        }
    }
    // Shade each vertex by how much of the sky the body round it hides
    // (and the helmet, shoes and gloves), and paint it.
    let pos: Vec<V3> = verts.iter().map(|v| v.p).collect();
    let grid = Occluders::new(&pos, &tris, 0.025);
    const RAYS: [V3; 10] = [
        [0.0, 0.0, 1.0],
        [0.7, 0.0, 0.714],
        [-0.7, 0.0, 0.714],
        [0.0, 0.7, 0.714],
        [0.0, -0.7, 0.714],
        [0.5, 0.5, 0.707],
        [-0.5, 0.5, 0.707],
        [0.5, -0.5, 0.707],
        [-0.5, -0.5, 0.707],
        [0.9, 0.3, 0.316],
    ];
    for (k, v) in verts.iter_mut().enumerate() {
        let n = norm(normals[k]);
        v.n = n;
        let t = norm(cross(
            n,
            if n[1].abs() < 0.9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            },
        ));
        let b = cross(n, t);
        let o = add(v.p, scale(n, 0.002));
        let blocked = RAYS
            .iter()
            .filter(|r| {
                grid.hit(
                    o,
                    norm(add(add(scale(t, r[0]), scale(b, r[1])), scale(n, r[2]))),
                    0.1,
                )
            })
            .count() as f32;
        let mesh = 1.0 - 0.75 * blocked / RAYS.len() as f32;
        v.ao = (mesh * sculpt.occlusion(v.p, n)).clamp(0.3, 1.0);
        let i = kept[k];
        v.paint = match h.part[i] {
            PART_BODY => human_paint(&stand, &face, region[k], v.q),
            part => face.eye_paint(&stand, usize::from(part == 2), v.q),
        };
    }
    // The muscles' shapes, from the skin's normal map: each normal turned
    // as the map turns it, in the directions its texture runs on the
    // riding body. Fully on bare skin; less under the kit, which is
    // stretched smooth over them.
    let pos: Vec<V3> = verts.iter().map(|v| v.p).collect();
    let smooth: Vec<V3> = verts.iter().map(|v| v.n).collect();
    let depth: Vec<f32> = verts
        .iter()
        .enumerate()
        .map(|(k, v)| match (h.part[kept[k]], v.paint) {
            (PART_BODY, _) if region[k] == HEAD => MUSCLES_ON_FACE,
            (PART_BODY, Paint::Skin) => MUSCLES_ON_SKIN,
            (PART_BODY, _) => MUSCLES_UNDER_KIT,
            _ => 0.0,
        })
        .collect();
    let detail = detail_normals(&pos, &smooth, &tris, &corners, &depth);
    for (v, n) in verts.iter_mut().zip(detail) {
        v.n = n;
    }

    // Crisp kit lines, as on the sculpted parts: triangles cut along the
    // boundaries between paints within one bone's region.
    let mut out = Vec::with_capacity(tris.len() * 3);
    let face = &face;
    let stand = &stand;
    let body = |a: &Vert, q: V3| human_paint(stand, face, a.bones[0] as usize, q);
    let eyes = [0, 1].map(|k| move |_: &Vert, q: V3| face.eye_paint(stand, k, q));
    for t in &tris {
        let paint_at: &PaintAt = match h.part[kept[t[0] as usize]] {
            PART_BODY => &body,
            part => &eyes[usize::from(part == 2)],
        };
        split(paint_at, &mut verts, *t, 0, &mut out);
    }
    (verts, out)
}

// ---------------------------------------------------------------------
// Bending and dressing the body smoothly

/// How deep the normal map's shapes are drawn (1 as it has them): the
/// mesh is too coarse to hold their sharpest edges, so on bare skin they
/// are deepened to read as an athlete's; under the kit, stretched over
/// them, as they are; on the face (where the map has the wrinkles of a
/// man older than our rider), as they are.
const MUSCLES_ON_SKIN: f32 = 2.5;
const MUSCLES_UNDER_KIT: f32 = 1.0;
const MUSCLES_ON_FACE: f32 = 0.8;

/// Each vertex's normal (`normal`, of the mesh `pos`) as the skin's normal
/// map turns it, `depth` times as far: the map's normal at the triangle
/// corners round it, in the directions the texture runs across the
/// surface there.
fn detail_normals(
    pos: &[V3],
    normal: &[V3],
    tris: &[[u32; 3]],
    corners: &[[Corner; 3]],
    depth: &[f32],
) -> Vec<V3> {
    let n = pos.len();
    let mut across = vec![[0.0f32; 3]; n];
    let mut up = vec![[0.0f32; 3]; n];
    let mut map = vec![[0.0f32; 3]; n];
    for (t, c) in tris.iter().zip(corners) {
        let [p0, p1, p2] = t.map(|i| pos[i as usize]);
        let (e1, e2) = (sub(p1, p0), sub(p2, p0));
        let (du1, dv1) = (c[1].uv[0] - c[0].uv[0], c[1].uv[1] - c[0].uv[1]);
        let (du2, dv2) = (c[2].uv[0] - c[0].uv[0], c[2].uv[1] - c[0].uv[1]);
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() < 1e-12 {
            continue;
        }
        // The surface's directions of increasing u and v.
        let du = norm(scale(sub(scale(e1, dv2), scale(e2, dv1)), 1.0 / det));
        let dv = norm(scale(sub(scale(e2, du1), scale(e1, du2)), 1.0 / det));
        let area = len(cross(e1, e2));
        for (k, &i) in t.iter().enumerate() {
            let i = i as usize;
            across[i] = add(across[i], scale(du, area));
            up[i] = add(up[i], scale(dv, area));
            map[i] = add(map[i], scale(c[k].normal, area));
        }
    }
    (0..n)
        .map(|i| {
            let nn = normal[i];
            if depth[i] == 0.0 {
                return nn;
            }
            let t = sub(across[i], scale(nn, dot(across[i], nn)));
            let b = sub(up[i], scale(nn, dot(up[i], nn)));
            if len(t) < 1e-6 || len(b) < 1e-6 || len(map[i]) < 1e-6 {
                return nn;
            }
            let t = norm(t);
            let b = norm(sub(b, scale(t, dot(b, t))));
            let m = norm(map[i]);
            let k = depth[i];
            norm(add(
                add(scale(t, k * m[0]), scale(b, k * m[1])),
                scale(nn, m[2]),
            ))
        })
        .collect()
}

/// `bent` (the mesh `tris` bent from `rest`) smoothed, with `rest`'s own
/// detail over its smoothed self put back on: delta mush.
fn mush(rest: &[V3], bent: &[V3], tris: &[[u32; 3]]) -> Vec<V3> {
    const ROUNDS: usize = 24;
    let n = rest.len();
    let near = neighbours(n, tris);
    let smooth = |pos: &[V3]| {
        let mut p = pos.to_vec();
        for _ in 0..ROUNDS {
            let next: Vec<V3> = (0..n)
                .map(|i| {
                    if near[i].is_empty() {
                        return p[i];
                    }
                    let mut s = [0.0f32; 3];
                    for &j in &near[i] {
                        s = add(s, p[j as usize]);
                    }
                    lerp(p[i], scale(s, 1.0 / near[i].len() as f32), 0.5)
                })
                .collect();
            p = next;
        }
        p
    };
    // Each vertex's frame on a smoothed mesh: its normal, towards its
    // first neighbour along the surface, and across.
    let frames = |pos: &[V3]| -> Vec<[V3; 3]> {
        let normals = vertex_normals(pos, tris);
        (0..n)
            .map(|i| {
                let nn = normals[i];
                let to = near[i]
                    .first()
                    .map_or([1.0, 0.0, 0.0], |&j| sub(pos[j as usize], pos[i]));
                let t = norm(sub(to, scale(nn, dot(to, nn))));
                [t, cross(nn, t), nn]
            })
            .collect()
    };
    let (rest_smooth, bent_smooth) = (smooth(rest), smooth(bent));
    let (rest_frames, bent_frames) = (frames(&rest_smooth), frames(&bent_smooth));
    (0..n)
        .map(|i| {
            let d = sub(rest[i], rest_smooth[i]);
            let [t, b, nn] = rest_frames[i];
            let local = [dot(d, t), dot(d, b), dot(d, nn)];
            let [t, b, nn] = bent_frames[i];
            if !local.iter().chain(&t).all(|x| x.is_finite()) {
                return bent[i];
            }
            add(
                bent_smooth[i],
                add(
                    add(scale(t, local[0]), scale(b, local[1])),
                    scale(nn, local[2]),
                ),
            )
        })
        .collect()
}

/// Each vertex's neighbours along the edges of `tris`.
fn neighbours(n: usize, tris: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut near: Vec<Vec<u32>> = vec![Vec::new(); n];
    for t in tris {
        for k in 0..3 {
            for d in [1, 2] {
                let (a, b) = (t[k], t[(k + d) % 3]);
                if !near[a as usize].contains(&b) {
                    near[a as usize].push(b);
                }
            }
        }
    }
    near
}

/// Each vertex's normal: the faces round it, by area.
fn vertex_normals(pos: &[V3], tris: &[[u32; 3]]) -> Vec<V3> {
    let mut normals = vec![[0.0f32; 3]; pos.len()];
    for t in tris {
        let [a, b, c] = t.map(|i| pos[i as usize]);
        let f = cross(sub(b, a), sub(c, a));
        for &i in t {
            normals[i as usize] = add(normals[i as usize], f);
        }
    }
    normals.into_iter().map(norm).collect()
}

/// Tight kit over the body `pos`: where a vertex is `cloth`, the fabric
/// spans the hollows under it (between the buttocks, in the small of the
/// back, along the creases of a bent hip) rather than following the skin
/// down into them. Each round lifts every cloth vertex lying below its
/// neighbours' middle out along its normal, never pushing it in, so the
/// rounded shapes stay as they are; no vertex moves more than `MOST`.
fn bridge(pos: &[V3], tris: &[[u32; 3]], cloth: &[bool]) -> Vec<V3> {
    const ROUNDS: usize = 60;
    const MOST: f32 = 0.03;
    let near = neighbours(pos.len(), tris);
    let mut p = pos.to_vec();
    for _ in 0..ROUNDS {
        let normals = vertex_normals(&p, tris);
        let next: Vec<V3> = (0..p.len())
            .map(|i| {
                if !cloth[i] || near[i].is_empty() {
                    return p[i];
                }
                let mut s = [0.0f32; 3];
                for &j in &near[i] {
                    s = add(s, p[j as usize]);
                }
                let mid = scale(s, 1.0 / near[i].len() as f32);
                let n = normals[i];
                let rise = dot(sub(mid, p[i]), n);
                if rise <= 0.0 || !n.iter().all(|x| x.is_finite()) {
                    return p[i];
                }
                let moved = add(p[i], scale(n, 0.5 * rise));
                let off = sub(moved, pos[i]);
                if len(off) > MOST {
                    add(pos[i], scale(norm(off), MOST))
                } else {
                    moved
                }
            })
            .collect();
        p = next;
    }
    p
}

// ---------------------------------------------------------------------
// Sunglasses

/// Sport sunglasses, made directly rather than sculpted (a real lens is
/// thinner than the sculpted surface can hold): one lens wrapping round
/// the face from temple to temple, about 13 mm in front of the eyes and
/// resting on the nose (about 45 mm tall at the eyes, as sport glasses
/// are), its top edge in a thin black frame, and arms back over the ears.
fn glasses(j: &Joints) -> (Vec<Vert>, Vec<u32>) {
    let [hf, hu, hr] = j.head_axes;
    let on = |f: f32, u: f32, r: f32| {
        let (f, u, r) = (f * HEAD_SCALE, u * HEAD_SCALE, r * HEAD_SCALE);
        add(j.head, add(scale(hf, f), add(scale(hu, u), scale(hr, r))))
    };
    // Round the head on an ellipse (forward, across), from -WRAP to WRAP
    // (right) of straight ahead.
    const FWD: f32 = 0.105;
    const ACROSS: f32 = 0.0863;
    const WRAP: f32 = 1.04;
    const THICK: f32 = 0.0025;
    // The lens's outline by how far round it is (0 at the nose, 1 at the
    // temple): its top edge nearly level, its bottom dipping under each
    // eye and rising over the nose and towards the temples.
    let eye_t = (0.0294f32 / ACROSS).asin() / WRAP;
    let top = |t: f32| 0.026 - 0.008 * t * t;
    let bottom = |t: f32| {
        if t < eye_t {
            -0.019 + 0.016 * (1.0 - t / eye_t).powi(2)
        } else {
            -0.019 + 0.024 * ((t - eye_t) / (1.0 - eye_t)).powi(2)
        }
    };
    // A point of the lens `a` round, `v` of the way up it, `out` off its
    // front (negative: towards the face).
    let at = |a: f32, v: f32, out: f32| {
        let t = a.abs() / WRAP;
        let u = bottom(t) + (top(t) - bottom(t)) * v;
        // Curved from top to bottom too, a little.
        let f = FWD * a.cos() - 2.0 * (u - 0.004) * (u - 0.004);
        let n = norm(add(scale(hf, a.cos() / FWD), scale(hr, a.sin() / ACROSS)));
        add(on(f, u, ACROSS * a.sin()), scale(n, out))
    };

    let mut verts: Vec<Vert> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // A grid of points `p(i, k)` (i across, k along) as one smooth sheet,
    // its triangles facing `outward(p)`.
    let mut sheet = |p: &dyn Fn(usize, usize) -> V3,
                     ni: usize,
                     nk: usize,
                     paint: Paint,
                     ao: f32,
                     outward: &dyn Fn(V3) -> V3| {
        let base = verts.len() as u32;
        let mut normals = vec![[0.0f32; 3]; ni * nk];
        let mut tris = Vec::new();
        for i in 0..ni - 1 {
            for k in 0..nk - 1 {
                let [a, b, c, d] = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
                for t in [[a, b, c], [a, c, d]] {
                    let [pa, pb, pc] = t.map(|(i, k)| p(i, k));
                    let n = cross(sub(pb, pa), sub(pc, pa));
                    let t = if dot(n, outward(pa)) < 0.0 {
                        [t[0], t[2], t[1]]
                    } else {
                        t
                    };
                    let n = if dot(n, outward(pa)) < 0.0 {
                        scale(n, -1.0)
                    } else {
                        n
                    };
                    for &(i, k) in &t {
                        normals[i * nk + k] = add(normals[i * nk + k], n);
                    }
                    tris.push(t.map(|(i, k)| base + (i * nk + k) as u32));
                }
            }
        }
        for i in 0..ni {
            for k in 0..nk {
                verts.push(Vert {
                    p: p(i, k),
                    q: p(i, k),
                    n: norm(normals[i * nk + k]),
                    ao,
                    bones: [HEAD as f32, 0.0, 0.0, 0.0],
                    weights: [1.0, 0.0, 0.0, 0.0],
                    paint,
                });
            }
        }
        idx.extend(tris.into_iter().flatten());
    };

    const NA: usize = 49;
    let angle = |i: usize| -WRAP + 2.0 * WRAP * i as f32 / (NA - 1) as f32;
    let centre = on(0.0, 0.004, 0.0);
    let away = |p: V3| sub(p, centre);
    let toward = |p: V3| sub(centre, p);
    // The lens, front and back, and its frame along the top.
    const LENS: [f32; 6] = [0.0, 0.2, 0.4, 0.6, 0.8, 0.88];
    const FRAME: [f32; 2] = [0.88, 1.0];
    for (rows, paint) in [(&LENS[..], Paint::Lens), (&FRAME[..], Paint::Frame)] {
        let n = rows.len();
        sheet(&|i, k| at(angle(i), rows[k], 0.0), NA, n, paint, 1.0, &away);
        sheet(
            &|i, k| at(angle(i), rows[k], -THICK),
            NA,
            n,
            paint,
            0.6,
            &toward,
        );
    }
    // Its edges: along the bottom and the top, and at each end.
    for (v, paint, dir) in [(0.0, Paint::Lens, -1.0f32), (1.0, Paint::Frame, 1.0)] {
        sheet(
            &|i, k| at(angle(i), v, -THICK * k as f32),
            NA,
            2,
            paint,
            0.8,
            &|_| scale(hu, dir),
        );
    }
    const ENDS: [f32; 7] = [0.0, 0.2, 0.4, 0.6, 0.8, 0.88, 1.0];
    for a in [-WRAP, WRAP] {
        let side = scale(hr, a.signum());
        sheet(
            &|i, k| at(a, ENDS[i], -THICK * k as f32),
            7,
            2,
            Paint::Frame,
            0.8,
            &|_| side,
        );
    }
    // The arms: from the ends of the lens back over the ears, and down
    // behind them; flat bars, deeper at the front.
    for s in [1.0f32, -1.0] {
        let path = [
            at(s * WRAP, 0.78, -THICK * 0.5),
            on(0.02, 0.019, s * 0.083),
            on(-0.024, 0.017, s * 0.081),
            on(-0.048, 0.004, s * 0.074),
        ];
        let depth = [0.009f32, 0.006, 0.0045, 0.004];
        let width = 0.0028;
        let corner = |i: usize, c: usize| {
            let along = norm(sub(path[(i + 1).min(3)], path[i.saturating_sub(1)]));
            let up = norm(sub(hu, scale(along, dot(hu, along))));
            let side = cross(along, up);
            let (x, y) = [
                (1.0f32, 1.0f32),
                (1.0, -1.0),
                (-1.0, -1.0),
                (-1.0, 1.0),
                (1.0, 1.0),
            ][c];
            add(
                path[i],
                add(scale(side, x * width * 0.5), scale(up, y * depth[i] * 0.5)),
            )
        };
        for c in 0..4 {
            let mid = |i: usize| scale(add(corner(i, c), corner(i, c + 1)), 0.5);
            let out = |p: V3| {
                let (mut best, mut d) = (0, f32::MAX);
                for (i, q) in path.iter().enumerate() {
                    if len(sub(p, *q)) < d {
                        best = i;
                        d = len(sub(p, *q));
                    }
                }
                sub(mid(best), path[best])
            };
            sheet(&|i, k| corner(i, c + k), 4, 2, Paint::Frame, 0.9, &out);
        }
    }
    (verts, idx)
}

// ---------------------------------------------------------------------
// The mesh

/// The body as a mesh: `STRIDE` floats per vertex, and triangles.
pub struct Skin {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

/// Build the body with cells `cell` metres across (about 8 mm looks
/// smooth up close).
pub fn build(cell: f32) -> Skin {
    let rest = joints(&rest_pose());
    let sculpt = sculpt(&rest);
    // The body and face...
    let (mut verts, mut indices) = human_mesh(&rest, &sculpt);
    let mut add = |(v, i): (Vec<Vert>, Vec<u32>)| {
        let base = verts.len() as u32;
        verts.extend(v);
        indices.extend(i.iter().map(|x| x + base));
    };
    // ...each shoe on the grid asked for, in a box round it...
    sculpt.pass.set(Some(false));
    for b in rest.ball {
        let lo = [0, 1, 2].map(|a| b[a] - 0.24);
        let hi = [0, 1, 2].map(|a| b[a] + 0.24);
        add(net(&sculpt, lo, hi, cell));
    }
    // ...each hand, fingers and all, on one 2.5 times finer...
    sculpt.pass.set(Some(true));
    for k in 0..2 {
        let (w, g) = (rest.wrist[k], rest.grip[k]);
        let lo = [0, 1, 2].map(|a| w[a].min(g[a]) - 0.07);
        let hi = [0, 1, 2].map(|a| w[a].max(g[a]) + 0.07);
        add(net(&sculpt, lo, hi, cell * 0.4));
    }
    // ...and the helmet and its straps on one twice as fine, so the vents
    // and the straps keep their shape...
    let h = rest.head;
    let lo = [0, 1, 2].map(|a| h[a] - 0.2);
    let hi = [0, 1, 2].map(|a| h[a] + 0.2);
    add(net(&sculpt, lo, hi, cell * 0.5));
    sculpt.pass.set(None);
    // ...and the sunglasses.
    add(glasses(&rest));

    let mut vertices = Vec::with_capacity(verts.len() * STRIDE);
    for v in &verts {
        let (col, mat) = v.paint.look();
        // (Shading darkens a kit colour's share, not its slot.)
        let col = if col[0] < 0.0 {
            [col[0] * v.ao, col[1], col[2]]
        } else {
            scale(col, v.ao)
        };
        vertices.extend_from_slice(&[
            v.p[0], v.p[1], v.p[2], v.n[0], v.n[1], v.n[2], col[0], col[1], col[2], mat,
        ]);
        vertices.extend_from_slice(&v.bones);
        vertices.extend_from_slice(&v.weights);
    }
    Skin { vertices, indices }
}

/// The surface of `sculpt` (its groups in the pass being made) inside the
/// box `lo`..`hi`, made on a grid of `cell`: its vertices, and triangles.
fn net(sculpt: &Sculpt, lo: V3, hi: V3, cell: f32) -> (Vec<Vert>, Vec<u32>) {
    let n = [
        ((hi[0] - lo[0]) / cell).ceil() as usize + 1,
        ((hi[1] - lo[1]) / cell).ceil() as usize + 1,
        ((hi[2] - lo[2]) / cell).ceil() as usize + 1,
    ];
    let idx = |i: usize, j: usize, k: usize| (i * n[1] + j) * n[2] + k;
    let pos = |i: usize, j: usize, k: usize| {
        [
            lo[0] + i as f32 * cell,
            lo[1] + j as f32 * cell,
            lo[2] + k as f32 * cell,
        ]
    };

    // Distances on the grid, worked out in detail only near the surface:
    // a coarse pass first, then blocks it shows the surface may cross.
    let mut field = vec![FAR; n[0] * n[1] * n[2]];
    const B: usize = 4;
    let reach = cell * B as f32 * 1.8;
    for bi in (0..n[0]).step_by(B) {
        for bj in (0..n[1]).step_by(B) {
            for bk in (0..n[2]).step_by(B) {
                let c = pos(
                    (bi + B / 2).min(n[0] - 1),
                    (bj + B / 2).min(n[1] - 1),
                    (bk + B / 2).min(n[2] - 1),
                );
                let d = sculpt.dist(c);
                let fill = d.abs() > reach;
                for i in bi..(bi + B + 1).min(n[0]) {
                    for j in bj..(bj + B + 1).min(n[1]) {
                        for k in bk..(bk + B + 1).min(n[2]) {
                            let v = &mut field[idx(i, j, k)];
                            if fill {
                                if *v == FAR {
                                    *v = d.signum() * reach;
                                }
                            } else {
                                *v = sculpt.dist(pos(i, j, k));
                            }
                        }
                    }
                }
            }
        }
    }

    // Surface net: a vertex in each cell the surface crosses...
    let mut cell_vertex = vec![u32::MAX; n[0] * n[1] * n[2]];
    let mut points: Vec<V3> = Vec::new();
    const CORNERS: [(usize, usize, usize); 8] = [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (1, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (0, 1, 1),
        (1, 1, 1),
    ];
    const EDGES: [(usize, usize); 12] = [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 7),
        (0, 2),
        (1, 3),
        (4, 6),
        (5, 7),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    for i in 0..n[0] - 1 {
        for j in 0..n[1] - 1 {
            for k in 0..n[2] - 1 {
                let v: Vec<f32> = CORNERS
                    .iter()
                    .map(|&(a, b, c)| field[idx(i + a, j + b, k + c)])
                    .collect();
                let inside = v.iter().filter(|x| **x < 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let mut sum = [0.0f32; 3];
                let mut count = 0.0;
                for &(a, b) in &EDGES {
                    if (v[a] < 0.0) != (v[b] < 0.0) {
                        let t = v[a] / (v[a] - v[b]);
                        let pa = CORNERS[a];
                        let pb = CORNERS[b];
                        let p = [
                            pa.0 as f32 + (pb.0 as f32 - pa.0 as f32) * t,
                            pa.1 as f32 + (pb.1 as f32 - pa.1 as f32) * t,
                            pa.2 as f32 + (pb.2 as f32 - pa.2 as f32) * t,
                        ];
                        sum = add(sum, p);
                        count += 1.0;
                    }
                }
                let c = scale(sum, 1.0 / count);
                let p = add(pos(i, j, k), scale(c, cell));
                cell_vertex[idx(i, j, k)] = points.len() as u32;
                points.push(p);
            }
        }
    }
    // ...joined across every grid edge the surface crosses.
    let mut indices: Vec<u32> = Vec::new();
    let mut quad = |a: u32, b: u32, c: u32, d: u32, flip: bool, points: &Vec<V3>| {
        if [a, b, c, d].contains(&u32::MAX) {
            return;
        }
        let (a, b, c, d) = if flip { (a, d, c, b) } else { (a, b, c, d) };
        // Split along the shorter diagonal.
        let ac = len(sub(points[a as usize], points[c as usize]));
        let bd = len(sub(points[b as usize], points[d as usize]));
        if ac <= bd {
            indices.extend([a, b, c, a, c, d]);
        } else {
            indices.extend([a, b, d, b, c, d]);
        }
    };
    for i in 0..n[0] - 1 {
        for j in 0..n[1] - 1 {
            for k in 0..n[2] - 1 {
                let here = field[idx(i, j, k)] < 0.0;
                if j > 0 && k > 0 && here != (field[idx(i + 1, j, k)] < 0.0) {
                    quad(
                        cell_vertex[idx(i, j - 1, k - 1)],
                        cell_vertex[idx(i, j, k - 1)],
                        cell_vertex[idx(i, j, k)],
                        cell_vertex[idx(i, j - 1, k)],
                        here,
                        &points,
                    );
                }
                if i > 0 && k > 0 && here != (field[idx(i, j + 1, k)] < 0.0) {
                    quad(
                        cell_vertex[idx(i - 1, j, k - 1)],
                        cell_vertex[idx(i - 1, j, k)],
                        cell_vertex[idx(i, j, k)],
                        cell_vertex[idx(i, j, k - 1)],
                        here,
                        &points,
                    );
                }
                if i > 0 && j > 0 && here != (field[idx(i, j, k + 1)] < 0.0) {
                    quad(
                        cell_vertex[idx(i - 1, j - 1, k)],
                        cell_vertex[idx(i, j - 1, k)],
                        cell_vertex[idx(i, j, k)],
                        cell_vertex[idx(i - 1, j, k)],
                        here,
                        &points,
                    );
                }
            }
        }
    }

    // Settle each vertex onto the true surface, then shade, weight and
    // paint it.
    let mut verts: Vec<Vert> = points
        .iter()
        .map(|p| {
            let mut p = *p;
            for _ in 0..2 {
                let d = sculpt.dist(p);
                let g = sculpt.normal(p);
                p = sub(p, scale(g, d));
            }
            let nrm = sculpt.normal(p);
            let part = sculpt.part_at(p);
            let (bones, weights) = part
                .map(|x| sculpt.weights(x, p))
                .unwrap_or(([PELVIS as f32, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]));
            Vert {
                p,
                q: p,
                n: nrm,
                ao: sculpt.occlusion(p, nrm),
                bones,
                weights,
                paint: sculpt.paint_at(p),
            }
        })
        .collect();

    // Crisp kit lines: a triangle whose corners are painted differently is
    // cut exactly along the boundary between the paints, so a sleeve hem
    // or a chest band is a clean line, not a jagged blend.
    let mut out = Vec::with_capacity(indices.len());
    let paint_at = |_: &Vert, q: V3| sculpt.paint_at(q);
    for t in indices.chunks(3) {
        split(&paint_at, &mut verts, [t[0], t[1], t[2]], 0, &mut out);
    }
    (verts, out)
}

/// A vertex of the body while it is being made.
#[derive(Debug, Clone, Copy)]
struct Vert {
    p: V3,
    /// Where it is painted from: the same, or for the human, where it is
    /// as the body stands.
    q: V3,
    n: V3,
    ao: f32,
    bones: [f32; 4],
    weights: [f32; 4],
    paint: Paint,
}

impl Sculpt {
    fn paint_at(&self, p: V3) -> Paint {
        self.part_at(p).map(|x| (x.paint)(p)).unwrap_or(Paint::Skin)
    }
}

/// A point `t` of the way from `a` to `b`. Its bones are a merge of both
/// ends' (the same however it is reached), so the two copies made along a
/// boundary bend exactly alike and no crack opens between them.
fn between(a: &Vert, b: &Vert, t: f32, paint: Paint) -> Vert {
    let mut bw: Vec<(f32, f32)> = Vec::new();
    for (v, f) in [(a, 1.0 - t), (b, t)] {
        for i in 0..4 {
            let w = v.weights[i] * f;
            if w <= 0.0 {
                continue;
            }
            match bw.iter_mut().find(|x| x.0 == v.bones[i]) {
                Some(x) => x.1 += w,
                None => bw.push((v.bones[i], w)),
            }
        }
    }
    bw.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.total_cmp(&y.0)));
    bw.truncate(4);
    let sum: f32 = bw.iter().map(|x| x.1).sum();
    let mut bones = [0.0; 4];
    let mut weights = [0.0; 4];
    for (i, (b, w)) in bw.into_iter().enumerate() {
        bones[i] = b;
        weights[i] = w / sum;
    }
    Vert {
        p: lerp(a.p, b.p, t),
        q: lerp(a.q, b.q, t),
        n: norm(lerp(a.n, b.n, t)),
        ao: a.ao + (b.ao - a.ao) * t,
        bones,
        weights,
        paint,
    }
}

/// The paint at a point near the vertex: the sculpture's, or as the
/// human's region round that vertex has it.
type PaintAt<'a> = dyn Fn(&Vert, V3) -> Paint + 'a;

/// Where along `a`-`b` the paint stops being `a`'s.
fn crossing(paint_at: &PaintAt, a: &Vert, b: &Vert) -> f32 {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..7 {
        let mid = (lo + hi) / 2.0;
        if paint_at(a, lerp(a.q, b.q, mid)) == a.paint {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// Add the triangle `t` to `out`, cut along paint boundaries.
fn split(paint_at: &PaintAt, verts: &mut Vec<Vert>, t: [u32; 3], depth: u32, out: &mut Vec<u32>) {
    let v = t.map(|i| verts[i as usize]);
    let same = |i: usize, j: usize| v[i].paint == v[j].paint;
    if (same(0, 1) && same(1, 2)) || depth >= 5 {
        out.extend(t);
        return;
    }
    // The corner on its own (if two share a paint), else the first.
    let odd = if same(1, 2) {
        0
    } else if same(0, 2) {
        1
    } else if same(0, 1) {
        2
    } else {
        0
    };
    let (o, x, y) = (odd, (odd + 1) % 3, (odd + 2) % 3);
    let tx = crossing(paint_at, &v[o], &v[x]);
    let ty = crossing(paint_at, &v[o], &v[y]);
    let mut push = |vert: Vert| {
        verts.push(vert);
        (verts.len() - 1) as u32
    };
    // Each crossing twice: once in the odd corner's paint, once in the
    // paint just beyond the boundary (which may be another band before
    // the far corner's: the rest is cut again).
    let beyond = |b: usize, t: f32| paint_at(&v[o], lerp(v[o].q, v[b].q, t));
    let (px, py) = (beyond(x, tx), beyond(y, ty));
    let ox = push(between(&v[o], &v[x], tx, v[o].paint));
    let oy = push(between(&v[o], &v[y], ty, v[o].paint));
    let xo = push(between(&v[o], &v[x], tx, px));
    let yo = push(between(&v[o], &v[y], ty, py));
    out.extend([t[o], ox, oy]);
    split(paint_at, verts, [xo, t[x], t[y]], depth + 1, out);
    split(paint_at, verts, [xo, t[y], yo], depth + 1, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_is_a_well_formed_mesh() {
        let skin = build(0.02);
        let n = skin.vertices.len() / STRIDE;
        assert!(n > 1000, "{n} vertices");
        assert_eq!(skin.indices.len() % 3, 0);
        assert!(skin.indices.iter().all(|&i| (i as usize) < n));
        for v in skin.vertices.chunks(STRIDE) {
            assert!(v.iter().all(|x| x.is_finite()), "{v:?}");
            assert!((len([v[3], v[4], v[5]]) - 1.0).abs() < 1e-3, "unit normals");
            let w: f32 = v[14..18].iter().sum();
            assert!((w - 1.0).abs() < 1e-3, "weights sum to 1: {w}");
            assert!(v[10..14].iter().all(|b| (*b as usize) < BONES));
        }
    }

    #[test]
    fn at_rest_the_bones_do_not_move_anything() {
        let rest = joints(&rest_pose());
        let skin = build(0.03);
        let _ = skin;
        for m in skinning(&rest_inverse(), &rest) {
            for (i, x) in m.iter().enumerate() {
                let identity = if i % 5 == 0 { 1.0 } else { 0.0 };
                assert!((x - identity).abs() < 1e-4, "{m:?}");
            }
        }
    }

    #[test]
    fn feet_follow_the_pedals() {
        // Turn the cranks: the shoe's vertices move with the foot bone.
        let skin = build(0.03);
        let mut p = rest_pose();
        p.crank += 1.0;
        let posed = joints(&p);
        let _ = &skin;
        let m = skinning(&rest_inverse(), &posed);
        let f = FOOT[0];
        let rest_toe = segments(&joints(&rest_pose()))[f].1;
        let moved = transform(&m[f], [rest_toe[0], rest_toe[1], rest_toe[2], 1.0]);
        let want = segments(&posed)[f].1;
        assert!(len(sub([moved[0], moved[1], moved[2]], want)) < 1e-4);
    }

    #[test]
    fn the_rider_is_posed_with_the_bodys_own_measurements() {
        // `mesh::joints` places the joints with these lengths: they must be
        // the body's, or it would stretch or squash where it bends.
        use super::super::mesh as m;
        let h = Human::load();
        let s = h.standing();
        let d = |a: V3, b: V3| len(sub(a, b));
        let both = |f: &dyn Fn(usize) -> f32| (f(0) + f(1)) / 2.0;
        let mid = |p: [V3; 2]| lerp(p[0], p[1], 0.5);
        let side = |p: V3| [p[0], p[1], 0.0];
        let mut wrong = Vec::new();
        for (name, have, want) in [
            ("thigh", both(&|k| d(s.hip[k], s.knee[k])), m::THIGH),
            ("shin", both(&|k| d(s.knee[k], s.ankle[k])), m::SHIN),
            (
                "upper arm",
                both(&|k| d(s.shoulder[k], s.elbow[k])),
                m::UPPER_ARM,
            ),
            ("forearm", both(&|k| d(s.elbow[k], s.wrist[k])), m::FOREARM),
            ("hips", d(s.hip[0], s.hip[1]) / 2.0, m::HIP_HALF),
            (
                "shoulders",
                d(s.shoulder[0], s.shoulder[1]) / 2.0,
                m::SHOULDER_HALF,
            ),
            ("torso", d(side(mid(s.shoulder)), side(s.hips)), m::TORSO),
            ("head", d(s.head, s.shoulders), m::HEAD_ABOVE),
        ] {
            if (have - want).abs() >= 0.002 {
                wrong.push(format!("{name}: body {have}, posed with {want}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("; "));
    }

    #[test]
    fn the_rider_wears_his_kit() {
        let skin = build(0.015);
        let count = |c: V3| {
            skin.vertices
                .chunks(STRIDE)
                .filter(|v| len(sub([v[6], v[7], v[8]], c)) < 0.35 * len(c).max(0.05))
                .count()
        };
        // Jersey (marked for the jersey colour), helmet and shoes are there.
        let jersey = skin.vertices.chunks(STRIDE).filter(|v| v[6] < 0.0).count();
        assert!(jersey > 200, "{jersey}");
        assert!(count(Paint::Helmet.look().0) > 50);
        assert!(count(Paint::Shoe.look().0) > 30);
        // Head, helmet and shoes are rigid.
        let rigid = skin
            .vertices
            .chunks(STRIDE)
            .filter(|v| v[14] == 1.0 && (v[10] as usize == HEAD))
            .count();
        assert!(rigid > 100);
    }
}
