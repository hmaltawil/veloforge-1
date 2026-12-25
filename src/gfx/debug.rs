//! For the debugging menu: parts of the 3D view left out or drawn as wires,
//! surfaces almost on top of each other coloured, and the names of what stands where
//! the camera looks.

use super::terrain::{self, Group, Reach, INSTANCE_STRIDE, KINDS};
use super::{
    far_objects, glow, wonders, Colour, FrameData, GlState, GpuWorld, HasContext, Made, Target,
    World, OBJ_LOOSE, OBJ_PLANK, OBJ_POST, OBJ_REFLECTOR, STANDING,
};

/// What the debugging menu asks of the picture; as usual unless set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Debug {
    /// Trees and bushes.
    pub no_trees: bool,
    pub no_buildings: bool,
    /// Animals, walls, hay and the scenery's great things.
    pub no_things: bool,
    pub no_grass: bool,
    pub no_flowers: bool,
    pub no_road: bool,
    pub no_land: bool,
    pub no_water: bool,
    pub no_shadows: bool,
    pub no_riders: bool,
    /// Edges only.
    pub wires: bool,
    /// Colour the surfaces within this many steps of the depth buffer of
    /// another (they fight over which is seen: z-fighting). 0: off.
    pub overlaps: u32,
    /// How far off trees turn into flat pictures (m), in place of the
    /// setting's.
    pub flat_from: Option<f32>,
    /// How many times as far as usual shadows reach, and how many times as
    /// thick as usual the haze is.
    pub shadow_reach: f32,
    pub haze: f32,
}

impl Default for Debug {
    fn default() -> Debug {
        Debug {
            no_trees: false,
            no_buildings: false,
            no_things: false,
            no_grass: false,
            no_flowers: false,
            no_road: false,
            no_land: false,
            no_water: false,
            no_shadows: false,
            no_riders: false,
            wires: false,
            overlaps: 0,
            flat_from: None,
            shadow_reach: 1.0,
            haze: 1.0,
        }
    }
}

impl Debug {
    /// Whether scattered objects of `kind` are left out.
    pub fn hides(&self, kind: usize) -> bool {
        match terrain::OBJECTS[kind].group {
            Group::Tree | Group::Bush => self.no_trees,
            Group::Building => self.no_buildings,
            Group::Still => self.no_things,
        }
    }
}

/// Each kind of scattered object, in the order of `terrain`'s numbers.
const NAMES: [&str; KINDS] = [
    "pine",
    "broadleaf tree",
    "rock",
    "cottage",
    "birch",
    "bush",
    "great barn",
    "cart lodge",
    "brick house",
    "oak",
    "maple",
    "hay bale",
    "dry-stone wall",
    "cherry tree",
    "Japanese maple",
    "cedar",
    "black pine",
    "Japanese farmhouse",
    "shrine gate",
    "stone lantern",
    "pagoda",
    "tea row",
    "bell tree",
    "clock tree",
    "plate tree",
    "curl",
    "glowing reeds",
    "crystal",
    "monolith",
    "larch",
    "chalet",
    "hay hut",
    "log house",
    "cow grazing",
    "cow watching",
    "stone house",
    "painted house",
    "bamboo",
    "umbrella pine",
    "cypress",
    "olive tree",
    "palm",
    "oleander",
    "parapet",
    "parasol",
    "tall villa",
    "wide villa",
    "small villa",
    "oast house",
    "street lamp",
    "pavement",
    "orange tree",
    "sea bench",
    "scooter",
    "market stall",
    "linden",
    "willow",
    "rushes",
    "lake birch",
    "lake maple",
    "lake oak",
    "lake broadleaf tree",
    "lake farmhouse",
    "lake town house",
    "lake barn",
    "lake shed",
    "poplar",
    "hedge",
    "sheep",
    "cow",
    "windmill",
    "old poplar",
    "inn",
];

