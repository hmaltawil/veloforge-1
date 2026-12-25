//! What farm and village buildings are made of, in metres: x along the
//! building (its long side faces the road), z across it, y up.

use super::math::*;
use super::mesh::{tinted, Mesh, MAT_GLOSS, MAT_LAMP, MAT_MATT, MAT_SMOKE, MAT_WINDOW};

pub(super) const STONE: V3 = [0.2, 0.19, 0.18];
pub(super) const TIMBER: V3 = [0.11, 0.07, 0.045];
const FRAME: V3 = [0.58, 0.56, 0.52];
pub(super) const GLASS: V3 = [0.03, 0.04, 0.055];
/// How deep the stone footings go: on a slope a building stands at the top
/// of its ground, and the footing shows below it on the downhill side.
pub const FOUNDATION: f32 = 3.5;

/// What a building is made of: materials for its walls and its roof, and the
/// colour and material of its footing.
pub(super) struct Stuff {
    pub walls: f32,
    pub roof: f32,
    pub footing: (V3, f32),
}

/// A side of a building, seen from outside.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    /// The long sides: +z (front, towards the road) and -z.
    Front,
    Back,
    /// The gable ends: +x and -x.
    East,
    West,
}

/// A point on a wall plane: `u` to the right as seen from outside, `v` up,
/// `d` out from the building's centre.
pub(super) fn at(side: Side, u: f32, v: f32, d: f32) -> V3 {
    match side {
        Side::Front => [u, v, d],
        Side::Back => [-u, v, -d],
        Side::East => [d, v, -u],
        Side::West => [-d, v, u],
    }
}

