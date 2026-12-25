//! What people have built round the lake of the Lakeside scenery, in metres
//! like the farm buildings (a building's front, +z, faces the road): the
//! lake farmhouse, the painted town house, the barn and the shed, and the
//! little castle on its island. Their stone, plaster, boards, shingles and
//! tiles are patterns the shader works out (`house_stuff`).

use super::buildings::{Side, Stuff, FOUNDATION};
use super::lakeside::{islet, trees, GLASS, IRON, SHINGLE, STONE, TIMBER};
use super::math::*;
use super::mesh::{
    rnd, tinted, Mesh, MAT_ASHLAR, MAT_BOARDS, MAT_FABRIC, MAT_GREAT_TILES, MAT_LEAF, MAT_LOGS,
    MAT_MATT, MAT_PLASTER, MAT_RUBBLE, MAT_SHINGLES, MAT_TILES, MAT_WINDOW,
};

/// Larch boards gone honey and brown in the sun.
const BOARDS: V3 = [0.27, 0.15, 0.075];
const LIMEWASH: V3 = [0.7, 0.67, 0.6];
const FIELDSTONE: V3 = [0.31, 0.29, 0.26];
const TRIM: V3 = [0.74, 0.71, 0.64];
const OAK: V3 = [0.16, 0.09, 0.05];
/// The castle's walls, a little warmer than the rock it stands on, and the
/// tiles of its towers.
const WALLSTONE: V3 = [0.6, 0.53, 0.42];
const TILE: V3 = [0.42, 0.14, 0.07];

impl Mesh {
    /// A box on a wall (see `block`) of the material `mat`.
    fn slab(&mut self, mat: f32, side: Side, u: (f32, f32), v: (f32, f32), d: (f32, f32), c: V3) {
        self.mat = mat;
        self.block(side, u.0, u.1, v.0, v.1, d.0, d.1, c);
        self.mat = MAT_MATT;
    }

    /// A gallery along the front, its floor at `v`, from `u0` to `u1`, out
    /// from the wall at `d`: brackets, a boarded rail and boxes of flowers.
    fn gallery(&mut self, u0: f32, u1: f32, v: f32, d: f32) {
        let side = Side::Front;
        let out = d + 1.15;
        self.slab(MAT_BOARDS, side, (u0, u1), (v - 0.14, v), (d, out), BOARDS);
        self.slab(
            MAT_BOARDS,
            side,
            (u0, u1),
            (v + 0.12, v + 0.86),
            (out - 0.07, out),
            scale(BOARDS, 1.15),
        );
        self.block(
            side,
            u0 - 0.03,
            u1 + 0.03,
            v + 0.86,
            v + 0.96,
            out - 0.12,
            out + 0.05,
            OAK,
        );
        for e in [u0 - 0.015, u1 - 0.055] {
            self.block(side, e, e + 0.07, v, v + 0.9, d, out, scale(BOARDS, 0.8));
        }
        let n = ((u1 - u0) / 2.6).ceil() as usize;
        for k in 0..=n {
            let u = u0 + 0.08 + (u1 - u0 - 0.16) * k as f32 / n as f32;
            // The posts go on up to the eaves; brackets hold the floor.
            self.block(
                side,
                u - 0.07,
                u + 0.07,
                v,
                v + 1.25,
                out - 0.14,
                out + 0.015,
                OAK,
            );
            self.block(side, u - 0.07, u + 0.07, v - 0.5, v - 0.14, d, d + 0.5, OAK);
        }
        for k in 0..n {
            let u = u0 + (u1 - u0) * (k as f32 + 0.5) / n as f32;
            self.flower_box(side, u, 1.5, v + 0.92, out, 40 + 3 * k as u32);
        }
    }

    /// Rafter ends under the eaves, and the timbers along the gables.
    fn rafters(&mut self, len: f32, dep: f32, wall: f32, ridge: f32, over: f32) {
        let slope = (ridge - wall) / (dep / 2.0);
        for side in [Side::Front, Side::Back] {
            let n = (len / 1.25) as usize;
            for k in 0..=n {
                let u = -len / 2.0 + 0.12 + (len - 0.24) * k as f32 / n as f32;
                let low = wall - (over - 0.12) * slope;
                self.block(
                    side,
                    u - 0.06,
                    u + 0.06,
                    low - 0.16,
                    low + 0.02,
                    dep / 2.0,
                    dep / 2.0 + over - 0.12,
                    OAK,
                );
            }
        }
        for side in [Side::East, Side::West] {
            for (u, v) in [
                (0.0, ridge),
                (-dep / 2.0 + 0.15, wall),
                (dep / 2.0 - 0.15, wall),
            ] {
                self.block(
                    side,
                    u - 0.1,
                    u + 0.1,
                    v - 0.28,
                    v - 0.02,
                    len / 2.0 - 0.1,
                    len / 2.0 + over - 0.1,
                    OAK,
                );
            }
        }
    }

    /// A window with its painted surround.
    #[allow(clippy::too_many_arguments)]
    fn framed(&mut self, side: Side, u: f32, w: f32, v0: f32, v1: f32, d: f32, lit: bool) {
        let h = w / 2.0;
        self.block(
            side,
            u - h - 0.2,
            u + h + 0.2,
            v0 - 0.2,
            v1 + 0.2,
            d - 0.02,
            d + 0.02,
            TRIM,
        );
        self.window(side, u, w, v0, v1, d + 0.02, lit, None);
    }
}