/// What a great thing (`wonders.rs`) is called.
fn wonder(number: usize) -> &'static str {
    use wonders::*;
    match number {
        ISLE..SPIRE => "floating island",
        SPIRE..GATE => "spire",
        GATE | GREAT => "ring over the road",
        ARCH..SHARDS => "stone arch",
        SHARDS | LAND_SHARDS => "crystals",
        LILY | LILY_FAR => "lake lily",
        WILLOW..LAND_SHARDS => "willow of light",
        FILM => "ring's film",
        FALL => "falling water",
        JELLY => "jelly",
        GREAT_TORII => "gate in the lake",
        ROAD_GATE => "road gate",
        LANE_GATE | LANE_GATE_FAR | LANE_HEAD => "lane of gates",
        LANE_LAMPS => "lane lamps",
        FESTOON => "lantern string",
        PINE_ISLE | PINE_ISLE_FAR => "pine island",
        BOAT => "boat",
        LANTERNS => "lanterns afloat",
        CASTLE => "castle",
        CASTLE_ISLE | CASTLE_ISLE_FAR => "castle island",
        WOOD_ISLE | WOOD_ISLE_FAR => "wooded island",
        BOATHOUSE => "boathouse",
        LAKE_JETTY | JETTY => "jetty",
        ROWBOAT => "rowing boat",
        SAILBOAT | SAILBOAT_FAR => "sailing boat",
        SWANS => "swans",
        LILIES => "water lilies",
        TIMBER_GATE => "timber gate",
        STREET_LAMPS => "street lamps",
        LIGHTHOUSE => "lighthouse",
        STACK..SEA_ARCH | STACK_FAR..SEA_ARCH_FAR => "sea stack",
        SEA_ARCH | SEA_ARCH_FAR => "sea arch",
        FISHER..SAIL => "fishing boat",
        SAIL..BEAMS => "sailing boat",
        _ => "great thing",
    }
}

/// How far along the ray from the camera (`fwd`) something `r` across
/// stands, `rel` from the camera, if the ray meets it.
fn met(rel: [f64; 3], fwd: [f64; 3], r: f64) -> Option<f64> {
    let along: f64 = (0..3).map(|i| rel[i] * fwd[i]).sum();
    let off: f64 = (0..3).map(|i| (rel[i] - along * fwd[i]).powi(2)).sum();
    (along > -r && off < r * r).then_some(along.max(0.0))
}

