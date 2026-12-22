//! The app's own model code (src/gfx/math.rs, mesh.rs, body.rs, figure.rs,
//! impostor.rs and, where it has them, buildings.rs, included as they are)
//! behind a few functions a web page can call.

#![allow(dead_code)]

#[cfg(lab_figures)]
#[path = "../../../src/gfx/body.rs"]
mod body;
// Farm buildings (build.sh sets lab_buildings when the code has them).
#[cfg(lab_buildings)]
#[path = "../../../src/gfx/buildings.rs"]
mod buildings;
// Walls and bales (build.sh sets lab_fields when the code has them).
#[cfg(lab_fields)]
#[path = "../../../src/gfx/fields.rs"]
mod fields;
// The textured rider and race bike (build.sh sets lab_figures when the code
// has them; without, the page has scenery only).
#[cfg(lab_figures)]
#[path = "../../../src/gfx/figure.rs"]
mod figure;
#[path = "../../../src/gfx/impostor.rs"]
mod impostor;
// The Japanese scenery's trees and buildings (build.sh sets lab_japanese
// when the code has them).
#[cfg(lab_japanese)]
#[path = "../../../src/gfx/japanese.rs"]
mod japanese;
#[cfg(lab_figures)]
#[path = "../../../src/kit.rs"]
mod kit;
#[path = "../../../src/gfx/math.rs"]
mod math;
#[path = "../../../src/gfx/mesh.rs"]
mod mesh;
// The mountains beyond the distant land (build.sh sets lab_mountains when
// the code has them).
#[cfg(lab_mountains)]
#[path = "../../../src/gfx/mountains.rs"]
mod mountains;

use math::*;
use std::cell::RefCell;

#[derive(Default)]
struct Lab {
    /// The textured figures: the rider, then the race bike.
    #[cfg(lab_figures)]
    figures: [Option<figure::Figure>; 2],
    /// The rider's bones, then the race bike's (16 floats each), and the
    /// colours of each (12 of 3 floats).
    bones: Vec<f32>,
    slots: Vec<f32>,
    /// The classic bike: position, normal, colour, material (10 floats).
    bike: Vec<f32>,
    model: Vec<f32>,
    joints: Vec<f32>,
    card: Option<impostor::Atlas>,
    /// How far through a breath, and the time it was worked out at.
    breath: (f32, f32),
}

thread_local! {
    static LAB: RefCell<Lab> = RefCell::new(Lab::default());
}

