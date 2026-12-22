//! The rider and the race bike: textured models made by `tools/figures`
//! (modelled there, painted onto one atlas each), read here and bent by
//! bones on the graphics card.
//!
//! Each has vertices (position, normal, tangent, texture coordinates, up to
//! four bones), an index list for each level of detail, and three maps:
//! colour and roughness; normals (as signed square roots, so that the
//! gentlest slopes keep their precision), ambient shade and metalness; and
//! how much of each of four chosen colours shows at a point (which four,
//! the vertex says: `slots`).

use super::math::*;
use super::mesh::{Joints, RiderPose};
use super::srgb;
use crate::kit::USUAL;
use std::io::Read;

/// Bytes per vertex: position (3 x f32), normal (4 x i16), tangent (4 x
/// i8), texture (2 x u16), bones and weights (4 x u8 each), then the group
/// of slots, how it is lit (`FIGURE_FS`) and two spare.
pub const STRIDE: usize = 40;

/// The colours a figure is painted with: three groups of four slots.
pub type Slots = [V3; 12];

pub struct Figure {
    pub vertices: Vec<u8>,
    /// Index lists, finest first.
    pub lods: Vec<Vec<u32>>,
    pub maps: Maps,
}

/// The three maps, `size` texels a side, four bytes a texel.
pub struct Maps {
    pub size: usize,
    /// Colour (sRGB), roughness.
    pub colour: Vec<u8>,
    /// Normal x and y, ambient shade, metalness.
    pub surface: Vec<u8>,
    /// The share of each slot's colour.
    pub mask: Vec<u8>,
}

macro_rules! figure_files {
    ($name:literal) => {
        Files {
            mesh: include_bytes!(concat!("../../assets/figures/", $name, ".bin")),
            colour: include_bytes!(concat!("../../assets/figures/", $name, "-colour.jpg")),
            surface: include_bytes!(concat!("../../assets/figures/", $name, "-surface.jpg")),
            normal: include_bytes!(concat!("../../assets/figures/", $name, "-normal.jpg")),
            mask: include_bytes!(concat!("../../assets/figures/", $name, "-mask.png")),
        }
    };
}

pub struct Files {
    mesh: &'static [u8],
    colour: &'static [u8],
    surface: &'static [u8],
    normal: &'static [u8],
    mask: &'static [u8],
}

pub const BIKE: Files = figure_files!("bike");
pub const RIDER: Files = figure_files!("rider");

impl Files {
    pub fn load(&self) -> Result<Figure, String> {
        let (vertices, lods) = read_mesh(self.mesh)?;
        let (size, colour) = jpeg(self.colour)?;
        let (_, surface) = jpeg(self.surface)?;
        let (_, normal) = jpeg(self.normal)?;
        let mask = png_rgba(self.mask)?;
        let n = size * size;
        if [colour.len(), surface.len(), normal.len()] != [n * 3; 3] || mask.len() != n * 4 {
            return Err("a figure's maps differ in size".into());
        }
        let texels = |a: &[u8], b: &dyn Fn(usize) -> [u8; 2], k: usize| -> Vec<u8> {
            (0..n)
                .flat_map(|i| {
                    let e = b(i);
                    let c = if k == 3 { a[i * 3 + 2] } else { e[0] };
                    [a[i * 3], a[i * 3 + 1], c, e[1]]
                })
                .collect()
        };
        Ok(Figure {
            vertices,
            lods,
            maps: Maps {
                size,
                colour: texels(&colour, &|i| [0, surface[i * 3]], 3),
                surface: texels(&normal, &|i| [surface[i * 3 + 2], surface[i * 3 + 1]], 2),
                mask,
            },
        })
    }
}

