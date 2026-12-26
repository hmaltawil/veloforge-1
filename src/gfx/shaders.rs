//! GLSL sources, written for both GLSL 3.30 core and GLSL ES 3.00 (a
//! version header is prepended at compile time).
//!
//! The scene is lit in linear colour and written to a floating point
//! target; exposure, tonemapping and grading happen once in `COMPOSITE_FS`.
//! Where float targets are missing the scene shaders encode for the screen
//! themselves (`u_encode`).

/// Noise and ground colours, shared by vertex and fragment shaders.
pub const NOISE: &str = r#"
uniform vec2 u_origin;
uniform float u_time;
uniform vec3 u_grass0;
uniform vec3 u_grass1;
uniform vec3 u_grass2;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
// Smooth value noise, hashed exactly at the four corners.
float vnoise_hash(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), u.x),
               mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), u.x), u.y);
}
#ifdef NOISE_TEX
// The same noise, read from a texture of random values made once
// (`noise_texture`): one filtered read, the hardware blending the four
// corners, instead of hashing them, for every pixel of the ground. The
// blend is only so precise, so where an exact value is traced (the road's
// cracks) `vnoise_hash` is used instead.
uniform sampler2D u_noise;
float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    vec2 u = f * f * (3.0 - 2.0 * f);
    return textureLod(u_noise, (mod(i, NOISE_SIZE) + u + 0.5) / NOISE_SIZE, 0.0).r;
}
#else
float vnoise(vec2 p) { return vnoise_hash(p); }
#endif
float fbm(vec2 p) {
    float s = 0.0;
    float a = 0.5;
    for (int i = 0; i < 5; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s / 0.96875;
}
// `fbm(p)` where it comes out above `lo`, else 0 or something else at or
// below `lo`: summed octave by octave, it stops once the octaves still to
// come can no longer lift it over `lo`. For a smoothstep starting at `lo`,
// which gives the same answer either way, for less work.
float fbm_over(vec2 p, float lo) {
    float s = 0.0;
    float a = 0.5;
    float left = 0.96875;   // the weight of the octaves still to come
    for (int i = 0; i < 5; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        left -= a;
        a *= 0.5;
        if ((s + left) / 0.96875 < lo - 0.001) return 0.0;
    }
    return s / 0.96875;
}
float fbm3(vec2 p) {
    float s = 0.0;
    float a = 0.5;
    for (int i = 0; i < 3; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s / 0.875;
}
float fbm_hash(vec2 p) {
    float s = 0.0;
    float a = 0.5;
    for (int i = 0; i < 5; i++) {
        s += a * vnoise_hash(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s / 0.96875;
}
float fbm3_hash(vec2 p) {
    float s = 0.0;
    float a = 0.5;
    for (int i = 0; i < 3; i++) {
        s += a * vnoise_hash(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s / 0.875;
}
// World (east, north) coordinates of a render-space point.
vec2 world_xz(vec3 p) { return vec2(p.x + u_origin.x, -p.z + u_origin.y); }

// Worn flagstones with weeds in the joints, from three sizes of noise.
vec3 flagstones(vec2 w, float big, float mid, float fine, float dcam) {
    vec2 q = mat2(0.86, 0.5, -0.5, 0.86) * w / vec2(0.95, 0.62);
    q.x += 0.5 * mod(floor(q.y), 2.0) + 0.22 * hash12(vec2(floor(q.y), 4.0));
    vec2 e = (0.5 - abs(fract(q) - 0.5)) * vec2(0.95, 0.62);
    float close = 1.0 - smoothstep(25.0, 90.0, dcam);
    float joint = (1.0 - smoothstep(0.02, 0.06, min(e.x, e.y) + 0.03 * (fine - 0.5))) * close;
    vec3 flag = mix(vec3(0.47, 0.4, 0.3), vec3(0.36, 0.31, 0.25), big);
    flag *= (0.72 + 0.4 * mid + 0.16 * fine) * (1.0 + 0.34 * (hash12(floor(q)) - 0.5) * close);
    return mix(flag, vec3(0.13, 0.13, 0.06), joint * 0.75);
}

// Meadow colour from the large-scale noise `n1`: lush, pale and dry patches.
vec3 grass_albedo(float n1) {
    vec3 g = mix(u_grass0, u_grass1, n1);
    return mix(g, u_grass2, smoothstep(0.62, 0.85, n1) * 0.55);
}
"#;

/// The farmland and hills scenery's patchwork of fields (after `NOISE`),
/// for the ground and for the crops that stand on it; worked out the same
/// way in `terrain/farmland.rs`.
pub const FARM: &str = r#"
const int WHEAT = 1;
const int BARLEY = 2;
const int RAPESEED = 3;
const int LAVENDER = 4;
const int GREEN_CROP = 5;
const int PASTURE = 6;
const int HAY = 7;
const int STUBBLE = 8;
// What grows at `w`; how far the field's nearest edge is, and where `w` is
// across its rows (metres).
int farm_field(vec2 w, out float edge, out float across) {
    w += vec2(11.0 * sin(w.y * 0.0131) + 6.0 * sin(w.y * 0.031),
              11.0 * sin(w.x * 0.0117) + 5.0 * sin(w.x * 0.029));
    vec2 q = vec2(0.94 * w.x - 0.34 * w.y, 0.34 * w.x + 0.94 * w.y);
    across = q.y;
    q /= vec2(170.0, 115.0);
    float row = floor(q.y);
    q.x += fract(0.618 * row);
    vec2 cell = vec2(floor(q.x), row);
    vec2 f = q - cell;
    edge = min(min(f.x, 1.0 - f.x) * 170.0, min(f.y, 1.0 - f.y) * 115.0);
    float id = hash12(cell + 3.7);
    return id < 0.24 ? WHEAT : id < 0.34 ? BARLEY : id < 0.47 ? RAPESEED : id < 0.55 ? LAVENDER
         : id < 0.63 ? GREEN_CROP : id < 0.82 ? PASTURE : id < 0.91 ? HAY : STUBBLE;
}
// The colour of a crop's heads, seen as a field.
vec3 crop_heads(int crop) {
    return crop == WHEAT ? vec3(0.5, 0.335, 0.085) : crop == BARLEY ? vec3(0.5, 0.43, 0.17)
         : crop == RAPESEED ? vec3(0.62, 0.52, 0.02) : crop == LAVENDER ? vec3(0.2, 0.13, 0.42)
         : vec3(0.075, 0.175, 0.03);
}
// How thick the poppies stand here (0 to 1): in drifts, along the edges of
// the corn more than in it. `patches` is the ground's middle noise.
float poppies(float patches, float edge) {
    return smoothstep(0.56, 0.78, patches + 0.16 * smoothstep(26.0, 3.0, edge));
}
"#;

/// The ground's large-scale noise, worked out once per terrain window
/// (`GROUND_MAP_FS`) instead of for every pixel, every frame (after `NOISE`).
pub const GROUND_MAP: &str = r#"
uniform sampler2D u_ground;
uniform float u_ground_half;   // half the window's size, or 0 without a map
// The map is pinned to the world, a texel a metre, and wraps round: as the
// window moves, only the ground newly in it has to be worked out.
const float GROUND_MAP_WORLD = 2048.0;
// At a render-space point inside the window: the meadow noise `n1`, the
// coarse octaves of the ground's detail noise (as fbm3) and the patches
// of wild flowers. (Its alpha is the noise of Japan's flower beds, read in
// `FLOWER_BEDS`.)
bool ground_map(vec3 p, out vec3 g) {
    if (u_ground_half <= 0.0) return false;
    if (abs(p.x) > u_ground_half || abs(p.z) > u_ground_half) return false;
    g = texture(u_ground, world_xz(p) / GROUND_MAP_WORLD).rgb;
    return true;
}
// The high pastures' flowers grow in drifts, each mostly of one colour
// (buttercups, bellflowers, daisies, alpine roses): the colour of the
// drift at `w` (world), and how thickly it flowers (from the ground map's
// patches, `patches`).
vec4 flower_drift(vec2 w, float patches) {
    float k = vnoise(w * 0.017 + 40.0) + 0.35 * (vnoise(w * 0.09) - 0.5);
    vec3 c = mix(vec3(0.3, 0.17, 0.52), vec3(0.64, 0.62, 0.55), smoothstep(0.28, 0.4, k));
    c = mix(c, vec3(0.68, 0.46, 0.03), smoothstep(0.44, 0.56, k));
    c = mix(c, vec3(0.58, 0.13, 0.26), smoothstep(0.66, 0.78, k));
    return vec4(c, smoothstep(0.4, 0.66, patches));
}
// The finest two octaves of `fbm(q)`, which `ground_map` leaves out:
// fbm(q) = (fbm3(q) * 0.875 + fbm_fine(q)) / 0.96875.
float fbm_fine(vec2 q) {
    for (int i = 0; i < 3; i++) q = q * 2.03 + vec2(17.1, 9.2);
    return 0.0625 * vnoise(q) + 0.03125 * vnoise(q * 2.03 + vec2(17.1, 9.2));
}
"#;

/// Fills the ground map for the terrain window (see `GROUND_MAP`).
pub const GROUND_MAP_FS: &str = r#"
// The world corner (east, north, whole metres) of the 2048 m square the
// map holds: each texel works out the one place inside it that it stands for.
uniform vec2 u_map_min;
const float GROUND_MAP_WORLD = 2048.0;
out vec4 frag;
void main() {
    vec2 w = u_map_min + mod(gl_FragCoord.xy - u_map_min, GROUND_MAP_WORLD);
    frag = vec4(fbm(w * 0.012), fbm3(w * 0.11), fbm3(w * 0.021 + 9.0),
                0.75 * vnoise_hash(w * 0.0125 + 31.7) + 0.25 * vnoise_hash(w * 0.06 + 3.1));
}
"#;

/// How leaves are lit (after the sun's uniforms in `LIGHT`): light wraps
/// round the crown and glows through it.
pub const FOLIAGE: &str = r#"
vec3 foliage(vec3 col, vec3 n, vec3 view, float vis, vec3 amb, vec3 lamp) {
    float wrap = max((dot(n, u_sun) + 0.45) / 1.45, 0.0);
    vec3 lit = col * (u_sun_col * wrap * vis * 1.45 + amb);
    float back = pow(max(dot(view, -u_sun), 0.0), 3.0);
    lit += col * vec3(1.2, 1.35, 0.5) * u_sun_col * vis * back * 0.7;
    return lit + col * lamp;
}
"#;

/// Fragment helpers: sky, clouds, shadows, fog, lighting and output.
pub const LIGHT: &str = r#"
uniform vec3 u_cam;
uniform vec3 u_sun;
uniform vec3 u_sun_col;
uniform vec3 u_sky_top;
uniform vec3 u_sky_hor;
uniform vec3 u_sky_anti;
uniform float u_fog;
uniform float u_fog_falloff;
uniform float u_glow;
uniform float u_clouds;
uniform float u_night;
uniform float u_lamp;
uniform vec3 u_lamp_pos;
uniform vec3 u_lamp_dir;
uniform float u_encode;
uniform float u_exposure;
uniform float u_desat;
uniform sampler2DShadow u_sm0;
uniform sampler2DShadow u_sm1;
uniform mat4 u_lvp0;
uniform mat4 u_lvp1;
// The close-up map around your rider: on (0 or 1), texel size, 1 / its
// size in texels, and how much a soft edge widens per metre from what casts
// it (as a share of the map); and its depths, read as they are.
uniform sampler2DShadow u_sm2;
uniform sampler2D u_sm2_depth;
uniform mat4 u_lvp2;
uniform vec4 u_sm2c;
// Shadow strength, world size of a texel in each cascade, 1 / resolution.
uniform vec4 u_sm;

vec3 sky_color(vec3 d) {
    float up = clamp(d.y, 0.0, 1.0);
    vec3 c = mix(u_sky_hor, u_sky_top, pow(up, 0.5));
    // The zenith is deeper still.
    c = mix(c, u_sky_top * 0.6, smoothstep(0.35, 1.0, up) * 0.6);
    // Opposite a low sun the horizon turns to dusky pink and blue.
    vec2 hd = normalize(d.xz + vec2(1.0e-5));
    vec2 hs = normalize(u_sun.xz + vec2(1.0e-5));
    float away = 0.5 - 0.5 * dot(hd, hs);
    c = mix(c, u_sky_anti, away * away * exp(-up * 5.0) * 0.85);
    float s = max(dot(d, u_sun), 0.0);
    c += u_sun_col * u_glow * (0.06 * pow(s, 4.0) + 0.2 * pow(s, 28.0) + 0.45 * pow(s, 220.0));
    if (d.y < 0.0) c = mix(c, u_sky_hor * 0.8, clamp(-d.y * 4.0, 0.0, 1.0));
    return c;
}

// The colour of the haze seen in direction `d` (a unit vector): the sky
// low over the horizon that way.
vec3 haze_sky(vec3 d) {
    return sky_color(normalize(vec3(d.x, max(d.y, 0.0) * 0.25 + 0.015, d.z)));
}
// `haze_sky` worked out once a frame for every way round and up and down
// (`HAZE_MAP_FS`), read here instead of in every pixel of the haze; or
// worked out here when there is no map.
uniform sampler2D u_haze;
uniform float u_haze_on;
#ifdef HAZE_VERTEX
// Worked out at each corner of the triangle instead (`HAZE_VS`).
in vec3 v_haze;
#endif
vec3 haze_color(vec3 d) {
    if (u_haze_on > 0.0) {
        float x = abs(d.x) + abs(d.z) > 1.0e-6 ? d.x : 1.0e-6;
        vec2 uv = vec2(atan(d.z, x) * (0.5 / 3.14159265) + 0.5, d.y * 0.5 + 0.5);
        return texture(u_haze, uv).rgb;
    }
    return haze_sky(d);
}

// Cloud cover (0..1) at a world position on the cloud deck: the large
// noise `fbm(q * 0.0009)` with finer noise added, through a smoothstep.
// The large noise is summed octave by octave, as `fbm` does; the octaves
// still to come and the finer noise can move it only so far, so once it is
// sure to be clear sky (or solid cloud) the rest is skipped. The answer is
// the same, for less work over most of the sky.
float cloud_cover(vec2 q) {
    q += u_time * vec2(6.0, 2.0);
    float lo = 0.57 - u_clouds * 0.43;
    float hi = 0.8 - u_clouds * 0.33;
    vec2 p = q * 0.0009;
    float s = 0.0;
    float a = 0.5;
    float left = 0.96875;   // the weight of the octaves still to come
    for (int i = 0; i < 5; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        left -= a;
        a *= 0.5;
        // The finer noise adds at most 0.13 either way.
        if ((s + left) / 0.96875 + 0.131 < lo) return 0.0;
        if (s / 0.96875 - 0.131 > hi) return 1.0;
    }
    float v = s / 0.96875 + 0.26 * (fbm3(q * 0.0042 + 7.3) - 0.5);
    return smoothstep(lo, hi, v);
}
// How much sun gets through the cloud deck at `q` (from `cloud_q`).
float cloud_light(vec2 q) {
    float cov = smoothstep(0.57 - u_clouds * 0.43, 0.8 - u_clouds * 0.33, fbm(q * 0.0009));
    return 1.0 - cov * 0.72 * (1.0 - 0.6 * u_clouds);
}
// Where the line from `p` towards the sun meets the drifting cloud deck.
vec2 cloud_q(vec3 p) {
    float t = (u_cam.y + 1400.0 - p.y) / max(u_sun.y, 0.12);
    return world_xz(p + u_sun * t) + u_time * vec2(6.0, 2.0);
}
// `cloud_light` worked out once per frame for the deck above the view
// (`CLOUD_MAP_FS`): centre and half size, or a size of 0 when there is none.
uniform sampler2D u_cloud_map;
uniform vec3 u_cloud_box;
// How much sun reaches the ground at `p` through the drifting clouds.
float cloud_shadow(vec3 p) {
    vec2 q = cloud_q(p);
    if (u_cloud_box.z > 0.0) {
        vec2 uv = (q - u_cloud_box.xy) / (2.0 * u_cloud_box.z) + 0.5;
        if (uv == clamp(uv, 0.0, 1.0)) return texture(u_cloud_map, uv).r;
    }
    return cloud_light(q);
}

float sm_pcf(sampler2DShadow sm, vec3 c, float r) {
    float s = texture(sm, c);
    s += texture(sm, vec3(c.xy + vec2(-0.94, -0.4) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.94, 0.34) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(-0.3, 0.95) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.34, -0.9) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(-0.7, 0.55) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.7, -0.5) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.55, 0.8) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(-0.5, -0.8) * r, c.z));
    return s / 9.0;
}
// Five of the same nine taps, for far away where a shadow's soft edge is
// only a pixel or two wide.
float sm_pcf5(sampler2DShadow sm, vec3 c, float r) {
    float s = texture(sm, c);
    s += texture(sm, vec3(c.xy + vec2(-0.94, -0.4) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.94, 0.34) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(-0.3, 0.95) * r, c.z));
    s += texture(sm, vec3(c.xy + vec2(0.34, -0.9) * r, c.z));
    return s / 5.0;
}
float sm_far(vec3 p, vec3 n, float k) {
    vec4 c = u_lvp1 * vec4(p + n * u_sm.z * k, 1.0);
    float e = max(abs(c.x), abs(c.y));
    if (e >= 1.0) return 1.0;
    vec3 s = c.xyz * 0.5 + 0.5;
    vec3 at = vec3(s.xy, clamp(s.z, 0.0, 1.0) - 0.00003);
    float v = length(p - u_cam) > 110.0 ? sm_pcf5(u_sm1, at, 1.2 * u_sm.w)
                                        : sm_pcf(u_sm1, at, 1.2 * u_sm.w);
    return mix(v, 1.0, smoothstep(0.85, 1.0, e));
}
// Sunlight past your rider (1 away from it): the close-up map, fine
// enough that the bike's shadow reaches its tyres.
float sm_close(vec3 p, vec3 n) {
    if (u_sm2c.x <= 0.0) return 1.0;
    float k = 1.0 + 2.0 * (1.0 - clamp(dot(n, u_sun), 0.0, 1.0));
    vec4 c = u_lvp2 * vec4(p + n * u_sm2c.y * k, 1.0);
    if (max(abs(c.x), abs(c.y)) >= 1.0 || abs(c.z) >= 1.0) return 1.0;
    vec3 s = c.xyz * 0.5 + 0.5;
    // How far, along the rays, what casts the shadow is: the soft edge
    // widens with it, as the sun's does (sharp where the tyres touch, soft
    // round the shadow of the head).
    const vec2 SEARCH[8] = vec2[8](vec2(-0.94, -0.4), vec2(0.94, 0.34), vec2(-0.3, 0.95),
        vec2(0.34, -0.9), vec2(-0.7, 0.55), vec2(0.7, -0.5), vec2(0.55, 0.8), vec2(-0.5, -0.8));
    float reach = 0.05 * u_sm2c.w / 0.016;   // 5 cm, as a share of the map
    float sum = 0.0, found = 0.0;
    float d0 = texture(u_sm2_depth, s.xy).r;
    if (d0 < s.z - 0.00005) { sum += d0; found += 1.0; }
    for (int i = 0; i < 8; i++) {
        float d = texture(u_sm2_depth, s.xy + SEARCH[i] * reach).r;
        if (d < s.z - 0.00005) { sum += d; found += 1.0; }
    }
    if (found == 0.0) return 1.0;
    // Depths span the map's 80 m along the rays (`CLOSE_DEPTH` each way).
    float metres = (s.z - sum / found) * 80.0;
    float r = max(metres * u_sm2c.w, 1.5 * u_sm2c.z);
    return sm_pcf(u_sm2, vec3(s.xy, s.z - 0.00005), r);
}
// Sunlight reaching `p` (0 in shadow): two cascades around the camera,
// and the close-up map around your rider.
float sun_shadow(vec3 p, vec3 n) {
    if (u_sm.x <= 0.0) return 1.0;
    float k = 1.0 + 2.0 * (1.0 - clamp(dot(n, u_sun), 0.0, 1.0));
    vec4 c = u_lvp0 * vec4(p + n * u_sm.y * k, 1.0);
    float e = max(abs(c.x), abs(c.y));
    float vis;
    if (e < 1.0) {
        vec3 s = c.xyz * 0.5 + 0.5;
        vis = sm_pcf(u_sm0, vec3(s.xy, clamp(s.z, 0.0, 1.0) - 0.00002), 1.7 * u_sm.w);
        if (e > 0.88) vis = mix(vis, sm_far(p, n, k), (e - 0.88) / 0.12);
    } else {
        vis = sm_far(p, n, k);
    }
    vis *= sm_close(p, n);
    return mix(1.0, vis, u_sm.x);
}
// One-tap version for grass.
float sun_shadow_fast(vec3 p) {
    if (u_sm.x <= 0.0) return 1.0;
    vec4 c = u_lvp0 * vec4(p, 1.0);
    float vis = 1.0;
    if (max(abs(c.x), abs(c.y)) < 1.0) {
        vec3 s = c.xyz * 0.5 + 0.5;
        vis = texture(u_sm0, vec3(s.xy, clamp(s.z, 0.0, 1.0) - 0.00003));
    } else {
        c = u_lvp1 * vec4(p, 1.0);
        float e = max(abs(c.x), abs(c.y));
        if (e < 1.0) {
            vec3 s = c.xyz * 0.5 + 0.5;
            vis = mix(texture(u_sm1, vec3(s.xy, clamp(s.z, 0.0, 1.0) - 0.00006)), 1.0,
                      smoothstep(0.85, 1.0, e));
        }
    }
    if (u_sm2c.x > 0.0) {
        vec4 q = u_lvp2 * vec4(p, 1.0);
        if (max(abs(q.x), abs(q.y)) < 1.0 && abs(q.z) < 1.0) {
            vec3 s = q.xyz * 0.5 + 0.5;
            vis *= texture(u_sm2, vec3(s.xy, s.z - 0.0001));
        }
    }
    return mix(1.0, vis, u_sm.x);
}
float sun_vis(vec3 p, vec3 n) { return sun_shadow(p, n) * cloud_shadow(p); }

// Sky light from above, light bounced off the ground from below.
vec3 ambient(vec3 n) {
    vec3 sky = mix(u_sky_hor, u_sky_top, 0.55) * 0.8;
    vec3 ground = (u_sky_hor * 0.3 + u_sun_col * max(u_sun.y, 0.0) * 0.16) * vec3(0.6, 0.64, 0.42);
    return mix(ground, sky, n.y * 0.5 + 0.5);
}
vec3 shade(vec3 albedo, vec3 n, float ao, float vis) {
    float ndl = max(dot(n, u_sun), 0.0);
    return albedo * (u_sun_col * ndl * vis * 1.45 + ambient(n) * ao);
}
float fog_amount(vec3 p) {
    float dist = length(p - u_cam);
    // Haze is thicker low down and thinner higher up.
    float density = u_fog * exp(-max(p.y - u_cam.y + 30.0, 0.0) * u_fog_falloff);
    return 1.0 - exp(-dist * density);
}
vec3 apply_fog(vec3 col, vec3 p) {
    vec3 v = p - u_cam;
    float dist = length(v);
#ifdef HAZE_VERTEX
    vec3 fc = v_haze;
#else
    vec3 fc = haze_color(v / max(dist, 0.001));
#endif
    return mix(col, fc, clamp(fog_amount(p), 0.0, 1.0));
}
// Bike headlight: a forward cone from just in front of the rider.
vec3 lamp_light(vec3 p, vec3 n) {
    if (u_lamp <= 0.0) return vec3(0.0);
    vec3 l = p - u_lamp_pos;
    float d = length(l);
    vec3 ld = l / max(d, 0.001);
    float cone = smoothstep(0.9, 0.99, dot(ld, u_lamp_dir));
    float ndl = max(dot(n, -ld), 0.0);
    // The beam is aimed down the road, so the ground right in front stays dim.
    float reach = smoothstep(1.5, 9.0, d);
    return vec3(1.0, 0.93, 0.8) * u_lamp * cone * ndl * reach * 900.0 / (30.0 + d * d);
}
vec3 tonemap(vec3 c) {
    c *= u_exposure;
    c = mix(c, vec3(dot(c, vec3(0.3, 0.6, 0.1))), u_desat);
    c = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
    return pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
}
vec4 out_col(vec3 c) {
    if (u_encode > 0.5) return vec4(tonemap(c), 1.0);
    return vec4(min(c, vec3(64.0)), 1.0);
}
"#;

pub const SCREEN_VS: &str = r#"
out vec2 v_ndc;
out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
    v_ndc = p;
    v_uv = p * 0.5 + 0.5;
    // At the far end of the depth range, behind everything (`DeepDepth`).
#ifdef DEEP_DEPTH
    gl_Position = vec4(p, 0.0, 1.0);
#else
    gl_Position = vec4(p, 1.0, 1.0);
#endif
}
"#;