impl Mesh {
    /// A flat rectangle on a wall, facing out.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn panel(
        &mut self,
        side: Side,
        u0: f32,
        u1: f32,
        v0: f32,
        v1: f32,
        d: f32,
        col: V3,
    ) {
        self.quad(
            at(side, u0, v0, d),
            at(side, u1, v0, d),
            at(side, u1, v1, d),
            at(side, u0, v1, d),
            col,
        );
    }

    /// A window centred at `u`, from `v0` to `v1`, on a wall `d` out: a
    /// frame, glass (lit at night when `lit`), a cross of glazing bars, a
    /// sill and, when given their colour, shutters.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn window(
        &mut self,
        side: Side,
        u: f32,
        w: f32,
        v0: f32,
        v1: f32,
        d: f32,
        lit: bool,
        shutters: Option<V3>,
    ) {
        let (a, b) = (u - w / 2.0, u + w / 2.0);
        let f = 0.08;
        // Layers far enough apart not to flicker against each other from
        // a distance.
        self.panel(side, a - f, b + f, v0 - f, v1 + f, d + 0.04, FRAME);
        self.mat = if lit { MAT_WINDOW } else { MAT_GLOSS };
        self.panel(side, a, b, v0, v1, d + 0.07, GLASS);
        self.mat = MAT_MATT;
        // Curtains drawn back to each side.
        let cw = (b - a) * 0.2;
        let curtain = [0.78, 0.72, 0.6];
        self.panel(side, a, a + cw, v0, v1, d + 0.085, curtain);
        self.panel(side, b - cw, b, v0, v1, d + 0.085, curtain);
        let bar = 0.035;
        self.panel(side, u - bar, u + bar, v0, v1, d + 0.1, FRAME);
        let mid = v0 + (v1 - v0) * 0.6;
        self.panel(side, a, b, mid - bar, mid + bar, d + 0.1, FRAME);
        // The sill sticks out.
        let s0 = at(side, a - 0.12, v0 - f - 0.07, d);
        let s1 = at(side, b + 0.12, v0 - f, d + 0.12);
        self.cuboid(
            [s0[0].min(s1[0]), s0[1], s0[2].min(s1[2])],
            [s0[0].max(s1[0]), s1[1], s0[2].max(s1[2])],
            [0.42, 0.4, 0.37],
        );
        if let Some(col) = shutters {
            let sw = w * 0.5;
            self.panel(
                side,
                a - f - sw - 0.04,
                a - f - 0.04,
                v0 - f,
                v1 + f,
                d + 0.05,
                col,
            );
            self.panel(
                side,
                b + f + 0.04,
                b + f + sw + 0.04,
                v0 - f,
                v1 + f,
                d + 0.05,
                col,
            );
        }
    }

    /// A door centred at `u`, `w` wide and `h` high, with its frame, a
    /// step in front and, if `canopy`, a little roof over it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn door(
        &mut self,
        side: Side,
        u: f32,
        w: f32,
        h: f32,
        d: f32,
        col: V3,
        canopy: bool,
    ) {
        let (a, b) = (u - w / 2.0, u + w / 2.0);
        self.panel(side, a - 0.1, b + 0.1, 0.0, h + 0.1, d + 0.04, FRAME);
        self.panel(side, a, b, 0.0, h, d + 0.07, col);
        // Two panels and a handle.
        let ins = scale(col, 0.75);
        self.panel(side, a + 0.12, b - 0.12, h * 0.55, h - 0.15, d + 0.09, ins);
        self.panel(side, a + 0.12, b - 0.12, 0.15, h * 0.45, d + 0.09, ins);
        self.panel(
            side,
            b - 0.2,
            b - 0.12,
            h * 0.48,
            h * 0.52,
            d + 0.1,
            [0.5, 0.45, 0.3],
        );
        let p0 = at(side, a - 0.35, -FOUNDATION, d);
        let p1 = at(side, b + 0.35, 0.0, d + 0.55);
        self.cuboid(
            [p0[0].min(p1[0]), p0[1], p0[2].min(p1[2])],
            [p0[0].max(p1[0]), p1[1], p0[2].max(p1[2])],
            STONE,
        );
        if canopy {
            let c0 = at(side, a - 0.5, h + 0.25, d);
            let c1 = at(side, b + 0.5, h + 0.4, d + 0.9);
            self.cuboid(
                [c0[0].min(c1[0]), c0[1], c0[2].min(c1[2])],
                [c0[0].max(c1[0]), c1[1], c0[2].max(c1[2])],
                tinted([0.85, 0.85, 0.85]),
            );
        }
    }

    /// A box standing out from a wall: `u0..u1` along it, `v0..v1` up,
    /// `d0..d1` out from the building's centre.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn block(
        &mut self,
        side: Side,
        u0: f32,
        u1: f32,
        v0: f32,
        v1: f32,
        d0: f32,
        d1: f32,
        col: V3,
    ) {
        let (p, q) = (at(side, u0, v0, d0), at(side, u1, v1, d1));
        self.cuboid(
            [p[0].min(q[0]), p[1], p[2].min(q[2])],
            [p[0].max(q[0]), q[1], p[2].max(q[2])],
            col,
        );
    }

    /// A box of flowers under a window centred at `u`, its top at `v`.
    pub(super) fn flower_box(&mut self, side: Side, u: f32, w: f32, v: f32, d: f32, seed: u32) {
        let (a, b) = (u - w / 2.0 - 0.1, u + w / 2.0 + 0.1);
        self.block(side, a, b, v - 0.3, v, d, d + 0.32, [0.3, 0.17, 0.08]);
        self.block(
            side,
            a + 0.04,
            b - 0.04,
            v,
            v + 0.12,
            d + 0.04,
            d + 0.3,
            [0.08, 0.2, 0.05],
        );
        let colours = [
            [0.75, 0.08, 0.08],
            [0.85, 0.35, 0.55],
            [0.85, 0.7, 0.1],
            [0.85, 0.82, 0.78],
            [0.5, 0.2, 0.6],
        ];
        let n = ((b - a) / 0.22) as usize;
        for k in 0..n {
            let x = a + 0.12 + k as f32 * (b - a - 0.24) / (n - 1).max(1) as f32;
            let c = colours[(k + seed as usize) % colours.len()];
            let h = 0.12 + 0.08 * ((k * 7 + seed as usize) % 3) as f32 / 2.0;
            self.block(
                side,
                x - 0.07,
                x + 0.07,
                v + 0.08,
                v + 0.08 + h,
                d + 0.1,
                d + 0.26,
                c,
            );
        }
    }

    /// A wooden bench against a wall, centred at `u`.
    pub(super) fn bench(&mut self, side: Side, u: f32, d: f32) {
        let wood = [0.33, 0.2, 0.1];
        self.block(side, u - 0.8, u + 0.8, 0.42, 0.5, d + 0.12, d + 0.55, wood);
        self.block(side, u - 0.8, u + 0.8, 0.6, 0.95, d + 0.1, d + 0.185, wood);
        for x in [u - 0.7, u + 0.62] {
            self.block(
                side,
                x,
                x + 0.08,
                0.0,
                0.42,
                d + 0.14,
                d + 0.53,
                scale(wood, 0.7),
            );
        }
    }

    /// A terracotta pot with a plant, at `u` in front of a wall.
    pub(super) fn pot(&mut self, side: Side, u: f32, d: f32) {
        self.block(
            side,
            u - 0.2,
            u + 0.2,
            0.0,
            0.45,
            d + 0.2,
            d + 0.6,
            [0.5, 0.24, 0.14],
        );
        self.block(
            side,
            u - 0.3,
            u + 0.3,
            0.45,
            0.85,
            d + 0.12,
            d + 0.68,
            [0.07, 0.19, 0.05],
        );
        self.block(
            side,
            u - 0.18,
            u + 0.18,
            0.85,
            1.05,
            d + 0.25,
            d + 0.55,
            [0.09, 0.23, 0.06],
        );
    }

    /// A lamp on a bracket, lit after dark.
    pub(super) fn lamp(&mut self, side: Side, u: f32, v: f32, d: f32) {
        self.block(
            side,
            u - 0.04,
            u + 0.04,
            v + 0.15,
            v + 0.22,
            d,
            d + 0.3,
            [0.08, 0.08, 0.08],
        );
        self.mat = MAT_LAMP;
        self.block(
            side,
            u - 0.1,
            u + 0.1,
            v - 0.12,
            v + 0.15,
            d + 0.2,
            d + 0.4,
            [0.3, 0.22, 0.12],
        );
        self.mat = MAT_MATT;
        self.block(
            side,
            u - 0.13,
            u + 0.13,
            v + 0.15,
            v + 0.2,
            d + 0.17,
            d + 0.43,
            [0.08, 0.08, 0.08],
        );
    }

    /// A bicycle leaning on a wall, centred at `u`.
    pub(super) fn bicycle(&mut self, side: Side, u: f32, d: f32) {
        let tyre = [0.04, 0.04, 0.04];
        let frame = [0.55, 0.08, 0.06];
        let dd = d + 0.3;
        let r = 0.34;
        // Each wheel a ring of short strips, both faces, the back one a
        // little behind the front one.
        let thick = 0.012;
        for c in [u - 0.52, u + 0.52] {
            for k in 0..14 {
                let a0 = k as f32 / 14.0 * std::f32::consts::TAU;
                let a1 = (k + 1) as f32 / 14.0 * std::f32::consts::TAU;
                for back in [0.0, thick] {
                    let ring =
                        |a: f32, rr: f32| at(side, c + a.cos() * rr, r + a.sin() * rr, dd - back);
                    let (p0, p1) = (ring(a0, r), ring(a1, r));
                    let (q1, q0) = (ring(a1, r - 0.05), ring(a0, r - 0.05));
                    if back == 0.0 {
                        self.quad(p0, p1, q1, q0, tyre);
                    } else {
                        self.quad(p0, q0, q1, p1, tyre);
                    }
                }
            }
        }
        // The frame: tubes as strips between joints, both faces.
        let joint = |x: f32, y: f32| (u + x, y);
        let (rear, front) = (joint(-0.52, r), joint(0.52, r));
        let (crank, seat, head) = (joint(-0.05, r), joint(-0.22, 0.85), joint(0.38, 0.88));
        let tube = |m: &mut Mesh, a: (f32, f32), b: (f32, f32), w: f32, col: V3| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = (dx * dx + dy * dy).sqrt().max(1e-4);
            let (nx, ny) = (-dy / l * w, dx / l * w);
            for back in [0.0, 2.0 * thick + 0.01] {
                let p = |x: f32, y: f32| at(side, x, y, dd + 0.01 - back);
                let (p0, p1) = (p(a.0 - nx, a.1 - ny), p(b.0 - nx, b.1 - ny));
                let (p2, p3) = (p(b.0 + nx, b.1 + ny), p(a.0 + nx, a.1 + ny));
                if back == 0.0 {
                    m.quad(p0, p1, p2, p3, col);
                } else {
                    m.quad(p0, p3, p2, p1, col);
                }
            }
        };
        for (a, b) in [
            (rear, crank),
            (crank, seat),
            (seat, rear),
            (seat, head),
            (crank, head),
            (head, front),
        ] {
            tube(self, a, b, 0.025, frame);
        }
        // Saddle and handlebar.
        tube(
            self,
            joint(-0.32, 0.9),
            joint(-0.12, 0.9),
            0.035,
            [0.05, 0.05, 0.05],
        );
        tube(
            self,
            joint(0.38, 0.88),
            joint(0.3, 1.02),
            0.02,
            [0.3, 0.3, 0.3],
        );
        tube(
            self,
            joint(0.22, 1.02),
            joint(0.38, 1.02),
            0.025,
            [0.05, 0.05, 0.05],
        );
    }

    /// A white picket fence around the front garden, `len` wide and `deep`
    /// out from the front wall at `d`, with an open gate before the door at
    /// `door` and a stone path from it to the door.
    pub(super) fn front_garden(&mut self, len: f32, d: f32, deep: f32, door: f32) {
        let white = [0.66, 0.65, 0.6];
        let (x0, x1, z) = (-len / 2.0 - 0.6, len / 2.0 + 0.6, d + deep);
        // A picket: a thin board between the ground and `h`, its back face
        // a finger's breadth behind its front one (in the same place, the
        // two would flicker through each other).
        let picket = |m: &mut Mesh, a: V3, b: V3, h: f32| {
            let (p0, p1) = ([a[0], 0.0, a[2]], [b[0], 0.0, b[2]]);
            let up = [0.0, h, 0.0];
            m.quad(p0, p1, add(p1, up), add(p0, up), white);
            let back = scale(norm(cross(sub(p1, p0), up)), -0.015);
            let (p0, p1) = (add(p0, back), add(p1, back));
            m.quad(p1, p0, add(p0, up), add(p1, up), white);
        };
        let gate = (door - 0.6, door + 0.6);
        // Along the front, with a gap for the gate.
        let mut x = x0;
        while x < x1 {
            if !(x > gate.0 - 0.1 && x < gate.1) {
                picket(
                    self,
                    [x, 0.0, z],
                    [x + 0.1, 0.0, z],
                    0.95 + 0.06 * ((x * 3.0).sin()),
                );
            }
            x += 0.32;
        }
        // Down both sides, back to the house.
        for sx in [x0, x1] {
            let mut zz = d + 0.4;
            while zz < z {
                // (Just clear of the rails' outer faces.)
                let px = sx + 0.01;
                picket(self, [px, 0.0, zz], [px, 0.0, zz + 0.1], 0.95);
                zz += 0.32;
            }
        }
        // Rails behind the pickets, and posts at the corners and the gate.
        for y in [0.3f32, 0.75] {
            for (a, b) in [(x0, gate.0), (gate.1, x1)] {
                self.cuboid([a, y, z - 0.07], [b, y + 0.07, z - 0.02], white);
            }
            for sx in [x0, x1] {
                self.cuboid([sx - 0.05, y, d + 0.3], [sx, y + 0.07, z], white);
            }
        }
        for px in [x0, x1, gate.0, gate.1] {
            self.cuboid(
                [px - 0.07, 0.0, z - 0.07],
                [px + 0.07, 1.15, z + 0.07],
                white,
            );
        }
        // The gate, standing open into the garden.
        let (hx, hz) = (gate.0 + 0.1, z);
        let open = 1.15f32;
        let w = gate.1 - gate.0 - 0.2;
        let (ex, ez) = (hx + w * open.cos(), hz - w * open.sin());
        for k in 0..5 {
            let f0 = k as f32 / 4.0 + 0.04;
            let f1 = f0 + 0.12;
            let p = |f: f32| [hx + (ex - hx) * f, 0.0, hz + (ez - hz) * f];
            picket(self, p(f0), p(f1), 0.9);
        }
        // The path: stone slabs from the gate to the door.
        let stone = [0.42, 0.4, 0.37];
        let mut zz = d + 0.7;
        let mut k = 0;
        while zz < z - 0.2 {
            let jitter = 0.08 * ((k * 7 % 5) as f32 - 2.0) / 2.0;
            self.cuboid(
                [door - 0.45 + jitter, 0.0, zz],
                [door + 0.45 + jitter, 0.05, zz + 0.5],
                stone,
            );
            zz += 0.62;
            k += 1;
        }
    }

    /// A garden table with two chairs under a striped parasol, at (x, z).
    pub(super) fn garden_table(&mut self, x: f32, z: f32) {
        let wood = [0.42, 0.28, 0.15];
        self.cuboid([x - 0.5, 0.72, z - 0.5], [x + 0.5, 0.78, z + 0.5], wood);
        for (dx, dz) in [(-0.42, -0.42), (0.36, -0.42), (-0.42, 0.36), (0.36, 0.36)] {
            self.cuboid(
                [x + dx, 0.0, z + dz],
                [x + dx + 0.06, 0.72, z + dz + 0.06],
                scale(wood, 0.7),
            );
        }
        for side in [-1.0f32, 1.0] {
            let cx = x + side * 0.85;
            self.cuboid(
                [cx - 0.22, 0.42, z - 0.22],
                [cx + 0.22, 0.47, z + 0.22],
                wood,
            );
            let bx = cx + side * 0.2;
            self.cuboid(
                [bx - 0.03, 0.47, z - 0.22],
                [bx + 0.03, 0.95, z + 0.22],
                wood,
            );
            for dz in [-0.2f32, 0.16] {
                self.cuboid(
                    [cx - 0.2, 0.0, z + dz],
                    [cx - 0.15, 0.42, z + dz + 0.04],
                    scale(wood, 0.7),
                );
                self.cuboid(
                    [cx + 0.15, 0.0, z + dz],
                    [cx + 0.2, 0.42, z + dz + 0.04],
                    scale(wood, 0.7),
                );
            }
        }
        // The parasol: a pole and a striped cone, both faces.
        self.cuboid(
            [x - 0.03, 0.0, z - 0.03],
            [x + 0.03, 2.3, z + 0.03],
            [0.6, 0.6, 0.6],
        );
        let n = 12;
        for k in 0..n {
            let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let col = if k % 2 == 0 {
                [0.7, 0.08, 0.06]
            } else {
                [0.75, 0.73, 0.68]
            };
            let top = [x, 2.4, z];
            let e = |a: f32| [x + a.cos() * 1.3, 1.95, z + a.sin() * 1.3];
            self.tri(top, e(a1), e(a0), col);
            // Its underside, just below.
            let down = |p: V3| [p[0], p[1] - 0.015, p[2]];
            self.tri(down(top), down(e(a0)), down(e(a1)), scale(col, 0.7));
        }
    }

    /// The same, built of `stuff`, and without the rows of tiles, which its
    /// roof has in its pattern.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gabled_in(
        &mut self,
        len: f32,
        dep: f32,
        wall: f32,
        ridge: f32,
        over: f32,
        walls: V3,
        plinth: f32,
        stuff: &Stuff,
    ) {
        let (hx, hz) = (len / 2.0, dep / 2.0);
        // A stone footing, then the walls.
        self.mat = stuff.footing.1;
        self.cuboid(
            [-hx - 0.06, -FOUNDATION, -hz - 0.06],
            [hx + 0.06, plinth, hz + 0.06],
            stuff.footing.0,
        );
        self.mat = stuff.walls;
        self.cuboid([-hx, plinth, -hz], [hx, wall, hz], walls);
        // The gables.
        for (x, s) in [(hx, 1.0f32), (-hx, -1.0)] {
            let (a, b) = ([x, wall, -hz * s], [x, wall, hz * s]);
            self.tri(a, [x, ridge, 0.0], b, walls);
        }
        self.mat = MAT_MATT;
        // Each side of the roof: the top, the underside, the fascia board
        // along the eaves and the boards along the gable edges.
        let roof = tinted([1.0, 1.0, 1.0]);
        let under = tinted([0.42, 0.42, 0.42]);
        let t = 0.18;
        let slope = (ridge - wall) / hz;
        let (ex, ez) = (hx + over, hz + over);
        let ey = wall - over * slope;
        for s in [1.0f32, -1.0] {
            let eave = |x: f32, dy: f32| [x, ey + dy, ez * s];
            let top = |x: f32, dy: f32| [x, ridge + dy, 0.0];
            if s > 0.0 {
                self.mat = stuff.roof;
                self.quad(eave(-ex, t), eave(ex, t), top(ex, t), top(-ex, t), roof);
                self.mat = MAT_MATT;
                self.quad(
                    eave(-ex, 0.0),
                    top(-ex, 0.0),
                    top(ex, 0.0),
                    eave(ex, 0.0),
                    under,
                );
                self.quad(
                    eave(-ex, 0.0),
                    eave(ex, 0.0),
                    eave(ex, t),
                    eave(-ex, t),
                    TIMBER,
                );
            } else {
                self.mat = stuff.roof;
                self.quad(eave(ex, t), eave(-ex, t), top(-ex, t), top(ex, t), roof);
                self.mat = MAT_MATT;
                self.quad(
                    eave(ex, 0.0),
                    top(ex, 0.0),
                    top(-ex, 0.0),
                    eave(-ex, 0.0),
                    under,
                );
                self.quad(
                    eave(ex, 0.0),
                    eave(-ex, 0.0),
                    eave(-ex, t),
                    eave(ex, t),
                    TIMBER,
                );
            }
            // Verge boards at both gable ends.
            for x in [ex, -ex] {
                let o = if (x > 0.0) == (s > 0.0) { 1.0 } else { -1.0 };
                let (p, q) = (eave(x, 0.0), top(x, 0.0));
                let (pt, qt) = (eave(x, t), top(x, t));
                if o > 0.0 {
                    self.quad(p, q, qt, pt, TIMBER);
                } else {
                    self.quad(q, p, pt, qt, TIMBER);
                }
            }
        }
        // The ridge cap, its ends just proud of the verge boards.
        self.cuboid(
            [-ex - 0.015, ridge + t - 0.05, -0.16],
            [ex + 0.015, ridge + t + 0.12, 0.16],
            scale(roof, 0.8),
        );
    }

    /// A chimney through the roof at (x, z), up to `top`.
    pub(super) fn chimney(&mut self, x: f32, z: f32, from: f32, top: f32) {
        self.smoke([x, top + 0.3, z]);
        self.mat = MAT_MATT;
        let w = 0.32;
        self.cuboid(
            [x - w, from, z - w],
            [x + w, top, z + w],
            [0.36, 0.22, 0.17],
        );
        self.cuboid(
            [x - w - 0.08, top, z - w - 0.08],
            [x + w + 0.08, top + 0.14, z + w + 0.08],
            STONE,
        );
    }

    /// Smoke rising from `base`: puffs a fifth of a cycle apart (the shader
    /// moves them, from where they leave).
    pub(super) fn smoke(&mut self, base: V3) {
        let [x, _, z] = base;
        self.mat = MAT_SMOKE;
        for k in 0..4 {
            let phase = k as f32 / 5.0 + 0.07 * (x + z).sin();
            let (rings, segs) = (4usize, 7usize);
            for i in 0..rings {
                for j in 0..segs {
                    let pt = |i: usize, j: usize| {
                        let th = i as f32 / rings as f32 * std::f32::consts::PI;
                        let ph =
                            (j as f32 + 0.5 * (i % 2) as f32) / segs as f32 * std::f32::consts::TAU;
                        let r = 0.38 * (1.0 + 0.15 * ((i * 3 + j * 5 + k) % 4) as f32 / 3.0);
                        [
                            th.sin() * ph.cos() * r,
                            th.cos() * r * 0.85,
                            th.sin() * ph.sin() * r,
                        ]
                    };
                    let q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                    for idx in [0, 1, 2, 0, 2, 3] {
                        self.push(q[idx], base, [phase, 0.0, 0.0]);
                    }
                }
            }
        }
        self.mat = MAT_MATT;
    }
}

/// A model built with its gable to the east (+x), turned so the gable
/// faces front (+z).
pub(super) fn gable_to_front(m: &mut Mesh) {
    for v in m.v.chunks_mut(super::mesh::VERTEX_STRIDE) {
        for at in [0, 3] {
            let (x, z) = (v[at], v[at + 2]);
            v[at] = -z;
            v[at + 2] = x;
        }
    }
}