/// The mesh file (`atlas.py`, `export`): deflated, each byte of a vertex
/// stored as its difference from the last vertex's, column by column.
fn read_mesh(raw: &[u8]) -> Result<(Vec<u8>, Vec<Vec<u32>>), String> {
    let word = |b: &[u8], at: usize| -> Option<usize> {
        Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    let bad = || "a figure's mesh is damaged".to_string();
    if raw.get(..4) != Some(b"VFFG") || word(raw, 4) != Some(2) {
        return Err(bad());
    }
    let mut body = Vec::with_capacity(word(raw, 8).ok_or_else(bad)?);
    flate2::read::ZlibDecoder::new(&raw[12..])
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    let n = word(&body, 0).ok_or_else(bad)?;
    let lods = word(&body, 4).ok_or_else(bad)?;
    let counts: Vec<usize> = (0..lods)
        .map(|l| word(&body, 8 + 4 * l))
        .collect::<Option<_>>()
        .ok_or_else(bad)?;
    let mut at = 8 + 4 * lods;
    let columns = body.get(at..at + n * STRIDE).ok_or_else(bad)?;
    let mut vertices = vec![0u8; n * STRIDE];
    for (c, column) in columns.chunks_exact(n).enumerate() {
        let mut v = 0u8;
        for (i, d) in column.iter().enumerate() {
            v = v.wrapping_add(*d);
            vertices[i * STRIDE + c] = v;
        }
    }
    at += n * STRIDE;
    let mut out = Vec::new();
    for count in counts {
        let b = body.get(at..at + 4 * count).ok_or_else(bad)?;
        let mut last = 0i64;
        let list: Vec<u32> = (0..count)
            .map(|i| {
                let z = u32::from_le_bytes([0, 1, 2, 3].map(|k| b[k * count + i]));
                last += i64::from(z >> 1) ^ -i64::from(z & 1);
                last as u32
            })
            .collect();
        if list.iter().any(|&i| i as usize >= n) {
            return Err(bad());
        }
        out.push(list);
        at += 4 * count;
    }
    Ok((vertices, out))
}

/// A square JPEG's width, and its pixels (three bytes each).
fn jpeg(raw: &[u8]) -> Result<(usize, Vec<u8>), String> {
    let mut d = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(raw));
    let px = d.decode().map_err(|e| e.to_string())?;
    let (w, _) = d.dimensions().ok_or("no size")?;
    Ok((w, px))
}

fn png_rgba(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = png::Decoder::new(std::io::Cursor::new(raw))
        .read_info()
        .map_err(|e| e.to_string())?;
    let mut px = vec![0; r.output_buffer_size().ok_or("a mask too large")?];
    let info = r.next_frame(&mut px).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err("a mask without four channels".into());
    }
    px.truncate(info.buffer_size());
    Ok(px)
}

// --- the bike's bones and colours ------------------------------------------

/// The bike's hubs, bottom bracket and crank length (`tools/figures/bike.py`
/// has the same), and how far out its pedals are.
const HUB_Y: f32 = 0.34;
const REAR_X: f32 = -0.432;
const FRONT_X: f32 = 0.57;
const BB: [f32; 2] = [-0.02, 0.28];
const CRANK: f32 = 0.17;
const PEDAL_Z: f32 = 0.1;

/// The bike's bones: what stays still, the front and back wheels, the
/// cranks, and the right and left pedals.
pub const BIKE_BONES: usize = 6;

/// Where each of the bike's bones is in the pose `p` with the joints `j`.
pub fn bike_bones(p: &RiderPose, j: &Joints) -> [M4; BIKE_BONES] {
    let f = &j.bike;
    let frame = |x: V3, y: V3, z: V3, o: V3| -> M4 {
        [
            x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, o[0], o[1], o[2],
            1.0,
        ]
    };
    let still = frame(f.fwd, f.up, f.right, f.pos);
    // Turned by `a` about an axle at `c`, the way wheels roll forward: a
    // point at the top goes to the front.
    let turned = |c: [f32; 2], a: f32| {
        let (s, co) = a.sin_cos();
        let (x, y) = (
            sub(scale(f.fwd, co), scale(f.up, s)),
            add(scale(f.fwd, s), scale(f.up, co)),
        );
        let at = f.at(c[0], c[1], 0.0);
        frame(x, y, f.right, sub(at, add(scale(x, c[0]), scale(y, c[1]))))
    };
    let pedal = |k: usize| {
        let side = [1.0, -1.0][k];
        let th = p.crank + [0.0, std::f32::consts::PI][k];
        let at = f.at(
            BB[0] + CRANK * th.sin(),
            BB[1] + CRANK * th.cos(),
            side * PEDAL_Z,
        );
        frame(j.foot_fwd[k], j.foot_up[k], f.right, at)
    };
    [
        still,
        turned([FRONT_X, HUB_Y], p.wheel),
        turned([REAR_X, HUB_Y], p.wheel),
        turned(BB, p.crank),
        pedal(0),
        pedal(1),
    ]
}

