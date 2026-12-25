//! Japan's own light and colour: the parts of the shared shaders
//! (`shaders.rs`) that are its own (`#ifdef JAPAN` there) use the pieces
//! here. Its programs are built the first time it is ridden, and change
//! places with the shared ones while it is (`enter_world`).

/// Goes before a shared shader to turn on its Japanese parts.
pub const JAPAN: &str = "#define JAPAN\n";
/// The same for the Lakeside scenery, which has its own colours and no
/// volcano.
pub const LAKESIDE: &str = "#define JAPAN\n#define LAKESIDE\n";

/// The flower beds beside the road, the same for the ground they colour
/// (`TERRAIN_FS`) and the grass that grows there (`GRASS_TUFT_VS`), after
/// `NOISE`: moss phlox in winding bands of pinks and white, and rape in
/// yellow strips along the verge. `w` is the place in the world, `dist`
/// its distance from the road. The colour, and how much of it there is;
/// `tall` is 1 for rape, whose stems stand over the grass.
pub const FLOWER_BEDS: &str = r#"
// Where the beds lie and how their bands run: from the ground map, or
// worked out where there is none.
float bed_noise(vec2 w) {
    vec2 rel = w - u_origin;
    if (max(abs(rel.x), abs(rel.y)) < u_ground_half) {
        return textureLod(u_ground, w / GROUND_MAP_WORLD, 0.0).a;
    }
    return 0.75 * vnoise_hash(w * 0.0125 + 31.7) + 0.25 * vnoise_hash(w * 0.06 + 3.1);
}
#ifdef LAKESIDE
// The wild flowers of the lake's meadows at `w`, in loose drifts: the
// colour of a plant there (`own`, 0 to 1, picks among its neighbours'
// kinds: scabious, yarrow, hawkbit, heather), and the share of the grass
// that is flowers.
vec4 wild_flowers(vec2 w, float own) {
    float drift = smoothstep(0.45, 0.8, vnoise_hash(w * 0.05 + 17.0));
    float kind = vnoise_hash(w * 0.08 + 53.0) + 0.3 * (own - 0.5);
    vec3 c = mix(vec3(0.27, 0.21, 0.42), vec3(0.56, 0.53, 0.45), smoothstep(0.34, 0.38, kind));
    c = mix(c, vec3(0.6, 0.4, 0.05), smoothstep(0.48, 0.52, kind));
    c = mix(c, vec3(0.4, 0.15, 0.27), smoothstep(0.62, 0.66, kind));
    return vec4(c, 0.02 + 0.2 * drift);
}
#endif
// How fit for flowers the land is: dry, well above the lake (`above`, in
// metres) and not steep (`up`, the upward part of its slope).
float flower_land(float above, float up) {
    return smoothstep(2.2, 3.4, above) * smoothstep(0.93, 0.97, up);
}
// The flowers growing at `w`, `dist` from the road, on land so `fit`: their
// colour and how many. `tall` is 1 for rape, 0 for moss phlox.
vec4 flower_bed(vec2 w, float dist, float fit, out float tall) {
    tall = 0.0;
#ifdef LAKESIDE
    // No beds by the lake: its flowers grow singly in the grass.
    return vec4(0.0);
#else
    if (dist < 5.4 || dist > 31.0 || fit < 0.05) return vec4(0.0);
    // (Each noise only where those before leave room for flowers.)
    float strip = dist < 12.0 ? smoothstep(0.6, 0.66, vnoise_hash(w * 0.0062 + 12.3)) : 0.0;
    if (strip > 0.0) {
        strip *= fit * smoothstep(6.0, 7.6, dist + 1.4 * vnoise_hash(w * 0.4 + 5.0))
            * smoothstep(12.0, 10.0, dist + 2.2 * vnoise_hash(w * 0.3));
    }
    if (strip > 0.5) {
        tall = 1.0;
        return vec4(0.64, 0.45, 0.025, strip);
    }
    if (dist < 7.0) return vec4(0.0);
    float beds = bed_noise(w);
    if (beds < 0.565) return vec4(0.0);
    float edge = vnoise_hash(w * 0.7 + 21.0);
    float here = fit * smoothstep(0.565, 0.6, beds - 0.02 * edge)
        * smoothstep(7.4, 9.6, dist + edge)
        * smoothstep(30.5, 25.0, dist + 3.0 * edge);
    if (here <= 0.0) return vec4(0.0);
    // Planted in wide patches of one kind, which grow into each other at
    // their edges.
    vec2 q = w + 3.0 * edge;
    float a = vnoise_hash(q * 0.055 + 17.0);
    float b = vnoise_hash(q * 0.055 + 53.0);
    float mixed = 0.09 * (vnoise_hash(w * 2.9) - 0.5);
    vec3 c = a + mixed > 0.5
        ? (b - mixed > 0.47 ? vec3(0.44, 0.13, 0.22) : vec3(0.55, 0.3, 0.36))
        : (b + mixed > 0.55 ? vec3(0.58, 0.54, 0.51) : vec3(0.37, 0.28, 0.44));
    return vec4(c, here);
#endif
}
"#;