/// sRGB (0 to 255) as linear light, as the app's.
#[cfg(lab_figures)]
fn srgb(r: u8, g: u8, b: u8) -> V3 {
    [r, g, b].map(|c| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// Unpack figure `which` (0 the rider, 1 the race bike). Returns how many
/// vertices it has, or 0 if it can't be read.
#[cfg(lab_figures)]
#[no_mangle]
pub extern "C" fn figure_load(which: usize) -> u32 {
    let files = if which == 0 {
        &figure::RIDER
    } else {
        &figure::BIKE
    };
    let f = files.load().ok();
    let n = f.as_ref().map_or(0, |f| f.vertices.len() / figure::STRIDE);
    LAB.with(|l| l.borrow_mut().figures[which.min(1)] = f);
    n as u32
}

/// A part of figure `which`: 0 its vertices (40 bytes each, see
/// `figure::STRIDE`), 1 to 3 its index lists, finest first, 4 its colour
/// map, 5 its surface map, 6 its mask (four bytes a texel).
#[cfg(lab_figures)]
fn figure_part<T>(which: usize, part: usize, none: T, f: impl Fn(*const u8, usize) -> T) -> T {
    LAB.with(|l| {
        let l = l.borrow();
        let Some(g) = l.figures.get(which).and_then(|g| g.as_ref()) else {
            return none;
        };
        let bytes = |b: &[u8]| f(b.as_ptr(), b.len());
        match part {
            0 => bytes(&g.vertices),
            1..=3 => g
                .lods
                .get(part - 1)
                .map_or(none, |i| f(i.as_ptr().cast(), i.len())),
            4 => bytes(&g.maps.colour),
            5 => bytes(&g.maps.surface),
            _ => bytes(&g.maps.mask),
        }
    })
}

#[cfg(lab_figures)]
#[no_mangle]
pub extern "C" fn figure_ptr(which: usize, part: usize) -> *const u8 {
    figure_part(which, part, std::ptr::null(), |p, _| p)
}

/// How many bytes (or, for an index list, indices) `figure_ptr` points at.
#[cfg(lab_figures)]
#[no_mangle]
pub extern "C" fn figure_len(which: usize, part: usize) -> u32 {
    figure_part(which, part, 0, |_, n| n as u32)
}

/// Choose the colours (linear): the jersey, the helmet, the bike's frame;
/// and whether gloves are worn.
#[cfg(lab_figures)]
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn set_colours(
    jr: f32,
    jg: f32,
    jb: f32,
    hr: f32,
    hg: f32,
    hb: f32,
    fr: f32,
    fg: f32,
    fb: f32,
    gloves: u32,
) {
    let mut k = figure::Kit::new([jr, jg, jb], &kit::Worn::default());
    k.helmet = [hr, hg, hb];
    let glove = kit::USUAL[2];
    k.gloves = (gloves != 0).then(|| srgb(glove[0], glove[1], glove[2]));
    let rider = figure::rider_slots(&k);
    let bike = figure::bike_slots([fr, fg, fb], srgb(58, 60, 65), k.jersey);
    LAB.with(|l| l.borrow_mut().slots = rider.iter().chain(&bike).flatten().copied().collect());
}

/// The colours of both figures (`Lab::slots`), 72 floats.
#[no_mangle]
pub extern "C" fn slots_ptr() -> *const f32 {
    LAB.with(|l| l.borrow().slots.as_ptr())
}

/// Pose the rider and the bikes. `lean` and `grade` are in degrees.
/// Afterwards `bones_ptr` holds the bones of the rider (17) and the race
/// bike (6), and `bike_ptr`/`bike_len` the classic bike (10 floats a
/// vertex, plain triangles).
#[cfg(lab_figures)]
#[no_mangle]
pub extern "C" fn pose(
    crank: f32,
    stand: f32,
    tuck: f32,
    lean: f32,
    grade: f32,
    effort: f32,
    time: f32,
) {
    LAB.with(|l| {
        let mut l = l.borrow_mut();
        let slope = (grade / 100.0).atan();
        let fwd = [slope.cos(), slope.sin(), 0.0];
        let flat_right = [0.0, 0.0, 1.0];
        let flat_up = cross(flat_right, fwd);
        let (ls, lc) = lean.to_radians().sin_cos();
        let up = add(scale(flat_up, lc), scale(flat_right, ls));
        let right = sub(scale(flat_right, lc), scale(flat_up, ls));
        let (b, then) = l.breath;
        let dt = (time - then).clamp(0.0, 0.5);
        let breath = (b + dt * mesh::breaths_per_second(effort)).fract();
        l.breath = (breath, time);
        let p = mesh::RiderPose {
            pos: [0.0; 3],
            fwd,
            up,
            right,
            crank,
            wheel: crank * 2.4,
            stand,
            tuck,
            effort,
            time,
            breath,
            ..body::rest_pose()
        };
        let j = mesh::joints(&p);
        l.bike = mesh::bike(&p, &j).v;
        l.joints.clear();
        for v in [j.hips, j.shoulders, j.head]
            .iter()
            .chain(&j.hip)
            .chain(&j.knee)
            .chain(&j.ankle)
            .chain(&j.shoulder)
            .chain(&j.elbow)
            .chain(&j.wrist)
        {
            l.joints.extend_from_slice(v);
        }
        let rider = body::skinning(&body::rest_inverse(), &j);
        let bike = figure::bike_bones(&p, &j);
        l.bones = rider.iter().chain(&bike).flatten().copied().collect();
    })
}

#[no_mangle]
pub extern "C" fn bones_ptr() -> *const f32 {
    LAB.with(|l| l.borrow().bones.as_ptr())
}

#[no_mangle]
pub extern "C" fn bike_ptr() -> *const f32 {
    LAB.with(|l| l.borrow().bike.as_ptr())
}

#[no_mangle]
pub extern "C" fn bike_len() -> u32 {
    LAB.with(|l| l.borrow().bike.len() as u32)
}

/// Joint positions (hips, shoulders, head, then hip, knee, ankle, shoulder,
/// elbow, wrist for each side), 3 floats each.
#[no_mangle]
pub extern "C" fn joints_ptr() -> *const f32 {
    LAB.with(|l| l.borrow().joints.as_ptr())
}

/// Build one of the scenery models: 0 pine, 1 broadleaf, 2 birch, 3 bush,
/// 4 rock, 5 house, 6 far pine, 7 far broadleaf, 11 barn, 12 shed,
/// 13 two-storey house, 14 oak, 15 maple, 16 a piece of stone wall,
/// 17 a bale, 18 cherry, 19 Japanese maple, 20 Japanese cedar, 21 black
/// pine, 22 thatched farmhouse, 23 shrine gate, 24 stone lantern, 25
/// pagoda, 26 a row of tea. Returns
/// the float count.
#[no_mangle]
pub extern "C" fn model(kind: u32) -> u32 {
    LAB.with(|l| {
        let mut l = l.borrow_mut();
        let m = match kind {
            0 => mesh::pine(),
            1 => mesh::broadleaf(),
            2 => mesh::birch(),
            3 => mesh::bush(),
            4 => mesh::rock(),
            #[cfg(lab_buildings)]
            5 => buildings::farmhouse(),
            #[cfg(not(lab_buildings))]
            5 => mesh::house(),
            6 => mesh::pine_far(),
            7 => mesh::broadleaf_far(),
            // Middle-distance trees, which releases before 1.6.8 drew (build.sh
            // sets lab_mid when the released code still has them).
            #[cfg(lab_mid)]
            8 => mesh::pine_mid(),
            #[cfg(lab_mid)]
            9 => mesh::broadleaf_mid(),
            #[cfg(lab_mid)]
            10 => mesh::birch_mid(),
            #[cfg(not(lab_mid))]
            8 => mesh::pine(),
            #[cfg(not(lab_mid))]
            9 => mesh::broadleaf(),
            #[cfg(lab_buildings)]
            11 => buildings::barn(),
            #[cfg(lab_buildings)]
            12 => buildings::shed(),
            #[cfg(lab_buildings)]
            13 => buildings::townhouse(),
            #[cfg(not(lab_buildings))]
            11..=13 => mesh::house(),
            #[cfg(lab_oak)]
            14 => mesh::oak(),
            #[cfg(lab_oak)]
            15 => mesh::maple(),
            #[cfg(lab_fields)]
            16 => fields::stone_wall(),
            #[cfg(lab_fields)]
            17 => fields::hay_bale(),
            #[cfg(lab_japanese)]
            18 => japanese::sakura(),
            #[cfg(lab_japanese)]
            19 => japanese::momiji(),
            #[cfg(lab_japanese)]
            20 => japanese::sugi(),
            #[cfg(lab_japanese)]
            21 => japanese::kuromatsu(),
            #[cfg(lab_japanese)]
            22 => japanese::minka(),
            #[cfg(lab_japanese)]
            23 => japanese::torii(),
            #[cfg(lab_japanese)]
            24 => japanese::toro(),
            #[cfg(lab_japanese)]
            25 => japanese::pagoda(),
            #[cfg(lab_japanese)]
            26 => japanese::tea_row(),
            // The far wall; releases without one show the full wall.
            #[cfg(all(lab_fields, lab_wall_far))]
            27 => fields::stone_wall_far(),
            #[cfg(all(lab_fields, not(lab_wall_far)))]
            27 => fields::stone_wall(),
            _ => mesh::birch(),
        };
        l.model = m.v;
        l.model.len() as u32
    })
}

/// Build grass tuft variant `kind` (0..4, as the app's meadow uses them):
/// position and colour, 6 floats a vertex. Returns the float count; the
/// floats are at `model_ptr`.
#[no_mangle]
pub extern "C" fn grass(kind: u32) -> u32 {
    LAB.with(|l| {
        let mut l = l.borrow_mut();
        l.model = match kind {
            0 => mesh::grass_tuft(6, 0, false, 1),
            1 => mesh::grass_tuft(7, 0, false, 2),
            2 => mesh::grass_tuft(5, 0, true, 3),
            3 => mesh::grass_tuft(4, 2, false, 4),
            // The sparse ring's tufts.
            4 => mesh::grass_tuft(4, 0, false, 5),
            _ => mesh::grass_tuft(5, 0, true, 6),
        };
        l.model.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn model_ptr() -> *const f32 {
    LAB.with(|l| l.borrow().model.as_ptr())
}

/// Make the card pictures of tree `kind` (0 pine, 1 broadleaf, 2 birch,
/// 3 oak, 4 maple, 5 cherry, 6 Japanese maple, 7 cedar, 8 black pine) as
/// the app does (`impostor::bake`). Returns the number of mipmap levels;
/// `card_size`, `card_albedo`, `card_normal` and `card_depth` give each.
#[no_mangle]
pub extern "C" fn card_bake(kind: u32) -> u32 {
    LAB.with(|l| {
        let mut l = l.borrow_mut();
        let m = match kind {
            0 => mesh::pine(),
            1 => mesh::broadleaf(),
            #[cfg(lab_oak)]
            3 => mesh::oak(),
            #[cfg(lab_oak)]
            4 => mesh::maple(),
            #[cfg(lab_japanese)]
            5 => japanese::sakura(),
            #[cfg(lab_japanese)]
            6 => japanese::momiji(),
            #[cfg(lab_japanese)]
            7 => japanese::sugi(),
            #[cfg(lab_japanese)]
            8 => japanese::kuromatsu(),
            _ => mesh::birch(),
        };
        let a = impostor::bake(&m.v);
        let n = a.levels.len() as u32;
        l.card = Some(a);
        n
    })
}

fn card_level<T>(level: u32, f: impl Fn(&impostor::Level) -> T, none: T) -> T {
    LAB.with(|l| {
        let l = l.borrow();
        l.card
            .as_ref()
            .and_then(|a| a.levels.get(level as usize))
            .map(f)
            .unwrap_or(none)
    })
}

#[no_mangle]
pub extern "C" fn card_size(level: u32) -> u32 {
    card_level(level, |l| l.size as u32, 0)
}

#[no_mangle]
pub extern "C" fn card_albedo(level: u32) -> *const u8 {
    card_level(level, |l| l.albedo.as_ptr(), std::ptr::null())
}

#[no_mangle]
pub extern "C" fn card_normal(level: u32) -> *const u8 {
    card_level(level, |l| l.normal.as_ptr(), std::ptr::null())
}

#[no_mangle]
pub extern "C" fn card_depth(level: u32) -> *const u8 {
    card_level(level, |l| l.depth.as_ptr(), std::ptr::null())
}

// ---- mountains --------------------------------------------------------

#[cfg(lab_mountains)]
thread_local! {
    /// The land under the mesh's vertices (height, forest), then the
    /// distant land's normals along its edge (3 floats each); the mesh.
    static MOUNTAINS: RefCell<(Vec<f32>, Vec<f32>, Vec<u32>)> = const { RefCell::new((Vec::new(), Vec::new(), Vec::new())) };
}

/// Room for the mountains' input: `floats` floats, filled by the page.
#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_input(floats: u32) -> *mut f32 {
    MOUNTAINS.with(|m| {
        let mut m = m.borrow_mut();
        m.0 = vec![0.0; floats as usize];
        m.0.as_mut_ptr()
    })
}

/// The app's mountain mesh (`mountains::build`) beyond a distant land
/// `half` metres from its centre to its edge with `cells` cells along a
/// side, from the input. Returns the number of floats.
#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_build(
    kind: u32,
    min_ele: f64,
    max_ele: f64,
    water: f64,
    snow: f64,
    half: f64,
    cells: u32,
) -> u32 {
    use mountains::*;
    let p = Params {
        kind: match kind {
            1 => Kind::Lake,
            2 => Kind::Alpine,
            3 => Kind::Coast,
            // Japan's mountains, in code that has them (build.sh sets
            // lab_volcano).
            #[cfg(lab_volcano)]
            4 => Kind::Japan,
            _ => Kind::Hills,
        },
        seed: 0,
        min_ele,
        max_ele,
        water: if water.is_nan() { None } else { Some(water) },
        snow,
        // The volcano's heights come with the land the page is given.
        #[cfg(lab_volcano)]
        volcano: None,
    };
    let seam = seam(half, cells as usize);
    let pts = points(&seam);
    MOUNTAINS.with(|m| {
        let mut m = m.borrow_mut();
        let ground: Vec<Ground> = (0..pts.len())
            .map(|i| Ground {
                h: m.0[2 * i] as f64,
                forest: m.0[2 * i + 1] as f64,
            })
            .collect();
        let at = 2 * pts.len();
        let edge: Vec<[f32; 3]> = (0..seam.len())
            .map(|j| [m.0[at + 3 * j], m.0[at + 3 * j + 1], m.0[at + 3 * j + 2]])
            .collect();
        m.1 = build(&p, &pts, &ground, &edge);
        m.2 = indices(seam.len());
        m.1.len() as u32
    })
}

#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_ptr() -> *const f32 {
    MOUNTAINS.with(|m| m.borrow().1.as_ptr())
}

#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_indices() -> *const u32 {
    MOUNTAINS.with(|m| m.borrow().2.as_ptr())
}

#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_index_count() -> u32 {
    MOUNTAINS.with(|m| m.borrow().2.len() as u32)
}

#[cfg(lab_mountains)]
#[no_mangle]
pub extern "C" fn mountains_stride() -> u32 {
    mountains::STRIDE as u32
}

thread_local! {
    static NOISE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// The app's noise texture (`noise_values` in src/gfx/mod.rs, the same
/// splitmix64 of each texel's index): `size` by `size` bytes.
#[no_mangle]
pub extern "C" fn noise_texture(size: u32) -> *const u8 {
    NOISE.with(|n| {
        let mut n = n.borrow_mut();
        *n = (0..(size as u64) * (size as u64))
            .map(|i| {
                let mut z = i.wrapping_add(0x9e37_79b9_7f4a_7c15);
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                ((z ^ (z >> 31)) >> 56) as u8
            })
            .collect();
        n.as_ptr()
    })
}