/// The bike's colours, and its bottle's cap (linear), from the one chosen
/// for the frame: the top tube is a deep shade of it, and it is the haze that
/// the white fork and seat tube run into. On a white frame neither would
/// show, so the paler it is the more they turn to blue and orange. The name
/// on the frame and the bottle is black or white, whichever reads.
pub fn bike_slots(bike: &crate::kit::Bike, cap: V3) -> Slots {
    let s = |c: [u8; 3]| srgb(c[0], c[1], c[2]);
    let ink = |c: V3| {
        if dot(c, [0.21, 0.72, 0.07]) > 0.16 {
            [0.010, 0.010, 0.012]
        } else {
            [0.80, 0.80, 0.80]
        }
    };
    let (frame, bottle) = (s(bike.frame), s(bike.bottle));
    // (as strong as its weakest part: a yellow or a pink is not pale)
    let pale = smoothstep(0.35, 0.80, frame[0].min(frame[1]).min(frame[2]));
    let top = lerp(scale(frame, 0.3), [0.007, 0.168, 0.644], pale);
    let haze = lerp(frame, [1.0, 0.127, 0.007], pale);
    [
        frame,
        top,
        haze,
        ink(frame),
        bottle,
        cap,
        bottle,
        ink(scale(bottle, 0.7)),
        [0.0; 3],
        [0.0; 3],
        [0.0; 3],
        [0.0; 3],
    ]
}

/// What the rider wears (linear colours): the jersey and the colour it fades
/// into, the helmet and the band round its back, gloves (none for bare
/// hands), socks and shoes.
#[derive(Debug, Clone, Copy)]
pub struct Kit {
    pub jersey: V3,
    pub second: V3,
    pub helmet: V3,
    pub band: V3,
    pub gloves: Option<V3>,
    pub socks: V3,
    pub shoes: V3,
}

impl Kit {
    pub fn new(jersey: V3, worn: &crate::kit::Worn) -> Kit {
        let s = |c: [u8; 3]| srgb(c[0], c[1], c[2]);
        let helmet = s(worn.helmet);
        let usual = [jersey, helmet] == [s(USUAL[0]), s(USUAL[1])];
        Kit {
            jersey,
            // A club's own, or a coloured helmet's, or one that goes with
            // the jersey.
            second: match worn.second {
                Some(c) => s(c),
                None if colourful(helmet) => helmet,
                None => partner(jersey),
            },
            helmet,
            // The jersey's colour goes with any helmet; the usual kit's
            // band is a bright lime.
            band: if usual { LIME } else { jersey },
            gloves: worn.gloves.map(s),
            socks: s(worn.socks),
            shoes: s(worn.shoes),
        }
    }
}

const LIME: V3 = [0.46, 0.66, 0.009];

/// Whether `c` is a colour, not a black, white or grey.
fn colourful(c: V3) -> bool {
    let (most, least) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    most - least > 0.35 * most && most > 0.05
}

/// The rider's colours (`tools/figures/rider.py` has the same slots).
pub fn rider_slots(k: &Kit) -> Slots {
    [
        k.jersey,
        k.second,
        [0.0095, 0.0098, 0.0115],
        [0.80, 0.81, 0.83],
        // (Below zero: not worn, `FIGURE_VS`.)
        k.gloves.unwrap_or([-1.0; 3]),
        k.socks,
        k.shoes,
        [0.0; 3],
        k.helmet,
        k.band,
        [0.012, 0.016, 0.030],
        [0.010, 0.008, 0.007],
    ]
}