/// The volcano's cone, for the distant land and the mountains beyond it
/// (after `NOISE`), and the light that falls through the cherries.
pub const VOLCANO: &str = r#"
uniform vec3 u_volcano;  // its summit's place (east, north), and its foot's height
#ifdef LAKESIDE
// None by the lake.
vec4 volcano_cone(vec2 w, float y, inout vec3 n) { return vec4(0.0); }
#else
// Its colour at `w`, `y` high, and how much of it this is: forest at its
// foot, then dark bare rock, then snow reaching down in long streaks between
// the ribs, none of them ending at one height. Turns `n` with the ribs.
vec4 volcano_cone(vec2 w, float y, inout vec3 n) {
    vec2 from = w - u_volcano.xy;
    float r = length(from);
    float up = y - u_volcano.z;
    float on = smoothstep(7600.0, 6000.0, r) * smoothstep(140.0, 420.0, up);
    if (on <= 0.0) return vec4(0.0);
    float a = atan(from.y, from.x);
    // Ribs finer than a pixel (where a flank turns away) fade to their
    // average.
    float wide = min(fwidth(a), 1.0);
    vec3 f = smoothstep(vec3(0.9), vec3(0.3), wide * vec3(14.0, 37.0, 90.0));
    float streak = 0.5 * mix(0.5, vnoise(vec2(a * 14.0 + 40.0, r * 0.0006)), f.x)
        + 0.3 * mix(0.5, vnoise(vec2(a * 37.0 + 90.0, r * 0.0011)), f.y)
        + 0.2 * mix(0.5, vnoise(vec2(a * 90.0 + 200.0, r * 0.002)), f.z);
    vec3 wood = vec3(0.034, 0.062, 0.034) * (0.75 + 0.5 * streak);
    vec3 bare = mix(vec3(0.06, 0.07, 0.1), vec3(0.12, 0.12, 0.15), streak);
    vec3 c = mix(wood, bare, smoothstep(520.0, 1050.0, up + 500.0 * (streak - 0.5)));
    c = mix(c, vec3(0.88, 0.91, 0.97) * (0.9 + 0.16 * streak),
            smoothstep(1180.0, 1330.0, up + 1100.0 * (streak - 0.5)));
    n = normalize(n + vec3(-from.y, 0.0, -from.x) / max(r, 1.0) * (streak - 0.5) * 0.7 * f.x);
    return vec4(c, on);
}
#endif
"#;

/// Sun through the cherries' crowns in flecks, drifting as they stir.
pub const DAPPLE: &str = r#"
float dapple(vec2 w) {
    vec2 q = w + 0.05 * vec2(sin(u_time * 0.4 + w.y * 0.1), cos(u_time * 0.31 + w.x * 0.1));
    float v = 0.55 * vnoise(q * 0.85 + 3.0) + 0.45 * vnoise(q * 2.4 + 11.0);
#ifdef LAKESIDE
    // (Thinning crowns, set further apart.)
    return smoothstep(0.42, 0.64, v) * 0.9;
#else
    return smoothstep(0.52, 0.7, v) * 0.85;
#endif
}
"#;