/// The lake farmhouse: limewashed below on a foot of field stones, boards
/// above, a gallery of flowers the length of its front under wide eaves of
/// shingles (which take the tint). As long as the farmhouse elsewhere.
pub fn farmhouse() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (13.4, 8.6, 5.1, 8.5, 1.25);
    let floor = 2.7;
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_SHINGLES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, BOARDS, 0.4, &stuff);
    m.rafters(len, dep, wall, ridge, over);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let (dx, dz) = (hx + 0.1, hz + 0.1);
    m.mat = MAT_PLASTER;
    m.cuboid([-dx, 0.7, -dz], [dx, floor, dz], LIMEWASH);
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [-dx - 0.06, -FOUNDATION, -dz - 0.06],
        [dx + 0.06, 0.7, dz + 0.06],
        FIELDSTONE,
    );
    m.mat = MAT_MATT;
    m.cuboid(
        [-dx - 0.03, floor, -dz - 0.03],
        [dx + 0.03, floor + 0.18, dz + 0.03],
        OAK,
    );
    let shutters = Some([0.07, 0.19, 0.12]);
    for side in [Side::Front, Side::Back] {
        let turned = usize::from(side == Side::Back);
        for (k, u) in [-5.0f32, -2.5, 2.5, 5.0].into_iter().enumerate() {
            m.window(
                side,
                u,
                0.95,
                1.05,
                2.15,
                dz,
                (k + turned) % 3 != 0,
                shutters,
            );
            m.window(
                side,
                u,
                0.95,
                3.5,
                4.45,
                hz,
                (k + turned) % 3 == 1,
                shutters,
            );
        }
    }
    m.door(Side::Front, 0.0, 1.15, 2.15, dz, OAK, false);
    m.door(Side::Front, 0.0, 1.0, 4.75, hz, scale(OAK, 1.2), false);
    // (Its upper door stands on the gallery: boards and beam below it.)
    m.slab(
        MAT_BOARDS,
        Side::Front,
        (-0.75, 0.75),
        (2.25, floor + 0.2),
        (hz, dz + 0.12),
        OAK,
    );
    m.gallery(-hx, hx, floor + 0.2, hz);
    for side in [Side::East, Side::West] {
        for u in [-2.2f32, 2.2] {
            m.window(side, u, 0.95, 1.05, 2.15, dx, u > 0.0, shutters);
            m.window(side, u, 0.95, 3.5, 4.5, hx, u < 0.0, shutters);
        }
        m.window(side, 0.0, 0.8, 6.0, 6.9, hx, side == Side::East, None);
    }
    m.bench(Side::Front, 1.6, dz);
    m.pot(Side::Front, -0.95, dz);
    m.pot(Side::Front, 3.75, dz);
    m.lamp(Side::Front, -0.8, 2.1, dz);
    m.bicycle(Side::Front, -3.75, dz + 0.05);
    m.front_garden(len, hz, 6.0, 0.0);
    m.garden_table(4.6, hz + 3.6);
    m.chimney(2.6, -1.4, 6.0, 9.4);
    // Its woodshed, against the west end: posts, logs and a lean-to roof.
    let x0 = -dx;
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [x0 - 2.8, -FOUNDATION, -3.0],
        [x0, 0.25, 2.6],
        scale(FIELDSTONE, 0.9),
    );
    m.mat = MAT_LOGS;
    m.cuboid([x0 - 2.4, 0.25, -2.7], [x0, 1.7, 2.2], [0.3, 0.2, 0.12]);
    m.mat = MAT_MATT;
    for z in [-2.9f32, -0.2, 2.45] {
        m.cuboid([x0 - 2.75, 0.2, z], [x0 - 2.6, 2.15, z + 0.15], OAK);
    }
    let lean = tinted([0.95, 0.95, 0.95]);
    let (a, b) = ([x0 - 3.1, 2.05], [x0 + 0.05, 2.75]);
    m.mat = MAT_SHINGLES;
    m.quad(
        [a[0], a[1], 2.95],
        [b[0], b[1], 2.95],
        [b[0], b[1], -3.3],
        [a[0], a[1], -3.3],
        lean,
    );
    m.mat = MAT_MATT;
    m.quad(
        [a[0], a[1] - 0.12, -3.3],
        [b[0], b[1] - 0.12, -3.3],
        [b[0], b[1] - 0.12, 2.95],
        [a[0], a[1] - 0.12, 2.95],
        OAK,
    );
    m
}