impl GpuWorld {
    /// What stands in the middle of the view from `eye` (east, up, north),
    /// looking `yaw` clockwise from north and `tilt` up: each thing's name
    /// and how far off it is (metres), nearest first.
    pub fn looked_at(&self, eye: [f64; 3], yaw: f64, tilt: f64) -> Vec<(f64, &'static str)> {
        let fwd = [yaw.sin() * tilt.cos(), tilt.sin(), yaw.cos() * tilt.cos()];
        let mut out = Vec::new();
        if let Some(land) = &self.land {
            for (kind, list) in land.instances.iter().enumerate() {
                if self.debug.hides(kind) {
                    continue;
                }
                for i in list.as_chunks::<INSTANCE_STRIDE>().0 {
                    // Instances lie from the window's middle, z to the south.
                    let (high, r) = match terrain::OBJECTS[kind].reach {
                        Reach::Height => (i[5] as f64 / 2.0, i[5] as f64 * 0.4),
                        Reach::Scaled(r) => (r as f64 * 0.3, (r * i[4]) as f64 * 0.8),
                        Reach::Fixed(r) => (0.6, r as f64),
                    };
                    let rel = [
                        i[0] as f64 + land.ox - eye[0],
                        i[1] as f64 + high - eye[1],
                        land.oz - i[2] as f64 - eye[2],
                    ];
                    if let Some(d) = met(rel, fwd, r.max(0.5)) {
                        out.push((d, NAMES[kind]));
                    }
                }
            }
        }
        if !self.debug.no_things {
            for w in self.wonders.iter() {
                let rel = [0, 1, 2].map(|i| w.at[i] - eye[i]);
                if let Some(d) = met(rel, fwd, w.reach as f64) {
                    out.push((d, wonder(w.model)));
                }
            }
        }
        out.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}

/// Steps of `DeepDepth` to one step looked for. Two surfaces in one place come
/// out a few steps apart, from the rounding of their corners' places, and
/// that is what flickers with it: 32 steps, the usual four, are 0.2 mm at
/// 100 m.
const DEEP_LOOK: f32 = 8.0;

/// Where the overlaps are counted: a picture of them, as large as the
/// scene, with a depth buffer of its own and a count for every pixel.
pub(super) struct Finder {
    seen: Target,
    size: (i32, i32),
    made: Made,
}

/// Marks the overlaps (`u_over` 0), then lays them over the scene, darkened
/// so that they stand out, each a little larger than it is.
pub(super) const OVERLAP_FS: &str = r#"
in vec2 v_uv;
uniform sampler2D u_seen;
uniform float u_over;
out vec4 frag;
void main() {
    if (u_over < 0.5) {
        frag = vec4(1.0);
        return;
    }
    vec2 px = 1.0 / vec2(textureSize(u_seen, 0));
    float hit = 0.0;
    for (int i = -1; i <= 1; i++)
        for (int j = -1; j <= 1; j++)
            hit += texture(u_seen, v_uv + vec2(i, j) * px).r;
    // (A pixel or two on its own is only where two faces meet at a corner.)
    frag = hit > 2.5 ? vec4(4.0, 0.0, 2.6, 1.0) : vec4(0.0, 0.0, 0.0, 0.6);
}
"#;

impl GlState {
    unsafe fn finder(&mut self, gl: &glow::Context, w: i32, h: i32) -> Result<(), String> {
        if self.finder.as_ref().is_some_and(|f| f.size == (w, h)) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = self.finder.take() {
                old.made.delete(gl);
            }
            let seen = Self::target(gl, w, h, Colour::Bytes)?;
            let depth = gl.create_renderbuffer()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
            let format = if self.deep_depth.is_some() {
                glow::DEPTH32F_STENCIL8
            } else {
                glow::DEPTH24_STENCIL8
            };
            gl.renderbuffer_storage(glow::RENDERBUFFER, format, w, h);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(seen.fbo));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_STENCIL_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(depth),
            );
            let made = Made {
                fbos: vec![seen.fbo],
                textures: vec![seen.tex],
                renderbuffers: vec![depth],
            };
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                made.delete(gl);
                return Err("no room to count overlaps".into());
            }
            self.finder = Some(Finder {
                seen,
                size: (w, h),
                made,
            });
        }
        Ok(())
    }

    /// Colour where solid surfaces lie almost on top of each other. All of
    /// them are drawn for their depths alone, then again pulled `overlaps`
    /// depth steps towards the camera: what then still lies behind the
    /// nearest is well behind it, and a pixel that two get through to has
    /// two surfaces too close to tell apart. (Not trees, bushes, grass and
    /// riders, whose leaves and limbs cross everywhere.)
    pub(super) unsafe fn show_overlaps(&mut self, gl: &glow::Context, f: &FrameData) {
        let Some((w, h, scene)) = self.targets.as_ref().map(|t| (t.w, t.h, t.scene_fbo)) else {
            return;
        };
        unsafe {
            if self.finder(gl, w, h).is_err() {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(scene));
                return;
            }
            let (fbo, tex) = self
                .finder
                .as_ref()
                .map(|k| (k.seen.fbo, k.seen.tex))
                .unwrap();
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.viewport(0, 0, w, h);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            // (Its order and far end are the scene's, as they are now.)
            gl.depth_mask(true);
            gl.stencil_mask(0xff);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear_stencil(0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT | glow::STENCIL_BUFFER_BIT);
            gl.color_mask(false, false, false, false);
            self.solids(gl, f, 0.0);
            gl.depth_mask(false);
            gl.enable(glow::STENCIL_TEST);
            gl.stencil_func(glow::ALWAYS, 0, 0xff);
            gl.stencil_op(glow::KEEP, glow::KEEP, glow::INCR);
            self.solids(gl, f, f.debug.overlaps as f32);
            gl.color_mask(true, true, true, true);

            // Where two or more got through.
            gl.disable(glow::DEPTH_TEST);
            gl.stencil_func(glow::LEQUAL, 2, 0xff);
            gl.stencil_op(glow::KEEP, glow::KEEP, glow::KEEP);
            let p = self.programs.get_mut("overlap").unwrap();
            gl.use_program(Some(p.id));
            p.f1(gl, "u_over", 0.0);
            p.i1(gl, "u_seen", 0);
            gl.bind_vertex_array(self.sky_vao);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.disable(glow::STENCIL_TEST);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(scene));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            p.f1(gl, "u_over", 1.0);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
        }
    }

    /// Everything solid, as `paint_frame` draws it, pulled `pull` depth
    /// steps nearer.
    unsafe fn solids(&mut self, gl: &glow::Context, f: &FrameData, pull: f32) {
        unsafe {
            gl.enable(glow::POLYGON_OFFSET_FILL);
            // As the scene's `towards`.
            let deep = self.deep_depth.is_some();
            let towards = |slope: f32, steps: f32| {
                if deep {
                    gl.polygon_offset(slope, steps * super::DEEP_STEPS + pull * DEEP_LOOK);
                } else {
                    gl.polygon_offset(-slope, -steps - pull);
                }
            };
            towards(0.0, 0.0);
            self.common(gl, "object", f);
            let p = self.programs.get_mut("object").unwrap();
            p.f1(gl, "u_obj_time", f.time);
            p.f1(gl, "u_wind", 0.0);
            self.draw_instanced(gl, &STANDING);
            self.draw_instanced(gl, &far_objects(false));
            self.draw_instanced(gl, &[OBJ_POST, OBJ_REFLECTOR, OBJ_PLANK, OBJ_LOOSE]);
            let great = if f.world == World::Usual && f.sea {
                wonders::COASTAL..wonders::BEAMS
            } else {
                f.world.solid()
            };
            for k in great {
                if wonders::sways(k) {
                    continue;
                }
                if let Some(b) = &self.wonders[k] {
                    Self::draw_object(gl, b, b.instances);
                }
            }
            if !f.debug.no_land {
                if let Some((vao, count)) = self.terrain.as_ref().map(|t| (t.vao, t.count)) {
                    self.common(gl, "terrain", f);
                    gl.bind_vertex_array(Some(vao));
                    self.draw_terrain(gl, &f.vp, count, Some(f.cam));
                }
            }
            if let Some((vao, count)) = self
                .road
                .as_ref()
                .filter(|_| !f.debug.no_road)
                .map(|r| (r.vao, r.count))
            {
                // (The road is always pulled over the land it lies on.)
                towards(1.0, 4.0);
                self.common(gl, "road", f);
                gl.bind_vertex_array(Some(vao));
                gl.draw_arrays(glow::TRIANGLES, 0, count);
            }
            gl.disable(glow::POLYGON_OFFSET_FILL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Names go by number: a few along the list, and none missing or twice.
    #[test]
    fn every_kind_has_its_own_name() {
        assert_eq!(NAMES[terrain::PINE], "pine");
        assert_eq!(NAMES[terrain::TEA], "tea row");
        assert_eq!(NAMES[terrain::STONE_HOUSE], "stone house");
        assert_eq!(NAMES[terrain::VILLA_TALL], "tall villa");
        assert_eq!(NAMES[terrain::LINDEN], "linden");
        assert_eq!(NAMES[terrain::POPLAR], "poplar");
        assert_eq!(NAMES[terrain::INN], "inn");
        let mut seen = std::collections::HashSet::new();
        assert!(NAMES.iter().all(|n| seen.insert(n)));
    }

    #[test]
    fn only_what_the_view_meets_is_looked_at() {
        let north = [0.0, 0.0, 1.0];
        assert_eq!(met([1.0, 0.0, 30.0], north, 2.0), Some(30.0));
        assert_eq!(met([5.0, 0.0, 30.0], north, 2.0), None);
        assert_eq!(met([0.0, 0.0, -30.0], north, 2.0), None);
    }
}