/// Reads one texel of every level of a texture into a 1 x 1 picture, so
/// the graphics driver moves the texture to the card's memory then, not at
/// its first real use (see `GlState::touch`).
pub const TOUCH_FS: &str = r#"
uniform sampler2D u_tex;
uniform float u_levels;
out vec4 frag;
void main() {
    vec4 s = vec4(0.0);
    for (float l = 0.0; l < u_levels; l += 1.0) s += textureLod(u_tex, vec2(0.5), l);
    frag = s * 1.0e-6;
}
"#;

pub const SKY_FS: &str = r#"
uniform mat4 u_inv_vp;
uniform float u_stars;
uniform float u_moon;
uniform vec3 u_cloud_lit;
uniform vec3 u_cloud_dark;
uniform vec3 u_disk;
in vec2 v_ndc;
in vec2 v_uv;
out vec4 frag;

float star_layer(vec3 d, float scale, float density) {
    vec2 sp = vec2(atan(d.x, d.z), asin(clamp(d.y, -1.0, 1.0))) * scale;
    vec2 cell = floor(sp);
    float h = hash12(cell);
    if (h < density) return 0.0;
    vec2 off = vec2(hash12(cell + 1.3), hash12(cell + 2.7)) - 0.5;
    vec2 f = fract(sp) - 0.5 - off * 0.6;
    float tw = 0.7 + 0.3 * sin(u_time * (1.5 + 3.0 * h) + h * 400.0);
    return smoothstep(0.2, 0.0, length(f)) * tw * (h - density) / (1.0 - density);
}

void main() {
    vec4 a = u_inv_vp * vec4(v_ndc, -1.0, 1.0);
    vec4 b = u_inv_vp * vec4(v_ndc, 1.0, 1.0);
    vec3 d = normalize(b.xyz / b.w - a.xyz / a.w);
    vec3 c = sky_color(d);
    float s = dot(d, u_sun);
    if (d.y > 0.0) {
        float rise = smoothstep(0.0, 0.2, d.y);
        if (u_stars > 0.0) {
            // The Milky Way: a faint, dusty band of light across the sky.
            float off = dot(d, normalize(vec3(0.5, 0.45, -0.74))) * 4.0;
            float band = exp(-off * off);
            float dust = fbm_hash(vec2(atan(d.x, d.z) * 6.0, d.y * 9.0));
            c += vec3(0.5, 0.56, 0.75) * band * (0.35 + 0.9 * dust * dust) * 0.035 * u_stars * rise;
            float st = star_layer(d, 150.0, 0.982) * 1.6 + star_layer(d, 310.0, 0.975 - 0.02 * band) * 0.55;
            vec3 tint = mix(vec3(1.0, 0.85, 0.7), vec3(0.75, 0.86, 1.0), hash12(floor(d.xz * 400.0)));
            c += tint * st * u_stars * rise * 0.9;
        }
        // The sun or moon sits behind the clouds.
        if (u_moon > 0.5) {
            vec3 t1 = normalize(cross(u_sun, vec3(0.0, 1.0, 0.0)));
            vec3 t2 = cross(u_sun, t1);
            vec2 m = vec2(dot(d, t1), dot(d, t2)) / 0.028;
            float r = length(m);
            if (s > 0.0 && r < 1.0) {
                float limb = sqrt(max(1.0 - r * r, 0.0));
                float maria = smoothstep(0.42, 0.62, fbm_hash(m * 2.3 + 4.0));
                c += u_disk * (0.55 + 0.45 * limb) * (1.0 - 0.45 * maria) * smoothstep(1.0, 0.94, r);
            }
            c += u_disk * 0.06 * pow(max(s, 0.0), 900.0);
        } else {
            c += u_disk * smoothstep(0.99955, 0.9998, s);
        }
        // Clouds on a deck 1.4 km up, drifting with the wind.
        float t = 1400.0 / max(d.y, 0.02);
        vec2 q = world_xz(u_cam + d * t);
        float far = exp(-t * 0.00007) * smoothstep(0.0, 0.07, d.y);
        // Thin, high cirrus (none under a full cover of cloud).
        float ci_most = 0.4 * (1.0 - u_clouds) * far;
        if (ci_most > 0.0) {
            float ci = fbm_over(vec2(q.x * 0.00011, q.y * 0.00042) + u_time * 0.0015, 0.5);
            ci = smoothstep(0.5, 0.95, ci) * ci_most;
            c = mix(c, u_cloud_lit * 0.8 + c * 0.25, ci);
        }
        float cov = cloud_cover(q);
        if (cov > 0.0) {
            // More cloud between here and the sun means a darker underside.
            vec2 sw = normalize(vec2(u_sun.x, -u_sun.z) + vec2(1.0e-5));
            float toward = cloud_cover(q + sw * 240.0);
            float thick = fbm3(q * 0.003 + 5.0);
            float dark = clamp(0.2 + 0.75 * (toward - 0.25) + 0.5 * smoothstep(0.4, 0.9, thick) * cov, 0.0, 1.0);
            vec3 cc = mix(u_cloud_lit, u_cloud_dark, dark);
            // Silver lining around the sun.
            cc += u_sun_col * u_glow * 0.7 * pow(max(s, 0.0), 8.0) * (1.0 - cov * 0.8);
            cc = mix(sky_color(normalize(vec3(d.x, 0.03, d.z))), cc, far);
            c = mix(c, cc, cov * smoothstep(0.0, 0.05, d.y));
        }
    }
    frag = out_col(c);
}
"#;

/// The haze's colour worked out at each vertex (after `NOISE` and `LIGHT`
/// in a vertex shader; `HAZE_VERTEX` in its fragment shader reads it), for
/// what is drawn in triangles small on the screen where the haze is thick:
/// the haze changes too slowly across one to tell, and every pixel is
/// spared the work.
pub const HAZE_VS: &str = r#"
#define HAZE_OUT
out vec3 v_haze;
void haze_out(vec3 p) {
    vec3 v = p - u_cam;
    v_haze = haze_sky(v / max(length(v), 0.001));
}
"#;