/// The colour a jersey of `c` fades into: a third of the way round the
/// colour wheel towards blue (a red one's is blue, a blue one's violet), or
/// a slate blue for greys.
fn partner(c: V3) -> V3 {
    let enc = c.map(|x| x.max(0.0).powf(1.0 / 2.2));
    let (most, least) = (
        enc[0].max(enc[1]).max(enc[2]),
        enc[0].min(enc[1]).min(enc[2]),
    );
    let span = most - least;
    if span < 0.12 {
        return if most > 0.5 {
            [0.09, 0.15, 0.30]
        } else {
            [0.12, 0.14, 0.18]
        };
    }
    let hue = if most == enc[0] {
        ((enc[1] - enc[2]) / span).rem_euclid(6.0)
    } else if most == enc[1] {
        (enc[2] - enc[0]) / span + 2.0
    } else {
        (enc[0] - enc[1]) / span + 4.0
    } * 60.0;
    // Reds and yellows go to blue; greens to deep blue; blues to pink.
    let to = if !(75.0..330.0).contains(&hue) {
        220.0
    } else if hue < 190.0 {
        hue + 65.0
    } else if hue < 260.0 {
        322.0
    } else {
        224.0
    };
    let (value, sat): (f32, f32) = (0.86, 0.82);
    let x = |k: f32| {
        let k = (k + to / 60.0).rem_euclid(6.0);
        let v = value - value * sat * k.min(4.0 - k).clamp(0.0, 1.0);
        v.powf(2.2)
    };
    [x(5.0), x(3.0), x(1.0)]
}

#[cfg(test)]
mod tests {
    use super::super::mesh::joints;
    use super::*;

    fn pos(f: &Figure, i: usize) -> V3 {
        let at = |k: usize| {
            let o = i * STRIDE + 4 * k;
            f32::from_le_bytes(f.vertices[o..o + 4].try_into().unwrap())
        };
        [at(0), at(1), at(2)]
    }

    #[test]
    fn the_bike_reads_back_whole() {
        let f = BIKE.load().unwrap();
        assert_eq!(f.lods.len(), 3);
        assert_eq!(f.maps.colour.len(), f.maps.size * f.maps.size * 4);
        let tris: Vec<usize> = f.lods.iter().map(|l| l.len() / 3).collect();
        assert!(tris[0] < 90_000, "{tris:?}");
        assert!(
            tris[1] < tris[0] * 6 / 10 && tris[2] < tris[0] * 4 / 10,
            "{tris:?}"
        );
        for i in 0..f.vertices.len() / STRIDE {
            let b = &f.vertices[i * STRIDE + 28..i * STRIDE + 40];
            assert!((b[0] as usize) < BIKE_BONES);
            assert_eq!(b[4..8].iter().map(|&w| w as u32).sum::<u32>(), 255);
        }
    }