/// Japan's leaves and blossom (after `LIGHT`), for the trees' meshes and
/// their cards.
pub const JAPAN_LEAVES: &str = r#"
// Sunlight on a spray, itself ragged and never still: four taps near by,
// one from further off, and no close-up map.
float leaf_shadow(vec3 p, vec3 n) {
    if (u_sm.x <= 0.0) return 1.0;
    float k = 1.0 + 2.0 * (1.0 - clamp(dot(n, u_sun), 0.0, 1.0));
    vec4 c = u_lvp0 * vec4(p + n * u_sm.y * k, 1.0);
    float vis;
    if (max(abs(c.x), abs(c.y)) < 0.98) {
        vec3 s = c.xyz * 0.5 + 0.5;
        s.z = clamp(s.z, 0.0, 1.0) - 0.00002;
        float r = 1.9 * u_sm.w;
        vis = 0.25 * (texture(u_sm0, vec3(s.xy + vec2(-0.7, -0.3) * r, s.z))
            + texture(u_sm0, vec3(s.xy + vec2(0.7, 0.3) * r, s.z))
            + texture(u_sm0, vec3(s.xy + vec2(-0.3, 0.7) * r, s.z))
            + texture(u_sm0, vec3(s.xy + vec2(0.3, -0.7) * r, s.z)));
    } else {
        c = u_lvp1 * vec4(p + n * u_sm.z * k, 1.0);
        float e = max(abs(c.x), abs(c.y));
        if (e >= 1.0) return 1.0;
        vec3 s = c.xyz * 0.5 + 0.5;
        vis = mix(texture(u_sm1, vec3(s.xy, clamp(s.z, 0.0, 1.0) - 0.00003)), 1.0, smoothstep(0.85, 1.0, e));
    }
    return mix(1.0, vis, u_sm.x);
}
// How much of a leaf's colour is blossom: pink, paler than it is green.
float blossom(vec3 c) {
    return smoothstep(0.08, 0.16, (min(c.r, c.b) - c.g) / max(c.r, 1.0e-4)) * step(0.05, c.g);
}
#ifdef SPRAY_TILE
// Sprays of leaf or blossom, finer than the mesh, read from a picture of
// them made once (`spray_values`, `SPRAY_TILE` metres across): how light each
// is, and which way it faces.
uniform sampler2D u_spray;
vec4 spray_at(vec2 uv) {
    vec4 t = texture(u_spray, uv);
    return vec4(t.r, (t.gba - 0.5) * vec3(1.1, 0.8, 1.1));
}
// The same on a clump, by where it is; `gn` is the way the triangle faces.
vec4 sprays(vec3 p, vec3 gn) {
    vec2 w = world_xz(p);
    vec3 a = abs(gn);
    vec2 uv = a.y > a.x && a.y > a.z ? w : (a.x > a.z ? vec2(w.y, p.y) : vec2(w.x, p.y));
    return spray_at(uv / SPRAY_TILE);
}
#endif
// Blossom lets the light through: bright on the sunny side, glowing pink
// against the sun, never dark in the shade; and after dark the lanterns
// under the trees light it from below, up to a few metres.
vec3 blossom_light(vec3 col, vec3 n, vec3 view, float vis, vec3 lamp) {
    float wrap = max((dot(n, u_sun) + 0.7) / 1.7, 0.0);
    float through = mix(vis, 1.0, 0.62);
    vec3 amb = mix(ambient(n), ambient(vec3(0.0, 1.0, 0.0)), 0.7) * 1.8;
    // (Light bounced from blossom to blossom, not the sky's blue.)
    amb = mix(amb, vec3(dot(amb, vec3(0.3, 0.45, 0.25))) * vec3(1.2, 1.02, 0.96), 0.88);
    vec3 lit = col * (u_sun_col * wrap * through * 1.35 + amb);
    float back = pow(max(dot(view, -u_sun), 0.0), 3.0);
    lit += col * vec3(1.15, 0.9, 1.0) * u_sun_col * vis * back * 0.8;
    lit += col * vec3(1.0, 0.56, 0.34) * u_night * 0.13 * (1.15 - 0.85 * n.y);
    return lit + col * lamp;
}
#ifdef LEAF_OUT
// A spray's light, worked out at its corners: what its colour is multiplied
// by, and how much more sun it gets for each step it turns towards the sun.
out vec4 v_leaf;
// Its place in the picture of sprays: fixed to the card, so the wind moves
// the spray and never the shape it is cut to. Each card (told by its colour)
// and each tree (`tree`) has a piece of its own.
out vec2 v_spray;
vec2 spray_place(float mat, vec3 col, float tree, float size) {
    vec2 at = vec2(hash12(col.rg * 977.0 + tree), hash12(col.gb * 1361.0 + tree));
    float corner = floor((mat - 5.55) * 10.0);
    if (corner < 0.0) return at;
    float a = 6.2832 * (corner / 5.0 + at.x);
    return at + vec2(cos(a), sin(a)) * 0.075 * size / SPRAY_TILE;
}
// How much sun reaches a corner, over a disc 1.3 m across that faces the sun:
// read at one point, a corner slipping in and out of a twig's shadow in the
// wind would switch the light of its whole side of the card. From a little
// nearer the sun, so that its own card is never what shades it.
#ifdef LAKESIDE
uniform float u_mirroring;  // 1 while the lake's mirror is drawn
#endif
float soft_shadow(vec3 p, vec3 n) {
    if (u_sm.x <= 0.0) return 1.0;
    float k = 1.0 + 2.0 * (1.0 - clamp(dot(n, u_sun), 0.0, 1.0));
    p += u_sun * 0.35;
    vec3 side = normalize(cross(u_sun, vec3(0.31, 0.2, 0.93)));
    vec3 up = cross(side, u_sun);
    vec3 a = (u_lvp0 * vec4(p + n * u_sm.y * k, 1.0)).xyz;
    vec3 b = (u_lvp1 * vec4(p + n * u_sm.z * k, 1.0)).xyz;
    // From the near shadow map to the far one, and from that to none.
    float far = smoothstep(0.75, 0.93, max(abs(a.x), abs(a.y)));
    float out_ = smoothstep(0.8, 0.97, max(abs(b.x), abs(b.y)));
    if (far >= 1.0 && out_ >= 1.0) return 1.0;
    float near_sum = 0.0;
    float far_sum = 0.0;
#ifdef LAKESIDE
    // Fewer looks where they can't be told apart: in the coarse far map, and
    // in the lake's mirror.
    int looks = far >= 1.0 || u_mirroring > 0.5 ? 4 : 12;
#else
    const int looks = 12;
#endif
    for (int i = 0; i < looks; i++) {
        float t = float(i) * 2.39996;
        float r = 0.65 * sqrt((float(i) + 0.5) / float(looks));
        vec4 o = vec4((side * cos(t) + up * sin(t)) * r, 0.0);
        if (far < 1.0) {
            vec3 q = (a + (u_lvp0 * o).xyz) * 0.5 + 0.5;
            near_sum += textureLod(u_sm0, vec3(q.xy, clamp(q.z, 0.0, 1.0) - 0.00002), 0.0);
        }
        if (far > 0.0) {
            vec3 q = (b + (u_lvp1 * o).xyz) * 0.5 + 0.5;
            far_sum += textureLod(u_sm1, vec3(q.xy, clamp(q.z, 0.0, 1.0) - 0.00003), 0.0);
        }
    }
    float vis = mix(near_sum, mix(far_sum, float(looks), out_), far) / float(looks);
    return mix(1.0, vis, u_sm.x);
}
void leaf_out(vec3 p, vec3 n, vec3 col) {
    vec3 view = normalize(u_cam - p);
    vec3 lamp = lamp_light(p, n);
    float vis = soft_shadow(p, n) * cloud_shadow(p);
    float bloom = blossom(col);
    vec3 one = vec3(1.0);
    v_leaf.rgb = mix(foliage(one, n, view, vis, ambient(n), lamp),
                     blossom_light(one, n, view, vis, lamp), bloom);
    v_leaf.a = mix(vis, mix(vis, 1.0, 0.62) * 0.79, bloom);
}
#endif
"#;

