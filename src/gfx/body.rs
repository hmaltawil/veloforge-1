//! The rider's skeleton: the bones that bend the rider's mesh (`figure.rs`)
//! on the graphics card, following the pose in `mesh::joints`.
//!
//! The mesh is modelled in the pose [`rest_pose`] gives, by
//! `tools/figures/rider.py`, which reads that pose from
//! `tools/figures/poses.json` (written by `figure.rs`'s `write_poses`).

use super::hands;
use super::math::*;
use super::mesh::{joints, Joints, RiderPose};

pub const BONES: usize = 17;
/// The bones of the fingers, after those: per hand (right, then left) three
/// a finger from its root, thumb to little finger.
pub const FINGERS: usize = 30;
/// Last, each forearm's lower end, which turns over with its hand.
pub const TWIST: usize = BONES + FINGERS;
pub const ALL_BONES: usize = TWIST + 2;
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

/// The pose the rider is modelled in: seated, pedals level, in the body's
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

/// Each bone's rest frame, inverted.
pub fn rest_inverse() -> [M4; BONES] {
    frames(&joints(&rest_pose())).map(|m| rigid_inverse(&m))
}

/// A turn by `turn` (its axis, as long as its angle) about the point `o`,
/// in the right hand's frame; or its mirror image, in the left's (which has
/// its sideways the other way).
fn turn_at(o: V3, turn: V3, left: bool) -> M4 {
    let (o, turn) = if left {
        ([o[0], o[1], -o[2]], [-turn[0], -turn[1], turn[2]])
    } else {
        (o, turn)
    };
    let angle = len(turn);
    let axis = scale(turn, 1.0 / angle.max(1e-6));
    let (s, c) = angle.sin_cos();
    let mut m = [0.0; 16];
    for i in 0..3 {
        let mut e = [0.0; 3];
        e[i] = 1.0;
        let col = add(
            add(scale(e, c), scale(cross(axis, e), s)),
            scale(axis, axis[i] * (1.0 - c)),
        );
        m[4 * i..4 * i + 3].copy_from_slice(&col);
    }
    let moved = transform(&m, [o[0], o[1], o[2], 0.0]);
    for i in 0..3 {
        m[12 + i] = o[i] - moved[i];
    }
    m[15] = 1.0;
    m
}

/// How far `b` is turned from `a`, about the direction `axis` of what both
/// move.
fn turn_about(a: &M4, b: &M4, axis: V3) -> f32 {
    let col = |m: &M4, i: usize| norm([m[4 * i], m[4 * i + 1], m[4 * i + 2]]);
    let d = |i: usize, j: usize| dot(col(a, i), col(b, j));
    let skew = [d(2, 1) - d(1, 2), d(0, 2) - d(2, 0), d(1, 0) - d(0, 1)];
    2.0 * dot(skew, axis).atan2(1.0 + d(0, 0) + d(1, 1) + d(2, 2))
}

/// A turn by `a` about x.
fn turn_x(a: f32) -> M4 {
    let (s, c) = a.sin_cos();
    [
        1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// The matrices that bend the rider into the pose `j`: each bone's
/// frame now, after the inverse of its frame at rest.
pub fn skinning(rest_inverse: &[M4; BONES], j: &Joints) -> [M4; ALL_BONES] {
    let now = frames(j);
    let mut out = [[0.0; 16]; ALL_BONES];
    for b in 0..BONES {
        out[b] = mul(&now[b], &rest_inverse[b]);
    }
    for (k, hand) in HAND.into_iter().enumerate() {
        for finger in 0..5 {
            let mut m = now[hand];
            for i in 3 * finger..3 * finger + 3 {
                m = mul(&m, &turn_at(hands::PIVOTS[i], j.fingers[i], k == 1));
                out[BONES + 15 * k + i] = mul(&m, &rest_inverse[hand]);
            }
        }
        let arm = FOREARM[k];
        let rest = &rest_inverse[arm];
        let twist = turn_about(&out[arm], &out[hand], norm([rest[0], rest[4], rest[8]]));
        out[TWIST + k] = mul(&mul(&now[arm], &turn_x(twist)), rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rest_the_bones_do_not_move_anything() {
        let rest = joints(&rest_pose());
        for m in skinning(&rest_inverse(), &rest) {
            for (i, x) in m.iter().enumerate() {
                let identity = if i % 5 == 0 { 1.0 } else { 0.0 };
                assert!((x - identity).abs() < 1e-4, "{m:?}");
            }
        }
    }

    #[test]
    fn feet_follow_the_pedals() {
        // Turn the cranks: the shoe moves with the foot bone.
        let mut p = rest_pose();
        p.crank += 1.0;
        let posed = joints(&p);
        let m = skinning(&rest_inverse(), &posed);
        let f = FOOT[0];
        let rest_toe = segments(&joints(&rest_pose()))[f].1;
        let moved = transform(&m[f], [rest_toe[0], rest_toe[1], rest_toe[2], 1.0]);
        let want = segments(&posed)[f].1;
        assert!(len(sub([moved[0], moved[1], moved[2]], want)) < 1e-4);
    }
}