pub const TERRAIN_VS: &str = r#"
in vec3 a_pos;
in vec3 a_nrm;
in float a_dist;
in float a_forest;
uniform mat4 u_vp;
out vec3 v_pos;
out vec3 v_nrm;
out float v_dist;
out float v_forest;
void main() {
    v_pos = a_pos;
    v_nrm = a_nrm;
    v_dist = a_dist;
    v_forest = a_forest;
#ifdef HAZE_OUT
    haze_out(a_pos);
#endif
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
"#;

/// Ribs and gullies down a mountainside, tens of metres apart (after
/// `NOISE`): for the mountains and for the land seen from far off.
pub const MOUNTAIN_RIBS: &str = r#"
// Noise across the face and stretched down it, laid on the world's two
// upright planes and blended by which way the face looks (laid along the
// face itself, it would swirl where the face curves). `t` is the way
// across the face.
// Meadow as seen from far off: duller and warmer.
vec3 far_meadow(vec3 g) {
    return mix(g, vec3(dot(g, vec3(0.3, 0.6, 0.1))) * vec3(1.1, 1.0, 0.72), 0.4);
}
float mountain_ribs(vec2 w, float y, vec2 t) {
    y *= 0.0025;
    float a = vnoise(vec2(w.y * 0.012, y)) * 0.6 + vnoise(vec2(w.y * 0.028, y * 1.9) + 7.3) * 0.4;
    float b = vnoise(vec2(w.x * 0.012, y)) * 0.6 + vnoise(vec2(w.x * 0.028, y * 1.9) + 7.3) * 0.4;
    return mix(a, b, t.x * t.x);
}
// The Alpine ranges' pale limestone at `w`, `y` high, on a face whose way
// across is `t`: beds of paler and yellower rock lying level through the
// whole wall, dark cracks and water streaks down it.
vec3 limestone(vec2 w, float y, vec2 t, float ribs) {
    float bed = vnoise(vec2(y * 0.022 + 0.0011 * (w.x + w.y), 4.5)) * 0.6
        + vnoise(vec2(y * 0.041 + 0.002 * (w.x - w.y), 9.5)) * 0.4;
    float tone = vnoise(w * 0.0021 + 5.0);
    vec3 c = mix(vec3(0.2, 0.19, 0.185), vec3(0.4, 0.34, 0.265), 0.65 * bed + 0.35 * tone);
    float streak = mix(vnoise(vec2(w.y * 0.045, y * 0.004 + 2.0)),
                       vnoise(vec2(w.x * 0.045, y * 0.004 + 2.0)), t.x * t.x);
    streak = smoothstep(0.55, 0.85, streak);
    return c * (0.3 + 0.95 * ribs) * (1.0 - 0.4 * streak);
}
"#;

pub const TERRAIN_FS: &str = r#"
// What the scenery has (`scenery.rs`): farmland, snow and rock above a
// snow line, beaches by the sea.
uniform int u_fields;
uniform int u_paddies;
uniform int u_snowy;
uniform int u_beach;
uniform float u_water;   // water level, or a large negative number
uniform float u_snow;    // snow line (alpine)
uniform float u_wet;
// How the ground under the water is drawn: 0 all of it in full, 1 only what
// can be seen, 2 the rest in pink (`bed_drawn`).
uniform int u_bed;
in vec3 v_pos;
in vec3 v_nrm;
in float v_dist;
in float v_forest;
out vec4 frag;
#ifdef JAPAN
uniform float u_standing;  // 1 where flowers stand in the beds, 0 with no grass drawn
#endif
#ifdef FAR_LAND
uniform float u_cut;  // none of the distant land inside the window this far out
#endif
void main() {
#ifdef FAR_LAND
    // (Only in the distant land's own program: a discard can cost the
    // window's land its early depth test.)
    if (max(abs(v_pos.x), abs(v_pos.z)) < u_cut) discard;
#endif
    // Ground so far under the water that none of it shows (`WATER_FS` does
    // not read it there: `murk`): most of a lake's bed, seen along the
    // surface. Not worked out.
    float under = u_water - v_pos.y;
    if (u_bed > 0 && under > 0.0 && u_cam.y > u_water) {
        vec3 way = v_pos - u_cam;
        float through = u_beach != 0
            ? under * 0.17 / sqrt(1.0 - (1.0 - way.y * way.y / dot(way, way)) * 0.565)
            : length(way) * under / (u_cam.y - v_pos.y) * 0.35;
        if (through > 9.8) {
            // (About its colour, for the pixels at the edge of what stands
            // before it.)
            vec3 mud = vec3(0.1, 0.12, 0.08) * (u_sun_col * max(u_sun.y, 0.0) * 1.45 + u_sky_top);
            frag = u_bed > 1 ? vec4(64.0, 0.0, 64.0, 1.0) : out_col(apply_fog(mud, v_pos));
            return;
        }
    }
    vec3 n = normalize(v_nrm);
    vec2 w = world_xz(v_pos);
    float dcam = length(v_pos - u_cam);
#if defined(JAPAN) && defined(FAR_LAND)
    // The volcano stands clear above the haze, as on the mountains beyond;
    // and on it nothing of the land shows, so that is not worked out.
    vec3 cone_n = n;
    vec4 cone = volcano_cone(w, v_pos.y, cone_n);
    float clear_air = 0.62 * cone.a * smoothstep(60.0, 900.0, v_pos.y - u_cam.y)
        * smoothstep(0.0022, 0.0009, u_fog);
    if (cone.a >= 1.0) {
        vec3 c = shade(cone.rgb, cone_n, 1.0 - 0.5 * smoothstep(0.3, 0.8, v_forest), sun_vis(v_pos, cone_n));
        frag = out_col(mix(apply_fog(c, v_pos), c, clear_air));
        return;
    }
#endif
    // Fine detail fades out with distance so it does not shimmer.
    float detail = 1.0 - smoothstep(40.0, 260.0, dcam);
    float near = 1.0 - smoothstep(10.0, 90.0, dcam);
    // The large-scale noise comes from the ground map where there is one.
    vec3 gm;
    bool mapped = ground_map(v_pos, gm);
    float n1 = mapped ? gm.r : fbm(w * 0.012);
    float coarse = mapped ? gm.g : fbm3(w * 0.11);
    // Far away, the finest noise is smaller than a pixel: skip it.
    float n2 = detail > 0.0
        ? mix(0.5, (coarse * 0.875 + fbm_fine(w * 0.11)) / 0.96875, 0.4 + 0.6 * detail)
        : mix(0.5, coarse, 0.4);
    float n3 = detail > 0.0 ? mix(0.5, vnoise(w * 1.7), detail) : 0.5;
    float n4 = near > 0.0 ? mix(0.5, vnoise(w * 7.0), near) : 0.5;
    vec3 grass = grass_albedo(n1) * (0.76 + 0.36 * n2 + 0.1 * n3) * (0.88 + 0.24 * n4);
    // Wild flowers scattered through the meadows.
    if (near > 0.0) {
        vec2 fc = floor(w * 2.4);
        float fh = hash12(fc);
        if (fh > 0.93) {
            vec2 ff = fract(w * 2.4) - 0.5 - (vec2(hash12(fc + 1.7), hash12(fc + 5.1)) - 0.5) * 0.6;
            float patchy = smoothstep(0.45, 0.7, mapped ? gm.b : fbm3(w * 0.021 + 9.0));
            vec3 fcol = fh > 0.975 ? vec3(0.7, 0.68, 0.62) : (fh > 0.952 ? vec3(0.7, 0.5, 0.04) : vec3(0.36, 0.16, 0.5));
            grass = mix(grass, fcol, smoothstep(0.17, 0.07, length(ff)) * near * patchy);
        }
    }
    if (u_snowy != 0 && detail > 0.0) {
        // The pastures' drifts of flowers: heads close by, and further off
        // the tint they give the grass between them.
        vec4 drift = flower_drift(w, mapped ? gm.b : fbm3(w * 0.021 + 9.0));
        float open_land = 1.0 - smoothstep(0.12, 0.35, v_forest);
        float thick = drift.a * open_land * smoothstep(6.0, 9.0, v_dist);
        grass += drift.rgb * thick * detail * mix(0.05, 0.16, smoothstep(15.0, 60.0, dcam));
    }
    // Meadows seen from far off duller, as in the distance they are (not
    // lime through the haze).
    float far_off = u_snowy != 0 ? smoothstep(250.0, 900.0, dcam) : smoothstep(600.0, 2000.0, dcam);
    grass = mix(grass, far_meadow(grass), smoothstep(600.0, 2000.0, dcam));
    vec3 col = grass;
    // How much of here is the open water of a flooded paddy.
    float paddy = 0.0;

    // How much ground a pixel spans.
    vec2 span = fwidth(w);
    if (u_fields == 2) {
        // Farmland: the crops up to the verge (`FARM`).
        float mask = smoothstep(0.93, 0.985, n.y) * (1.0 - smoothstep(0.12, 0.35, v_forest))
            * smoothstep(9.5, 12.5, v_dist)
            // Yards round the buildings: the land there has less than no forest.
            * smoothstep(-0.7, -0.3, v_forest);
        if (mask > 0.0) {
            float edge, across;
            int crop = farm_field(w, edge, across);
            // What is finer across than a pixel fades out before it shimmers.
            float px = dot(span, vec2(0.34, 0.94));
            float fine = detail * (1.0 - smoothstep(0.25, 0.7, px));
            // The rows close by, and the tractor's two tracks every 24 m,
            // which show from far off.
            float rows = sin(across * 4.2);
            float tram = abs(abs(fract(across / 24.0) - 0.5) * 24.0 - 0.9);
            tram = smoothstep(0.42 + px, 0.2, tram) * min(1.0, 0.45 / max(px, 0.01));
            vec3 c;
            if (crop <= GREEN_CROP) {
                c = crop_heads(crop) * (0.8 + 0.3 * n2 + 0.12 * n3);
                if (crop == LAVENDER) {
                    // Rounded rows of flowers, grey-green earth between.
                    float bush = 0.5 + 0.5 * sin(across * 3.5);
                    float show = 1.0 - smoothstep(0.4, 0.9, px);
                    c = mix(c, vec3(0.13, 0.14, 0.07), (1.0 - bush) * 0.75 * show);
                    tram = 0.0;
                } else {
                    c *= 1.0 + 0.09 * rows * fine;
                    if (crop != GREEN_CROP && crop != RAPESEED) {
                        float red = poppies(mapped ? gm.b : fbm3(w * 0.021 + 9.0), edge);
                        // (Close by they stand in it themselves.)
                        c = mix(c, vec3(0.55, 0.045, 0.02), red * 0.2 * (1.0 - near));
                    }
                }
                c = mix(c, vec3(0.2, 0.15, 0.075), tram * 0.75);
            } else if (crop == PASTURE) {
                c = mix(grass, vec3(0.12, 0.215, 0.04), 0.5);
            } else if (crop == HAY) {
                // Mown in stripes, up the field and down it.
                float stripe = smoothstep(-0.25, 0.25, sin(across * 0.785));
                stripe = mix(stripe, 0.5, smoothstep(2.0, 5.0, px));
                c = mix(vec3(0.17, 0.235, 0.05), vec3(0.25, 0.28, 0.085), stripe) * (0.8 + 0.35 * n2);
            } else {
                // Stubble, gold in lines.
                c = vec3(0.48, 0.36, 0.14) * (0.76 + 0.3 * n2 + 0.12 * n3) * (1.0 + 0.12 * rows * fine);
            }
            // A grassy balk round each field, darker under its hedge.
            float balk = smoothstep(2.9, 1.7, edge);
            c = mix(c, mix(grass, vec3(0.035, 0.075, 0.018), smoothstep(1.7, 0.9, edge) * 0.8), balk);
            col = mix(col, c, mask);
        }
    } else if (u_fields != 0) {
        // Farmland: a patchwork of fields with crop rows and hedges.
        float flat_ground = smoothstep(0.93, 0.985, n.y);
        float open_land = 1.0 - smoothstep(0.12, 0.35, v_forest);
        float mask = flat_ground * open_land * smoothstep(28.0, 50.0, v_dist);
        vec2 q = mat2(0.94, 0.34, -0.34, 0.94) * w / vec2(150.0, 105.0);
        vec2 cell = floor(q);
        vec2 f = fract(q);
        float id = hash12(cell + 3.7);
        vec3 crop = id < 0.2 ? vec3(0.42, 0.33, 0.08)       // ripe wheat
                  : id < 0.32 ? vec3(0.5, 0.44, 0.03)       // rapeseed
                  : id < 0.46 ? vec3(0.085, 0.2, 0.03)      // young green
                  : id < 0.58 ? vec3(0.17, 0.11, 0.065)     // ploughed
                  : id < 0.74 ? vec3(0.14, 0.24, 0.05)      // pasture
                  : grass;
        float along = id > 0.5 ? q.x * 150.0 : q.y * 105.0;
        float rows = 0.84 + 0.16 * sin(along * 1.6) * detail;
        crop *= rows * (0.86 + 0.28 * n2);
        float edge = min(min(f.x, 1.0 - f.x) * 150.0, min(f.y, 1.0 - f.y) * 105.0);
        crop = mix(vec3(0.028, 0.065, 0.014) * (0.7 + 0.6 * n3), crop, smoothstep(1.5, 4.5, edge));
        if (u_paddies != 0) {
            // Rice paddies: each field terraced into paddies about 30 m by
            // 35 m between low grassy banks; most flooded for planting,
            // mirroring the sky, rows of seedlings showing close by; some
            // already green with young rice.
            vec2 pq = q * vec2(5.0, 3.0);
            vec2 pf = fract(pq);
            float pid = hash12(floor(pq) + 7.1);
            float bank = min(min(pf.x, 1.0 - pf.x) * 30.0, min(pf.y, 1.0 - pf.y) * 35.0);
            float flooded = pid < 0.72 ? 1.0 : 0.0;
            float seedlings = 0.5 + 0.5 * sin(dot(w, vec2(0.34, 0.94)) * 18.0);
            vec3 mud = vec3(0.035, 0.045, 0.035) * (0.85 + 0.3 * n3);
            vec3 rice = vec3(0.07, 0.17, 0.03) * (0.85 + 0.3 * n2);
            vec3 sown = mix(mud, rice, flooded > 0.5 ? 0.35 * seedlings * near : 1.0);
            vec3 banks = vec3(0.06, 0.12, 0.03) * (0.75 + 0.5 * n3);
            float on_bank = 1.0 - smoothstep(0.5, 1.1, bank);
            crop = mix(sown, banks, on_bank);
            // Inside a field, as the patchwork's crops are.
            float field = id < 0.74 ? smoothstep(1.5, 4.5, edge) : 0.0;
#ifdef JAPAN
            // On a slope the paddies climb it in steps: narrow terraces that
            // follow the contours, each a level strip of water behind a
            // green bank.
            float tilt = length(n.xz) / max(n.y, 0.2);
            float step_up = tilt < 0.09 ? 0.9 : (tilt < 0.17 ? 1.7 : 3.0);
            float climbs = smoothstep(0.03, 0.05, tilt);
            float up = (v_pos.y + 0.35 * n1) / step_up;
            float strip = fract(up) * step_up / max(tilt, 0.03);
            float wide = step_up / max(tilt, 0.03);
            float rim = min(strip, wide - strip);
            float lip = 1.0 - smoothstep(0.35, 0.8 + 0.004 * dcam, rim);
            float level = hash12(vec2(floor(up), cell.x + 3.0 * cell.y));
            flooded = mix(flooded, level < 0.75 - 0.55 * smoothstep(0.05, 0.12, tilt) ? 1.0 : 0.0, climbs);
            on_bank = mix(on_bank, max(lip, 0.0), climbs);
            crop = mix(mix(mud, rice, flooded > 0.5 ? 0.35 * seedlings * near : 1.0), banks, on_bank);
#endif
            paddy = mask * field * flooded * (1.0 - on_bank) * (1.0 - 0.45 * seedlings * near);
            crop = id < 0.74 ? crop : grass;
        }
        col = mix(col, crop, mask);
    }
#ifdef JAPAN
#ifdef LAKESIDE
    // The meadow's flowers where none stand yet: a dab for each plant, and
    // further off what they come to together. (Not in the lake's mirror, seen from under the water.)
    vec2 fx = dFdx(w) * 2.1;
    vec2 fy = dFdy(w) * 2.1;
    if (dcam < 220.0 && u_cam.y > u_water) {
        float fit = smoothstep(6.5, 7.5, v_dist) * smoothstep(0.7, 0.85, n.y)
            * smoothstep(1.0, 1.6, v_pos.y - u_water) * (1.0 - smoothstep(0.1, 0.4, abs(v_forest)))
            * (1.0 - smoothstep(26.0, 34.0, v_dist) * float(u_fields != 0));
        if (fit > 0.0) {
            // Dabs and their colours only where a pixel is fine enough to
            // show each whole: any finer and they glitter as you ride.
            float px = sqrt(max(dot(fx, fx), dot(fy, fy)));
            float each = 1.0 - smoothstep(0.12, 0.4, px);
            vec2 cell = floor(w * 2.1);
            vec4 wild = wild_flowers(w, 0.5);
            fit *= wild.a * smoothstep(220.0, 120.0, dcam);
            float dab = 0.0;
            if (each > 0.0) {
                wild.rgb = mix(wild.rgb, wild_flowers(w, hash12(cell + 3.3)).rgb, each);
                vec2 off = fract(w * 2.1) - 0.5
                    - (vec2(hash12(cell + 1.7), hash12(cell + 5.1)) - 0.5) * 0.5;
                dab = hash12(cell + 9.2) < 1.6 * fit
                    ? smoothstep(0.3, 0.16, length(off)) * (0.7 + 0.3 * hash12(cell + 2.9)) : 0.0;
            }
            // Together no more than a tint, with the grass between them.
            float shown = mix(fit * 0.75, dab, each);
            shown *= mix(1.0, smoothstep(12.0, 26.0, dcam), u_standing);
            col = mix(col, wild.rgb * 0.95, clamp(shown, 0.0, 0.8));
        }
    }
#endif
    // Beds of flowers beside the road, and the petals lying under the
    // cherries (how many: the forest's share, negative; see `terrain.rs`).
    if (v_dist < 31.0) {
        float tall;
        vec4 bed = flower_bed(w, v_dist, flower_land(v_pos.y - u_water, n.y), tall);
        if (bed.a > 0.0) {
            // Cushions half a metre across with leaves between them, and the
            // flowers on them; from further off, what they come to together.
            float cushion = near > 0.0 ? mix(0.5, vnoise(w * 2.7 + 9.0), near) : 0.5;
            // (Finer than a pixel sooner: it would glitter as you ride.)
            float close = near * smoothstep(24.0, 9.0, dcam);
            float speck = close > 0.0 ? mix(0.5, vnoise(w * 17.0), close) : 0.5;
            vec3 leaf = grass * vec3(0.62, 0.66, 0.6) * (0.55 + 0.9 * cushion);
            float full = mix(0.72, smoothstep(0.27, 0.5, cushion + 0.3 * (n4 - 0.5)), near);
            full *= mix(0.9, 0.4 + 0.6 * smoothstep(0.28, 0.5, speck), close);
            vec3 petals = bed.rgb * (0.22 + 0.85 * cushion + 0.6 * speck) * (0.85 + 0.3 * n3);
            // Close by, the flowers standing on it (`bloom_at`) are what you see.
            full *= 1.0 - 0.6 * close * u_standing;
            petals *= 1.0 - 0.3 * close * u_standing;
            // Under rape it is mostly leaves; its flowers stand above.
            full *= 1.0 - tall * mix(0.35, 0.94, near * u_standing);
            col = mix(col, mix(leaf, petals, full), smoothstep(0.15, 0.75, bed.a + 0.4 * (n4 - 0.5)));
        }
        float fallen = clamp(-v_forest * 1.6, 0.0, 1.0);
        fallen *= smoothstep(0.7 - 0.3 * fallen, 0.98 - 0.3 * fallen, 0.3 * n2 + 0.3 * n3 + 0.4 * n4 + 0.12);
#ifdef LAKESIDE
        col = mix(col, mix(vec3(0.48, 0.27, 0.03), vec3(0.34, 0.12, 0.02), n4 * n3) * (0.6 + 0.6 * n4), fallen * 0.85);
#else
        col = mix(col, vec3(0.78, 0.4, 0.52) * (0.75 + 0.4 * n4), fallen * 0.8);
#endif
    }
#endif
    // Forest floor: needles, moss and leaf litter.
    vec3 floor_col = mix(vec3(0.03, 0.06, 0.018), vec3(0.075, 0.06, 0.03), n2) * (0.8 + 0.4 * n3);
    col = mix(col, floor_col, smoothstep(0.15, 0.55, v_forest));
    if (v_forest < 0.0 && u_beach != 0) {
        // The coast's villages: worn flagstones between the houses, weeds
        // in the joints, giving way raggedly to the grass.
        float paved = smoothstep(0.32, 0.5, -v_forest + 0.45 * (n2 - 0.5));
        if (paved > 0.0) {
            col = mix(col, flagstones(w, n1, n2, n4, dcam), paved);
        }
    }
    // Rock on steep slopes, in tilted layers.
    float rock = smoothstep(0.8, 0.62, n.y);
    float ribs = 0.5;
    vec3 rib_dir = vec3(0.0);
    if (u_snowy != 0) {
        // Far off, bare where the ranges beyond are (`mountains::vertex`).
        float up = 0.12 * smoothstep(u_snow - 1000.0, u_snow - 600.0, v_pos.y);
        rock = mix(rock, smoothstep(0.76 + up, 0.56 + 0.83 * up, n.y), far_off);
        // Above the trees the turf is short and tawny, with pale scree
        // where it steepens under the walls.
        float high = smoothstep(u_snow - 760.0, u_snow - 480.0, v_pos.y + n1 * 160.0);
        vec3 turf = vec3(0.17, 0.165, 0.055) * (0.72 + 0.5 * n2);
        col = mix(col, turf, high * 0.55 * (1.0 - smoothstep(0.15, 0.55, v_forest)));
        float scree = high * smoothstep(0.93, 0.8, n.y + (n2 - 0.5) * 0.12);
        col = mix(col, vec3(0.36, 0.34, 0.31) * (0.65 + 0.6 * n3), scree * 0.85);
    }
    if (rock > 0.0) {
        // Layers about 2 m apart: from a few hundred metres off finer than a
        // pixel, and banding if drawn, so they fade out.
        float strata = mix(vnoise(vec2(dot(w, vec2(0.02, 0.013)), v_pos.y * 0.45 + n2 * 2.0)), 0.5,
                           smoothstep(150.0, 600.0, dcam));
        float grain = n2;
        // On a steep face the ground's noise, seen from above, smears into
        // streaks down it: there the rock's pattern is laid on the face
        // itself instead, along it and up it, in broken blocks and cracks.
        float face = smoothstep(0.62, 0.3, n.y);
        if (face > 0.0) {
            float fl = length(n.xz);
            vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
            // Render z is minus north.
            vec2 fc = vec2(dot(w, vec2(t.x, -t.y)), v_pos.y);
            float big = vnoise(fc * vec2(0.05, 0.07));
            float blocks = vnoise(fc * vec2(0.22, 0.34) + big * 1.5);
            float fine = detail > 0.0 ? mix(0.5, vnoise(fc * 1.4), detail) : 0.5;
            float crack = smoothstep(0.08, 0.0, abs(vnoise(fc * vec2(0.12, 0.05) + 3.1) - 0.5));
            float ledges = vnoise(vec2(fc.x * 0.015, fc.y * 0.12 + big * 3.0));
            strata = mix(strata, 0.55 * ledges + 0.45 * blocks, face);
            grain = mix(grain, (0.45 * big + 0.35 * blocks + 0.2 * fine) * (1.0 - 0.45 * crack), face);
        }
        // Far off, the rock's layers and blocks are finer than a pixel and
        // would shimmer into stripes: the mountains' ribs and gullies
        // instead, as on the mountains beyond.
        if (far_off > 0.0) {
            float fl = length(n.xz);
            vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
            ribs = mountain_ribs(w, v_pos.y, t);
            rib_dir = vec3(t.x, 0.0, t.y) * smoothstep(0.92, 0.6, n.y) * far_off;
            strata = mix(strata, 0.5, far_off);
            grain = mix(grain, 0.42 + 0.3 * ribs, far_off);
        }
        vec3 rockc = mix(vec3(0.2, 0.185, 0.165), vec3(0.1, 0.098, 0.097), strata) * (0.75 + 0.5 * grain);
        if (u_beach != 0) {
            // Limestone: pale, its beds streaked with ochre, dark with weed
            // where the sea wets it, dry scrub holding on where it leans.
            float up = v_pos.y - u_water;
            float bed = vnoise(vec2(dot(w, vec2(0.021, 0.017)), up * 0.62 + n2 * 1.6));
            float joint = smoothstep(0.1, 0.0, abs(bed - 0.5)) * (1.0 - smoothstep(200.0, 700.0, dcam));
            rockc = mix(vec3(0.62, 0.56, 0.46), vec3(0.38, 0.32, 0.25), strata) * (0.66 + 0.56 * grain);
            rockc *= (0.72 + 0.56 * bed) * (1.0 - 0.4 * joint);
            rockc = mix(rockc, vec3(0.42, 0.25, 0.13), smoothstep(0.55, 0.8, n1 + 0.35 * (n2 - 0.5)) * 0.55);
            rockc = mix(rockc, vec3(0.085, 0.1, 0.035), smoothstep(0.5, 0.62, n2 + 0.55 * (n.y - 0.62)) * 0.75);
            rockc = mix(vec3(0.08, 0.075, 0.055), rockc, smoothstep(0.4, 2.2, v_pos.y - u_water + 1.2 * (n2 - 0.5)));
        } else if (u_snowy != 0) {
            rockc = mix(vec3(0.44, 0.4, 0.35), vec3(0.25, 0.24, 0.23), strata) * (0.7 + 0.6 * grain);
            if (far_off > 0.0) {
                float fl = length(n.xz);
                vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
                rockc = mix(rockc, limestone(w, v_pos.y, t, ribs), far_off);
            }
        }
        col = mix(col, rockc, rock);
    }
    float gloss = 0.0;
    if (u_snowy != 0) {
        float snow = smoothstep(u_snow - 15.0, u_snow + 25.0, v_pos.y + n1 * 90.0) * smoothstep(0.66, 0.86, n.y + (ribs - 0.5) * 0.12);
        col = mix(col, vec3(0.86, 0.89, 0.95), snow);
        gloss = snow;
    }
    // Sand and mud at the waterline; wide pale beaches by the sea.
    if (u_beach != 0) {
        float beach = (1.0 - smoothstep(2.6, 3.7, v_pos.y - u_water + n1 - 0.5)) * smoothstep(0.75, 0.9, n.y);
        float ripples = 0.9 + 0.1 * sin(dot(w, vec2(0.9, 0.5)) * 3.0 + n2 * 6.0) * near;
        col = mix(col, vec3(0.66, 0.55, 0.38) * (0.88 + 0.22 * n3) * ripples, beach);
        // Wet sand where the waves reach.
        col *= 1.0 - 0.42 * smoothstep(-0.6, 0.0, v_pos.y - u_water) * (1.0 - smoothstep(0.0, 0.7, v_pos.y - u_water));
    } else {
        float shore = 1.0 - smoothstep(0.0, 1.2, v_pos.y - u_water);
        col = mix(col, vec3(0.2, 0.16, 0.1) * (0.8 + 0.3 * n3), shore);
    }
    // Under water the bed is darker and bluer.
    float below = smoothstep(0.0, -3.0, v_pos.y - u_water);
    if (u_beach != 0) {
        // Pale sand between dark beds of sea grass, seen through the sea.
        float weed = smoothstep(0.5, 0.64, n1 * 0.6 + coarse * 0.45) * below;
        col = mix(col, vec3(0.05, 0.09, 0.05), weed * 0.8);
    } else {
        col = mix(col, col * vec3(0.5, 0.75, 0.8), below);
    }
    col *= 1.0 - 0.22 * u_wet;

#if defined(JAPAN) && defined(FAR_LAND)
    col = mix(col, cone.rgb, cone.a);
    n = cone_n;
    rock *= 1.0 - cone.a;
#endif
    vec3 nb = normalize(n + vec3(n2 - 0.5, 0.0, n3 - 0.5) * 0.45 * detail + rib_dir * (ribs - 0.5) * (u_snowy != 0 ? 2.0 : 1.2) * rock);
    float ao = 1.0 - 0.5 * smoothstep(0.3, 0.8, v_forest);
    float vis = sun_vis(v_pos, n);
#ifdef JAPAN
    if (v_forest < 0.0) vis = max(vis, dapple(w) * min(-2.0 * v_forest, 1.0) * u_sm.x);
#endif
    vec3 lit = shade(col, nb, ao, vis) + col * lamp_light(v_pos, n);
#ifdef JAPAN
    // By the lanterns' light, under the cherries after dark.
    lit += col * vec3(1.0, 0.5, 0.22) * u_night * 0.22 * max(-v_forest, 0.0);
#endif
    // Snow glitters towards the sun.
    vec3 view = normalize(u_cam - v_pos);
    vec3 hv = normalize(view + u_sun);
    lit += u_sun_col * vis * gloss * 0.35 * pow(max(dot(nb, hv), 0.0), 24.0);
    if (paddy > 0.0) {
        // The paddy's still water mirrors the sky, more as you look along
        // it, and the sun glints on it.
        float fres = 0.2 + 0.8 * pow(1.0 - max(view.y, 0.0), 4.0);
        // Muddy, shallow water: the sky's colour, darkened and greened.
        vec3 mirror = sky_color(reflect(-view, vec3(0.0, 1.0, 0.0))) * vec3(0.6, 0.68, 0.64);
#ifdef JAPAN
        // Far off, seedlings and banks break up the shine.
        fres *= 1.0 - 0.45 * smoothstep(80.0, 500.0, dcam);
#endif
        lit = mix(lit, mirror, paddy * fres * 0.85);
        lit += u_sun_col * vis * paddy * 0.6 * pow(max(dot(vec3(0.0, 1.0, 0.0), hv), 0.0), 120.0);
    }
#if defined(JAPAN) && defined(FAR_LAND)
    lit = mix(apply_fog(lit, v_pos), lit, clear_air);
    frag = out_col(lit);
#else
    frag = out_col(apply_fog(lit, v_pos));
#endif
}
"#;

pub const ROAD_VS: &str = r#"
in vec3 a_pos;
in vec2 a_uv;
uniform mat4 u_vp;
out vec3 v_pos;
out vec2 v_uv;
void main() {
    v_pos = a_pos;
    v_uv = a_uv;
#ifdef HAZE_OUT
    haze_out(a_pos);
#endif
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
"#;

/// The road's slowly changing noise, worked out once for the road near
/// the rider (`ROAD_MAP_FS`) instead of in every pixel, every frame (after
/// `NOISE` and `GROUND_MAP`). The map is laid along the road, across it
/// (`u`) and along it (`v`, metres along the route), and wraps round along
/// it: as the rider moves on, only the road newly ahead is worked out.
pub const ROAD_MAP: &str = r#"
const float ROAD_MAP_U = 6.0;        // across: -6 m to 6 m
const float ROAD_MAP_PER_U = 32.0;   // texels a metre across
const float ROAD_MAP_PER_M = 8.0;    // texels a metre along
const float ROAD_MAP_ROWS = 2048.0;  // 256 m along
uniform sampler2D u_road_a;
uniform sampler2D u_road_b;
// Where along the road the map holds (from, to), or from past to.
uniform vec2 u_road_win;
vec2 road_map_at(float u, float v) {
    return vec2((u + ROAD_MAP_U) / (2.0 * ROAD_MAP_U), v * ROAD_MAP_PER_M / ROAD_MAP_ROWS);
}
bool road_mapped(float v) {
    return v >= u_road_win.x && v < u_road_win.y;
}
"#;

/// Fills the road map's rows (see `ROAD_MAP`): the coarse octaves of the
/// tarmac's grain and of its repair patches, the patches' finest two, how
/// worn the road is, and the noise its cracks follow, each exactly as the
/// road shader works them out.
pub const ROAD_MAP_FS: &str = r#"
// The first row of the window, counted from the start of the route.
uniform float u_g0;
layout(location = 0) out vec4 o_a;
layout(location = 1) out vec4 o_b;
void main() {
    float c = floor(gl_FragCoord.x);
    float r = floor(gl_FragCoord.y);
    float g = u_g0 + mod(r - mod(u_g0, ROAD_MAP_ROWS), ROAD_MAP_ROWS);
    float u = (c + 0.5) / ROAD_MAP_PER_U - ROAD_MAP_U;
    float v = (g + 0.5) / ROAD_MAP_PER_M;
    vec2 gq = vec2(u * 1.5, v * 0.4);
    vec2 pq = vec2(u * 0.25, v * 0.04) + 3.0;
    o_a = vec4(fbm3(gq), fbm3(pq), fbm_fine(pq), fbm3(vec2(u * 0.1, v * 0.02)));
    o_b = vec4(fbm3_hash(vec2(u * 0.9, v * 0.22) + 21.0), 0.0, 0.0, 1.0);
}
"#;

pub const ROAD_FS: &str = r#"
#ifdef JAPAN
uniform vec4 u_avenue;  // two stretches under cherries: from, to, from, to
#endif
uniform float u_wet;
uniform float u_snow;
in vec3 v_pos;
in vec2 v_uv;
out vec4 frag;
// How much of the stretch x - h .. x + h lies between lo and hi.
float band(float x, float lo, float hi, float h) {
    return max(min(x + h, hi) - max(x - h, lo), 0.0) / (2.0 * h);
}
// Painted length up to x, in dash periods, for dashes 0.42 of a period long.
float dashes(float x) {
    return floor(x) * 0.42 + min(fract(x), 0.42);
}
void main() {
    float u = v_uv.x;
    float a = abs(u);
    float v = v_uv.y;
    float dcam = length(v_pos - u_cam);
    float detail = 1.0 - smoothstep(25.0, 140.0, dcam);
    float near = 1.0 - smoothstep(6.0, 45.0, dcam);
    // The finest two octaves of the road's noise fade out with distance,
    // where they are smaller than a pixel (see `fbm_fine`).
    vec2 gq = vec2(u * 1.5, v * 0.4);
    vec2 pq = vec2(u * 0.25, v * 0.04) + 3.0;
    // The coarse noise from the road map near the rider (`ROAD_MAP`).
    bool mapped = road_mapped(v);
    vec2 mt = road_map_at(u, v);
    vec4 rm = vec4(0.0);
    if (mapped) {
        rm = textureLod(u_road_a, mt, 0.0);
    } else {
        rm.r = fbm3(gq);
        rm.g = fbm3(pq);
    }
    float g = (rm.r * 0.875 + (detail > 0.0 ? mix(0.046875, fbm_fine(gq), detail) : 0.046875)) / 0.96875;
    float fine = mix(0.5, vnoise(vec2(u, v) * 14.0), detail);
    // Stone chips in the tarmac.
    float chips = mix(0.5, vnoise(vec2(u, v) * 42.0), near);
    vec3 asphalt = vec3(0.03, 0.032, 0.036) * (0.76 + 0.3 * g + 0.16 * fine + 0.2 * (chips - 0.5));
    // Polished wheel tracks, darker repair patches and tar-filled cracks.
    asphalt *= 1.0 - 0.16 * exp(-pow((a - 1.6) / 0.4, 2.0));
    float pfine = 0.046875;
    if (detail > 0.0) {
        if (!mapped) rm.b = fbm_fine(pq);
        pfine = mix(0.046875, rm.b, detail);
    }
    float patches = (rm.g * 0.875 + pfine) / 0.96875;
    asphalt = mix(asphalt, asphalt * 0.62, smoothstep(0.66, 0.7, patches));
    // Cracks only show close by, and only in stretches of worn road.
    if (detail > 0.0) {
        if (!mapped) rm.a = fbm3(vec2(u * 0.1, v * 0.02));
        float worn = smoothstep(0.52, 0.7, rm.a);
        if (worn > 0.0) {
            float cn;
            if (mapped) {
                cn = textureLod(u_road_b, mt, 0.0).r;
            } else {
                cn = fbm3_hash(vec2(u * 0.9, v * 0.22) + 21.0);
            }
            float crack = abs(cn - 0.5);
            asphalt *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.0045, crack)) * detail * worn;
        }
    }
    vec3 col = asphalt;
    // The lines, as the share of each pixel they cover: far ahead a pixel
    // spans metres of road, and a line or dash that is simply on or off
    // there flickers as you ride. Across the road, over the pixel's width;
    // along it, the dashes (5 m of every 12) over its length, fading to
    // their average where a pixel spans a whole dash and gap.
    float hu = max(fwidth(u) * 0.75, 0.002);
    float edge = band(a, 2.86, 3.0, hu);
    float hv = max(fwidth(v) * 0.75, 0.002) / 12.0;
    float dash = (dashes(v / 12.0 + hv) - dashes(v / 12.0 - hv)) / (2.0 * hv);
    float centre = band(u, -0.065, 0.065, hu) * dash;
    // Paint wears thin where tyres run over it.
    float painted = max(edge, centre);
    if (painted > 0.0) painted *= 0.75 + 0.25 * smoothstep(0.3, 0.6, fbm3(vec2(u * 3.0, v * 0.5) + 2.0));
    vec3 paint = vec3(0.66, 0.66, 0.63) * (0.85 + 0.2 * fine);
    col = mix(col, paint, painted);
    vec3 gravel = vec3(0.11, 0.098, 0.078) * (0.6 + 0.5 * fine + 0.5 * (chips - 0.5));
    float shoulder = smoothstep(3.2, 3.35, a);
    col = mix(col, gravel, shoulder);
    // The verge takes the colour of the meadow beside it.
    vec2 w = world_xz(v_pos);
    vec3 gm;
    float n1 = ground_map(v_pos, gm) ? gm.r : fbm(w * 0.012);
    vec3 verge = grass_albedo(n1) * (0.72 + 0.4 * g + 0.2 * fine);
    // High up the verge lies under snow, ploughed back from the tarmac.
    float snow = smoothstep(u_snow - 15.0, u_snow + 25.0, v_pos.y + n1 * 90.0);
    verge = mix(verge, vec3(0.86, 0.89, 0.95), snow * smoothstep(3.75, 4.3, a));
    float grassy = smoothstep(3.7 + 0.3 * g, 4.25, a);
    col = mix(col, verge, grassy);
#ifdef JAPAN
    // Fallen petals: drifts of them along the edges and between the wheel
    // tracks, single ones blown over the rest.
    float under = max(smoothstep(u_avenue.x, u_avenue.x + 40.0, v) * smoothstep(u_avenue.y, u_avenue.y - 40.0, v),
                      smoothstep(u_avenue.z, u_avenue.z + 40.0, v) * smoothstep(u_avenue.w, u_avenue.w - 40.0, v));
    if (under > 0.0) {
        float lie = smoothstep(1.9, 3.7, a) * 0.75 + 0.22 * smoothstep(0.55, 0.0, a) + 0.07;
        float drifts = lie * (0.35 + 1.3 * smoothstep(0.35, 0.75, vnoise(vec2(u * 0.9, v * 0.23) + 5.0)));
        // One petal to a cell a few centimetres across; from further off,
        // the share of the road they cover.
        float close = 1.0 - smoothstep(5.0, 17.0, dcam);
        float one = 0.0;
        if (close > 0.0) {
            vec2 cq = vec2(u, v) * 17.0;
            vec2 pc = floor(cq);
            float h1 = hash12(pc + 0.7);
            if (h1 <= drifts) {
                vec2 off = fract(cq) - 0.5 - (vec2(hash12(pc + 3.3), hash12(pc + 9.1)) - 0.5) * 0.62;
                one = smoothstep(0.24, 0.16, length(off * vec2(1.0, 0.7 + 0.8 * h1)));
            }
        }
        float petals = mix(drifts * 0.3, one, close) * under * (1.0 - 0.8 * smoothstep(3.7, 4.6, a));
#ifdef LAKESIDE
        // (Leaves, from lemon to rust.)
        vec3 shed = mix(vec3(0.55, 0.31, 0.03), vec3(0.4, 0.13, 0.02), hash12(floor(vec2(u, v) * 17.0) + 5.7) * close);
        col = mix(col, shed * (0.8 + 0.4 * fine), clamp(petals, 0.0, 0.92));
#else
        col = mix(col, vec3(0.84, 0.42, 0.55) * (0.85 + 0.3 * fine), clamp(petals, 0.0, 0.92));
#endif
    }
    // After dark the lanterns strung overhead light the road in pools.
    float pools = under * u_night;
#endif
    float tarmac = 1.0 - smoothstep(3.0, 3.3, a);
    // Rain darkens the surface and leaves puddles that mirror the sky.
    float puddle = u_wet > 0.0 ? u_wet * tarmac * smoothstep(0.58, 0.7, fbm(vec2(u * 0.7, v * 0.09) + 11.0)) : 0.0;
    col *= 1.0 - 0.42 * u_wet * (1.0 - smoothstep(3.6, 4.2, a));

    vec3 up = vec3(0.0, 1.0, 0.0);
    vec3 n = normalize(vec3((g - 0.5) * 0.1 * tarmac, 1.0, (fine - 0.5) * 0.06 * tarmac));
    float vis = sun_vis(v_pos, up);
#ifdef JAPAN
    if (under > 0.0) vis = max(vis, dapple(w) * under * u_sm.x);
#endif
    vec3 lit = shade(col, up, 1.0, vis) + col * lamp_light(v_pos, up);
#ifdef JAPAN
    if (pools > 0.0) {
        float from = v - (under > 0.0 && v > u_avenue.x - 1.0 && v < u_avenue.y + 1.0 ? u_avenue.x : u_avenue.z);
        float along = (fract(from / 44.0) - 0.5) * 44.0;
        lit += (col + 0.012) * vec3(1.0, 0.5, 0.22) * pools * (0.1 + 0.75 * exp(-(along * along + u * u * 0.6) * 0.018));
    }
#endif
    vec3 view = normalize(u_cam - v_pos);
    // Low sun glares off the road surface.
    vec3 h = normalize(view + u_sun);
    float fres = 0.04 + 0.96 * pow(1.0 - max(dot(view, up), 0.0), 5.0);
    float rough = mix(60.0, 600.0, u_wet);
    float spec = pow(max(dot(n, h), 0.0), rough);
    lit += u_sun_col * vis * spec * fres * (1.1 + 7.0 * u_wet) * (tarmac * (1.0 - 0.5 * painted) + 0.1);
    // The headlight catches the paint.
    lit += paint * lamp_light(v_pos, up) * painted * 1.5;
    if (u_wet > 0.0) {
        vec2 rip = vec2(vnoise(vec2(u, v) * 2.5 + u_time * 0.5), vnoise(vec2(v, u) * 2.5 - u_time * 0.4)) - 0.5;
        // Rings spreading where drops land: two overlapping layers of cells,
        // each drop at a random spot in its cell, of its own size and pace,
        // and some cells left dry for a while, so they never line up.
        vec2 ring_n = vec2(0.0);
        for (int layer = 0; layer < 2; layer++) {
            vec2 q = vec2(u, v) * (layer == 0 ? 1.3 : 1.75) + float(layer) * vec2(0.37, 0.71);
            vec2 cell = floor(q);
            float t = u_time * 1.4 * (0.8 + 0.4 * hash12(cell + 1.3)) + hash12(cell) * 7.0;
            float drop = floor(t);
            float ph = fract(t);
            vec2 at = vec2(hash12(cell + drop * 0.173 + 3.1), hash12(cell + drop * 0.291 + 7.7)) - 0.5;
            vec2 rc = fract(q) - 0.5 - at * 0.3;
            float size = 0.33 * (0.65 + 0.35 * hash12(cell + drop * 0.37 + 5.5));
            float wet = step(0.3, hash12(cell + drop * 0.131 + 9.2));
            float ring = sin(clamp((length(rc) - ph * size) * 40.0, -3.14, 3.14)) * (1.0 - ph) * wet;
            ring_n += ring * rc;
        }
        ring_n *= near;
        vec3 nrm = normalize(vec3(rip.x * 0.1 * (1.0 - puddle * 0.7) + ring_n.x * 0.6, 1.0, rip.y * 0.1 + ring_n.y * 0.6));
        vec3 r = reflect(-view, nrm);
        r.y = abs(r.y);
        float fr = 0.04 + 0.96 * pow(1.0 - max(dot(view, nrm), 0.0), 5.0);
        lit = mix(lit, sky_color(r), clamp(fr * (0.55 * u_wet * tarmac + 0.6 * puddle) + 0.25 * puddle, 0.0, 1.0));
    }
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// Trees' levels of detail dissolve into one another instead of switching
/// from one frame to the next: when a tree crosses its own distance to the
/// next level, both are drawn for a moment, each in a share of the pixels
/// that slides from one to the other (`split_scattered` keeps track of each
/// tree's progress). `LOD_FADE` turns it on in the object shaders (only
/// trees in the middle of a change need it: it costs the early depth test).
pub const LOD_FADE: &str = "#define LOD_FADE\n";
/// The terrain shader for the distant land (`FAR_LAND`).
pub const FAR_LAND: &str = "#define FAR_LAND\n";

/// Whether this pixel belongs to this level, given (share faded in, share
/// faded out). Every level uses the same fine pattern, so two levels
/// changing places share the pixels out exactly, without gaps or overlaps.
pub const LOD_FS: &str = r#"
// A 4 x 4 ordered pattern: an even, fine screen with no grain to it.
const float LOD_ORDER[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
                                      3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
bool lod_keep(vec2 fade) {
    ivec2 q = ivec2(gl_FragCoord.xy) & 3;
    float t = (LOD_ORDER[q.y * 4 + q.x] + 0.5) / 16.0;
    return t >= 1.0 - fade.x && t < 1.0 - fade.y;
}
"#;

/// Distant trees as cards (after `NOISE` and `WIND`): a picture
/// of the tree (`impostor.rs`) that turns about its trunk to face the
/// camera, or for its shadow the sun, showing the two views baked nearest
/// to that direction. It sways like the tree's mesh. The constants match
/// `impostor.rs`.
pub const IMPOSTOR_VS: &str = r#"
const float IMP_FRAMES = 16.0;
const float IMP_GRID = 4.0;
const float IMP_HALF = 0.6;
const float IMP_BOTTOM = -0.05;
const float IMP_TOP = 1.15;
in vec2 a_corner;     // -1..1 across, 0..1 up
in vec4 i_pos_rot;
in vec2 i_scale;
in vec3 i_tint;
in vec2 i_lod;        // share faded in and out (as distant forest thins too)
uniform mat4 u_vp;
uniform vec3 u_eye;
uniform float u_obj_time;
uniform float u_wind;
uniform vec3 u_face;  // the sun's direction to face it (shadows); 0 to face the camera
out vec3 v_pos;
out vec2 v_uv0;
out vec2 v_uv1;
out float v_blend;
out vec3 v_tint;
out vec2 v_lod;
out vec3 v_rot;       // cos and sin of the tree's turn, and its height over width
out vec3 v_toward;    // towards the viewer across the ground, times the tree's width
void main() {
    vec3 base = i_pos_rot.xyz;
    vec2 wp = vec2(base.x + u_origin.x, u_origin.y - base.z);
    vec2 to = length(u_face) > 0.0 ? u_face.xz : u_eye.xz - base.xz;
    to = normalize(to + vec2(1.0e-6, 0.0));
    float phi = atan(to.x, to.y);
    // The direction it is seen from, in the tree's own frame, in views.
    float f = mod((phi - i_pos_rot.w) / 6.2831853 * IMP_FRAMES, IMP_FRAMES);
    float f0 = floor(f);
    float f1 = mod(f0 + 1.0, IMP_FRAMES);
    // Mostly one view, blending into the next only around halfway, so the
    // two hardly show at once (asymmetric crowns would look doubled).
    v_blend = smoothstep(0.3, 0.7, f - f0);
    vec2 uv = vec2(a_corner.x * 0.5 + 0.5, a_corner.y);
    v_uv0 = (vec2(mod(f0, IMP_GRID), floor(f0 / IMP_GRID)) + uv) / IMP_GRID;
    v_uv1 = (vec2(mod(f1, IMP_GRID), floor(f1 / IMP_GRID)) + uv) / IMP_GRID;
    float y = mix(IMP_BOTTOM, IMP_TOP, a_corner.y);
    vec3 right = vec3(to.y, 0.0, -to.x);
    vec3 p = right * a_corner.x * IMP_HALF * i_scale.x + vec3(0.0, y * i_scale.y, 0.0);
    // Sway as the tree's mesh does (OBJECT_VS).
    float ph = hash12(floor(wp * 0.5)) * 6.2832;
    float gust = gust_at(wp, u_obj_time);
    float sway = u_wind * y * y * ((0.35 + 0.9 * gust) * sway_at(u_obj_time, ph) + 1.1 * gust);
    p.x += sway * i_scale.y * 0.0066;
    p.z += sway * i_scale.y * 0.0042;
    v_pos = base + p;
    v_tint = i_tint;
    v_lod = i_lod;
    v_rot = vec3(cos(i_pos_rot.w), sin(i_pos_rot.w), i_scale.y / i_scale.x);
    v_toward = vec3(to.x, 0.0, to.y) * i_scale.x;
    gl_Position = u_vp * vec4(v_pos, 1.0);
}
"#;

/// A card's picture: colour, coverage, normal and foliage, decoded from
/// the premultiplied atlases (`impostor.rs`), the two views blended.
pub const IMPOSTOR_SURFACE: &str = r#"
const float IMP_DEPTH_HALF = 0.6;  // as IMP_HALF: depth is stored across the same span
uniform sampler2D u_imp_albedo;
uniform sampler2D u_imp_normal;
uniform sampler2D u_imp_depth;
in vec2 v_uv0;
in vec2 v_uv1;
in float v_blend;
in vec3 v_rot;
in vec3 v_toward;
// Coverage (alpha), colour, normal in render space, foliage (0..1), and
// how far in front of the card the surface stands (render space).
float imp_surface(out vec3 col, out vec3 n, out float leaf, out vec3 front) {
    vec4 a = mix(texture(u_imp_albedo, v_uv0), texture(u_imp_albedo, v_uv1), v_blend);
    vec4 b = mix(texture(u_imp_normal, v_uv0), texture(u_imp_normal, v_uv1), v_blend);
    float d = mix(texture(u_imp_depth, v_uv0).r, texture(u_imp_depth, v_uv1).r, v_blend);
    float inv = 1.0 / max(a.a, 1.0e-3);
    front = v_toward * (d * inv - 0.5) * 2.0 * IMP_DEPTH_HALF;
    col = a.rgb * inv;
    col *= col;
    vec3 m = b.rgb * inv * 2.0 - 1.0;
    leaf = clamp(b.a * inv, 0.0, 1.0);
    // Turned with the tree, and corrected for its height over width.
    m = vec3(v_rot.x * m.x + v_rot.y * m.z, m.y / v_rot.z, -v_rot.y * m.x + v_rot.x * m.z);
    n = normalize(m);
    return a.a;
}
"#;

pub const IMPOSTOR_FS: &str = r#"
uniform float u_a2c;  // 1: soft edges by coverage (multisampled); 0: cut out
in vec3 v_pos;
in vec3 v_tint;
in vec2 v_lod;
out vec4 frag;
void main() {
    vec3 col;
    vec3 n;
    float leaf;
    vec3 front;
    float cov = imp_surface(col, n, leaf, front);
    float edge = fwidth(cov);
    // (Left out only once the picture is read: what a neighbouring pixel
    // that has been left out reads is anyone's guess.)
    if (!lod_keep(v_lod)) discard;
    if (u_a2c > 0.5) {
        // Sharp, smooth edges at any size: coverage turned into samples.
        cov = (cov - 0.5) / max(edge, 1.0e-4) + 0.5;
        if (cov <= 0.0) discard;
    } else if (cov < 0.5) {
        discard;
    }
    col *= mix(vec3(1.0), v_tint, leaf);
    // Lit, shadowed and fogged where the leaves really are.
    vec3 p = v_pos + front;
    vec3 view = normalize(u_cam - p);
#ifdef JAPAN
    float vis = leaf_shadow(p, n) * cloud_shadow(p);
#else
    float vis = sun_vis(p, n);
#endif
    vec3 lamp = lamp_light(p, n);
    vec3 lit = mix(shade(col, n, 1.0, vis) + col * lamp,
                   foliage(col, n, view, vis, ambient(n), lamp), leaf);
#ifdef JAPAN
    float bloom = blossom(col) * leaf;
    if (bloom > 0.0) lit = mix(lit, blossom_light(col, n, view, vis, lamp), bloom);
#endif
#ifdef OTHERWORLD
    // The beads of light in the picture are the brightest of its colours.
    vec2 w = world_xz(v_pos);
    float bright = max(col.r, max(col.g, col.b));
    lit += col * (1.0 - leaf) * smoothstep(0.34, 0.6, bright) * (0.25 + 3.4 * u_life);
    lit += col * leaf * u_life * (0.2 + 0.2 * sin(u_time * 0.5 + w.x * 0.05 + w.y * 0.04));
#endif
    frag = out_col(apply_fog(lit, p));
    frag.a = clamp(cov, 0.0, 1.0);
}
"#;

/// A card's shadow: its outline, facing the sun.
pub const IMPOSTOR_DEPTH_FS: &str = r#"
void main() {
    vec3 col;
    vec3 n;
    float leaf;
    vec3 front;
    if (imp_surface(col, n, leaf, front) < 0.5) discard;
}
"#;

/// Wind for trees and grass (after `NOISE`): it comes in gusts, a field of
/// stronger and calmer air drifting across the land, and sways at speeds
/// that drift too, so nothing settles into a loop.
pub const WIND: &str = r#"
// 0 calm .. 1 in a gust, at world position `w` (metres) and time `t`.
float gust_at(vec2 w, float t) {
    float g = 0.65 * vnoise(w * 0.012 - vec2(t * 0.21, t * 0.07))
            + 0.35 * vnoise(w * 0.037 - vec2(t * 0.43, -t * 0.11) + 13.0);
    return smoothstep(0.2, 0.85, g);
}
// A sway about -1..1 that never repeats exactly: two swings whose speeds
// wander slowly.
float sway_at(float t, float ph) {
    return 0.65 * sin(t * 1.1 + ph + 0.8 * sin(t * 0.13 + ph))
         + 0.35 * sin(t * 1.9 + ph * 2.3 + 1.1 * sin(t * 0.07 + ph * 1.7));
}
"#;

pub const OBJECT_VS: &str = r#"
in vec3 a_pos;
in vec3 a_nrm;
in vec3 a_col;
in float a_mat;
in vec4 i_pos_rot;
in vec2 i_scale;
in vec3 i_tint;
uniform mat4 u_vp;
uniform float u_obj_time;
uniform float u_wind;
out vec3 v_pos;
out vec3 v_nrm;
out vec3 v_col;
out float v_mat;
out float v_h;
out vec2 v_tex;
#ifdef LOD_FADE
in vec2 i_lod;
out vec2 v_lod;
#endif
void main() {
    vec3 ap = a_pos;
    vec3 an = a_nrm;
    // Smoke (material 8): each puff carries where it leaves the chimney
    // (in its normal) and when (in its colour), and rises, drifts, swells
    // and thins away, over and over.
    // A windmill's sails (material 0.05), turning about their hub.
    if (a_mat > 0.01 && a_mat < 0.1) {
        float a = -u_obj_time * 0.75 - i_pos_rot.w * 5.0;
        mat2 turn = mat2(cos(a), sin(a), -sin(a), cos(a));
        ap.xy = turn * (ap.xy - vec2(0.0, 13.6)) + vec2(0.0, 13.6);
        an.xy = turn * an.xy;
    }
    if (a_mat > 7.5 && a_mat < 9.5) {
        float t = fract(u_obj_time * 0.07 + a_col.r);
        float size = (0.45 + 1.7 * t) * (1.0 - smoothstep(0.65, 1.0, t));
        ap = a_nrm + vec3(1.2 * t * t, 6.0 * t, 0.5 * t) + a_pos * size;
        an = normalize(a_pos);
    }
#ifdef OTHERWORLD
    // The jellies of its air (material 12): the bell closes and opens, the
    // stroke running on down the frills and tendrils, which trail behind.
    if (a_mat > 11.5) {
        float t = u_obj_time * 1.15 + i_scale.x * 40.0;
        float down = max(-a_pos.y, 0.0);
        float stroke = sin(t - 1.2 * (1.0 - a_pos.y));
        ap.xz *= 1.0 + 0.11 * stroke * (1.0 - smoothstep(0.55, 1.0, a_pos.y)) * exp(-down * 0.7);
        ap.y *= 1.0 - 0.06 * sin(t);
        ap.x += 0.17 * down * sin(t * 0.5 - down * 1.5 + a_pos.z * 1.2);
        ap.z += 0.17 * down * cos(t * 0.43 - down * 1.3 + a_pos.x * 1.2);
    }
#endif
    float c = cos(i_pos_rot.w);
    float s = sin(i_pos_rot.w);
    vec3 p = vec3(ap.x * i_scale.x, ap.y * i_scale.y, ap.z * i_scale.x);
    p = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
    // Trees sway gently, more towards the top, leaning further and swaying
    // harder as gusts pass, and their leaves flutter. Each tree's timing
    // comes from where it stands in the world, so it never jumps.
    vec2 wp = vec2(i_pos_rot.x + u_origin.x, u_origin.y - i_pos_rot.z);
    float ph = hash12(floor(wp * 0.5)) * 6.2832;
    float gust = gust_at(wp, u_obj_time);
    float sway = u_wind * ap.y * ap.y
        * ((0.35 + 0.9 * gust) * sway_at(u_obj_time, ph) + 1.1 * gust);
    p.x += sway * i_scale.y * 0.0066;
    p.z += sway * i_scale.y * 0.0042;
    vec3 n = vec3(c * an.x + s * an.z, an.y, -s * an.x + c * an.z);
    n = normalize(n / vec3(i_scale.x, i_scale.y, i_scale.x));
#ifndef CALM_LEAVES
    if (a_mat > 4.5 && u_wind > 0.0) {
        float fl = sin(u_obj_time * 3.1 + a_pos.x * 37.0 + a_pos.z * 29.0 + ph * 3.0)
                 + sin(u_obj_time * 4.7 + a_pos.y * 41.0 + ph);
        p += n * fl * 0.0055 * i_scale.x * u_wind * (0.3 + 1.2 * gust);
    }
#endif
    v_pos = p + i_pos_rot.xyz;
    v_nrm = n;
    v_col = a_mat > 7.5 && a_mat < 9.5 ? vec3(0.5, 0.5, 0.5) : a_col.r < 0.0 ? -a_col * i_tint : a_col;
    v_mat = a_mat;
    v_h = a_pos.y;
    // Where on its surface a point of a house is, in metres: along it, and
    // up it (`house_stuff`).
    v_tex = vec2(0.0);
    if (a_mat > 0.1 && a_mat < 0.5) {
        vec3 along = abs(a_nrm.y) > 0.99 ? vec3(1.0, 0.0, 0.0) : normalize(vec3(a_nrm.z, 0.0, -a_nrm.x));
        v_tex = vec2(dot(a_pos, along), dot(a_pos, cross(a_nrm, along)));
    }
#ifdef LOD_FADE
    v_lod = i_lod;
#endif
#ifdef HAZE_OUT
    haze_out(v_pos);
#endif
#ifdef LEAF_OUT
    v_leaf = vec4(0.0);
    v_spray = vec2(0.0);
    if (a_mat > 5.3 && a_mat < 6.5) {
        v_mat = min(a_mat, 5.6);
        v_spray = spray_place(a_mat, a_col, ph, i_scale.x);
        leaf_out(v_pos, n, v_col);
    }
#endif
    gl_Position = u_vp * vec4(v_pos, 1.0);
}
"#;

/// Materials (`a_mat`): 0 matt, 0.11 to 0.49 what houses are built
/// of (`house_stuff`), 0.55 to 0.85 the coast's tiles, pavement, limestone,
/// painted tower, plaster and shutters, 1 window (lit at night), 1.25 paper screen
/// (lit at night, matt by day), 2 lamp, 2.9 a bike's lacquered paint,
/// 3 glossy, 3.25 polished metal,
/// 4 reflector, 5 leaves, 7 fabric, 8 smoke.
pub const OBJECT_FS: &str = r#"
in vec3 v_pos;
in vec3 v_nrm;
in vec3 v_col;
in float v_mat;
in float v_h;
in vec2 v_tex;
#ifdef JAPAN
in vec4 v_leaf;
in vec2 v_spray;
#endif
#ifdef LOD_FADE
in vec2 v_lod;
#endif
out vec4 frag;
#ifndef OTHERWORLD
uniform float u_pixel;   // how many of the screen's pixels one here is wide
// How much of a pattern to show whose parts are `size` metres across, when
// a pixel covers `px` metres: it gives way to its average before it could
// shimmer (where it darkens its surface, to one as dark, so a house does not
// change as you ride up to it).
float seen(float size, float px) { return 1.0 - smoothstep(0.25, 0.7, px / size); }

// What the mountain houses are built of (`MAT_PLASTER` to `MAT_RUBBLE` in
// `mesh.rs`): the colour at `t` (metres along the surface and up it) for a
// surface painted `col`, turning `n` with its relief.
vec3 house_stuff(vec2 t, vec3 col, vec3 view, float far, inout vec3 n) {
    vec3 along = abs(n.y) > 0.99 ? vec3(1.0, 0.0, 0.0) : normalize(vec3(n.z, 0.0, -n.x));
    vec3 up = cross(n, along);
    // What a pixel covers along the surface and up it: about a thousandth of
    // how far off it is, and more the way the surface leans from you (and
    // more again in a lake's mirror, whose picture is smaller: finer than
    // its pixels, the stones would flicker as you ride).
    float facing = max(dot(view, n), 0.04);
    float lean = 1.0 / (facing * facing) - 1.0;
    vec2 g = vec2(dot(view, along), dot(view, up));
    g *= g / max(g.x * g.x + g.y * g.y, 1e-4);
    vec2 pp = far * 0.001 * u_pixel * sqrt(1.0 + g * lean);
    float px = max(pp.x, pp.y);
    float broad = vnoise(t * 0.55 + 7.3) * 0.6 + vnoise(t * 1.7) * 0.4;
    if (v_mat < 0.14) {
        // Plaster: trowelled by hand, streaked by rain, damp at its foot.
        float near = seen(0.09, px);
        float mid = seen(0.35, px);
        vec2 p = t * 5.5;
        float b = vnoise(p);
        n = normalize(n + (along * (b - vnoise(p + vec2(0.35, 0.0)))
                         + up * (b - vnoise(p + vec2(0.0, 0.35)))) * 0.2 * mid);
        col *= 1.0 + 0.2 * (broad - 0.5) + 0.1 * (b - 0.5) * mid + 0.12 * (vnoise(t * 24.0) - 0.5) * near;
        float streak = smoothstep(0.62, 0.95, vnoise(vec2(t.x * 3.1, t.y * 0.3)));
        col *= 1.0 - 0.16 * streak * seen(0.3, px);
        float damp = 1.0 - smoothstep(0.3, 1.0 + 0.7 * broad, t.y);
        return mix(col, col * vec3(0.66, 0.65, 0.56), damp * 0.8);
    }
    if (v_mat < 0.2) {
        // Boards: each its own shade, with its grain, darker in the joints
        // and silvered where the weather reaches it.
        const float W = 0.23;
        float id = floor(t.x / W);
        float f = fract(t.x / W);
        float k = seen(W, pp.x);
        float h = hash12(vec2(id, 3.7));
        float edge = min(f, 1.0 - f) * W;
        float grain = vnoise(vec2(t.x * 42.0, t.y * 1.9 + id * 9.1)) * 0.6
                    + vnoise(vec2(t.x * 90.0, t.y * 4.3 + id * 5.3)) * 0.4;
        float weather = smoothstep(0.35, 0.8, broad + 0.35 * (h - 0.5) * k);
        col = mix(col, vec3(dot(col, vec3(0.45, 0.4, 0.15))) * vec3(1.45, 1.32, 1.18), weather * 0.5);
        col *= 1.0 + 0.62 * (h - 0.45) * k;
        col *= 1.0 + 0.6 * (grain - 0.5) * seen(0.045, pp.x);
        // Two lengths of board meet somewhere up the wall.
        float butt = abs(fract((t.y + h * 7.0) / 2.9) - 0.5) * 2.9;
        float gap = 1.0 - smoothstep(0.008, 0.02 + pp.x, min(edge, butt));
        n = normalize(n + along * (f - 0.5) * 0.22 * k);
        return col * mix(0.9, 1.0 - 0.68 * gap, k);
    }
    if (v_mat < 0.26) {
        // Logs: round, moss and lime in the seams between.
        const float H = 0.3;
        float id = floor(t.y / H);
        float f = fract(t.y / H) * 2.0 - 1.0;
        float k = seen(H, pp.y);
        float h = hash12(vec2(id, 11.3));
        float grain = vnoise(vec2(t.x * 1.3 + id * 7.7, t.y * 40.0)) * 0.6
                    + vnoise(vec2(t.x * 3.7 + id * 3.1, t.y * 85.0)) * 0.4;
        col *= (0.86 + 0.3 * broad) * (1.0 + 0.45 * (h - 0.5) * k);
        col *= 1.0 + 0.6 * (grain - 0.5) * seen(0.05, pp.y);
        float seam = smoothstep(0.78, 0.97, abs(f));
        n = normalize(n + up * f * 0.95 * k);
        return col * mix(0.92, 1.0 - 0.62 * seam, k);
    }
    if (v_mat < 0.32) {
        // Shingles: split by hand, no two the same grey, in courses that
        // shade the one below; lichen where they stay damp.
        const float H = 0.3;
        float row = floor(t.y / H);
        float f = fract(t.y / H);
        float x = t.x / 0.21 + hash12(vec2(row, 1.9)) * 9.0;
        x += 0.28 * sin(x * 1.7 + row);
        float id = floor(x);
        float s = fract(x);
        float k = seen(0.21, px);
        float h = hash12(vec2(id, row) + 0.5);
        float grain = vnoise(vec2(x * 7.0, t.y * 2.2 + h * 30.0));
        col *= 1.0 + 0.85 * (h - 0.45) * k;
        col = mix(col, col * vec3(1.18, 0.98, 0.8), hash12(vec2(row, id)) * 0.6 * k);
        col *= 1.0 + 0.5 * (grain - 0.5) * seen(0.05, px);
        // Streaks the rain has washed down the roof: what still shows of it
        // seen along its slope.
        float wash = vnoise(vec2(t.x * 2.6, t.y * 0.35)) * 0.6 + vnoise(vec2(t.x * 6.5 + 4.0, t.y * 0.5)) * 0.4;
        col *= 1.0 + 0.75 * (wash - 0.5) * seen(0.2, pp.x);
        // The foot of a shingle is uneven, and shades the course below it.
        float foot = f + 0.12 * (h - 0.5);
        float shade = smoothstep(0.76, 0.98, foot) * 0.55;
        float split = 1.0 - smoothstep(0.03, 0.09 + px * 4.0, min(s, 1.0 - s));
        n = normalize(n + up * (f - 0.6) * 0.3 * seen(H, pp.y) + along * (h - 0.5) * 0.2 * k);
        col *= mix(0.9, 1.0 - shade, seen(H, pp.y)) * mix(0.93, 1.0 - 0.5 * split, k);
        float lichen = smoothstep(0.55, 0.8, broad + 0.25 * (h - 0.5) * k);
        return mix(col, vec3(0.13, 0.145, 0.07), lichen * 0.45);
    }
    if (v_mat > 0.455 && v_mat < 0.48) {
        // Squared stone in courses, seen from across a lake: blocks each
        // of their own shade, walls weathered in great patches, streaked
        // by the rain and green towards the water.
        const float H = 0.62;
        float row = floor(t.y / H);
        float f = fract(t.y / H);
        float w = 0.9 + 0.5 * hash12(vec2(row, 5.1));
        float x = t.x / w + hash12(vec2(row, 8.3)) * 9.0;
        float id = floor(x);
        float s = fract(x);
        float k = seen(H, px);
        float h = hash12(vec2(id, row) + 0.5);
        float great = vnoise(t * 0.17 + 3.0) * 0.6 + vnoise(t * 0.47 + 11.0) * 0.4;
        vec3 c = col * (0.62 + 0.76 * great) * (1.0 + 0.6 * (h - 0.48) * k);
        c = mix(c, c * vec3(1.16, 0.98, 0.76), smoothstep(0.35, 0.75, vnoise(t * 0.11 + 27.0)));
        float streak = smoothstep(0.55, 0.9, vnoise(vec2(t.x * 0.85, t.y * 0.07 + 5.0)));
        c *= 1.0 - 0.34 * streak;
        float damp = 1.0 - smoothstep(4.0, 9.5, t.y + 5.0 * (great - 0.5));
        c = mix(c, vec3(0.13, 0.14, 0.07), damp * 0.5);
        float e = min(min(f, 1.0 - f) * H, min(s, 1.0 - s) * w);
        c *= 1.0 - 0.42 * (1.0 - smoothstep(0.02, 0.05 + 0.6 * px, e)) * seen(H, px * 0.7);
        c *= 0.86 + 0.28 * mix(0.5, vnoise(t * 7.0), seen(0.15, px));
        n = normalize(n + (along * (s - 0.5) + up * (f - 0.5)) * 0.25 * k);
        return c;
    }
    if (v_mat < 0.4) {
        if (v_mat > 0.38) {
            t *= 0.42;
            pp *= 0.42;
            px *= 0.42;
        }
        // Clay tiles: rounded, in courses, some paler, some burnt dark.
        const float W = 0.26;
        const float H = 0.38;
        float row = floor(t.y / H);
        float f = fract(t.y / H);
        float id = floor(t.x / W);
        float s = fract(t.x / W);
        float k = seen(W, px);
        float h = hash12(vec2(id, row) + 0.5);
        col *= 1.0 + 0.75 * (h - 0.45) * k;
        col = mix(col, col * vec3(0.8, 0.95, 1.05), hash12(vec2(row, id)) * 0.5 * k);
        n = normalize(n + along * cos(s * 3.14159) * -0.75 * seen(W, pp.x) + up * (f - 0.6) * 0.2 * k);
        float ku = seen(W, pp.x);
        col *= mix(0.95, 1.0 - 0.5 * smoothstep(0.8, 1.0, f), seen(H, pp.y));
        col *= mix(0.92, 0.4 + 0.6 * smoothstep(0.02, 0.14, min(s, 1.0 - s)), ku);
        col *= 1.0 + 0.5 * (vnoise(vec2(t.x * 2.2, t.y * 0.4)) - 0.5) * seen(0.25, pp.x);
        col *= 0.88 + 0.24 * vnoise(t * 11.0);
        float moss = smoothstep(0.6, 0.85, broad);
        return mix(col, vec3(0.12, 0.12, 0.06), moss * 0.35);
    }
    if (v_mat > 0.48) {
        // Thatch: straws combed down the roof, laid in thick coats, bleached
        // where the sun gets at it and mossy where it does not.
        float comb = vnoise(vec2(t.x * 9.0, t.y * 0.8)) * 0.5 + vnoise(vec2(t.x * 24.0 + 3.0, t.y * 1.7)) * 0.5;
        float straw = vnoise(vec2(t.x * 62.0, t.y * 3.1));
        float coat = fract((t.y + 0.22 * vnoise(vec2(t.x * 1.6, floor(t.y))) ) / 0.95);
        col *= 1.0 + 0.62 * (comb - 0.5) * seen(0.07, pp.x) + 0.6 * (straw - 0.5) * seen(0.03, pp.x);
        col *= mix(0.94, 1.0 - 0.34 * smoothstep(0.72, 0.98, coat), seen(0.4, pp.y));
        n = normalize(n + along * (comb - 0.5) * 0.7 * seen(0.09, pp.x) + up * (coat - 0.5) * 0.18 * seen(0.4, pp.y));
        col *= 0.74 + 0.52 * broad;
        float damp = smoothstep(0.58, 0.8, vnoise(t * 0.42 + 19.0));
        return mix(col, vec3(0.115, 0.125, 0.05), damp * 0.4);
    }
    if (v_mat > 0.425) {
        // Brick: laid by hand, each its own red, a few burnt blue, the
        // mortar pale between; stained in patches that show from far off.
        const float H = 0.105;
        const float W = 0.31;
        float row = floor(t.y / H);
        float f = fract(t.y / H);
        float x = t.x / W + 0.5 * mod(row, 2.0);
        float id = floor(x);
        float s = fract(x);
        float k = seen(H, px);
        float kw = seen(W, px);
        float h = hash12(vec2(id, row) + 0.5);
        float e = min(min(f, 1.0 - f) * H, min(s, 1.0 - s) * W);
        vec3 c = col * (1.0 + 0.7 * (h - 0.5) * kw);
        c = mix(c, vec3(0.13, 0.075, 0.075), step(0.86, hash12(vec2(row, id) + 2.5)) * 0.65 * kw);
        c = mix(c, c * vec3(1.18, 1.35, 1.3), hash12(vec2(id + 7.0, row)) * 0.6 * kw);
        c *= 1.0 + 0.3 * (vnoise(t * 17.0) - 0.5) * seen(0.09, px);
        float joint = 1.0 - smoothstep(0.004, 0.016 + 0.5 * px, e);
        n = normalize(n + (along * (s - 0.5) + up * (f - 0.5)) * 0.35 * k);
        c = mix(c, vec3(0.36, 0.31, 0.24), mix(0.14, joint * 0.8, k));
        float worn = vnoise(t * vec2(0.9, 0.6) + 3.0);
        c = mix(c, c * vec3(1.25, 1.3, 1.2), smoothstep(0.5, 0.85, worn) * 0.6);
        float damp = 1.0 - smoothstep(0.4, 1.3 + broad, t.y);
        return c * (0.72 + 0.56 * broad) * (1.0 - 0.3 * damp);
    }
    // Rubble: stones of all widths in uneven courses, pale mortar between.
    const float H = 0.33;
    vec2 q = t + 0.1 * vec2(vnoise(t * 2.3) - 0.5, vnoise(t * 2.3 + 31.0) - 0.5);
    float row = floor(q.y / H);
    float f = fract(q.y / H);
    float w = 0.36 + 0.3 * hash12(vec2(row, 5.1));
    float x = q.x / w + hash12(vec2(row, 8.3)) * 9.0;
    x += 0.24 * sin(x * 2.1 + row * 1.3);
    float id = floor(x);
    float s = fract(x);
    float k = seen(H, px);
    float h = hash12(vec2(id, row) + 0.5);
    float e = min(min(f, 1.0 - f) * H, min(s, 1.0 - s) * w);
    float stone = smoothstep(0.012, 0.05, e);
    vec3 c = col * (1.0 + 0.8 * (h - 0.45) * k);
    c = mix(c, c * vec3(1.2, 1.0, 0.78), hash12(vec2(row, id)) * k);
    c *= 0.8 + 0.4 * mix(0.5, vnoise(t * 13.0), seen(0.08, px));
    n = normalize(n + (along * (s - 0.5) * (1.0 - smoothstep(0.02, 0.14, min(s, 1.0 - s) * w))
                     + up * (f - 0.5) * (1.0 - smoothstep(0.02, 0.12, min(f, 1.0 - f) * H))) * 1.3 * k);
    c = mix(c, vec3(0.33, 0.31, 0.27), (1.0 - stone) * 0.75 * k);
    return c * (0.85 + 0.3 * broad);
}
#endif
void main() {
    vec3 n = normalize(v_nrm);
    vec3 view = normalize(u_cam - v_pos);
    vec3 col = v_col;
    // (A tree changing level is left out of its other level's pixels only
    // once its textures are read: a pixel left out sooner gives its
    // neighbours nothing to tell the size of theirs by.)
#ifdef JAPAN
    float bloom = 0.0;
    float vis;
    if (v_mat > 4.5 && v_mat < 6.5) {
        // Sprays of leaf or blossom, before anything else: what is cut away
        // is then never lit.
#ifdef LAKESIDE
        // (The castle's trees are only ever seen across the water.)
        float near = 1.0 - smoothstep(110.0, 320.0, length(v_pos - u_cam));
#else
        float near = 1.0 - smoothstep(45.0, 130.0, length(v_pos - u_cam));
#endif
        bloom = blossom(v_col);
        if (v_mat > 5.3) {
            vec4 spray = spray_at(v_spray);
#ifdef LOD_FADE
    if (!lod_keep(v_lod)) discard;
#endif
            float s = mix(0.5, spray.x, near);
            col *= mix(0.42 + 1.16 * s, 0.6 + 0.8 * s, bloom);
            // A spray's card, cut to the shape of what grows on it, by how
            // far out from its middle it is (see `SPRAY`); its light worked
            // out at its corners (`leaf_out`), all but the finest turns.
            if (clamp((v_mat - 5.4) * 5.0, 0.0, 1.0) > 0.12 + 1.25 * s) discard;
            float turned = dot(spray.yzw, u_sun) * near * v_leaf.a;
            vec3 light = max(v_leaf.rgb + u_sun_col * turned, v_leaf.rgb * 0.4);
            frag = out_col(apply_fog(col * light, v_pos));
            return;
        }
        vec3 gn = normalize(cross(dFdx(v_pos), dFdy(v_pos)) + vec3(0.0, 1.0e-9, 0.0));
        vec4 spray = sprays(v_pos, gn);
#ifdef LOD_FADE
    if (!lod_keep(v_lod)) discard;
#endif
        float s = mix(0.5, spray.x, near);
        col *= mix(0.42 + 1.16 * s, 0.6 + 0.8 * s, bloom);
        n = normalize(n + spray.yzw * near);
        // Ragged where a clump turns away from you: sprays against the sky,
        // not the straight edge of a triangle.
        if (abs(dot(gn, view)) < (0.72 - s) * 0.95 * near) discard;
        vis = leaf_shadow(v_pos, n) * cloud_shadow(v_pos);
    } else {
#ifdef LOD_FADE
    if (!lod_keep(v_lod)) discard;
#endif
        vis = sun_vis(v_pos, n);
    }
#elif defined(OTHERWORLD)
#ifdef LOD_FADE
    if (!lod_keep(v_lod)) discard;
#endif
    // Curtains of hanging leaf let the light through to one another: a
    // quick look at the shadows does for them.
    float vis = v_mat > 5.25 && v_mat < 5.75
        ? 0.7 + 0.3 * sun_shadow_fast(v_pos)
        : sun_vis(v_pos, n);
#else
#ifdef LOD_FADE
    if (!lod_keep(v_lod)) discard;
#endif
    float vis = sun_vis(v_pos, n);
#endif
    vec3 lamp = lamp_light(v_pos, n);
    vec3 lit;
#ifdef OTHERWORLD
    vec2 w = world_xz(v_pos);
    if (v_mat > 0.1 && v_mat < 0.5) {
        // Banded stone, moss on its ledges.
        float dcam = length(v_pos - u_cam);
        float detail = 1.0 - smoothstep(120.0, 700.0, dcam);
        col = banded_stone(v_pos, w, 1.0 - detail) * v_col;
        float grain = 0.5;
        if (detail > 0.0) {
            vec2 fc = abs(n.x) > abs(n.z) ? vec2(v_pos.z, v_pos.y) : vec2(v_pos.x, v_pos.y);
            grain = mix(0.5, vnoise(fc * vec2(0.5, 1.1)) * 0.55 + vnoise(fc * vec2(2.7, 4.1)) * 0.45, detail);
        }
        col *= 0.7 + 0.6 * grain;
        if (dcam < 60.0) {
            // Close by, the fine beds it was laid down in, and pits.
            float by = 1.0 - smoothstep(25.0, 60.0, dcam);
            vec2 fc = abs(n.x) > abs(n.z) ? vec2(v_pos.z, v_pos.y) : vec2(v_pos.x, v_pos.y);
            float beds = vnoise(vec2(fc.x * 0.7, v_pos.y * 7.0 + 1.5 * grain));
            float pits = vnoise(fc * vec2(9.0, 13.0));
            col *= mix(1.0, (0.62 + 0.55 * beds) * (0.75 + 0.4 * pits), by);
            grain = mix(grain, 0.5 * grain + 0.5 * beds, by);
        }
        float moss = smoothstep(0.55, 0.8, n.y + (grain - 0.5) * 0.3);
        col = mix(col, grass_albedo(vnoise(w * 0.03)) * (0.75 + 0.5 * grain), moss);
        n = normalize(n + (vec3(grain, 0.5, vnoise(v_pos.zy * 1.3)) - 0.5) * 0.35 * detail);
        lit = shade(col, n, 1.0, vis) + col * lamp;
    } else if (v_mat > 1.5 && v_mat < 2.1) {
        // Living light: a faint glow by day, breathing after dark, and
        // flaring as the rings of light pass it.
        float breath = 0.72 + 0.28 * sin(u_time * 0.8 + w.x * 0.13 + w.y * 0.09);
        lit = shade(v_col * 0.5, n, 1.0, vis) + v_col * (0.25 + 3.4 * u_life * breath);
        lit += v_col * pulse_wave(v_pos) * 5.0;
    } else if (v_mat > 2.1 && v_mat < 2.4) {
        // Crystal: clear faces, and light within that shows most where
        // you look through its edges.
        float rim = 1.0 - max(dot(view, n), 0.0);
        lit = shade(v_col * 0.7, n, 1.0, vis) + v_col * lamp;
        lit += v_col * u_sun_col * vis * pow(max(dot(view, -u_sun) * 0.5 + 0.5, 0.0), 2.0) * 0.8;
        vec3 h = normalize(view + u_sun);
        lit += u_sun_col * vis * pow(max(dot(n, h), 0.0), 160.0) * 2.5;
        lit += sky_color(reflect(-view, n)) * (0.05 + 0.8 * rim * rim * rim);
        float breath = 0.75 + 0.25 * sin(u_time * 0.55 + w.x * 0.2);
        lit += v_col * u_life * breath * (0.7 + 1.6 * rim) + v_col * pulse_wave(v_pos) * 6.0;
    } else
#else
    if (v_mat > 0.5 && v_mat < 0.95) {
        // The coast's stone, tiles, plaster and shutters. Their patterns
        // are laid on the face, across it (in the world, so they stay put
        // when the land's window moves on) and up it.
        float dcam = length(v_pos - u_cam);
        vec2 w = world_xz(v_pos);
        vec2 fc = vec2(abs(n.x) > abs(n.z) ? w.y : w.x, v_pos.y);
        if (v_mat < 0.6) {
            // Barrel tiles: ridges running up the slope, each tile a shade
            // of its own, dark in the channels between them.
            float detail = 1.0 - smoothstep(35.0, 110.0, dcam);
            float old = vnoise(w * 0.6) * 0.6 + vnoise(w * 2.3) * 0.4;
            col *= 0.72 + 0.56 * old;
            float fl = length(n.xz);
            if (detail > 0.0 && fl > 0.05) {
                vec2 t = vec2(-n.z, n.x) / fl;
                float u = dot(w, vec2(t.x, -t.y)) / 0.3;
                float row = v_pos.y / (0.36 * fl);
                float ridge = cos(u * 6.2832);
                float own = hash12(floor(vec2(u + 0.5, row)));
                float lip = smoothstep(0.0, 0.16, fract(row));
                col *= 1.0 + detail * ((own - 0.5) * 0.6 + 0.3 * ridge - 0.12 - 0.4 * (1.0 - lip));
                n = normalize(n - vec3(t.x, 0.0, t.y) * sin(u * 6.2832) * 0.55 * detail);
            }
        } else if (v_mat < 0.64) {
            // The villages' raised pavement, flagged as the ground is.
            col = flagstones(w, vnoise(w * 0.05), vnoise(w * 0.7), vnoise(w * 7.0), dcam);
        } else if (v_mat < 0.7) {
            // Limestone: beds a metre or two thick with dark joints between
            // them, broken by cracks, rough close to.
            float detail = 1.0 - smoothstep(90.0, 480.0, dcam);
            if (detail > 0.0) {
                float warp = vnoise(fc * vec2(0.09, 0.2));
                float bed = vnoise(vec2(fc.x * 0.05, fc.y * 0.85 + warp * 2.0));
                float grain = vnoise(fc * vec2(0.8, 1.5)) * 0.6 + vnoise(fc * 3.7) * 0.4;
                float crack = smoothstep(0.07, 0.0, abs(vnoise(fc * vec2(0.42, 0.13) + 7.0) - 0.5));
                float wall = 1.0 - smoothstep(0.55, 0.8, n.y);
                col *= 1.0 + detail * ((0.75 * (bed - 0.5) - 0.35 * crack) * wall + 0.55 * (grain - 0.5));
                n = normalize(n + (vec3(grain, bed, vnoise(fc.yx * 1.1)) - 0.5) * vec3(0.5, 0.7, 0.5) * detail);
            }
        } else if (v_mat < 0.8) {
            // Painted plaster: faded in patches, streaked by the rain, damp
            // at its foot, and here and there fallen from the stones.
            float detail = 1.0 - smoothstep(60.0, 200.0, dcam);
            // (Round a tower, along one line across the world: no seam.)
            bool tower = v_mat < 0.735;
            if (tower) fc.x = 0.8 * (w.x + 0.7 * w.y);
            float big = vnoise(fc * vec2(0.4, 0.55));
            float streak = vnoise(vec2(fc.x * 2.1, fc.y * 0.2));
            col *= 1.0 + 0.3 * (big - 0.5) + 0.26 * (streak - 0.5) * (0.4 + 0.6 * detail);
            float damp = 1.0 - smoothstep(0.3, 1.2 + 1.8 * streak, v_h);
            col = mix(col, col * vec3(0.66, 0.6, 0.5), damp * 0.7);
            if (detail > 0.0) {
                float grain = vnoise(fc * 5.0) * 0.6 + vnoise(fc * 13.0) * 0.4;
                float off = vnoise(fc * 0.75 + 11.0) * 0.62 + vnoise(fc * 2.6 + 3.0) * 0.38 + 0.07 * damp;
                float bare = tower ? 0.0 : smoothstep(0.75, 0.765, off) * detail;
                col *= 1.0 + 0.2 * (grain - 0.5) * detail;
                // The broken edge of the plaster, in shadow.
                col *= 1.0 - 0.3 * smoothstep(0.72, 0.75, off) * (tower ? 0.0 : 1.0 - bare) * detail;
                if (bare > 0.0) {
                    vec2 q = fc / vec2(0.52, 0.27);
                    q.x += 0.5 * mod(floor(q.y), 2.0);
                    vec2 e = abs(fract(q) - 0.5);
                    float joint = max(smoothstep(0.43, 0.48, e.x), smoothstep(0.38, 0.46, e.y));
                    vec3 rubble = vec3(0.4, 0.32, 0.22) * (0.65 + 0.6 * hash12(floor(q))) * (0.7 + 0.6 * grain);
                    col = mix(col, rubble * (1.0 - 0.45 * joint), bare);
                }
                n = normalize(n + (vec3(grain, 0.5, vnoise(fc.yx * 4.1)) - 0.5) * 0.22 * detail);
            }
        } else {
            // Louvred shutters: slats, their paint worn.
            float detail = 1.0 - smoothstep(14.0, 50.0, dcam);
            float slat = fract(v_h / 0.085);
            col *= 0.8 + 0.4 * vnoise(fc * vec2(3.0, 1.1));
            col *= 1.0 + detail * (0.55 * slat - 0.4);
        }
        lit = shade(col, n, 1.0, vis) + col * lamp;
    } else
    if (v_mat > 0.1 && v_mat < 0.5) {
        col = house_stuff(v_tex, col, view, length(u_cam - v_pos), n);
        lit = shade(col, n, 1.0, vis) + col * lamp;
    } else
#endif
    if (v_mat > 7.5) {
        // Smoke: soft, lit mostly by the sky, a little by the sun.
        lit = v_col * (ambient(n) * 1.15 + u_sun_col * vis * max(dot(n, u_sun) * 0.5 + 0.5, 0.0) * 0.55);
    } else if (v_mat > 6.5) {
        // Fabric: matt, with a soft sheen as it turns away from you. (By the
        // lake sails and flags are one sheet, lit on the side you see: two
        // back to back flicker through each other from afar.)
#ifdef LAKESIDE
        if (dot(n, view) < 0.0) n = -n;
#endif
        lit = shade(col, n, 1.0, vis) + col * lamp;
        float rim = pow(1.0 - max(dot(view, n), 0.0), 2.5);
        lit += (u_sun_col * vis * max(dot(n, u_sun), 0.0) * 0.5 + ambient(n)) * rim * (0.08 + col * 0.5);
#ifdef LAKESIDE
        // The sun shines through it from behind.
        lit += col * u_sun_col * vis * max(-dot(n, u_sun), 0.0) * 0.55;
#endif
    } else if (v_mat > 4.5) {
        // Leaves (see `FOLIAGE`).
#ifdef JAPAN
        if (bloom >= 1.0) {
            lit = blossom_light(col, n, view, vis, lamp);
        } else if (bloom > 0.0) {
            lit = mix(foliage(col, n, view, vis, ambient(n), lamp),
                      blossom_light(col, n, view, vis, lamp), bloom);
        } else {
            lit = foliage(col, n, view, vis, ambient(n), lamp);
        }
#else
        lit = foliage(v_col, n, view, vis, ambient(n), lamp);
#endif
#ifdef OTHERWORLD
        // Its leaves hold some of the day's light.
        lit += v_col * u_life * (0.2 + 0.2 * sin(u_time * 0.5 + w.x * 0.05 + w.y * 0.04));
#endif
    } else {
        lit = shade(v_col, n, 1.0, vis) + v_col * lamp;
        vec3 h = normalize(view + u_sun);
        float gloss = v_mat > 2.5 && v_mat < 3.5 ? 1.0 : 0.0;
        float fres = 0.04 + 0.96 * pow(1.0 - max(dot(view, n), 0.0), 5.0);
        lit += u_sun_col * vis * (0.06 + gloss * 0.9) * pow(max(dot(n, h), 0.0), 30.0 + gloss * 90.0);
        lit += sky_color(reflect(-view, n)) * fres * gloss * 0.35;
        if (v_mat > 1.35 && v_mat < 1.5) {
            // A balloon's cloth: lit through by its burner after dark.
            lit += v_col * vec3(1.5, 0.9, 0.5) * u_night * 0.4;
        } else if (v_mat > 1.1 && v_mat < 1.5) {
            // Paper screens: matt by day, lit warm from inside after dark.
            lit += vec3(1.0, 0.7, 0.36) * u_night * 0.8;
        } else if (v_mat > 0.5 && v_mat < 1.5) {
            // Windows mirror the sky by day and glow warm after dark.
            lit = mix(lit, sky_color(reflect(-view, n)), 0.35 * (1.0 - u_night));
            lit += vec3(1.0, 0.62, 0.25) * u_night * 0.9;
        } else if (v_mat > 1.5 && v_mat < 2.5) {
            lit += v_col * (1.5 + 10.0 * u_night);
        } else if (v_mat > 3.5) {
            // Reflectors throw the headlight straight back.
            lit += v_col * lamp * 14.0;
        }
    }
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// The rider and the race bike (`figure.rs`), bent by their bones: the
/// four colours a vertex's mask picks from, and how it is lit, are flat.
pub const FIGURE_VS: &str = r#"
in vec3 a_pos;
in vec3 a_nrm;
in vec4 a_tan;
in vec2 a_uv;
in vec4 a_bones;
in vec4 a_weights;
in vec2 a_kind;
uniform mat4 u_vp;
uniform mat4 u_bones[49];
uniform vec3 u_slots[12];
out vec3 v_pos;
out vec3 v_nrm;
out vec4 v_tan;
out vec2 v_uv;
out float v_kind;
flat out vec3 v_slot0;
flat out vec3 v_slot1;
flat out vec3 v_slot2;
flat out vec3 v_slot3;
void main() {
    mat4 m = u_bones[int(a_bones.x)] * a_weights.x;
    if (a_weights.x < 0.999) {
        m += u_bones[int(a_bones.y)] * a_weights.y
           + u_bones[int(a_bones.z)] * a_weights.z
           + u_bones[int(a_bones.w)] * a_weights.w;
    }
    vec4 p = m * vec4(a_pos, 1.0);
    v_pos = p.xyz;
    v_nrm = normalize(mat3(m) * a_nrm);
    v_tan = vec4(mat3(m) * a_tan.xyz, a_tan.w);
    v_uv = a_uv;
    v_kind = a_kind.y;
    int s = int(a_kind.x + 0.5) * 4;
    v_slot0 = u_slots[s];
    v_slot1 = u_slots[s + 1];
    v_slot2 = u_slots[s + 2];
    v_slot3 = u_slots[s + 3];
#ifdef HAZE_OUT
    haze_out(v_pos);
#endif
    gl_Position = u_vp * p;
    // Gloves (kind 6) not worn: folded away.
    if (a_kind.y > 5.5 && u_slots[4].x < 0.0) gl_Position = vec4(0.0, 0.0, -2.0, 1.0);
}
"#;

/// Lights a figure by its maps: roughness and metalness, with the sun as a
/// soft highlight and the sky and ground mirrored in what is smooth. Kinds:
/// 0 plain, 1 skin, 2 cloth, 3 lacquer (a clear coat over its paint),
/// 4 a lamp, 5 a mirrored lens.
pub const FIGURE_FS: &str = r#"
in vec3 v_pos;
in vec3 v_nrm;
in vec4 v_tan;
in vec2 v_uv;
in float v_kind;
flat in vec3 v_slot0;
flat in vec3 v_slot1;
flat in vec3 v_slot2;
flat in vec3 v_slot3;
uniform sampler2D u_fig_colour;
uniform sampler2D u_fig_surface;
uniform sampler2D u_fig_mask;
out vec4 frag;

// What a surface mirrors along `r`: the sky above, the ground below, more
// spread out the rougher it is.
vec3 surroundings(vec3 r, float rough) {
    vec3 below = ambient(vec3(0.0, -1.0, 0.0)) * 0.75;
    float blur = 0.04 + 0.6 * rough;
    vec3 above = mix(sky_color(vec3(r.x, max(r.y, 0.02), r.z)), ambient(vec3(0.0, 1.0, 0.0)), rough * rough);
    return mix(below, above, smoothstep(-blur, blur, r.y));
}
// The sun's highlight: how much of its light comes back this way (GGX).
float glint(vec3 n, vec3 v, vec3 l, float rough) {
    vec3 h = normalize(v + l);
    float a = max(rough * rough, 0.006);
    float a2 = a * a;
    float nh = max(dot(n, h), 0.0);
    float nv = max(dot(n, v), 0.05);
    float nl = max(dot(n, l), 0.0);
    float d = nh * nh * (a2 - 1.0) + 1.0;
    float k = a * 0.5 + 0.0625;
    // (D and G over 4, times pi: `shade`'s light is per pi.)
    return min(a2 / (d * d) * nl / (4.0 * (nv * (1.0 - k) + k) * (nl * (1.0 - k) + k)), 40.0);
}
// The share of what surrounds it a surface sends back: scale and offset
// of its reflectance head on (Karis's fit).
vec2 mirrored(float rough, float nv) {
    vec4 r = rough * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    float a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    return vec2(-1.04, 1.04) * a + r.zw;
}

void main() {
    vec4 paint = texture(u_fig_colour, v_uv);
    vec4 surf = texture(u_fig_surface, v_uv);
    vec4 mask = texture(u_fig_mask, v_uv);
    int kind = int(v_kind + 0.5);
    vec3 base = paint.rgb * (v_slot0 * mask.r + v_slot1 * mask.g + v_slot2 * mask.b + v_slot3 * mask.a
        + vec3(max(1.0 - mask.r - mask.g - mask.b - mask.a, 0.0)));
    float rough = paint.a;
    float ao = surf.b;
    float metal = surf.a;
    vec3 ng = normalize(v_nrm);
    vec3 view = normalize(u_cam - v_pos);
    vec3 t = normalize(v_tan.xyz - ng * dot(ng, v_tan.xyz));
    vec3 b = cross(ng, t) * v_tan.w;
    vec2 s = (surf.rg * 255.0 - 128.0) / 127.0;
    s = s * abs(s);
    vec3 n = normalize(t * s.x + b * s.y + ng * sqrt(max(1.0 - dot(s, s), 0.0)));
    // (never facing away from the eye: a relief's far side)
    float nv = dot(n, view);
    if (nv < 0.02) { n = normalize(n + view * (0.02 - nv)); nv = 0.02; }

    float vis = sun_vis(v_pos, ng);
    vec3 lamp = lamp_light(v_pos, n);
    vec3 sun = u_sun_col * vis * 1.45;
    float ndl = dot(n, u_sun);
    vec3 r = reflect(-view, n);
    vec3 f0 = mix(vec3(0.04), base, metal);
    vec3 matt = base * (1.0 - metal);
    vec3 lit;
    if (kind == 1) {
        // Skin: light wraps softly round it, warm where it fades into
        // shadow (light scattered under the skin).
        float wrap = max((ndl + 0.25) / 1.25, 0.0);
        float edge = max(0.0, 1.0 - abs(ndl + 0.05) * 2.4);
        lit = matt * (sun * (vec3(wrap) * vec3(0.98, 0.94, 0.92) + vec3(0.13, 0.05, 0.03) * edge)
            + ambient(n) * mix(vec3(ao), sqrt(vec3(ao)) * vec3(1.05, 0.98, 0.95), 0.5));
    } else {
        lit = matt * (sun * max(ndl, 0.0) + ambient(n) * ao);
    }
    lit += matt * lamp;
#ifdef OTHERWORLD
    // The glow of the ground all round, and of each ring of light as it
    // leaves the wheels: you stand out against the dark.
    lit += (matt * (0.14 + 0.3 * clamp(0.5 - 0.7 * n.y, 0.0, 1.0)) + 0.3 * pow(1.0 - nv, 3.0)) * GLOW * u_life * ao;
    lit += (matt + 0.04) * u_pulse_col * u_pulse.z * u_life * 0.5 * exp(-5.0 * u_pulse.x) * clamp(0.7 - n.y, 0.0, 1.0) * ao;
#endif
    vec2 m = mirrored(rough, nv);
    float open = clamp(ao * ao + ao * (0.4 + nv) * 0.6, 0.0, 1.0);
    float dim = mix(0.6, 1.0, vis);
    lit += surroundings(r, rough) * (f0 * m.x + m.y) * open * dim;
    lit += sun * glint(n, view, u_sun, rough) * (f0 + (1.0 - f0) * pow(1.0 - max(dot(view, normalize(view + u_sun)), 0.0), 5.0));
    if (kind == 2 || kind == 6) {
        // Cloth: fine fibres catch the light along its edges.
        float rim = pow(1.0 - nv, 3.0);
        lit += (sun * max(ndl, 0.0) * 0.35 + ambient(n) * ao) * rim * (0.04 + base * 0.6);
    } else if (kind == 3) {
        // A clear coat, smooth over whatever is painted under it.
        float fc = 0.04 + 0.96 * pow(1.0 - max(dot(ng, view), 0.0), 5.0);
        lit *= 1.0 - fc * 0.8;
        lit += surroundings(reflect(-view, ng), 0.04) * fc * open * dim;
        lit += sun * glint(ng, view, u_sun, 0.13) * 0.045;
    } else if (kind == 4) {
        lit += base * (1.5 + 10.0 * u_night);
    } else if (kind == 5) {
        // A mirrored lens: the sky in it, tinted, over near black.
        float fl = 0.32 + 0.68 * pow(1.0 - nv, 4.0);
        lit = mix(base * 0.4 * ambient(n), surroundings(r, 0.05) * mix(base * 2.2, vec3(1.0), pow(1.0 - nv, 3.0)), fl) * dim
            + sun * glint(n, view, u_sun, 0.10) * 0.12;
    }
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// Depth-only fragment shader for the shadow maps.
pub const DEPTH_FS: &str = r#"
void main() {}
"#;

pub const BLOB_VS: &str = r#"
in vec2 a_corner;
in vec4 i_shadow;   // centre (3), radius (half the width, if long)
in vec2 i_long;     // half the length along the ground, or none for round
uniform mat4 u_vp;
out vec2 v_uv;
out vec3 v_pos;
void main() {
    v_uv = a_corner;
    vec3 p = i_shadow.xyz + vec3(a_corner.x, 0.0, a_corner.y) * i_shadow.w;
    if (dot(i_long, i_long) > 0.0) {
        vec2 side = normalize(vec2(-i_long.y, i_long.x)) * i_shadow.w;
        vec2 o = i_long * a_corner.y + side * a_corner.x;
        p = i_shadow.xyz + vec3(o.x, 0.0, o.y);
    }
    v_pos = p;
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

/// Soft darkening under trees and riders, where little sky light reaches.
pub const BLOB_FS: &str = r#"
uniform float u_strength;
in vec2 v_uv;
in vec3 v_pos;
out vec4 frag;
void main() {
    float r = dot(v_uv, v_uv);
    float a = (1.0 - smoothstep(0.1, 1.0, r)) * u_strength * (1.0 - fog_amount(v_pos));
    frag = vec4(0.0, 0.0, 0.0, a);
}
"#;

/// The tuft pass: once a frame, for each tuft (drawn as a point, nothing
/// rasterised, the results captured by transform feedback), where it grows
/// this frame, how big, its angle, how far the wind bends it and its
/// colour. A tuft out of view, or too small to see, gets size 0 and
/// `GRASS_VS` puts all its vertices outside the view. Before this pass,
/// every one of a tuft's 54 to 84 vertices worked all this out again.
pub const GRASS_TUFT_VS: &str = r#"
in vec4 i_seed;   // position in the patch (2), rotation, random
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec2 u_centre;
uniform float u_patch;
uniform sampler2D u_height;   // height, road distance, forest
uniform vec3 u_hmap;          // half size, cell size, cells per side
uniform float u_water;
uniform float u_snow;
uniform float u_gust;
uniform vec2 u_shift;   // the terrain window's origin, modulo the patch
uniform vec2 u_lap;     // ... and in whole patches
uniform int u_fields;   // 2: farmland, its crops standing in the fields (`FARM`)
uniform float u_drifts;  // 1: flowers in drifts (the high pastures)
uniform float u_outer;  // 0: the dense patch; 1: the sparse grass around and under it
out vec4 t_base;   // the tuft's foot, and its size (0: not drawn)
out vec4 t_turn;   // cosine and sine of its angle, its bend in the wind, random
out vec4 t_blade;  // the colour of its blades (1 after it: of their tips, in flower;
                   // 11 and up: which crop it is, `FARM`)

vec4 ground(vec2 xz) {
    vec2 g = vec2(xz.x + u_hmap.x, u_hmap.x - xz.y) / u_hmap.y;
    g = clamp(g, vec2(0.0), vec2(u_hmap.z - 1.001));
    ivec2 i = ivec2(floor(g));
    vec2 f = fract(g);
    vec4 a = texelFetch(u_height, i, 0);
    vec4 b = texelFetch(u_height, i + ivec2(1, 0), 0);
    vec4 c = texelFetch(u_height, i + ivec2(0, 1), 0);
    vec4 d = texelFetch(u_height, i + ivec2(1, 1), 0);
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// Whether a sphere is at least partly inside the plane `row3 + k * row`
// of the view (clip space: -w <= x, y, z and x, y <= w).
bool inside(vec4 rowk, vec4 row3, float k, vec3 c, float r) {
    vec4 pl = row3 + k * rowk;
    return dot(pl, vec4(c, 1.0)) >= -r * length(pl.xyz);
}

void main() {
    // The patch follows the camera; tufts wrap round as it moves. Each
    // time a tuft comes round (at the far edge, where tufts fade in) it
    // grows somewhere slightly different, with its own size, angle and
    // shade, so the meadow does not repeat every patch length. The layout
    // is pinned to the world, not to the terrain window, so the meadow
    // stays put when the window moves on.
    vec2 pinned = u_centre + u_shift;
    vec2 lap = floor((i_seed.xy - pinned) / u_patch) - u_lap;
    float again = hash12(lap * 1.618 + i_seed.xy * 0.37);
    vec2 rel = mod(i_seed.xy - pinned, u_patch) - u_patch * 0.5;
    rel += (vec2(again, fract(again * 7.31)) - 0.5) * 1.6;
    vec2 xz = u_centre + rel;
    vec4 g = ground(xz);
    vec4 gx = ground(xz + vec2(2.0, 0.0));
    vec4 gz = ground(xz + vec2(0.0, 2.0));
    float steep = length(vec2(gx.x - g.x, gz.x - g.x)) * 0.5;
    float rnd = fract(i_seed.w + again);
    float size = (0.55 + 0.9 * rnd);
    int crop = 0;
    float field_edge = 0.0, across = 0.0;
    if (u_fields == 2) {
        vec2 fw = vec2(xz.x + u_origin.x, -xz.y + u_origin.y);
        float mask = (1.0 - smoothstep(0.12, 0.35, g.z)) * smoothstep(9.5, 12.5, g.y)
            * smoothstep(0.38, 0.2, steep) * smoothstep(-0.7, -0.3, g.z);
        if (mask > 0.5) crop = farm_field(fw, field_edge, across);
        if (crop > 0) {
            // Corn stands level and as high as your waist; grazed and mown
            // fields are short; the balks between them are left to grow.
            float in_field = smoothstep(1.8, 2.8, field_edge);
            float stand = crop == WHEAT || crop == BARLEY ? 1.35 + 0.2 * rnd
                        : crop == RAPESEED ? 1.45 + 0.35 * rnd
                        : crop == LAVENDER ? 0.95 + 0.2 * rnd
                        : crop == GREEN_CROP ? 0.95 + 0.25 * rnd
                        : crop == PASTURE ? 0.35 + 0.3 * rnd
                        : 0.2 + 0.15 * rnd;
            // None in the tractor's tracks, nor between rows of lavender.
            float tram = abs(abs(fract(across / 24.0) - 0.5) * 24.0 - 0.9);
            if (crop <= RAPESEED) stand *= smoothstep(0.15, 0.5, tram);
            if (crop == LAVENDER) stand *= smoothstep(-0.35, 0.2, sin(across * 3.5));
            size = mix(size * 1.1, stand, in_field);
            if (in_field < 0.5) crop = 0;
        }
    }
    // No grass on the road, in water, on rock or snow, or far away.
    size *= smoothstep(u_patch * 0.5, u_patch * 0.34, length(rel));
    if (u_outer > 0.5) {
        // Sparse, slightly bigger tufts reach twice as far. They grow under
        // the dense patch too, so where it fades out the meadow just thins:
        // nothing has to grow out of the ground there as you ride.
        size *= 1.25;
    } else {
        // Further off, fewer but slightly bigger tufts look the same. A
        // tuft being thinned out shrinks away over several metres of
        // travel: even at 23 frames a second, no tuft changes by more than
        // a few percent from one frame to the next.
        float far = smoothstep(12.0, 30.0, length(xz - u_cam.xz));
        float pick = fract(rnd * 7.31);
        size *= smoothstep(pick - 0.2, pick + 0.2, 1.0 - 0.55 * far) * (1.0 + 0.3 * far);
    }
    size *= smoothstep(4.1, 6.5, g.y) * (0.45 + 0.55 * smoothstep(5.0, 14.0, g.y));
    size *= smoothstep(u_water + 0.5, u_water + 1.6, g.x);
    size *= 1.0 - smoothstep(0.45, 0.7, steep);
    size *= 1.0 - 0.6 * smoothstep(0.2, 0.7, g.z);
#ifndef JAPAN
    // None on the paving of the coast's villages (their forest is below
    // nought; so is that of the farmland's yards and Japan's and the lake's
    // avenues, which are grass).
    if (u_fields != 2) size *= smoothstep(-0.3, -0.1, g.z);
#endif
    // Beside the road the ground rises to meet the tarmac.
    float y = g.x + 0.27 * (1.0 - smoothstep(4.6, 5.8, g.y)) - 0.03;
    float turn = i_seed.z + again * 6.2832;
    vec2 w = vec2(xz.x + u_origin.x, -xz.y + u_origin.y);
    // The meadow's colour noise, from the ground map where there is one.
    vec3 gm = vec3(0.0);
    bool mapped = ground_map(vec3(xz.x, 0.0, xz.y), gm);
    float n1 = mapped ? gm.r : fbm(w * 0.012);
    // Only a few tips show through the snow.
    size *= 1.0 - 0.93 * smoothstep(u_snow - 45.0, u_snow - 5.0, g.x + n1 * 90.0);
    // Little grows on the scree below the snow line.
    size *= 1.0 - 0.85 * smoothstep(u_snow - 210.0, u_snow - 110.0, g.x + n1 * 70.0);
    // Wind runs across the meadow in waves.
    // Gusts sweep across the meadow: the grass leans with them and waves
    // harder, then settles.
    float gust = gust_at(w, u_time);
    float wave = (0.35 + 0.9 * gust)
        * (sin(u_time * 1.7 + w.x * 0.21 + w.y * 0.13 + 0.8 * sin(u_time * 0.11 + w.x * 0.05))
           + 0.6 * sin(u_time * 2.9 + w.x * 0.47 - w.y * 0.31 + rnd * 6.0))
        + 1.2 * gust;
    float sway = (0.07 + 0.09 * u_gust) * wave;
    vec3 base = vec3(xz.x, y, xz.y);
    // Out of view? A tuft reaches at most 0.4 m sideways (`grass_tuft`'s
    // 0.8 at most, halved) plus its bend (at most 1.9^2 times the sway,
    // along (1, 0.6)), and up 0.42 times 1.9 times its size (see the test
    // `grass_tufts_fit_their_bounds`).
    float r = 0.5 + 0.8 * size + 4.3 * abs(sway);
    vec4 r0 = vec4(u_vp[0][0], u_vp[1][0], u_vp[2][0], u_vp[3][0]);
    vec4 r1 = vec4(u_vp[0][1], u_vp[1][1], u_vp[2][1], u_vp[3][1]);
    vec4 r2 = vec4(u_vp[0][2], u_vp[1][2], u_vp[2][2], u_vp[3][2]);
    vec4 r3 = vec4(u_vp[0][3], u_vp[1][3], u_vp[2][3], u_vp[3][3]);
    bool seen = inside(r0, r3, 1.0, base, r) && inside(r0, r3, -1.0, base, r)
        && inside(r1, r3, 1.0, base, r) && inside(r1, r3, -1.0, base, r)
        && inside(r2, r3, 1.0, base, r);
    t_base = vec4(base, seen && size > 0.01 ? size : 0.0);
    t_turn = vec4(cos(turn), sin(turn), sway, rnd);
    vec3 blade = grass_albedo(n1) * (0.8 + 0.4 * vnoise(w * 0.11)) * (0.82 + 0.36 * rnd);
    float flowering = 0.0;
#ifdef JAPAN
    // In a flower bed: low cushions of phlox, or rape standing tall.
    float tall;
    vec4 bed = flower_bed(w, g.y, flower_land(g.x - u_water, 1.0 / sqrt(1.0 + steep * steep)), tall);
    if (bed.a > 0.3 + 0.4 * fract(rnd * 5.3)) {
        t_base.w *= tall > 0.5 ? 1.4 : 1.0;
        blade = tall > 0.5 ? blade * 0.8 : bed.rgb * (0.85 + 0.3 * rnd);
        flowering = 1.0 + tall;
    }
#endif
#ifdef LAKESIDE
    // Wild flowers by the lake: here and there a tuft is a plant of them,
    // green all round it (`wild_flowers`). Each grows out of the painted
    // ones on the ground over the last metres of the patch.
    vec4 wild = wild_flowers(w, fract(rnd * 17.9));
    if (fract(rnd * 5.3) < wild.a && g.y > 6.5) {
        float grown = smoothstep(u_patch * 0.5, u_patch * 0.3, length(rel))
            * smoothstep(6.5, 7.5, g.y)
            * smoothstep(u_water + 0.5, u_water + 1.6, g.x)
            * (1.0 - smoothstep(0.45, 0.7, steep)) * (1.0 - smoothstep(0.2, 0.7, g.z));
        t_base.w = seen && grown > 0.01 ? grown : 0.0;
        blade = wild.rgb * (0.85 + 0.3 * rnd);
        flowering = 1.0;
    }
#endif
#ifdef OTHERWORLD
    // In its drifts of flowers the blades carry petals: most, not all.
    if (ground_map(vec3(xz.x, 0.0, xz.y), gm)) {
        vec4 b = bloom(gm.r, gm.b);
        b.a *= smoothstep(0.12, 0.3, fract(rnd * 5.13)) * (1.0 - 0.7 * smoothstep(0.2, 0.7, g.z));
        blade = mix(blade, b.rgb * (0.7 + 0.6 * rnd), b.a);
        flowering = b.a;
    }
#else
    if (u_drifts > 0.5) {
        // Tufts in flower, more of them where a drift is thick.
        vec4 drift = flower_drift(w, gm.b);
        if (g.y > 7.5 && fract(rnd * 13.7) < drift.a * 0.42) {
            blade = drift.rgb * (0.8 + 0.3 * rnd);
            flowering = 1.0;
        }
    }
#endif
    t_blade = vec4(blade, flowering);
    if (u_fields == 2) {
        // The crop's stems, and which heads they carry (`GRASS_VS`): 9 for
        // poppies, 10 for the verges' wild flowers.
        float drift = poppies(mapped ? gm.b : 0.5, crop > 0 ? field_edge : 3.0);
        float pick = fract(rnd * 13.7);
        t_blade.w = crop > 0 ? 10.0 + float(crop) : 0.0;
        if (crop == WHEAT || crop == BARLEY) {
            t_blade.rgb = crop_heads(crop) * (0.8 + 0.35 * rnd);
            if (pick < drift * 0.5) t_blade.w = 19.0;
        } else if (crop == RAPESEED) {
            t_blade.rgb = vec3(0.13, 0.2, 0.035) * (0.8 + 0.4 * rnd);
        } else if (crop == LAVENDER) {
            t_blade.rgb = vec3(0.12, 0.15, 0.08) * (0.8 + 0.4 * rnd);
        } else if (crop == GREEN_CROP) {
            t_blade.rgb = crop_heads(crop) * (0.8 + 0.4 * rnd);
        } else if (crop == STUBBLE) {
            t_blade.rgb = vec3(0.46, 0.35, 0.14) * (0.8 + 0.35 * rnd);
        } else if (crop == PASTURE) {
            t_blade.rgb = mix(t_blade.rgb, vec3(0.12, 0.215, 0.04), 0.6);
        } else if (crop == HAY) {
            t_blade.rgb = mix(vec3(0.17, 0.235, 0.05), vec3(0.25, 0.28, 0.085),
                              smoothstep(-0.25, 0.25, sin(across * 0.785))) * (0.95 + 0.25 * rnd);
        } else if (crop == 0) {
            t_blade.w = pick < 0.15 + 0.85 * drift ? 19.0 : 20.0;
        }
    }
}
"#;

/// Nothing is drawn in the tuft pass (`GRASS_TUFT_VS`).
pub const GRASS_TUFT_FS: &str = r#"
out vec4 frag;
void main() {
    frag = vec4(0.0);
}
"#;

pub const GRASS_VS: &str = r#"
in vec3 a_pos;
in vec3 a_col;
in vec4 i_base;   // from the tuft pass (`GRASS_TUFT_VS`)
in vec4 i_turn;
in vec4 i_blade;
uniform vec3 u_grass1;
uniform mat4 u_vp;
out vec3 v_col;
out vec3 v_pos;
out vec3 v_base;
out float v_h;

#ifdef JAPAN
// Where on its flower this is, of radius 1 (2), how large on the screen the
// flower is, roughly, and whether it is one.
out vec4 v_petal;
// Where flowers grow, a blade's five corners become the five petals of a
// flower: of moss phlox, on a low cushion; of rape, in heads at the top of
// stems (every third blade stays one). Moves `p` there, and says how light
// the flower is (0: no flower).
float bloom_at(inout vec3 p, float size) {
    v_petal = vec4(0.0);
    if (i_blade.w < 0.5) return 0.0;
    bool rape = i_blade.w > 1.5;
    if (a_col.r != -1.0) {
        // No seed heads here, nor meadow flowers among phlox.
        if (!rape || a_col.r > -0.95 && a_col.r != -0.8) p = vec3(0.0);
        return 0.0;
    }
    float k = -1.0 - a_col.g;
    float own = fract(sin(k * 12.99 + i_turn.w * 78.2) * 437.5);
    if (rape && mod(k, 3.0) < 0.5) return 0.0;
    // Which way out from the middle of the plant, and how far.
    float a = k * 2.39996 + own;
    float far = rape ? 0.05 + 0.13 * own : 0.3 * sqrt((k + 0.4) / 6.0);
    vec3 out_ = vec3(cos(a), 0.0, sin(a));
    float up = rape ? size * (0.3 + 0.17 * own) : (0.13 - 0.75 * far * far) * (0.7 + 0.5 * own);
    // The flower faces up and out.
    vec3 face = normalize(out_ * (rape ? 0.9 : 0.35 + 1.6 * far) + vec3(0.0, 1.0, 0.0));
    vec3 u = normalize(cross(face, vec3(0.31, 0.2, 0.93)));
    vec3 v = cross(face, u);
    float b = a_col.b * 1.25664 + own * 6.0;
    p = out_ * far + vec3(0.0, up, 0.0)
        + (u * cos(b) + v * sin(b)) * (rape ? 0.056 : 0.072) * (0.75 + 0.5 * own);
#ifdef LAKESIDE
    p *= size;
#endif
    v_petal = vec4(cos(b), sin(b), rape ? 2.0 : 1.0, 1.0);
    // Darker low down among the others.
    return (0.62 + 0.42 * fract(own * 7.7))
        * (rape ? 0.6 + 1.0 * clamp(up / size - 0.27, 0.0, 0.4) * 2.5 : 0.72 + 2.6 * max(up, 0.0));
}
#endif

void main() {
    float size = i_base.w;
    if (size <= 0.0) {
        // Out of view or too small to see: outside the view, so its
        // triangles are dropped before anything is drawn.
        v_col = vec3(0.0);
        v_pos = vec3(0.0);
        v_base = vec3(0.0);
        v_h = 0.0;
        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
        return;
    }
    int crop = max(int(i_blade.w + 0.5) - 10, 0);
    vec3 ap = a_pos;
    // Wild flowers: a seed head's tip drawn in, to a petal's length.
    if (crop >= 6 && a_col.b > 0.1005 && a_col.b < 0.102) ap *= vec3(0.87, 0.81, 0.87);
    vec3 p = ap * vec3(0.5, 0.42, 0.5) * vec3(1.0, size, 1.0);
#ifdef JAPAN
    float bloom = bloom_at(p, size);
#endif
    float c = i_turn.x;
    float s = i_turn.y;
    p = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
    float bend = ap.y * ap.y * i_turn.z;
    // (Short grass, grazed or mown, has less for the wind to take hold of.)
    if (crop > 0) bend *= min(1.0, size);
    p.x += bend;
    p.z += bend * 0.6;
    // A blade leaning over keeps its length, so its tip comes down rather
    // than reaching further out (which, seen from behind, made the meadow
    // seem to rise and fall as gusts passed).
    float lean = bend * 1.17;
    p.y /= sqrt(1.0 + lean * lean / max(p.y * p.y, 0.0004));
    vec3 base = i_base.xyz;
    v_base = base + vec3(0.0, 0.08, 0.0);
    v_pos = base + p;
    v_h = a_pos.y;
    float rnd = i_turn.w;
    vec3 blade = i_blade.rgb;
#if !defined(OTHERWORLD) && !defined(JAPAN)
    // In flower: green stems, the flowers' colour at their tops.
    if (i_blade.w > 0.5 && crop == 0) blade = mix(u_grass1, blade, smoothstep(0.4, 0.72, a_pos.y));
#endif
    if (crop > 0 && (a_col.r < -1.5 || a_col.r >= 0.0)) {
        // Farmland: the crop's own heads, poppies in the corn and by the
        // road, daisies, cornflowers and buttercups in the verges.
        vec3 wild = rnd < 0.4 ? vec3(0.66, 0.65, 0.6) : (rnd < 0.68 ? vec3(0.07, 0.13, 0.55)
                  : (rnd < 0.88 ? vec3(0.66, 0.48, 0.03) : vec3(0.45, 0.16, 0.5)));
        v_col = crop == 9 ? vec3(0.66, 0.045, 0.02) : crop >= 6 ? wild
              : crop == 3 ? vec3(0.74, 0.62, 0.02) : crop == 4 ? vec3(0.27, 0.17, 0.55)
              : crop == 5 ? blade * 1.25 : blade * vec3(1.2, 1.15, 1.05);
    } else if (crop == 3 || crop == 4) {
        // Rape and lavender: green stems, their upper halves in flower.
        vec3 heads = crop == 3 ? vec3(0.68, 0.57, 0.02) : vec3(0.24, 0.15, 0.5);
        v_col = mix(blade * 0.6, heads * (0.85 + 0.3 * rnd), smoothstep(0.35, 0.62, a_pos.y));
    } else if (a_col.r < -1.5) {
        // Flower heads: the kind is chosen per tuft.
#ifdef OTHERWORLD
        v_col = i_blade.a > 0.3 ? blade * 1.15 : rnd < 0.4 ? vec3(0.7, 0.55, 0.42) : (rnd < 0.7 ? vec3(0.62, 0.16, 0.34) : vec3(0.3, 0.6, 0.62));
#else
#ifdef JAPAN
        if (i_blade.w > 0.5) v_col = i_blade.w > 1.5 ? vec3(0.7, 0.5, 0.03) : blade * 1.1;
        else
#endif
        v_col = rnd < 0.3 ? vec3(0.6, 0.59, 0.55) : (rnd < 0.58 ? vec3(0.62, 0.43, 0.03) : (rnd < 0.82 ? vec3(0.33, 0.16, 0.5) : vec3(0.55, 0.05, 0.035)));
#endif
    } else if (a_col.r < 0.0) {
        // Darker at the root, sunlit at the tip.
#ifdef OTHERWORLD
        // (Petals only above the leaves.)
        blade = mix(blade, vec3(0.02, 0.13, 0.115), i_blade.a * (1.0 - smoothstep(0.3, 0.62, a_pos.y)));
#endif
        v_col = blade * (-a_col.r) * mix(0.55, 1.12, a_pos.y);
#ifdef JAPAN
        if (bloom > 0.0) v_col = (i_blade.w > 1.5 ? vec3(0.7, 0.49, 0.035) : blade) * bloom;
#endif
    } else {
        v_col = a_col;
    }
    gl_Position = u_vp * vec4(v_pos, 1.0);
}
"#;

pub const GRASS_FS: &str = r#"
in vec3 v_col;
in vec3 v_pos;
in vec3 v_base;
in float v_h;
out vec4 frag;
#ifdef JAPAN
in vec4 v_petal;
#endif
void main() {
    vec3 up = vec3(0.0, 1.0, 0.0);
    vec3 col = v_col;
#ifdef JAPAN
    if (v_petal.w > 0.5) {
        // Cut into petals, round an eye, where near enough to see them.
        float px = length(fwidth(v_petal.xy));
        float seen = smoothstep(0.55, 0.2, px);
        if (seen > 0.0) {
            float r = length(v_petal.xy);
            bool rape = v_petal.z > 1.5;
            // Four petals to rape's flowers, five to phlox's.
            float turn = atan(v_petal.y, v_petal.x) * (rape ? 2.0 : 2.5);
            float petal = abs(cos(turn));
            if (r > mix(1.0, 0.36 + 0.6 * sqrt(petal), seen)) discard;
            float eye = smoothstep(0.34, 0.16, r) * seen;
            col *= mix(1.0, 0.72 + 0.45 * r * petal + 0.1, seen);
            col = mix(col, rape ? vec3(0.3, 0.3, 0.02) : col * vec3(0.55, 0.22, 0.5), eye * 0.8);
        }
    }
#endif
    float vis = sun_shadow_fast(v_base) * cloud_shadow(v_base);
    vec3 lit = shade(col, normalize(vec3(u_sun.x * 0.2, 1.0, u_sun.z * 0.2)), 0.75 + 0.25 * v_h, vis);
    // Blades glow when the sun is behind them.
    vec3 view = normalize(u_cam - v_pos);
    lit += col * vec3(1.2, 1.3, 0.45) * u_sun_col * vis * pow(max(dot(view, -u_sun), 0.0), 3.0) * 0.5 * v_h;
    lit += col * lamp_light(v_pos, up);
#ifdef OTHERWORLD
    // Gusts of light run through the meadow as the wind does, and each
    // blade's tip lights as the rider's rings of light pass.
    vec2 w = world_xz(v_base);
    if (u_life > 0.02) {
        float gust = vnoise(w * 0.035 - vec2(u_time * 0.35, u_time * 0.12));
        gust = smoothstep(0.55, 0.9, gust);
        lit += (GLOW * 0.14 + col * 1.2) * u_life * v_h * v_h * (0.1 + 1.1 * gust);
    }
    lit += u_pulse_col * pulse_wave(v_base) * v_h * v_h * 1.3;
#endif
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

pub const RAIN_VS: &str = r#"
in vec2 a_corner;
in vec4 i_seed;
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec3 u_cam_vel;
out float v_x;
out float v_fade;
void main() {
    vec3 box = vec3(36.0, 26.0, 36.0);
    vec3 vel = vec3(-2.2, -(10.0 + 5.0 * i_seed.w), 1.1);
    vec3 p0 = i_seed.xyz * box + vel * u_time;
    vec3 rel = mod(p0 - u_cam, box) - box * 0.5;
    vec3 p = u_cam + rel;
    // Streaks follow the drop's motion as seen from the moving camera.
    vec3 dir = normalize(vel - u_cam_vel);
    float dist = length(rel);
    vec3 side = normalize(cross(dir, rel)) * max(0.004, dist * 0.0011);
    p += dir * a_corner.y * (0.35 + 0.25 * i_seed.w) + side * a_corner.x;
    v_x = a_corner.x;
    v_fade = smoothstep(18.0, 12.0, dist) * smoothstep(0.4, 1.5, dist);
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

pub const RAIN_FS: &str = r#"
in float v_x;
in float v_fade;
out vec4 frag;
void main() {
    float a = (1.0 - abs(v_x)) * v_fade * 0.3;
    vec3 c = (u_sky_hor * 0.9 + u_sun_col * 0.25) * 1.2 + vec3(0.03) * u_night;
    if (u_encode > 0.5) c = tonemap(c);
    frag = vec4(c, a);
}
"#;

pub const WATER_VS: &str = r#"
in vec3 a_pos;
uniform mat4 u_vp;
out vec3 v_pos;
void main() {
    v_pos = a_pos;
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
"#;

/// Depth as the shaders' `u_inv_vp` has it, 1 the furthest, however it is kept
/// (`DeepDepth`).
pub const DEPTH: &str = r#"
#ifdef DEEP_DEPTH
#define DEPTH_OF(d) (1.0 - (d))
#else
#define DEPTH_OF(d) (d)
#endif
"#;

/// Steadies the lake's mirror (`Mirror::steady`). In so small a picture the
/// windows and battlements of a castle fall between its pixels, now one, now
/// another, and it would flicker as you ride. So each picture is mixed into
/// those before it, moved to where what they show is by now.
pub const STEADY_FS: &str = r#"
in vec2 v_uv;
uniform sampler2D u_now;
uniform sampler2D u_depth;
uniform sampler2D u_before;
uniform mat4 u_inv_vp;     // of the mirrored view
uniform mat4 u_before_vp;  // the frame before's
uniform vec3 u_eye;        // the camera, mirrored
uniform vec4 u_kept;       // the part of the picture before that was drawn
uniform float u_share;     // of the new picture
out vec4 frag;

void main() {
    ivec2 at = ivec2(gl_FragCoord.xy);
    ivec2 last = textureSize(u_now, 0) - 1;
    vec4 now = texelFetch(u_now, at, 0);
    frag = now;
    if (u_share >= 1.0) return;
    vec4 lo = now;
    vec4 hi = now;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            ivec2 p = clamp(at + ivec2(x, y), ivec2(0), last);
            vec4 c = texelFetch(u_now, p, 0);
            lo = min(lo, c);
            hi = max(hi, c);
        }
    }
    // Where what is here was, a frame ago. (Nothing but sky: far off along
    // the line from the camera through the water.)
    float z = DEPTH_OF(texelFetch(u_depth, at, 0).r);
    vec4 p = u_inv_vp * vec4(v_uv * 2.0 - 1.0, z < 1.0 ? z * 2.0 - 1.0 : -1.0, 1.0);
    vec3 place = p.xyz / p.w;
    if (z >= 1.0) place = u_eye + normalize(place - u_eye) * 3000.0;
    vec4 q = u_before_vp * vec4(place, 1.0);
    vec2 uv = q.xy / max(q.w, 0.001) * 0.5 + 0.5;
    if (q.w <= 0.1 || any(lessThan(uv, u_kept.xy)) || any(greaterThan(uv, u_kept.zw))) return;
    // Nothing that is no longer here, or it would leave a trail.
    vec4 before = clamp(textureLod(u_before, uv, 0.0), lo, hi);
    frag = mix(before, now, u_share);
}
"#;

pub const WATER_FS: &str = r#"
uniform sampler2D u_scene;
uniform sampler2D u_depth;
uniform mat4 u_inv_vp;
uniform vec2 u_res;
uniform float u_has_scene;
uniform float u_sea;
uniform mat4 u_mirror_vp;
uniform vec3 u_cloud_lit;
in vec3 v_pos;
out vec4 frag;

vec3 behind(vec2 uv) {
    float z = DEPTH_OF(texture(u_depth, uv).r);
    vec4 p = u_inv_vp * vec4(uv * 2.0 - 1.0, z * 2.0 - 1.0, 1.0);
    return p.xyz / p.w;
}

#ifdef OTHERWORLD
// What stands over the lake, mirrored in it: the reflected ray followed
// across the picture drawn so far, in strides that grow, until it goes
// behind something there. Where it leaves the picture, the sky.
vec3 mirrored(vec3 sky, vec3 r, float dist) {
    vec4 from = u_mirror_vp * vec4(v_pos, 1.0);
    vec4 step_ = u_mirror_vp * vec4(normalize(r), 0.0);
    float t = 3.0 + dist * 0.04;
    float last = 0.0;
    for (int i = 0; i < 15; i++) {
        vec4 q = from + step_ * t;
        if (q.w <= 0.1) return sky;
        vec3 s = q.xyz / q.w * 0.5 + 0.5;
        if (s.x < 0.0 || s.x > 1.0 || s.y > 1.0) return sky;
        float z = DEPTH_OF(texture(u_depth, s.xy).r);
        // (What stands nearer than the water here only hides what it mirrors.)
        if (z < s.z && z > DEPTH_OF(gl_FragCoord.z)) {
            // Between the last stride and this one: closer in.
            float lo = last, hi = t;
            vec3 hit = s;
            float ray = q.w;
            for (int k = 0; k < 5; k++) {
                float mid = 0.5 * (lo + hi);
                q = from + step_ * mid;
                s = q.xyz / q.w * 0.5 + 0.5;
                z = DEPTH_OF(texture(u_depth, s.xy).r);
                if (z < s.z) { hi = mid; hit = s; ray = q.w; } else lo = mid;
            }
            // Something far in front of the ray only hides it.
            float seen = length(behind(hit.xy) - u_cam);
            if (ray - seen > 0.12 * ray + (hi - lo) * 2.0 + 4.0) return sky;
            float edge = smoothstep(0.0, 0.08, hit.x) * smoothstep(1.0, 0.92, hit.x) * smoothstep(1.0, 0.9, hit.y);
            return mix(sky, texture(u_scene, hit.xy).rgb, edge * 0.92);
        }
        last = t;
        t *= 1.5;
    }
    return sky;
}
#endif
#ifdef JAPAN
uniform sampler2D u_mirror;   // the shores upside down (`mirror_pass`)
uniform float u_mirrored;     // 1 when there is such a picture
uniform float u_clear_to;     // no further off is the bed seen, or foam
// The lake's mirror along the reflected ray `r`: on flat water the same
// point of the picture as this one, and with a ripple a little beside it.
vec3 lake_mirror(vec3 sky, vec3 r, float dist) {
    float reach = 30.0 + 0.8 * dist;
    vec4 q = u_mirror_vp * vec4(v_pos + vec3(r.x, -r.y, r.z) * reach, 1.0);
    if (q.w <= 0.1) return sky;
    vec2 uv = clamp(q.xy / q.w * 0.5 + 0.5, 0.002, 0.998);
    vec4 m = texture(u_mirror, uv);
    return sky * (1.0 - 0.94 * m.a) + m.rgb * 0.94;
}
#ifdef LAKESIDE
// The same, drawn out down the water by `smear` (a share of the picture's
// height): what ripples too small to see one by one do to a reflection.
// Each of them moved on its own would only flicker.
vec3 lake_smear(vec3 sky, vec3 r, float dist, float smear) {
    float reach = 30.0 + 0.8 * dist;
    vec4 q = u_mirror_vp * vec4(v_pos + vec3(r.x, -r.y, r.z) * reach, 1.0);
    if (q.w <= 0.1) return sky;
    vec2 uv = q.xy / q.w * 0.5 + 0.5;
    float apart = smear / 2.0;
    // (Half a size softer than the looks are apart, or it flutters as you
    // ride: the picture is small.)
    float lod = max(log2(apart * float(textureSize(u_mirror, 0).y)), 0.0) + 0.5;
    vec4 m = vec4(0.0);
    for (int i = -2; i <= 2; i++) {
        float k = float(i) / 2.0;
        vec2 at = clamp(uv + vec2(0.0, k * smear), 0.002, 0.998);
        m += textureLod(u_mirror, at, lod) * (1.0 - 0.75 * k * k);
    }
    m /= 3.125;
    return sky * (1.0 - 0.94 * m.a) + m.rgb * 0.94;
}
#endif
#endif

void main() {
    vec2 w = world_xz(v_pos);
    vec3 vv = v_pos - u_cam;
    float dist = length(vv);
    vec3 vdir = vv / dist;
    // Ripples flatten out with distance so the far water stays calm.
    float calm = 1.0 / (1.0 + dist * 0.004);
    float swell = mix(0.7, 1.6, u_sea);
#ifdef LAKESIDE
    // (A lake this still shows no difference between noise worked out and
    // noise read from its texture, which costs far less.)
    vec2 g = vec2(fbm3(w * 0.07 + vec2(u_time * 0.07, 0.0)), fbm3(w * 0.07 + vec2(7.0, -u_time * 0.06))) - 0.5;
    // Each size of ripple only where a pixel is fine enough to show it.
    vec2 fx = dFdx(w);
    vec2 fy = dFdy(w);
    float px = sqrt(max(dot(fx, fx), dot(fy, fy)));
    vec2 all = g;
    float fine = 1.0 - smoothstep(0.1, 0.4, px);
    float mid = 1.0 - smoothstep(0.35, 1.3, px);
    g *= 1.0 - smoothstep(0.8, 5.0, px);
    if (mid > 0.0) {
        g += 0.55 * mid * (vec2(vnoise(w * 0.55 + u_time * 0.45), vnoise(w * 0.55 - u_time * 0.4 + 3.0)) - 0.5);
        g += 0.3 * fine * (vec2(vnoise(w * 2.3 - u_time * 0.9), vnoise(w * 2.3 + u_time * 0.8 + 5.0)) - 0.5) * calm;
    }
#else
    vec2 g = vec2(fbm_hash(w * 0.07 + vec2(u_time * 0.07, 0.0)), fbm_hash(w * 0.07 + vec2(7.0, -u_time * 0.06))) - 0.5;
    g += 0.55 * (vec2(vnoise_hash(w * 0.55 + u_time * 0.45), vnoise_hash(w * 0.55 - u_time * 0.4 + 3.0)) - 0.5);
    g += 0.3 * (vec2(vnoise_hash(w * 2.3 - u_time * 0.9), vnoise_hash(w * 2.3 + u_time * 0.8 + 5.0)) - 0.5) * calm;
#endif
    // Long swell rolling in from the open sea.
    g += u_sea * 0.25 * vec2(cos(dot(w, vec2(0.05, 0.03)) + u_time * 0.8), cos(dot(w, vec2(-0.03, 0.06)) + u_time * 0.6));
    vec3 n = normalize(vec3(g.x * 0.3 * swell, 1.0, g.y * 0.3 * swell));
    n = normalize(mix(vec3(0.0, 1.0, 0.0), n, 0.25 + 0.75 * calm));

#ifdef OTHERWORLD
    // Still, heavy water: a mirror for what hangs over it.
    n = normalize(vec3(n.x * 0.34, n.y, n.z * 0.34));
    vec3 deep = vec3(0.006, 0.105, 0.12);
#elif defined(JAPAN)
    // A still lake: the mountain and the trees mirrored in it, a breath of
    // wind roughening it in patches.
    float breeze = smoothstep(0.42, 0.7, vnoise(w * 0.006 + u_time * 0.01));
    float rough = mix(0.16, 0.42, breeze) * (0.35 + 0.65 / (1.0 + dist * 0.012));
#ifdef LAKESIDE
    // The sun glitters on all of them, though.
    vec3 glint = normalize(vec3((g.x + all.x) * 0.1 * rough, 1.0, (g.y + all.y) * 0.1 * rough));
    rough *= 0.6;
#endif
    n = normalize(vec3(n.x * rough, n.y, n.z * rough));
#ifdef LAKESIDE
    // Meltwater: a clear, deep turquoise.
    vec3 deep = vec3(0.004, 0.105, 0.115) * (1.0 - 0.6 * u_night);
#else
    vec3 deep = vec3(0.006, 0.05, 0.062);
#endif
#else
    vec3 deep = mix(vec3(0.008, 0.045, 0.055), vec3(0.004, 0.035, 0.07), u_sea);
#endif
    vec3 body = deep * (0.35 + 1.3 * max(u_sun.y, 0.0) * length(u_sun_col) * 0.5 + 0.6 * length(u_sky_top));
    float foam = 0.0;
    if (u_has_scene > 0.5) {
        vec2 uv = gl_FragCoord.xy / u_res;
        vec3 bed = behind(uv);
        float depth = max(v_pos.y - bed.y, 0.0);
        // Refraction: look through the surface a little to the side.
        vec2 ruv = uv + n.xz * 0.035 * clamp(depth, 0.0, 2.0) / (1.0 + dist * 0.03);
        vec3 rbed = behind(ruv);
        if (rbed.y > v_pos.y) { ruv = uv; rbed = bed; }
        float thick = length(rbed - v_pos);
        // Shallows are clear and turquoise; depth swallows the light. Where
        // less than a ten-thousandth of what lies beneath gets through
        // (most of the water seen), it is not read.
        float murk = 1.0 - exp(-thick * mix(0.35, 0.22, u_sea));
        vec3 through = mix(vec3(1.0), vec3(0.55, 0.9, 0.85), clamp(thick * 0.5, 0.0, 1.0));
        if (u_sea > 0.5) {
            // Clear, sunlit sea over pale sand. The sight line bends down
            // as it goes in, so even far off it soon meets the bottom: red
            // goes first, then green, and the shallows shine turquoise.
            thick = max(v_pos.y - rbed.y, 0.0) / sqrt(1.0 - (1.0 - vdir.y * vdir.y) * 0.565);
            murk = 1.0 - exp(-thick * 0.17);
            through = exp(-thick * vec3(0.42, 0.075, 0.055));
            body *= mix(vec3(3.0, 7.5, 3.6), vec3(1.0), 1.0 - exp(-thick * 0.085));
        }
#ifdef JAPAN
        // (What lies there is not copied, further off: `lake_shallows`.)
        float gone = smoothstep(0.7, 1.0, dist / u_clear_to);
        murk = mix(murk, 1.0, gone);
#endif
        if (murk < 0.9999) {
            vec3 seen = texture(u_scene, ruv).rgb;
            vec3 shallow = seen * through;
            body = mix(shallow, body, murk);
        }
        // Foam where waves meet the shore: none further out than it reaches
        // (1.4 m deep on a lake, 2.6 m on the sea), so nothing to work out.
        if (depth < max(0.5 + 0.9 * u_sea, 2.6 * u_sea)) {
            float lap = sin(depth * 5.0 - u_time * 1.6 + fbm3_hash(w * 0.2) * 6.0) * 0.5 + 0.5;
            foam = (1.0 - smoothstep(0.0, 0.5 + 0.9 * u_sea, depth)) * (0.35 + 0.65 * lap);
            foam += u_sea * (1.0 - smoothstep(0.0, 2.6, depth)) * smoothstep(0.55, 0.8, vnoise_hash(w * 0.9 + u_time * 0.3)) * 0.6;
            if (u_sea > 0.5) {
                // Breakers: lines of surf that come in over the shallows,
                // sharp in front and trailing lace behind, here and there
                // along the shore.
                float broken = vnoise_hash(w * 0.06 + vec2(u_time * 0.02, 0.0));
                float at = fract(depth * 0.62 + u_time * 0.12 + broken * 0.45);
                float lace = vnoise_hash(w * 1.3 + u_time * 0.2);
                float surf = smoothstep(0.0, 0.05, at) * (1.0 - smoothstep(0.05, 0.2 + 0.4 * lace, at));
                surf *= (1.0 - smoothstep(1.3, 2.5, depth)) * smoothstep(0.3, 0.55, broken + 0.25 * lace);
                float wash = (1.0 - smoothstep(0.0, 0.45, depth)) * (0.4 + 0.6 * lap);
                foam = max(surf * (0.55 + 0.45 * lace), wash);
            }
            foam = clamp(foam, 0.0, 1.0) * smoothstep(0.0, 0.06, depth);
#ifdef JAPAN
            foam *= 1.0 - gone;
#endif
#ifdef LAKESIDE
            // None on the leg of a jetty, which is no shore: deep water on
            // both sides of it. White there would hide where it goes in,
            // and the jetty would seem to float.
            if (foam > 0.0) {
                // (Looked for twice each way: another leg may stand there.)
                vec2 beside = vec2(min(0.3 / max(length(fx) * u_res.x, 0.001), 0.04), 0.0);
                float left = min(behind(uv - beside).y, behind(uv - 2.0 * beside).y);
                float right = min(behind(uv + beside).y, behind(uv + 2.0 * beside).y);
                // (Beyond the edge of the picture: the other side tells.)
                if (uv.x < beside.x) left = right;
                if (uv.x > 1.0 - beside.x) right = left;
                float sides = v_pos.y - max(left, right);
                foam *= 1.0 - smoothstep(0.1, 0.5, sides - depth);
            }
#endif
        }
    }
    vec3 r = reflect(vdir, n);
    r.y = abs(r.y);
    float fres = 0.02 + 0.98 * pow(1.0 - max(dot(-vdir, n), 0.0), 5.0);
    vec3 sky = sky_color(r);
    // Clouds mirrored in the water.
    float ct = 1400.0 / max(r.y, 0.05);
    float cov = cloud_cover(world_xz(v_pos + r * ct)) * exp(-ct * 0.00007);
#ifdef OTHERWORLD
    vec4 pl = planet(normalize(r));
    sky = mix(sky, pl.rgb, pl.a);
    sky = mix(sky, u_cloud_lit * 0.9, cov * 0.45);
    if (u_has_scene > 0.5) sky = mirrored(sky, r, dist);
#elif defined(JAPAN)
    sky = mix(sky, u_cloud_lit * 0.9, cov * 0.6);
#ifdef LAKESIDE
    if (u_mirrored > 0.5) sky = lake_smear(sky, r, dist, mix(0.012, 0.03, breeze) * (1.0 - 0.7 * fine));
#else
    if (u_mirrored > 0.5) sky = lake_mirror(sky, r, dist);
#endif
#ifdef LAKESIDE
    // The water's own colour in what it mirrors.
    sky *= vec3(0.66, 0.9, 0.95);
#endif
#else
    sky = mix(sky, u_cloud_lit * 0.9, cov * 0.8);
#endif
    vec3 col = mix(body, sky, fres);
    float vis = cloud_shadow(v_pos);
    // The sun's glitter path.
    vec3 h = normalize(u_sun - vdir);
#ifdef LAKESIDE
    n = glint;
#endif
    col += u_sun_col * vis * (pow(max(dot(n, h), 0.0), 900.0) * 14.0 + pow(max(dot(n, h), 0.0), 90.0) * 0.25);
    vec3 foam_col = vec3(0.8, 0.85, 0.88) * (u_sun_col * max(u_sun.y, 0.0) * vis * 1.2 + ambient(vec3(0.0, 1.0, 0.0)));
#ifdef OTHERWORLD
    // What lives in the water shines where it is stirred.
    float alive = smoothstep(0.62, 0.86, vnoise(w * 0.5 + u_time * 0.12)) * smoothstep(0.4, 0.75, vnoise(w * 0.021 - u_time * 0.02));
    col += GLOW * u_life * (foam * 0.22 + alive * 0.12 * calm);
    foam *= 0.45;
#endif
    col = mix(col, foam_col, foam * 0.85);
    frag = out_col(apply_fog(col, v_pos));
}
"#;

/// A lighthouse's beam (`riviera::beams`): light on the haze, fading along
/// the beam and towards its edges.
pub const BEAM_FS: &str = r#"
in vec3 v_pos;
in vec3 v_nrm;
in vec3 v_col;
in float v_mat;
in float v_h;
out vec4 frag;
void main() {
    vec3 view = normalize(u_cam - v_pos);
    float mid = abs(dot(normalize(v_nrm), view));
    float along = 1.0 - v_col.r;
    float light = mid * mid * along * along * (0.35 + 0.65 * along);
    light *= 1.0 - fog_amount(v_pos);
    frag = vec4(vec3(1.0, 0.86, 0.6) * light * 0.16, 1.0);
}
"#;

/// The mountains beyond the distant land (`mountains.rs`): forest, rock,
/// snow and shade worked out for each vertex, haze as on the land.
pub const MOUNTAIN_VS: &str = r#"
in vec3 a_pos;
in vec3 a_nrm;
in vec4 a_mat;      // forest, snow, rock, shade
in float a_beyond;  // metres beyond the distant land's edge
uniform mat4 u_vp;
uniform vec3 u_anchor;   // the distant land's centre
out vec3 v_pos;
out vec3 v_nrm;
out vec4 v_mat;
out float v_beyond;
void main() {
    vec3 p = a_pos + u_anchor;
    v_pos = p;
    v_nrm = a_nrm;
    v_mat = a_mat;
    v_beyond = a_beyond;
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

pub const MOUNTAIN_FS: &str = r#"
in vec3 v_pos;
in vec3 v_nrm;
in vec4 v_mat;
in float v_beyond;
uniform int u_snowy;     // the Alpine ranges
out vec4 frag;
// Haze as on the land (`apply_fog`) at the distant land's edge, where the
// two meet; beyond it the low haze thins (the ranges stand above it) and
// clear air takes over, so the far ranges show, each further one paler.
vec3 mountain_haze(vec3 col, vec3 p) {
    vec3 v = p - u_cam;
    float dist = length(v);
    vec3 d = v / max(dist, 0.001);
    float density = u_fog * exp(-max(p.y - u_cam.y + 30.0, 0.0) * u_fog_falloff);
    float low = 1.0 - exp(-(dist - v_beyond * 0.85) * density);
    float air = 1.0 - exp(-v_beyond * 3.5e-5);
    vec3 fc = haze_color(d);
    float haze = clamp(1.0 - (1.0 - low) * (1.0 - air), 0.0, 1.0);
#ifdef JAPAN
    // The volcano stands clear above the haze its foot is lost in.
    haze *= 1.0 - 0.62 * smoothstep(60.0, 900.0, p.y - u_cam.y) * smoothstep(0.0022, 0.0009, u_fog);
#endif
    return mix(col, fc, haze);
}
void main() {
    vec3 n = normalize(v_nrm);
    vec2 w = world_xz(v_pos);
#ifdef JAPAN
    // On the volcano itself nothing of the ranges shows.
    vec4 cone = volcano_cone(w, v_pos.y, n);
    if (cone.a >= 1.0) {
        frag = out_col(mountain_haze(shade(cone.rgb, n, v_mat.w, 1.0), v_pos));
        return;
    }
#endif
    // Ribs and gullies down the fall line, finer than the mesh.
    float fl = length(n.xz);
    vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
    float ribs = mountain_ribs(w, v_pos.y, t);
    float patchy = vnoise(w * 0.0035 + 3.0);
    float face = smoothstep(0.92, 0.6, n.y);
    n = normalize(n + vec3(t.x, 0.0, t.y) * (ribs - 0.5) * 1.2 * face
#ifdef JAPAN
        * (1.0 - cone.a)
#endif
    );
    // Ragged edges to the forest and the snow; snow lies on in the gullies.
    float forest = smoothstep(0.35, 0.6, v_mat.x + (patchy - 0.5) * 0.5);
    float snow = smoothstep(0.42, 0.58, v_mat.y + (0.5 - ribs) * 0.55 * (0.4 + face) + (patchy - 0.5) * 0.25);
    float rock = clamp(v_mat.z + (ribs - 0.5) * 0.3, 0.0, 1.0);
    // Rock: paler and darker faces across a range, a little banded.
    vec3 stone = mix(vec3(0.2, 0.185, 0.165), vec3(0.11, 0.105, 0.1), patchy) * (0.85 + 0.3 * ribs);
    if (u_snowy != 0) {
        stone = limestone(w, v_pos.y, t, ribs);
        n = normalize(n + vec3(t.x, 0.0, t.y) * (ribs - 0.5) * 0.9 * face);
    }
    vec3 col = mix(far_meadow(grass_albedo(patchy)), stone, rock);
    col = mix(col, vec3(0.025, 0.05, 0.022) * (0.8 + 0.4 * patchy), forest);
#ifdef JAPAN
#ifdef LAKESIDE
    // Larches and beeches turning, in drifts among the firs.
    float turned = smoothstep(0.5, 0.72, vnoise(w * 0.011 + 40.0) * 0.6 + 0.4 * vnoise(w * 0.03));
    col = mix(col, mix(vec3(0.17, 0.1, 0.02), vec3(0.13, 0.05, 0.015), patchy), forest * turned * 0.75);
#endif
    col = mix(col, cone.rgb, cone.a);
    snow *= 1.0 - cone.a;
#endif
    col = mix(col, vec3(0.86, 0.89, 0.95), snow);
#ifdef OTHERWORLD
    float soft = smoothstep(3000.0, 9000.0, length(v_pos - u_cam));
    col = mix(grass_albedo(patchy), banded_stone(v_pos * vec3(1.0, 0.16, 1.0), w * 0.2, soft), max(rock, face)) * (0.8 + 0.4 * ribs);
    col = mix(col, mix(vec3(0.2, 0.06, 0.07), vec3(0.05, 0.09, 0.12), patchy) * (0.7 + 0.5 * ribs), forest);
#endif
    frag = out_col(mountain_haze(shade(col, n, v_mat.w, 1.0), v_pos));
}
"#;

// ---------------------------------------------------------------------------
// Post-processing

/// Downsample with a wide 13-tap kernel (stable, no flicker).
/// The cloud shadow map: `cloud_light` across the cloud deck above the view.
pub const CLOUD_MAP_FS: &str = r#"
in vec2 v_uv;
out vec4 frag;
void main() {
    frag = vec4(cloud_light(u_cloud_box.xy + (v_uv * 2.0 - 1.0) * u_cloud_box.z));
}
"#;

/// Fills the haze map (`haze_color`, after `LIGHT`): each texel the
/// direction it stands for, all the way round (across) and from straight
/// down to straight up (up the map), worked out exactly at its centre.
pub const HAZE_MAP_FS: &str = r#"
in vec2 v_uv;
out vec4 frag;
void main() {
    float a = (v_uv.x - 0.5) * 2.0 * 3.14159265;
    float y = clamp(v_uv.y * 2.0 - 1.0, -1.0, 1.0);
    float r = sqrt(max(1.0 - y * y, 0.0));
    frag = vec4(haze_sky(vec3(cos(a) * r, y, sin(a) * r)), 1.0);
}
"#;

pub const DOWN_FS: &str = r#"
uniform sampler2D u_tex;
uniform vec2 u_texel;
uniform float u_first;
uniform float u_cheap;
in vec2 v_uv;
out vec4 frag;
vec3 tap(vec2 o) {
    vec3 c = texture(u_tex, v_uv + o * u_texel).rgb;
    // Tame single very bright pixels on the first pass.
    if (u_first > 0.5) c /= 1.0 + 0.15 * max(c.r, max(c.g, c.b));
    return c;
}
void main() {
    if (u_cheap > 0.5) {
        // Four bilinear taps: sixteen texels for a quarter of the work.
        frag = vec4((tap(vec2(-1.0, 1.0)) + tap(vec2(1.0, 1.0)) + tap(vec2(-1.0, -1.0)) + tap(vec2(1.0, -1.0))) * 0.25, 1.0);
        return;
    }
    vec3 a = tap(vec2(-2.0, 2.0));
    vec3 b = tap(vec2(0.0, 2.0));
    vec3 c = tap(vec2(2.0, 2.0));
    vec3 d = tap(vec2(-2.0, 0.0));
    vec3 e = tap(vec2(0.0, 0.0));
    vec3 f = tap(vec2(2.0, 0.0));
    vec3 g = tap(vec2(-2.0, -2.0));
    vec3 h = tap(vec2(0.0, -2.0));
    vec3 i = tap(vec2(2.0, -2.0));
    vec3 j = tap(vec2(-1.0, 1.0));
    vec3 k = tap(vec2(1.0, 1.0));
    vec3 l = tap(vec2(-1.0, -1.0));
    vec3 m = tap(vec2(1.0, -1.0));
    vec3 s = e * 0.125 + (a + c + g + i) * 0.03125 + (b + d + f + h) * 0.0625 + (j + k + l + m) * 0.125;
    frag = vec4(s, 1.0);
}
"#;

/// Blend a blurrier level into the next sharper one with a tent filter.
pub const UP_FS: &str = r#"
uniform sampler2D u_tex;    // the smaller, blurrier level
uniform sampler2D u_base;   // this level
uniform vec2 u_texel;
uniform float u_mix;
in vec2 v_uv;
out vec4 frag;
void main() {
    vec2 t = u_texel;
    vec3 s = texture(u_tex, v_uv).rgb * 4.0;
    s += (texture(u_tex, v_uv + vec2(t.x, 0.0)).rgb + texture(u_tex, v_uv - vec2(t.x, 0.0)).rgb
        + texture(u_tex, v_uv + vec2(0.0, t.y)).rgb + texture(u_tex, v_uv - vec2(0.0, t.y)).rgb) * 2.0;
    s += texture(u_tex, v_uv + t).rgb + texture(u_tex, v_uv - t).rgb
       + texture(u_tex, v_uv + vec2(t.x, -t.y)).rgb + texture(u_tex, v_uv + vec2(-t.x, t.y)).rgb;
    frag = vec4(mix(texture(u_base, v_uv).rgb, s / 16.0, u_mix), 1.0);
}
"#;

/// The share of each 4x4 block of the scene that is open sky (nothing
/// drawn: depth at the far end), from four of its pixels.
pub const SKY_MASK_FS: &str = r#"
uniform sampler2D u_depth;
out vec4 frag;
void main() {
    ivec2 p = ivec2(gl_FragCoord.xy) * 4;
    ivec2 last = textureSize(u_depth, 0) - 1;
    float sky = 0.0;
    for (int i = 0; i < 4; i++) {
        ivec2 q = min(p + ivec2(1 + 2 * (i & 1), 1 + (i & 2)), last);
        float d = texelFetch(u_depth, q, 0).r;
#ifdef DEEP_DEPTH
        d = 1.0 - d;
#endif
        sky += step(0.99999, d);
    }
    frag = vec4(sky * 0.25);
}
"#;

/// Shafts of sunlight: march from each pixel towards the sun and count how
/// much open sky lies in between, in the quarter-size sky mask.
pub const RAYS_FS: &str = r#"
uniform sampler2D u_sky;
uniform vec2 u_sun_uv;
uniform float u_aspect;
uniform int u_samples;
in vec2 v_uv;
out vec4 frag;
float ign(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
void main() {
    vec2 delta = u_sun_uv - v_uv;
    float span = length(delta * vec2(u_aspect, 1.0));
    float n = float(u_samples);
    vec2 stepv = delta / n * min(1.0, 0.9 / max(span, 0.001));
    vec2 uv = v_uv + stepv * ign(gl_FragCoord.xy);
    float sum = 0.0;
    float wgt = 1.0;
    for (int i = 0; i < 28; i++) {
        if (i >= u_samples) break;
        vec2 c = clamp(uv, vec2(0.001), vec2(0.999));
        float sky = texture(u_sky, c).r;
        // Sky close to the sun counts most.
        vec2 ds = (u_sun_uv - uv) * vec2(u_aspect, 1.0);
        sum += sky * wgt * exp(-dot(ds, ds) * 5.0);
        wgt *= pow(0.955, 28.0 / n);
        uv += stepv;
    }
    frag = vec4(vec3(sum / n), 1.0);
}
"#;

/// Texels along each side of the grade table (`GRADE_LUT_FS`).
pub const GRADE_LUT_SIZE: i32 = 33;

/// The final colour pass's tonemap and grade (`grade` in `COMPOSITE_FS`)
/// worked out ahead for a 33 x 33 x 33 grid of colours, one slice (blue)
/// per draw: the composite then looks each pixel's colour up in it instead
/// of working the curves out. The grid is spaced by `sqrt(c / (c + 0.5))`
/// (`grade_coord`), even in what the eye sees, so the table matches the
/// curves to within a fifth of a screen level.
/// Follows `GRADE`.
pub const GRADE_LUT_FS: &str = r#"
uniform float u_slice;
out vec4 frag;
void main() {
    vec3 s = vec3(floor(gl_FragCoord.xy), u_slice) / 32.0;
    // `grade_coord` the other way; the top of the grid stands for the
    // brightest colours (some 12 000 times white, where the curve is flat).
    s = min(s, vec3(0.99998));
    vec3 c = 0.5 * s * s / (1.0 - s * s);
    frag = vec4(grade(c), 1.0);
}
"#;

/// The tonemap and grade: from the scene's light (exposure applied) to
/// the screen's colour, before the vignette and the glass.
pub const GRADE: &str = r#"
uniform float u_desat;
uniform vec3 u_grade;       // contrast, saturation, vignette
uniform vec3 u_tint_shadow;
uniform vec3 u_tint_light;
vec3 aces(vec3 c) {
    return (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
}
vec3 grade(vec3 c) {
    c = mix(c, vec3(dot(c, vec3(0.3, 0.6, 0.1))), u_desat);
    c = aces(c);
    c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
    // A gentle S-curve, a little more colour, split toning.
    float l = dot(c, vec3(0.299, 0.587, 0.114));
    c = mix(vec3(l), c, u_grade.y);
    c = mix(c, c * c * (3.0 - 2.0 * c), u_grade.x);
    return c * mix(u_tint_shadow, u_tint_light, smoothstep(0.0, 0.8, l));
}
"#;

/// Final pass (follows `GRADE`): bloom, light shafts, frosted glass behind
/// the HUD, exposure, tonemapping, grading, vignette and dither.
pub const COMPOSITE_FS: &str = r#"
uniform sampler2D u_scene;
uniform sampler2D u_bloom;
uniform sampler2D u_blur;
uniform sampler2D u_rays;
uniform float u_hdr;
uniform float u_exposure;
uniform float u_bloom_k;
uniform vec3 u_ray_col;
uniform vec2 u_res;
uniform float u_time;
uniform int u_glass_n;
uniform vec4 u_glass[16];   // x, y, width, height in pixels from the top left
uniform float u_glass_r[16];
uniform vec2 u_scene_texel; // 1 / the scene's size in pixels
uniform float u_upscale;    // 1 when the scene was drawn smaller than the screen
uniform sampler3D u_lut;    // `grade` worked out ahead (`GRADE_LUT_FS`)
uniform float u_lut_on;
in vec2 v_uv;
out vec4 frag;

// The scene enlarged with a Catmull-Rom filter (sharper than bilinear),
// from five bilinear taps.
vec3 catmull_rom(vec2 uv) {
    vec2 px = uv / u_scene_texel;
    vec2 p = floor(px - 0.5) + 0.5;
    vec2 f = px - p;
    vec2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    vec2 w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    vec2 w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    vec2 w3 = f * f * (-0.5 + 0.5 * f);
    vec2 w12 = w1 + w2;
    vec2 t0 = (p - 1.0) * u_scene_texel;
    vec2 t3 = (p + 2.0) * u_scene_texel;
    vec2 t12 = (p + w2 / w12) * u_scene_texel;
    float a = w12.x * w0.y, b = w0.x * w12.y, c = w12.x * w12.y, d = w3.x * w12.y, e = w12.x * w3.y;
    vec3 s = texture(u_scene, vec2(t12.x, t0.y)).rgb * a
           + texture(u_scene, vec2(t0.x, t12.y)).rgb * b
           + texture(u_scene, t12).rgb * c
           + texture(u_scene, vec2(t3.x, t12.y)).rgb * d
           + texture(u_scene, vec2(t12.x, t3.y)).rgb * e;
    return max(s / (a + b + c + d + e), vec3(0.0));
}

// Enlarge, then sharpen edges in proportion to how much contrast is
// already there (like AMD's contrast adaptive sharpening), never beyond
// the neighbours' range, so there are no halos.
vec3 upscaled(vec2 uv) {
    vec3 c = catmull_rom(uv);
    vec3 n = texture(u_scene, uv + vec2(0.0, u_scene_texel.y)).rgb;
    vec3 s = texture(u_scene, uv - vec2(0.0, u_scene_texel.y)).rgb;
    vec3 e = texture(u_scene, uv + vec2(u_scene_texel.x, 0.0)).rgb;
    vec3 w = texture(u_scene, uv - vec2(u_scene_texel.x, 0.0)).rgb;
    vec3 lo = min(c, min(min(n, s), min(e, w)));
    vec3 hi = max(c, max(max(n, s), max(e, w)));
    // Judged on brightness squeezed into 0..1, as the screen will show it.
    float l = dot(lo / (1.0 + lo), vec3(0.3, 0.6, 0.1));
    float h = dot(hi / (1.0 + hi), vec3(0.3, 0.6, 0.1));
    float amp = sqrt(clamp(min(l, 1.0 - h) / max(h, 1e-4), 0.0, 1.0));
    float k = -amp * 0.16;
    vec3 sharp = (c + k * (n + s + e + w)) / (1.0 + 4.0 * k);
    return clamp(sharp, lo, hi);
}

float ign(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }

// Where colour `c` falls in the grade table, as a texture coordinate on
// its 33 texel centres.
vec3 grade_coord(vec3 c) {
    vec3 s = sqrt(c) * inversesqrt(c + 0.5);
    return s * (32.0 / 33.0) + 0.5 / 33.0;
}

void main() {
    vec3 c = u_upscale > 0.5 ? upscaled(v_uv) : texture(u_scene, v_uv).rgb;
    vec3 bloom = texture(u_bloom, v_uv).rgb;
    // Frosted glass under the HUD panels.
    vec2 px = vec2(v_uv.x, 1.0 - v_uv.y) * u_res;
    float glass = 0.0;
    for (int i = 0; i < 16; i++) {
        if (i >= u_glass_n) break;
        vec4 g = u_glass[i];
        vec2 half_size = g.zw * 0.5;
        vec2 d = abs(px - (g.xy + half_size)) - half_size;
        // Half a pixel or more outside the panel's box, the rounded panel
        // (which lies inside it) adds nothing: skip the rest, as for most
        // of the screen.
        if (max(d.x, d.y) >= 0.5) continue;
        vec2 q = d + u_glass_r[i];
        float sd = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - u_glass_r[i];
        glass = max(glass, 1.0 - smoothstep(-1.0, 0.5, sd));
    }
    if (glass > 0.0) c = mix(c, texture(u_blur, v_uv).rgb, glass);
    if (u_hdr > 0.5) {
        c = mix(c, bloom, u_bloom_k * (1.0 - 0.6 * glass));
        // No shafts (the sun out of sight): their buffer is black.
        if (u_ray_col != vec3(0.0)) {
            float rays = texture(u_rays, v_uv).r;
            c += u_ray_col * rays * (1.0 - 0.5 * glass);
        }
        c = max(c * u_exposure, vec3(0.0));
        if (u_lut_on > 0.5) {
            c = texture(u_lut, grade_coord(c)).rgb;
        } else {
            c = grade(c);
        }
    } else {
        c = mix(c, max(c, bloom), 0.25 * (1.0 - glass));
        // Grade: a gentle S-curve, a little more colour, split toning.
        float l = dot(c, vec3(0.299, 0.587, 0.114));
        c = mix(vec3(l), c, u_grade.y);
        c = mix(c, c * c * (3.0 - 2.0 * c), u_grade.x);
        c *= mix(u_tint_shadow, u_tint_light, smoothstep(0.0, 0.8, l));
    }
    vec2 vg = v_uv - 0.5;
    c *= 1.0 - u_grade.z * smoothstep(0.25, 1.1, dot(vg, vg) * 2.2);
    // The glass darkens what is behind it so text stays readable.
    c = mix(c, c * 0.42 + vec3(0.012, 0.016, 0.024), glass);
    c += (ign(gl_FragCoord.xy + fract(u_time) * 61.0) - 0.5) / 255.0;
    frag = vec4(c, 1.0);
}
"#;