/// The town house by the lake: two storeys of rose plaster with pale corners
/// and window surrounds, a boarded gable, and a steep roof of clay tiles
/// (which take the tint).
pub fn townhouse() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (11.0, 8.2, 6.3, 10.2, 0.7);
    let rose = [0.66, 0.42, 0.29];
    let stuff = Stuff {
        walls: MAT_PLASTER,
        roof: MAT_TILES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, rose, 0.7, &stuff);
    m.rafters(len, dep, wall, ridge, over);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    for side in [Side::Front, Side::Back, Side::East, Side::West] {
        let (half, d) = match side {
            Side::Front | Side::Back => (hx, hz),
            _ => (hz, hx),
        };
        let deep = (d - 0.05, d + 0.04);
        for u in [-half - 0.03, half - 0.42] {
            m.slab(
                MAT_PLASTER,
                side,
                (u, u + 0.45),
                (0.7, wall - 0.05),
                deep,
                TRIM,
            );
        }
        m.slab(
            MAT_PLASTER,
            side,
            (-half + 0.42, half - 0.42),
            (3.2, 3.4),
            deep,
            TRIM,
        );
    }
    // The gables boarded from the eaves up.
    for (x, s) in [(hx + 0.05, 1.0f32), (-hx - 0.05, -1.0)] {
        m.mat = MAT_BOARDS;
        m.facing(
            vec![[x, wall, -hz], [x, wall, hz], [x, ridge, 0.0]],
            [s, 0.0, 0.0],
            BOARDS,
        );
        m.mat = MAT_MATT;
    }
    let shutters = Some([0.1, 0.2, 0.23]);
    for side in [Side::Front, Side::Back] {
        let turned = usize::from(side == Side::Back);
        for (k, u) in [-3.9f32, -1.5, 1.5, 3.9].into_iter().enumerate() {
            m.framed(side, u, 0.95, 4.0, 5.45, hz, (k + turned) % 3 == 0);
            if turned == 0 && (k == 1 || k == 2) {
                continue;
            }
            m.window(
                side,
                u,
                0.95,
                1.1,
                2.5,
                hz,
                (k + 2 + turned) % 3 == 0,
                shutters,
            );
        }
    }
    m.door(Side::Front, 0.0, 1.25, 2.4, hz, OAK, true);
    for side in [Side::East, Side::West] {
        m.window(side, 0.0, 0.8, 7.2, 8.2, hx + 0.05, true, None);
        for u in [-2.0f32, 2.0] {
            m.framed(
                side,
                u,
                0.9,
                4.0,
                5.4,
                hx,
                (u > 0.0) == (side == Side::East),
            );
            m.window(side, u, 0.9, 1.1, 2.5, hx, false, shutters);
        }
    }
    for (k, u) in [-3.9f32, -1.5, 1.5, 3.9].into_iter().enumerate() {
        m.flower_box(Side::Front, u, 0.95, 3.82, hz + 0.02, k as u32 + 2);
    }
    for (k, u) in [-3.9f32, 3.9].into_iter().enumerate() {
        m.flower_box(Side::Front, u, 0.95, 0.92, hz, k as u32);
    }
    m.pot(Side::Front, -1.1, hz);
    m.pot(Side::Front, 1.1, hz);
    m.lamp(Side::Front, 1.0, 2.2, hz);
    m.front_garden(len, hz, 5.5, 0.0);
    m.garden_table(-3.4, hz + 3.2);
    m.chimney(3.6, 0.9, 8.0, 11.2);
    m.chimney(-3.6, 0.9, 8.0, 11.2);
    m
}

/// The barn: field stones to above the doors' middle, dark boards and a hay
/// loft over them, and a great roof of shingles (which take the tint).
pub fn barn() -> Mesh {
    let mut m = Mesh::default();
    let (len, dep, wall, ridge, over) = (17.6, 10.0, 5.0, 10.0, 0.95);
    let old = scale(BOARDS, 0.72);
    let stuff = Stuff {
        walls: MAT_BOARDS,
        roof: MAT_SHINGLES,
        footing: (FIELDSTONE, MAT_RUBBLE),
    };
    m.gabled_in(len, dep, wall, ridge, over, old, 0.4, &stuff);
    m.rafters(len, dep, wall, ridge, over);
    let (hx, hz) = (len / 2.0, dep / 2.0);
    let (dx, dz) = (hx + 0.14, hz + 0.14);
    m.mat = MAT_RUBBLE;
    m.cuboid([-dx, -FOUNDATION, -dz], [dx, 2.5, dz], FIELDSTONE);
    m.mat = MAT_MATT;
    m.cuboid(
        [-dx - 0.02, 2.5, -dz - 0.02],
        [dx + 0.02, 2.72, dz + 0.02],
        OAK,
    );
    // The great doors, in a frame of oak, braced across.
    let side = Side::Front;
    let (w, h) = (2.1, 4.0);
    m.slab(
        MAT_MATT,
        side,
        (-w - 0.25, w + 0.25),
        (0.0, h + 0.3),
        (hz, dz + 0.06),
        OAK,
    );
    for s in [-1.0f32, 1.0] {
        let (a, b) = if s < 0.0 { (-w, -0.03) } else { (0.03, w) };
        m.slab(
            MAT_BOARDS,
            side,
            (a, b),
            (0.05, h),
            (dz, dz + 0.1),
            scale(BOARDS, 1.25),
        );
        for v in [0.5f32, 1.95, 3.4] {
            m.block(
                side,
                a + 0.08,
                b - 0.08,
                v,
                v + 0.2,
                dz + 0.1,
                dz + 0.16,
                scale(OAK, 1.2),
            );
        }
        m.block(
            side,
            s * 0.22 - 0.03,
            s * 0.22 + 0.03,
            1.7,
            2.2,
            dz + 0.16,
            dz + 0.22,
            IRON,
        );
    }
    for side in [Side::Front, Side::Back] {
        for u in [-6.6f32, -4.0, 4.0, 6.6] {
            m.window(side, u, 0.7, 1.25, 1.95, dz, u == 4.0, None);
        }
        // Slots that air the hay.
        for k in 0..8 {
            let u = -7.4 + 2.1 * k as f32;
            if side == Side::Back || u.abs() > 2.6 {
                m.panel(side, u - 0.05, u + 0.05, 3.3, 4.2, hz + 0.02, [0.02; 3]);
            }
        }
    }
    for side in [Side::East, Side::West] {
        m.slab(
            MAT_BOARDS,
            side,
            (-1.0, 1.0),
            (5.3, 7.3),
            (hx, hx + 0.09),
            scale(BOARDS, 1.3),
        );
        for (u, v) in [
            ((-1.1, 1.1), (7.3, 7.46)),
            ((-1.1, 1.1), (5.14, 5.3)),
            ((-1.1, -1.0), (5.3, 7.3)),
            ((1.0, 1.1), (5.3, 7.3)),
            ((-0.03, 0.03), (5.3, 7.3)),
        ] {
            m.block(side, u.0, u.1, v.0, v.1, hx, hx + 0.13, OAK);
        }
        m.door(side, 0.0, 1.5, 2.2, dx, scale(BOARDS, 1.1), false);
    }
    m
}