    /// The bike stands on its tyres, its pedals under the rider's feet,
    /// whatever way the cranks and wheels are round.
    #[test]
    fn the_bike_stands_on_its_tyres_under_the_feet() {
        let f = BIKE.load().unwrap();
        for crank in [0.0f32, 1.2, 2.9, 4.4] {
            let mut p = super::super::body::rest_pose();
            p.crank = crank;
            p.wheel = crank * 2.0;
            let j = joints(&p);
            let bones = bike_bones(&p, &j);
            let mut low = f32::MAX;
            for i in 0..f.vertices.len() / STRIDE {
                let b = f.vertices[i * STRIDE + 28] as usize;
                let (m, v) = (&bones[b], pos(&f, i));
                low = low.min(m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13]);
            }
            assert!(low.abs() < 0.004, "crank {crank}: lowest point {low}");
            for k in 0..2 {
                let o = [bones[4 + k][12], bones[4 + k][13], bones[4 + k][14]];
                assert!(len(sub(o, j.ball[k])) < 0.03);
            }
        }
    }

    /// Vertex `i`'s bones and weights (out of 255).
    fn bound(f: &Figure, i: usize) -> [(usize, f32); 4] {
        let b = &f.vertices[i * STRIDE + 28..i * STRIDE + 36];
        [0, 1, 2, 3].map(|k| (b[k] as usize, f32::from(b[4 + k]) / 255.0))
    }

    #[test]
    fn the_rider_reads_back_whole() {
        let f = RIDER.load().unwrap();
        assert_eq!(f.lods.len(), 3);
        assert_eq!(f.maps.mask.len(), f.maps.size * f.maps.size * 4);
        let tris: Vec<usize> = f.lods.iter().map(|l| l.len() / 3).collect();
        assert!(tris[0] < 80_000 && tris[1] < 32_000, "{tris:?}");
        assert!(tris[2] < 10_000, "{tris:?}");
        for i in 0..f.vertices.len() / STRIDE {
            let b = bound(&f, i);
            assert!(b.iter().all(|&(k, _)| k < super::super::body::ALL_BONES));
            let sum: f32 = b.iter().map(|w| w.1).sum();
            assert!((sum - 1.0).abs() < 1e-4);
            assert!(f.vertices[i * STRIDE + 36] < 3, "no such group of slots");
        }
    }

    /// The helmet goes with the jersey in every kit: its band is the
    /// jersey's colour (the usual kit's lime apart), and a coloured helmet
    /// is the colour the jersey fades into.
    #[test]
    fn the_helmet_goes_with_every_kit() {
        for k in &crate::kit::CLUB_KITS {
            let s = |i: usize| srgb(k.colours[i][0], k.colours[i][1], k.colours[i][2]);
            let mut settings = crate::store::Settings {
                club_kit: k.id.into(),
                ..Default::default()
            };
            settings.set_kit(k.colours);
            let slots = rider_slots(&Kit::new(s(0), &settings.worn()));
            assert_eq!(slots[9], s(0), "{}", k.name);
            if colourful(s(1)) {
                assert_eq!(slots[1], slots[8], "{}", k.name);
            }
        }
        let j = srgb(USUAL[0][0], USUAL[0][1], USUAL[0][2]);
        let mut worn = crate::kit::Worn::default();
        assert_eq!(Kit::new(j, &worn).band, LIME);
        worn.helmet = [238, 238, 240];
        assert_eq!(Kit::new(j, &worn).band, j);
    }

    /// Steady, standing, sprinting and tucked down, round a whole turn of
    /// the cranks: the rider's skin and kit where the shader puts them, in
    /// the bike's own terms.
    fn ridden(mut see: impl FnMut(&str, V3, &[(usize, f32); 4])) {
        use super::super::body;
        let f = RIDER.load().unwrap();
        let inverse = body::rest_inverse();
        // (Every vertex of the middle level is plenty.)
        let mut used: Vec<u32> = f.lods[1].clone();
        used.sort_unstable();
        used.dedup();
        let skin: Vec<_> = used
            .iter()
            .map(|&i| (pos(&f, i as usize), bound(&f, i as usize)))
            .collect();
        for (stand, tuck, effort) in [
            (0.0f32, 0.0f32, 0.8f32),
            (1.0, 0.0, 1.0),
            (1.0, 0.0, 1.8),
            (0.0, 1.0, 0.2),
        ] {
            for step in 0..12 {
                let mut p = body::rest_pose();
                (p.stand, p.tuck, p.effort) = (stand, tuck, effort);
                p.crank = step as f32 * std::f32::consts::TAU / 12.0;
                let j = joints(&p);
                let m = body::skinning(&inverse, &j);
                let name = format!("stand {stand} tuck {tuck} effort {effort} step {step}");
                for (v, b) in &skin {
                    let mut q = [0.0; 3];
                    for &(k, w) in b {
                        let t = transform(&m[k], [v[0], v[1], v[2], 1.0]);
                        q = add(q, scale([t[0], t[1], t[2]], w));
                    }
                    let d = sub(q, j.bike.pos);
                    let own = [dot(d, j.bike.fwd), dot(d, j.bike.up), dot(d, j.bike.right)];
                    see(&name, own, b);
                }
            }
        }
    }

    /// The rider's thighs and shorts keep off the top tube.
    #[test]
    fn the_top_tube_stays_between_the_legs() {
        // The tube, a centimetre at a time from in front of the saddle to
        // the head tube: its top, and how wide its upper part is.
        let bike = BIKE.load().unwrap();
        let slice = |x: f32| ((x - 0.10) / 0.01).floor();
        let mut tube = [(0.0f32, 0.0f32); 28];
        for widths in [false, true] {
            for i in 0..bike.vertices.len() / STRIDE {
                let v = pos(&bike, i);
                let k = slice(v[0]);
                if bound(&bike, i)[0].0 != 0 || !(0.0..28.0).contains(&k) || v[1] > 0.86 {
                    continue;
                }
                let t = &mut tube[k as usize];
                if !widths {
                    t.0 = t.0.max(v[1]);
                } else if v[1] > t.0 - 0.03 {
                    t.1 = t.1.max(v[2].abs());
                }
            }
        }
        assert!(
            tube.iter()
                .all(|t| (0.6..0.86).contains(&t.0) && (0.008..0.05).contains(&t.1)),
            "{tube:?}"
        );
        let mut worst = (0.0f32, String::new());
        ridden(|name, q, _| {
            let k = slice(q[0]);
            if !(0.0..28.0).contains(&k) {
                return;
            }
            let (top, half) = tube[k as usize];
            let depth = (half - q[2].abs()).min(top - q[1]);
            if q[1] > top - 0.03 && depth > worst.0 {
                worst = (depth, name.to_string());
            }
        });
        assert!(
            worst.0 < 0.001,
            "{:.1} mm in: {}",
            worst.0 * 1000.0,
            worst.1
        );
    }

    /// Writes the poses `tools/figures` models the rider in and shows them
    /// in: `VELOFORGE_POSES=tools/figures/poses.json cargo test --release
    /// write_poses -- --ignored`, after any change to the rest pose.
    #[test]
    #[ignore]
    fn write_poses() {
        let path = std::env::var("VELOFORGE_POSES").expect("VELOFORGE_POSES=<file>");
        std::fs::write(path, poses()).unwrap();
    }

    fn poses() -> String {
        use super::super::body;
        let rest = body::rest_pose();
        let inverse = body::rest_inverse();
        let with = |stand: f32, tuck: f32, effort: f32, crank: f32| {
            let mut p = body::rest_pose();
            (p.stand, p.tuck, p.effort, p.crank) = (stand, tuck, effort, crank);
            p
        };
        let q = std::f32::consts::FRAC_PI_2;
        let mut tops = with(0.0, 0.0, 0.6, 0.4);
        (tops.fwd, tops.up) = ([0.9965, 0.0834, 0.0], [-0.0834, 0.9965, 0.0]);
        let all = [
            ("rest", rest),
            ("low", with(0.0, 1.0, 0.8, q)),
            ("steady", with(0.0, 0.0, 0.6, 0.4)),
            ("stand", with(1.0, 0.0, 1.0, q)),
            ("sprint", with(1.0, 0.0, 2.0, 2.6)),
            ("tops", tops),
        ];
        let mut out = String::from("{\n");
        for (k, (name, p)) in all.iter().enumerate() {
            let j = joints(p);
            let joint = [
                ("hip", j.hip.to_vec()),
                ("knee", j.knee.to_vec()),
                ("ankle", j.ankle.to_vec()),
                ("ball", j.ball.to_vec()),
                ("foot_fwd", j.foot_fwd.to_vec()),
                ("foot_up", j.foot_up.to_vec()),
                ("shoulder", j.shoulder.to_vec()),
                ("elbow", j.elbow.to_vec()),
                ("wrist", j.wrist.to_vec()),
                ("grip", j.grip.to_vec()),
                ("hand_side", j.hand_side.to_vec()),
                (
                    "spine",
                    vec![j.pelvis, j.spine(0.3), j.spine(0.62), j.shoulders],
                ),
                ("hips", vec![j.hips]),
                ("neck_base", vec![j.neck_base]),
                ("head", vec![j.head]),
                ("head_axes", j.head_axes.to_vec()),
            ];
            let joint: Vec<String> = joint
                .iter()
                .map(|(n, v)| format!("    \"{n}\": {v:.5?}"))
                .collect();
            out += &format!(
                "  \"{name}\": {{\n{},\n    \"frames\": {:.6?},\n    \"skin\": {:.6?},\n    \"bike\": {:.6?}\n  }}{}\n",
                joint.join(",\n"),
                body::frames(&j).to_vec(),
                body::skinning(&inverse, &j).to_vec(),
                bike_bones(p, &j).to_vec(),
                if k + 1 < all.len() { "," } else { "" }
            );
        }
        out + "}\n"
    }
}