/// What drifts in the air: petals by day (thick under the cherries, a few
/// elsewhere), and fireflies low over the meadows after dark. Drawn from
/// the rain's seeds.
pub const PETAL_VS: &str = r#"
in vec2 a_corner;
in vec4 i_seed;
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec3 u_right;
uniform float u_petals;  // how thick they fall here, 0 to 1
uniform float u_dark;    // 1: fireflies
uniform float u_foot;    // how high the road is
out vec2 v_q;
out vec3 v_at;
out float v_fade;
out float v_kind;
void main() {
    float r = i_seed.w;
    float t = u_time;
    vec3 box = u_dark > 0.5 ? vec3(64.0, 5.0, 64.0) : vec3(34.0, 11.0, 34.0);
    vec3 drift;
    if (u_dark > 0.5) {
        drift = vec3(sin(t * (0.3 + 0.3 * r) + r * 60.0), 0.35 * sin(t * (0.5 + r) + r * 31.0),
                     cos(t * (0.26 + 0.3 * r) + r * 17.0)) * 1.6;
    } else {
        drift = vec3(1.3 + 0.5 * r, -(0.55 + 0.5 * fract(r * 5.3)), 0.5 - 0.4 * r) * t;
        drift += vec3(sin(t * (0.9 + r) + r * 60.0), 0.25 * sin(t * (1.7 + r) + r * 31.0),
                      cos(t * (0.8 + r) + r * 17.0)) * 0.45;
    }
    // Pinned to the world, so riding past them they stay where they float.
    vec3 mid = vec3(u_cam.x, u_foot + box.y * 0.5, u_cam.z);
    vec3 here = vec3(mid.x + mod(u_origin.x, box.x), 0.0, mid.z - mod(u_origin.y, box.z));
    vec3 rel = mod(i_seed.xyz * box + drift - here, box) - box * 0.5;
    vec3 p = mid + rel;
    float dist = length(p - u_cam);
    v_kind = fract(r * 13.7);
    float spin = t * (2.0 + 3.0 * r) + r * 90.0;
    float shown = fract(r * 77.7) < u_petals ? 1.0 : 0.0;
    vec2 q = vec2(a_corner.x, a_corner.y * 2.0 - 1.0);
    float size;
    if (u_dark > 0.5) {
        size = 0.045 * (1.0 + dist * 0.03);
        v_fade = smoothstep(31.0, 22.0, dist) * smoothstep(2.0, 5.0, dist)
            * smoothstep(0.1, 0.9, sin(t * (0.7 + 0.8 * r) + r * 80.0));
        p += (u_right * q.x + vec3(0.0, 1.0, 0.0) * q.y) * size * shown;
    } else {
        // A petal turning over and over as it falls.
        size = 0.017 + 0.011 * fract(r * 7.3);
#ifdef LAKESIDE
        size *= 1.5;
#endif
        size *= 1.0 + dist * 0.03;
        float c = cos(spin), s = sin(spin);
        vec2 e = vec2(c * q.x - s * q.y, s * q.x + c * q.y) * vec2(1.0, 0.3 + 0.45 * abs(cos(spin * 0.7)));
        p += (u_right * e.x + vec3(0.0, 1.0, 0.0) * e.y) * size * shown;
        v_fade = smoothstep(17.0, 13.0, dist) * smoothstep(2.0, 3.6, dist);
    }
    v_q = q;
    v_at = p;
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

pub const PETAL_FS: &str = r#"
uniform float u_dark;
in vec2 v_q;
in vec3 v_at;
in float v_fade;
in float v_kind;
out vec4 frag;
void main() {
    float d = dot(v_q, v_q);
    vec3 c;
    float a;
    if (u_dark > 0.5) {
        a = max(exp(-d * 4.0) - 0.02, 0.0) * v_fade;
        c = mix(vec3(0.5, 1.0, 0.12), vec3(0.95, 1.0, 0.25), v_kind) * 1.7;
    } else {
        a = smoothstep(1.0, 0.7, d) * v_fade;
        vec3 view = normalize(u_cam - v_at);
        float back = pow(max(dot(view, -u_sun), 0.0), 3.0);
#ifdef LAKESIDE
        vec3 col = mix(vec3(0.62, 0.36, 0.04), vec3(0.6, 0.2, 0.03), v_kind * v_kind);
#else
        vec3 col = mix(vec3(0.88, 0.46, 0.6), vec3(0.92, 0.7, 0.78), v_kind);
#endif
        c = col * (u_sun_col * (0.7 + 0.6 * back) + ambient(vec3(0.0, 1.0, 0.0)));
        c += col * vec3(1.0, 0.6, 0.38) * u_night * 0.1;
    }
    if (a <= 0.01) discard;
    if (u_encode > 0.5) c = tonemap(c);
    frag = vec4(c, a);
}
"#;