/// The shed: logs on stones, under one slope of shingles (which take the
/// tint).
pub fn shed() -> Mesh {
    let mut m = Mesh::default();
    let (hx, hz, back, front) = (2.5f32, 1.8f32, 2.15f32, 2.85f32);
    let wood = [0.24, 0.16, 0.1];
    m.mat = MAT_RUBBLE;
    m.cuboid(
        [-hx - 0.08, -FOUNDATION, -hz - 0.08],
        [hx + 0.08, 0.35, hz + 0.08],
        FIELDSTONE,
    );
    m.mat = MAT_LOGS;
    m.cuboid([-hx, 0.35, -hz], [hx, back, hz], wood);
    m.mat = MAT_BOARDS;
    m.facing(
        vec![
            [-hx, back, hz],
            [hx, back, hz],
            [hx, front, hz],
            [-hx, front, hz],
        ],
        [0.0, 0.0, 1.0],
        BOARDS,
    );
    for s in [-1.0f32, 1.0] {
        let x = s * hx;
        m.facing(
            vec![[x, back, -hz], [x, back, hz], [x, front, hz]],
            [s, 0.0, 0.0],
            BOARDS,
        );
    }
    let slope = (front - back) / (2.0 * hz);
    let y = |z: f32| back + (z + hz) * slope;
    let (x, z0, z1) = (hx + 0.45, -hz - 0.4, hz + 0.55);
    let corner = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    let roof = tinted([1.0; 3]);
    m.mat = MAT_SHINGLES;
    m.facing(
        vec![
            corner(-x, z0, 0.16),
            corner(x, z0, 0.16),
            corner(x, z1, 0.16),
            corner(-x, z1, 0.16),
        ],
        [0.0, 1.0, 0.0],
        roof,
    );
    m.mat = MAT_MATT;
    m.facing(
        vec![
            corner(-x, z0, 0.0),
            corner(x, z0, 0.0),
            corner(x, z1, 0.0),
            corner(-x, z1, 0.0),
        ],
        [0.0, -1.0, 0.0],
        OAK,
    );
    for (a, b, out) in [
        ((-x, z1), (x, z1), [0.0, 0.0, 1.0]),
        ((-x, z0), (x, z0), [0.0, 0.0, -1.0]),
        ((-x, z0), (-x, z1), [-1.0, 0.0, 0.0]),
        ((x, z0), (x, z1), [1.0, 0.0, 0.0]),
    ] {
        m.facing(
            vec![
                corner(a.0, a.1, 0.0),
                corner(b.0, b.1, 0.0),
                corner(b.0, b.1, 0.16),
                corner(a.0, a.1, 0.16),
            ],
            out,
            OAK,
        );
    }
    m.door(Side::Front, -0.9, 1.0, 1.9, hz, scale(BOARDS, 1.2), false);
    m.window(Side::Front, 1.1, 0.7, 1.1, 1.8, hz, false, None);
    m
}

// ---- the castle -------------------------------------------------------------

/// A slit or a small window in a wall of the castle at `c`, facing `out`
/// (level): a pale stone frame, and glass lit after dark.
fn slit(m: &mut Mesh, c: V3, out: V3, w: f32, h: f32) {
    let side = [out[2], 0.0, -out[0]];
    for (grow, d, mat, col) in [
        (0.16f32, 0.05f32, MAT_MATT, scale(WALLSTONE, 1.35)),
        (0.0, 0.08, MAT_WINDOW, GLASS),
    ] {
        m.mat = mat;
        let base = add(c, scale(out, d));
        let (a, b) = (w / 2.0 + grow, h / 2.0 + grow);
        let at = |u: f32, v: f32| add(base, add(scale(side, u), [0.0, v, 0.0]));
        // A pointed head.
        m.facing(
            vec![
                at(-a, -b),
                at(a, -b),
                at(a, b * 0.6),
                at(0.0, b),
                at(-a, b * 0.6),
            ],
            out,
            col,
        );
    }
    m.mat = MAT_MATT;
}

/// A round tower at (x, z) from `y0` up to `y1`, `r` across (radius): a
/// ring of corbels, a parapet and a steep cone of tiles, with a pennant.
#[allow(clippy::too_many_arguments)]
fn tower(m: &mut Mesh, [x, z]: [f32; 2], y0: f32, y1: f32, r: f32, cone: f32, n: usize, seed: u32) {
    let tone = 0.92 + 0.16 * rnd(701, seed, 0);
    m.mat = MAT_ASHLAR;
    // Splayed at its foot.
    m.prism(
        [x, z],
        y0 - 3.5,
        y0 + 2.2,
        r * 1.16,
        r,
        n,
        0.1,
        scale(WALLSTONE, 0.85 * tone),
    );
    m.prism(
        [x, z],
        y0 + 2.2,
        y1,
        r,
        r * 0.98,
        n,
        0.1,
        scale(WALLSTONE, tone),
    );
    m.mat = MAT_MATT;
    m.prism(
        [x, z],
        y1 - 0.5,
        y1,
        r * 1.0,
        r * 1.16,
        n,
        0.1,
        scale(WALLSTONE, 0.7),
    );
    m.mat = MAT_ASHLAR;
    m.prism(
        [x, z],
        y1,
        y1 + 1.5,
        r * 1.16,
        r * 1.16,
        n,
        0.1,
        scale(WALLSTONE, 1.06 * tone),
    );
    m.mat = MAT_GREAT_TILES;
    let e = r * 1.36;
    m.prism(
        [x, z],
        y1 + 1.45,
        y1 + 1.45 + cone * 0.24,
        e,
        r * 0.92,
        n,
        0.1,
        TILE,
    );
    m.prism(
        [x, z],
        y1 + 1.45 + cone * 0.24,
        y1 + 1.45 + cone,
        r * 0.92,
        0.06,
        n,
        0.1,
        scale(TILE, 1.08),
    );
    m.mat = MAT_MATT;
    let tip = y1 + 1.45 + cone;
    m.tube([x, tip - 0.4, z], [x, tip + 2.3, z], 0.06, 0.04, 5, IRON);
    // Bands of dressed stone round it.
    for y in [y0 + 2.2, y0 + 0.52 * (y1 - y0)] {
        m.prism(
            [x, z],
            y,
            y + 0.4,
            r * 1.05,
            r * 1.05,
            n,
            0.1,
            scale(WALLSTONE, 1.25),
        );
    }
    // Loopholes up it, and openings under the roof.
    for k in 0..6 {
        let a = 0.5 + k as f32 * TAU_F / 6.0;
        let out = [a.cos(), 0.0, a.sin()];
        let at = |r: f32, y: f32| add([x, y, z], scale(out, r));
        slit(m, at(r * 1.14, y1 + 0.8), out, 0.55, 0.9);
        if k % 2 == seed as usize % 2 {
            slit(m, at(r * 0.97, y0 + 0.62 * (y1 - y0)), out, 0.42, 1.3);
        }
    }
}

/// A dormer window in a roof, its sill at `c`, facing `s` along z, `w` wide.
fn dormer(m: &mut Mesh, c: V3, s: f32, w: f32) {
    let h = w / 2.0;
    let front = c[2] + s * 0.5;
    let back = c[2] - s * 2.2;
    m.mat = MAT_BOARDS;
    m.cuboid(
        [c[0] - h, c[1] - 0.6, front.min(back)],
        [c[0] + h, c[1] + 1.15, front.max(back)],
        scale(BOARDS, 0.9),
    );
    m.facing(
        vec![
            [c[0] - h, c[1] + 1.15, front],
            [c[0] + h, c[1] + 1.15, front],
            [c[0], c[1] + 2.05, front],
        ],
        [0.0, 0.0, s],
        scale(BOARDS, 0.9),
    );
    m.mat = MAT_GREAT_TILES;
    for d in [-1.0f32, 1.0] {
        let (x, y0, y1) = (c[0] + d * (h + 0.28), c[1] + 0.95, c[1] + 2.2);
        let over = front + s * 0.3;
        m.facing(
            vec![
                [x, y0, over],
                [c[0], y1, over],
                [c[0], y1, back],
                [x, y0, back],
            ],
            [d, 1.0, 0.0],
            scale(TILE, 0.95),
        );
    }
    m.mat = MAT_MATT;
    slit(m, [c[0], c[1] + 0.35, front], [0.0, 0.0, s], w * 0.4, 1.0);
}

/// Ivy on a wall from its foot at `c`, the wall facing `out`: leaves in
/// clumps, thinning upwards, green below and turning red above.
fn ivy(m: &mut Mesh, c: V3, out: V3, wide: f32, tall: f32, seed: u32) {
    let side = [out[2], 0.0, -out[0]];
    m.mat = MAT_LEAF;
    for k in 0..34 {
        let q = |i: u32| rnd(seed, k, i);
        let v = q(1) * q(1).sqrt();
        let u = (q(2) - 0.5) * wide * (1.0 - 0.65 * v);
        let r = 0.42 + 0.4 * q(3);
        let at = add(add(c, scale(side, u)), [0.0, v * tall, 0.0]);
        let col = lerp(
            [0.07, 0.14, 0.03],
            [0.42, 0.07, 0.03],
            (1.5 * v + 0.5 * q(4) - 0.3).clamp(0.0, 1.0),
        );
        let flat = [r * (side[0].abs() + 0.3), r, r * (side[2].abs() + 0.3)];
        m.boulder(at, flat, 3, 6, col, seed * 50 + k);
    }
    m.mat = MAT_MATT;
}

const TAU_F: f32 = std::f32::consts::TAU;

/// A pennant flying from (x, y, z).
fn pennant(m: &mut Mesh, c: V3, col: V3) {
    m.mat = MAT_FABRIC;
    let at = |u: f32, v: f32, w: f32| add(c, [u, v, w]);
    for (a, b) in [
        ([0.0, 0.0, 0.0, 0.75], [1.0, 0.1, 0.18, 0.62]),
        ([1.0, 0.1, 0.18, 0.62], [2.1, 0.3, -0.05, 0.38]),
    ] {
        let (p, q) = (
            [at(a[0], a[1], a[2]), at(a[0], a[3], a[2])],
            [at(b[0], b[1], b[2]), at(b[0], b[3], b[2])],
        );
        // (One sheet, lit on the side you see: `OBJECT_FS`.)
        m.facing(vec![p[0], q[0], q[1], p[1]], [0.0, 0.0, 1.0], col);
    }
    m.mat = MAT_MATT;
}

/// The island: a wooded rock with a small castle on it, its curtain wall
/// strung between four round towers with tiled cones, a keep and a hall
/// inside, and steps from the gate down to a landing at the water (+z).
/// About 60 m long, the keep's roof 32 m up. From far off (not `fine`) its
/// trees are simpler.
pub fn castle_isle(fine: bool) -> Mesh {
    let mut m = Mesh::default();
    islet(&mut m, 31.0, 21.0, 5.2, 551, fine, 3.4);
    let y = 4.4;
    let n = if fine { 14 } else { 9 };
    // The curtain wall, battlemented, and the yard inside it.
    let (hx, hz, top) = (14.0f32, 10.0f32, y + 6.2);
    m.mat = MAT_ASHLAR;
    m.cuboid([-hx, 0.0, -hz], [hx, y + 0.3, hz], scale(WALLSTONE, 0.8));
    let t = 0.75;
    for (a, b) in [
        ([-hx - t, -hz - t], [hx + t, -hz + t]),
        ([-hx - t, hz - t], [hx + t, hz + t]),
        ([-hx - t, -hz], [-hx + t, hz]),
        ([hx - t, -hz], [hx + t, hz]),
    ] {
        m.cuboid([a[0], 0.5, a[1]], [b[0], top, b[1]], WALLSTONE);
    }
    let mut merlon = |x: f32, z: f32, along: bool| {
        let (dx, dz) = if along { (0.62, 0.25) } else { (0.25, 0.62) };
        let c = scale(
            WALLSTONE,
            1.0 + 0.15 * rnd(709, (x * 9.0) as u32, (z * 9.0 + 99.0) as u32),
        );
        m.cuboid([x - dx, top, z - dz], [x + dx, top + 1.0, z + dz], c);
    };
    for s in [-1.0f32, 1.0] {
        for k in 0..12 {
            merlon(-11.0 + 2.0 * k as f32, s * (hz + 0.5), true);
        }
        for k in 0..8 {
            merlon(s * (hx + 0.5), -7.0 + 2.0 * k as f32, false);
        }
    }
    m.mat = MAT_MATT;
    // Towers at its corners, no two the same.
    for (k, (x, z, r, high, cone)) in [
        (-hx, hz, 3.0f32, 10.5f32, 7.0f32),
        (hx, hz, 2.7, 9.0, 6.2),
        (hx, -hz, 3.1, 12.5, 7.6),
        (-hx, -hz, 2.8, 9.5, 6.4),
    ]
    .into_iter()
    .enumerate()
    {
        tower(&mut m, [x, z], y - 1.5, y + high, r, cone, n, k as u32);
        let tip = y + high + 1.45 + cone + 1.5;
        let col = if k % 2 == 0 {
            [0.6, 0.06, 0.05]
        } else {
            [0.75, 0.55, 0.12]
        };
        pennant(&mut m, [x, tip, z], col);
    }
    // The gatehouse on +z: an arch with its doors, a boarded storey over
    // it, and a roof of its own.
    m.mat = MAT_ASHLAR;
    let gz = hz + 2.0;
    m.cuboid(
        [-3.4, 0.5, hz - 1.6],
        [3.4, y + 7.2, gz],
        scale(WALLSTONE, 1.08),
    );
    m.mat = MAT_BOARDS;
    m.cuboid(
        [-3.8, y + 7.2, hz - 2.0],
        [3.8, y + 9.6, gz + 0.45],
        scale(TIMBER, 1.5),
    );
    let mut roof = Mesh {
        mat: MAT_BOARDS,
        ..Mesh::default()
    };
    roof.shingled(-3.8, 3.8, 2.22, 0.0, 3.0, 0.5, SHINGLE, scale(TIMBER, 1.5));
    m.place(&roof, [0.0, y + 9.6, hz + 0.22], 1.0);
    m.mat = MAT_MATT;
    let arch = |m: &mut Mesh, w: f32, h: f32, d: f32, col: V3| {
        let mut pts = vec![[-w, y + 0.4, d], [w, y + 0.4, d]];
        for i in 0..=8 {
            let a = i as f32 / 8.0 * std::f32::consts::PI;
            pts.push([a.cos() * w, y + 0.4 + h - w + a.sin() * w, d]);
        }
        m.facing(pts, [0.0, 0.0, 1.0], col);
    };
    arch(&mut m, 1.95, 4.6, gz + 0.04, scale(WALLSTONE, 1.45));
    m.mat = MAT_BOARDS;
    arch(&mut m, 1.55, 4.15, gz + 0.08, scale(OAK, 1.3));
    m.mat = MAT_MATT;
    m.cuboid(
        [-0.04, y + 0.4, gz + 0.08],
        [0.04, y + 4.5, gz + 0.12],
        IRON,
    );
    for x in [-2.3f32, 0.0, 2.3] {
        slit(&mut m, [x, y + 8.4, gz + 0.45], [0.0, 0.0, 1.0], 0.75, 1.1);
    }
    // The steps, down to a landing at the water.
    for k in 0..14 {
        let t = k as f32;
        let high = y + 0.4 - 0.33 * t;
        m.cuboid(
            [-2.4, -2.0, gz + 0.72 * t],
            [2.4, high, gz + 0.72 * (t + 1.0)],
            scale(STONE, 1.35 + 0.18 * (k % 2) as f32),
        );
    }
    for s in [-1.0f32, 1.0] {
        m.mat = MAT_ASHLAR;
        m.cuboid(
            [s * 2.7 - 0.3, -2.0, gz],
            [s * 2.7 + 0.3, 1.2, 23.4],
            scale(STONE, 1.2),
        );
        m.mat = MAT_MATT;
        m.lantern([s * 2.7, 1.55, 23.1], 0.3);
        m.lantern([s * 2.6, y + 3.4, gz + 0.35], 0.28);
    }
    // The keep: square and tall, stepped out at the top, under a steep roof
    // hipped on all four sides.
    let (kx, kz, k, high) = (5.6f32, -3.4f32, 4.3f32, y + 19.5);
    m.mat = MAT_ASHLAR;
    m.cuboid(
        [kx - k, y - 1.0, kz - k],
        [kx + k, high, kz + k],
        scale(WALLSTONE, 1.12),
    );
    m.cuboid(
        [kx - k - 0.55, high, kz - k - 0.55],
        [kx + k + 0.55, high + 2.0, kz + k + 0.55],
        scale(WALLSTONE, 1.0),
    );
    m.mat = MAT_MATT;
    for i in 0..5 {
        let u = -k + 0.3 + (2.0 * k - 0.6) * i as f32 / 4.0;
        for s in [-1.0f32, 1.0] {
            for (x, z) in [(kx + u, kz + s * (k + 0.27)), (kx + s * (k + 0.27), kz + u)] {
                m.cuboid(
                    [x - 0.28, high - 0.75, z - 0.28],
                    [x + 0.28, high, z + 0.28],
                    scale(WALLSTONE, 0.75),
                );
            }
        }
    }
    let (e, foot, tip) = (k + 1.1, high + 1.9, high + 8.6);
    for (a, b, out) in [
        ([-e, e], [e, e], [0.0, 0.6, 1.0]),
        ([-e, -e], [e, -e], [0.0, 0.6, -1.0]),
        ([e, -e], [e, e], [1.0, 0.6, 0.0]),
        ([-e, -e], [-e, e], [-1.0, 0.6, 0.0]),
    ] {
        // Along x it ends in a short ridge.
        let ridge = |p: [f32; 2]| [kx + p[0] * 0.3, tip, kz];
        m.mat = MAT_GREAT_TILES;
        m.facing(
            vec![
                [kx + a[0], foot, kz + a[1]],
                [kx + b[0], foot, kz + b[1]],
                ridge(b),
                ridge(a),
            ],
            out,
            TILE,
        );
    }
    m.mat = MAT_MATT;
    m.facing(
        vec![
            [kx - e, foot, kz - e],
            [kx + e, foot, kz - e],
            [kx + e, foot, kz + e],
            [kx - e, foot, kz + e],
        ],
        [0.0, -1.0, 0.0],
        OAK,
    );
    for x in [-0.3f32, 0.3] {
        let x = kx + x * e;
        m.tube([x, tip - 0.3, kz], [x, tip + 1.6, kz], 0.07, 0.03, 5, IRON);
    }
    for (out, d) in [
        ([0.0f32, 0.0, 1.0], [0.0f32, 1.0]),
        ([0.0, 0.0, -1.0], [0.0, -1.0]),
        ([1.0, 0.0, 0.0], [1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [-1.0, 0.0]),
    ] {
        let at = |u: f32, v: f32, r: f32| {
            [
                kx + d[0] * r + d[1].abs() * u,
                y + v,
                kz + d[1] * r + d[0].abs() * u,
            ]
        };
        for (u, v, w, h) in [
            (-1.7f32, 16.2f32, 0.8f32, 1.7f32),
            (1.7, 16.2, 0.8, 1.7),
            (0.0, 11.6, 0.9, 1.9),
            (-1.6, 8.0, 0.5, 1.3),
        ] {
            slit(&mut m, at(u, v, k), out, w, h);
        }
        for u in [-2.6f32, 0.0, 2.6] {
            slit(&mut m, at(u, 20.5, k + 0.55), out, 0.7, 1.0);
        }
    }
    // Dressed stones up its corners, and bands between its floors.
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        for i in 0..18 {
            let (a, b) = if i % 2 == 0 { (1.5, 0.8) } else { (0.8, 1.5) };
            let yy = y + 0.6 + 1.05 * i as f32;
            let (cx, cz) = (kx + sx * (k + 0.08), kz + sz * (k + 0.08));
            let (ex, ez) = (cx - sx * a, cz - sz * b);
            m.cuboid(
                [cx.min(ex), yy, cz.min(ez)],
                [cx.max(ex), yy + 0.92, cz.max(ez)],
                scale(
                    WALLSTONE,
                    1.12 + 0.25 * rnd(719, i, (sx + 2.0 * sz + 4.0) as u32),
                ),
            );
        }
    }
    for v in [6.6f32, 14.2] {
        m.cuboid(
            [kx - k - 0.2, y + v, kz - k - 0.2],
            [kx + k + 0.2, y + v + 0.4, kz + k + 0.2],
            scale(WALLSTONE, 1.3),
        );
    }
    // A stair turret climbs one corner of it and looks out over its roof.
    let (sx, sz) = (kx - k - 0.4, kz + k + 0.2);
    m.mat = MAT_ASHLAR;
    m.prism(
        [sx, sz],
        y + 5.0,
        high + 5.4,
        1.55,
        1.55,
        10,
        0.2,
        scale(WALLSTONE, 1.08),
    );
    m.mat = MAT_MATT;
    m.prism(
        [sx, sz],
        high + 5.0,
        high + 5.4,
        1.55,
        1.85,
        10,
        0.2,
        scale(WALLSTONE, 1.3),
    );
    m.mat = MAT_GREAT_TILES;
    m.prism([sx, sz], high + 5.4, high + 11.4, 2.2, 0.05, 10, 0.2, TILE);
    m.mat = MAT_MATT;
    m.tube(
        [sx, high + 11.0, sz],
        [sx, high + 14.2, sz],
        0.06,
        0.04,
        5,
        IRON,
    );
    pennant(&mut m, [sx, high + 13.2, sz], [0.6, 0.06, 0.05]);
    for v in [10.0f32, 14.0, 18.0, 22.6] {
        let out = [-0.6f32, 0.0, 0.8];
        slit(&mut m, add([sx, y + v, sz], scale(out, 1.5)), out, 0.4, 1.2);
    }
    // Dormers in its roof.
    for s in [-1.0f32, 1.0] {
        dormer(&mut m, [kx, foot + 1.6, kz + s * (e - 1.0)], s, 1.6);
    }
    // The hall beside it, plastered, with tall windows over the wall.
    let (x0, x1, zc, half) = (-11.0f32, 1.3f32, -4.2f32, 3.9f32);
    let eaves = y + 9.6;
    m.mat = MAT_PLASTER;
    m.cuboid(
        [x0, y - 1.0, zc - half],
        [x1, eaves, zc + half],
        scale(LIMEWASH, 0.95),
    );
    let mut hall = Mesh {
        mat: MAT_PLASTER,
        ..Mesh::default()
    };
    hall.shingled(
        x0,
        x1,
        half,
        0.0,
        4.8,
        0.5,
        scale(SHINGLE, 1.3),
        scale(LIMEWASH, 0.95),
    );
    m.place(&hall, [0.0, eaves, zc], 1.0);
    for x in [-9.2f32, -6.4, -3.6, -0.8] {
        for s in [-1.0f32, 1.0] {
            slit(
                &mut m,
                [x, y + 7.8, zc + s * half],
                [0.0, 0.0, s],
                0.95,
                2.1,
            );
        }
    }
    slit(&mut m, [x0, y + 8.2, zc], [-1.0, 0.0, 0.0], 1.1, 2.4);
    m.mat = MAT_ASHLAR;
    m.cuboid(
        [-7.6, eaves, zc - 2.6],
        [-6.6, eaves + 5.0, zc - 1.6],
        WALLSTONE,
    );
    m.mat = MAT_MATT;
    // Dormers along the hall's roof, a second chimney, and timbers in its
    // plaster.
    for x in [-8.6f32, -5.2, -1.8] {
        dormer(&mut m, [x, eaves + 1.35, zc + half * 0.72], 1.0, 1.35);
    }
    m.mat = MAT_ASHLAR;
    m.cuboid(
        [-3.4, eaves, zc - 2.4],
        [-2.4, eaves + 5.4, zc - 1.4],
        WALLSTONE,
    );
    m.mat = MAT_MATT;
    for s in [-1.0f32, 1.0] {
        let z = zc + s * (half + 0.04);
        for i in 0..9 {
            let x = x0 + 0.15 + (x1 - x0 - 0.3) * i as f32 / 8.0;
            m.cuboid(
                [x - 0.14, y + 5.8, z - 0.06],
                [x + 0.14, eaves, z + 0.06],
                OAK,
            );
        }
        for v in [y + 6.0, y + 9.3] {
            m.cuboid([x0, v - 0.14, z - 0.07], [x1, v + 0.14, z + 0.07], OAK);
        }
    }
    // Buttresses against the curtain wall, a band of dressed stone under its
    // walk, and loopholes between them.
    for s in [-1.0f32, 1.0] {
        let z = s * (hz + 0.75);
        for x in [-9.2f32, -5.6, 5.6, 9.2] {
            for (v0, v1, d) in [(0.5f32, y + 2.4, 1.0f32), (y + 2.4, y + 4.3, 0.55)] {
                let (a, b) = (z, z + s * d);
                m.mat = MAT_ASHLAR;
                m.cuboid(
                    [x - 0.55, v0, a.min(b)],
                    [x + 0.55, v1, a.max(b)],
                    scale(WALLSTONE, 1.12),
                );
                m.mat = MAT_MATT;
                m.cuboid(
                    [x - 0.62, v1, (a - s * 0.02).min(b + s * 0.06)],
                    [x + 0.62, v1 + 0.2, (a - s * 0.02).max(b + s * 0.06)],
                    scale(WALLSTONE, 1.35),
                );
            }
        }
        m.cuboid(
            [-hx, top - 0.35, (z - 0.02).min(z + s * 0.18)],
            [hx, top, (z - 0.02).max(z + s * 0.18)],
            scale(WALLSTONE, 1.3),
        );
        for x in [-7.4f32, 7.4] {
            slit(&mut m, [x, y + 3.4, z], [0.0, 0.0, s], 0.4, 1.5);
        }
        let x = s * (hx + 0.75);
        for z in [-5.0f32, 0.0, 5.0] {
            slit(&mut m, [x, y + 3.4, z], [s, 0.0, 0.0], 0.4, 1.5);
        }
        m.cuboid(
            [(x - 0.02).min(x + s * 0.18), top - 0.35, -hz],
            [(x - 0.02).max(x + s * 0.18), top, hz],
            scale(WALLSTONE, 1.3),
        );
    }
    // Long banners either side of the gate.
    m.mat = MAT_FABRIC;
    for x in [-2.65f32, 2.65] {
        for (w, col, d) in [
            (0.5f32, [0.55, 0.05, 0.045], 0.1f32),
            (0.16, [0.75, 0.55, 0.12], 0.13),
        ] {
            m.facing(
                vec![
                    [x - w, y + 6.9, gz + d],
                    [x + w, y + 6.9, gz + d],
                    [x + w, y + 4.2, gz + d],
                    [x, y + 3.7, gz + d],
                    [x - w, y + 4.2, gz + d],
                ],
                [0.0, 0.0, 1.0],
                col,
            );
        }
    }
    m.mat = MAT_MATT;
    // Ivy up the walls, turning red.
    if fine {
        for (i, (c, out, wide, tall)) in [
            (
                [-11.0f32, y - 0.4, hz + 0.8],
                [0.0f32, 0.0, 1.0],
                3.0f32,
                5.6f32,
            ),
            ([11.2, y - 0.4, hz + 0.8], [0.0, 0.0, 1.0], 2.4, 4.4),
            ([-hx - 0.8, y - 0.4, 3.0], [-1.0, 0.0, 0.0], 4.2, 5.8),
            ([hx + 0.8, y - 0.4, -2.0], [1.0, 0.0, 0.0], 4.0, 5.2),
            ([7.0, y - 0.4, -hz - 0.8], [0.0, 0.0, -1.0], 5.0, 5.5),
        ]
        .into_iter()
        .enumerate()
        {
            ivy(&mut m, c, out, wide, tall, 730 + i as u32);
        }
    }
    // Trees round the foot of the walls, gold and green, clear of the steps.
    let spots = [
        (-24.0f32, 4.0f32, 11.0f32, 0),
        (-21.5, -7.5, 12.5, 1),
        (-25.5, -2.0, 8.5, 3),
        (-19.5, -11.5, 9.0, 2),
        (-9.0, -15.8, 10.0, 0),
        (1.0, -16.5, 9.0, 3),
        (9.0, -15.5, 11.0, 1),
        (15.5, -13.5, 8.5, 2),
        (20.5, -8.5, 11.5, 0),
        (24.0, 0.5, 10.0, 1),
        (20.5, 5.0, 7.5, 3),
        (19.5, 9.5, 8.5, 2),
        (-20.0, 11.0, 8.0, 3),
        (-8.5, 15.2, 6.0, 2),
        (9.0, 15.2, 5.5, 0),
    ];
    trees(&mut m, &spots, 2.0, fine);
    m
}
