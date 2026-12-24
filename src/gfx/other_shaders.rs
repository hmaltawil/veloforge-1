//! Otherworld's GLSL: its sky (the ringed planet, its moons, nebula and
//! aurora), its ground and its road; and what the shared shaders
//! (`shaders.rs`) use of it where `OTHERWORLD` is defined. Its programs are
//! compiled only when that scenery is first ridden (`GlState::enter_world`),
//! so the others' shaders stay as they are.

/// Before every one of its shaders.
pub const OTHERWORLD: &str = "#define OTHERWORLD\n";

/// The world's own light (after `LIGHT`): what glows, how it answers the
/// rider, its banded stone, and the planet.
pub const OTHER: &str = r#"
// Where your rider is; how far the next ring of light has got (0 to 1),
// how hard they ride (1 at threshold) and how strongly the ground
// answers them; and how far along the road they are.
uniform vec3 u_rider;
uniform vec3 u_pulse;
// The colour the world answers in (`pulse_colour`).
uniform vec3 u_pulse_col;
uniform float u_rider_d;
// How much everything glows: a little by day, fully after dark.
uniform float u_life;
// Towards the planet, and the light on it.
uniform vec3 u_planet;
uniform vec3 u_planet_sun;
uniform float u_planet_lum;

const vec3 GLOW = vec3(0.09, 0.8, 0.74);
const vec3 EMBER = vec3(1.0, 0.42, 0.09);

// Rings of light running out from the rider, one for every three turns of
// the pedals (slow enough never to flicker), fading over some thirty metres.
float pulse_wave(vec3 p) {
    float d = length(p.xz - u_rider.xz);
    if (d > 70.0) return 0.0;
    float s = fract(d / 14.0 - u_pulse.x);
    float ring = pow(s, 9.0) * (1.0 - smoothstep(0.95, 1.0, s));
    return u_pulse.z * exp(-d / 15.0) * (0.03 + ring) * smoothstep(0.6, 2.4, d);
}

// Banded stone: layers of cream, rose, plum and rust, each its own thickness,
// bending a little across the land; `y` is how far up through them.
vec3 stone_layers(float y, float soft) {
    float a = vnoise(vec2(y, 1.7));
    float b = vnoise(vec2(y * 3.1, 8.3));
    vec3 cream = vec3(0.56, 0.43, 0.32);
    vec3 rose = vec3(0.42, 0.17, 0.13);
    vec3 plum = vec3(0.17, 0.09, 0.15);
    vec3 slate = vec3(0.23, 0.22, 0.31);
    vec3 c = mix(rose, cream, smoothstep(0.35, 0.62, a));
    c = mix(c, plum, smoothstep(0.32, 0.18, a));
    c = mix(c, slate, smoothstep(0.62, 0.85, b) * 0.65);
    // Thin seams between the layers.
    float seam = smoothstep(0.1, 0.0, abs(fract(y * 1.7) - 0.5)) * (1.0 - soft);
    return mix(c * (0.82 + 0.36 * b), cream * 1.15, seam * 0.35);
}
vec3 banded_stone(vec3 p, vec2 w, float soft) {
    return stone_layers(p.y * 0.21 + vnoise(w * 0.011) * 3.15 + vnoise(w * 0.05 + 3.0) * 0.77, soft);
}

// ---- the planet ------------------------------------------------------------
const float PLANET_R = 0.2;       // its angular radius (as a tangent)
const float RING_IN = 1.32;
const float RING_OUT = 2.25;
const float RING_OPEN = 0.23;     // how far the rings lie open to us (sine)

float ring_density(float r) {
    if (r < RING_IN || r > RING_OUT) return 0.0;
    float t = (r - RING_IN) / (RING_OUT - RING_IN);
    float n = 0.45 + 0.35 * vnoise(vec2(t * 23.0, 2.0)) + 0.3 * vnoise(vec2(t * 71.0, 5.0));
    n *= smoothstep(0.0, 0.1, t) * smoothstep(1.0, 0.95, t);
    // The gaps its moons have swept.
    n *= 1.0 - 0.92 * smoothstep(0.022, 0.012, abs(t - 0.63));
    n *= 1.0 - 0.7 * smoothstep(0.012, 0.006, abs(t - 0.86));
    n *= mix(0.4, 1.0, smoothstep(0.12, 0.34, t));
    return clamp(n, 0.0, 0.95);
}

// The planet and its rings seen along `d`: colour, and how much of the sky
// behind it hides.
vec4 planet(vec3 d) {
    float s = dot(d, u_planet);
    if (s < 0.905) return vec4(0.0);
    vec3 X = normalize(cross(vec3(0.0, 1.0, 0.0), u_planet));
    vec3 Y = cross(u_planet, X);
    // Turned so its rings lie aslant.
    const float TC = 0.927;
    const float TS = 0.375;
    vec3 U = X * TC + Y * TS;
    vec3 V = Y * TC - X * TS;
    vec2 q = vec2(dot(d, U), dot(d, V)) / (s * PLANET_R);
    vec3 L = vec3(dot(u_planet_sun, U), dot(u_planet_sun, V), -dot(u_planet_sun, u_planet));
    const float CB = 0.9732;      // cosine of the opening
    vec3 A = vec3(0.0, CB, RING_OPEN);
    float r = length(q);
    float v = -q.y / RING_OPEN;
    float rr = length(vec2(q.x, v));
    vec4 o = vec4(0.0);
    // The rings, but for the part behind the globe.
    float dens = ring_density(rr);
    if (dens > 0.0 && (v > 0.0 || r > 1.0)) {
        vec3 P = vec3(q.x, q.y, v * CB);
        float t = dot(P, L);
        float sh = t < 0.0 ? smoothstep(0.96, 1.04, length(P - L * t)) : 1.0;
        float tone = vnoise(vec2(rr * 9.0, 4.0));
        vec3 c = mix(vec3(0.86, 0.72, 0.56), vec3(0.62, 0.45, 0.42), tone);
        o = vec4(c * (0.06 + 0.94 * sh), dens * (0.35 + 0.65 * sh));
    }
    if (r < 1.0) {
        vec3 n = vec3(q, sqrt(1.0 - r * r));
        float lat = dot(n, A);
        float lon = atan(n.x, dot(n, vec3(0.0, -RING_OPEN, CB))) + u_time * 0.002;
        // Bands of cloud, sheared into eddies where they pass each other.
        float eddy = fbm3(vec2(lon * 3.2, lat * 10.0)) - 0.5;
        float b = lat * 6.5 + eddy * 0.9;
        float broad = vnoise(vec2(b, 3.3));
        float thin = vnoise(vec2(b * 3.7 + eddy, 9.1));
        vec3 c = mix(vec3(0.87, 0.66, 0.42), vec3(0.62, 0.27, 0.16), smoothstep(0.35, 0.7, broad));
        c = mix(c, vec3(0.95, 0.86, 0.72), smoothstep(0.55, 0.85, thin) * 0.7);
        c = mix(c, vec3(0.36, 0.34, 0.44), smoothstep(0.62, 0.95, abs(lat)));
        // A storm that never blows out.
        vec2 st = vec2((lon - 0.35) * 1.0, (lat + 0.33) * 2.1);
        float eye = length(st + eddy * 0.05);
        c = mix(c, vec3(0.93, 0.5, 0.3) * (0.8 + 0.4 * sin(eye * 60.0 + atan(st.y, st.x) * 2.0)), smoothstep(0.2, 0.12, eye));
        float ndl = dot(n, L);
        float lit = smoothstep(-0.1, 0.55, ndl);
        // The rings' shadow across it.
        float t = -lat / (abs(dot(L, A)) > 0.01 ? dot(L, A) : 0.01);
        if (t > 0.0) lit *= 1.0 - 0.75 * ring_density(length(n + L * t));
        float limb = pow(1.0 - n.z, 2.5);
        c = c * lit * (0.55 + 0.45 * n.z) + vec3(0.45, 0.62, 0.8) * limb * smoothstep(-0.25, 0.4, ndl) * 0.6;
        float edge = smoothstep(1.0, 0.992, r);
        // Its night side is only there where the sky is dark.
        float solid = edge * mix(0.12 + 0.88 * smoothstep(0.0, 0.25, lit), 1.0, u_night);
        o = vec4(mix(c, o.rgb, v > 0.0 ? o.a : 0.0), max(solid, v > 0.0 ? o.a : 0.0));
    }
    o.rgb *= u_planet_lum;
    // Lost behind thick weather.
    o.a *= smoothstep(0.02, 0.3, u_planet_lum);
    // Sinking into the haze over the horizon.
    o.a *= smoothstep(-0.02, 0.1, d.y);
    return o;
}
"#;

/// Its meadows in flower (after `GROUND_MAP`), for the ground and for the
/// blades that stand on it.
pub const OTHER_BLOOM: &str = r#"
// The drifts of flowers where the ground's slow noise is `n1` and its patches
// `patchy`: their colour, and how thick they stand. They follow the land's own
// contours, as its agate does: coral, gold, white and violet in turn, in swathes.
vec4 bloom(float n1, float patchy) {
    vec3 c = mix(vec3(0.62, 0.1, 0.13), vec3(0.72, 0.36, 0.05), smoothstep(0.37, 0.43, n1));
    c = mix(c, vec3(0.66, 0.36, 0.36), smoothstep(0.46, 0.51, n1));
    c = mix(c, vec3(0.31, 0.13, 0.62), smoothstep(0.54, 0.59, n1));
    c = mix(c, vec3(0.6, 0.09, 0.32), smoothstep(0.64, 0.7, n1));
    float swathe = 0.62 + 0.38 * smoothstep(0.1, 0.3, abs(fract(n1 * 17.0) - 0.5));
    return vec4(c, smoothstep(0.47, 0.57, patchy) * swathe);
}
"#;

/// The sky (after `NOISE`, `LIGHT` and `OTHER`).
pub const OTHER_SKY_FS: &str = r#"
uniform mat4 u_inv_vp;
uniform float u_stars;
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

// A small moon at `m`, `r` across (radius).
vec4 moon(vec3 d, vec3 m, float r, vec3 tint) {
    float s = dot(d, m);
    if (s < 1.0 - r * r) return vec4(0.0);
    vec3 X = normalize(cross(vec3(0.0, 1.0, 0.0), m));
    vec3 Y = cross(m, X);
    vec2 q = vec2(dot(d, X), dot(d, Y)) / (s * r);
    float l = length(q);
    if (l >= 1.0) return vec4(0.0);
    vec3 n = vec3(q, sqrt(1.0 - l * l));
    vec3 L = vec3(dot(u_planet_sun, X), dot(u_planet_sun, Y), -dot(u_planet_sun, m));
    float seas = smoothstep(0.4, 0.62, fbm3(n.xy * 2.6 + r * 90.0));
    float pits = vnoise(n.xy * 9.0 + 4.0);
    float lit = smoothstep(-0.02, 0.4, dot(n, L));
    vec3 c = tint * (1.0 - 0.4 * seas) * (0.8 + 0.4 * pits) * lit;
    return vec4(c * u_planet_lum, smoothstep(1.0, 0.95, l) * mix(lit, 1.0, u_night) * smoothstep(0.0, 0.12, d.y) * smoothstep(0.02, 0.3, u_planet_lum));
}

void main() {
    vec4 a = u_inv_vp * vec4(v_ndc, -1.0, 1.0);
    vec4 b = u_inv_vp * vec4(v_ndc, 1.0, 1.0);
    vec3 d = normalize(b.xyz / b.w - a.xyz / a.w);
    vec3 c = sky_color(d);
    if (d.y > 0.0) {
        float rise = smoothstep(0.0, 0.22, d.y);
        // Above the haze its blue comes through sooner than ours would.
        c = mix(c, u_sky_top * 1.15 + vec3(0.02, 0.07, 0.1), smoothstep(0.05, 0.42, d.y) * 0.62 * (1.0 - u_night) * (1.0 - u_clouds));
        if (u_stars > 0.0) {
            // A nebula right across the sky, rose and blue-green, dark
            // lanes of dust through it.
            float off = dot(d, normalize(vec3(0.62, 0.5, 0.4))) * 2.3;
            float band = exp(-off * off);
            vec2 q = vec2(atan(d.x, d.z) * 1.6, d.y * 3.2);
            float gas = fbm(q * 1.7 + 3.0);
            float dust = fbm3(q * 3.1 + gas * 1.4 + 11.0);
            vec3 hue = mix(vec3(0.75, 0.16, 0.42), vec3(0.1, 0.5, 0.62), smoothstep(0.35, 0.65, fbm3(q * 0.8 + 7.0)));
            c += hue * band * pow(gas, 2.2) * smoothstep(0.68, 0.36, dust) * 0.34 * u_stars * rise;
            float st = star_layer(d, 140.0, 0.98) * 1.8 + star_layer(d, 300.0, 0.965 - 0.03 * band) * 0.6;
            vec3 tint = mix(vec3(1.0, 0.82, 0.66), vec3(0.7, 0.85, 1.0), hash12(floor(d.xz * 400.0)));
            c += tint * st * u_stars * rise;
            // The aurora: curtains drawn across the sky, folding slowly,
            // green at the hem and violet above.
            float up = 0.0;
            vec3 glow = vec3(0.0);
            for (int i = 0; i < 6; i++) {
                float h = 1.0 + 0.09 * float(i);
                vec2 p = d.xz / (d.y + 0.12) * h;
                float fold = vnoise(p * 0.75 + vec2(u_time * 0.018, 1.0)) * 1.0 + vnoise(p * 1.9 - vec2(0.0, u_time * 0.03)) * 0.42;
                float line = exp(-abs(fold - 0.72) * 17.0);
                float rays = 0.55 + 0.45 * vnoise(vec2(p.x * 9.0 + p.y * 6.0, u_time * 0.25 + float(i) * 0.1));
                glow += mix(vec3(0.08, 0.75, 0.42), vec3(0.42, 0.14, 0.75), float(i) / 5.0) * line * rays * (1.0 - 0.13 * float(i));
            }
            c += glow * 0.05 * u_stars * smoothstep(0.03, 0.3, d.y) * smoothstep(1.0, 0.45, d.y);
        }
        if (u_night < 0.5) {
            // A halo round the sun, as in air full of ice: red within, blue
            // without, brightest at its top and sides.
            float away = acos(clamp(dot(d, u_sun), -1.0, 1.0));
            float x = (away - 0.384) / 0.03;
            if (abs(x) < 3.0) {
                vec3 arc = exp(-vec3(x + 0.55, x, x - 0.6) * vec3(x + 0.55, x, x - 0.6) * vec3(3.0, 2.4, 1.6));
                float side = abs(d.y - u_sun.y) < 0.2 ? exp(-pow((d.y - u_sun.y) * 16.0, 2.0)) : 0.0;
                c += arc * u_sun_col * (0.1 + 0.4 * side) * (1.0 - u_clouds) * rise;
            }
        } else if (u_stars > 0.0) {
            // Now and then a shooting star.
            float nth = floor(u_time / 7.0);
            float go = fract(u_time / 7.0) * 7.0;
            if (go < 1.1) {
                vec2 r = vec2(hash12(vec2(nth, 3.1)), hash12(vec2(nth, 8.7)));
                float az = atan(u_planet.x, -u_planet.z) - 1.9 + 1.7 * r.x;
                vec3 from = normalize(vec3(sin(az), 0.55 + 0.4 * r.y, -cos(az)));
                vec3 way = normalize(cross(from, vec3(0.3 - 0.6 * r.y, 1.0, 0.2)));
                vec3 at = d - from * dot(d, from);
                float along = dot(at, way);
                float across = length(at - way * along);
                float head = go * 0.42;
                float tail = smoothstep(head - 0.24, head, along) * step(along, head) * step(0.0, dot(d, from));
                c += vec3(0.75, 0.95, 1.0) * tail * tail * smoothstep(0.0032 * tail + 0.0004, 0.0, across) * 1.7 * smoothstep(1.1, 0.7, go) * u_stars;
            }
        }
        c += u_disk * smoothstep(0.99975, 0.99988, dot(d, u_sun)) * (1.0 - u_night);
        vec4 m = moon(d, normalize(vec3(-0.77, 0.47, 0.43)), 0.034, vec3(0.62, 0.78, 0.8));
        c = mix(c, m.rgb, m.a);
        m = moon(d, normalize(vec3(-0.16, 0.36, -0.9)), 0.016, vec3(0.9, 0.62, 0.45));
        c = mix(c, m.rgb, m.a);
        vec4 p = planet(d);
        c = mix(c, p.rgb, p.a);
        // Thin cloud drawn out in long combed streaks, and a few banks of it.
        float t = 1400.0 / max(d.y, 0.02);
        vec2 q = world_xz(u_cam + d * t);
        float far = exp(-t * 0.00007) * smoothstep(0.0, 0.07, d.y);
        float comb = fbm_over(vec2(dot(q, vec2(0.00012, 0.00009)), dot(q, vec2(-0.0006, 0.0008))) + u_time * 0.0012, 0.48);
        comb = smoothstep(0.48, 0.9, comb) * mix(0.3, 0.5, u_night) * (1.0 - u_clouds) * far;
        c = mix(c, u_cloud_lit * 0.85 + c * 0.2, comb);
        float cov = cloud_cover(q);
        if (cov > 0.0) {
            vec2 sw = normalize(vec2(u_sun.x, -u_sun.z) + vec2(1.0e-5));
            float toward = cloud_cover(q + sw * 240.0);
            float thick = fbm3(q * 0.003 + 5.0);
            float dark = clamp(0.2 + 0.75 * (toward - 0.25) + 0.5 * smoothstep(0.4, 0.9, thick) * cov, 0.0, 1.0);
            vec3 cc = mix(u_cloud_lit, u_cloud_dark, dark);
            cc += u_sun_col * u_glow * 0.7 * pow(max(dot(d, u_sun), 0.0), 8.0) * (1.0 - cov * 0.8) * (1.0 - u_night);
            cc = mix(sky_color(normalize(vec3(d.x, 0.03, d.z))), cc, far);
            // Clear nights and days keep the planet in sight.
            c = mix(c, cc, cov * smoothstep(0.0, 0.05, d.y) * mix(0.55, 1.0, u_clouds));
        }
    }
    frag = out_col(c);
}
"#;

/// The ground (in place of `TERRAIN_FS`): moss in blue-green and mauve,
/// inlaid with pale mineral bands like the rings of an agate, which glow
/// after dark; banded stone where it is steep; pale sand by the water.
pub const OTHER_TERRAIN_FS: &str = r#"
uniform float u_water;
uniform float u_wet;
in vec3 v_pos;
in vec3 v_nrm;
in float v_dist;
in float v_forest;
out vec4 frag;
#ifdef FAR_LAND
uniform float u_cut;
#endif
void main() {
#ifdef FAR_LAND
    if (max(abs(v_pos.x), abs(v_pos.z)) < u_cut) discard;
#endif
    vec3 n = normalize(v_nrm);
    vec2 w = world_xz(v_pos);
    float dcam = length(v_pos - u_cam);
    // The bed of the lake, seen through so much water that none of its light
    // gets out (`WATER_FS` leaves it out past 26 m): most of the lake's.
    float deep = u_water - v_pos.y;
    if (deep > 0.0 && dcam * deep > 34.0 * (u_cam.y - v_pos.y)) {
        frag = vec4(0.0, 0.0, 0.0, 1.0);
        return;
    }
    float detail = 1.0 - smoothstep(40.0, 260.0, dcam);
    float near = 1.0 - smoothstep(10.0, 90.0, dcam);
    vec3 gm;
    bool mapped = ground_map(v_pos, gm);
    float n1 = mapped ? gm.r : fbm(w * 0.012);
    float coarse = mapped ? gm.g : fbm3(w * 0.11);
    float n2 = detail > 0.0
        ? mix(0.5, (coarse * 0.875 + fbm_fine(w * 0.11)) / 0.96875, 0.4 + 0.6 * detail)
        : mix(0.5, coarse, 0.4);
    float n3 = detail > 0.0 ? mix(0.5, vnoise(w * 1.7), detail) : 0.5;
    float n4 = near > 0.0 ? mix(0.5, vnoise(w * 7.0), near) : 0.5;
    vec3 col = grass_albedo(n1) * (0.72 + 0.42 * n2 + 0.12 * n3) * (0.86 + 0.28 * n4);
    // Agate: bands following the land's own slow noise.
    float ring = n1 * 11.0 + coarse * 0.35;
    float band = abs(fract(ring) - 0.5);
    float px = max(fwidth(ring), 1.0e-4);
    float open_land = 1.0 - smoothstep(0.15, 0.6, v_forest);
    float inlay = (1.0 - smoothstep(0.045, 0.045 + max(px, 0.02), band)) * min(0.09 / px, 1.0);
    float some = smoothstep(0.42, 0.6, mapped ? gm.b : fbm3(w * 0.021 + 9.0));
    vec3 mineral = mix(vec3(0.42, 0.33, 0.3), vec3(0.26, 0.24, 0.33), n2) * (0.75 + 0.5 * n3);
    col = mix(col, mineral, inlay * (0.25 + 0.6 * some));
    // Drifts of flowers, flecked close by with the leaves between them.
    vec4 fl4 = bloom(n1, mapped ? gm.b : fbm3(w * 0.021 + 9.0));
    fl4.a *= open_land * smoothstep(0.6, 1.8, v_pos.y - u_water);
    col = mix(col, fl4.rgb * (0.6 + 0.45 * n2 + 0.3 * n4), fl4.a * mix(0.62, smoothstep(0.32, 0.68, 0.5 * (n3 + n4)) * 0.85, near));
    // Under the trees: dark mould, mauve and rust.
    vec3 mould = mix(vec3(0.03, 0.045, 0.06), vec3(0.11, 0.045, 0.075), n2) * (0.75 + 0.5 * n3);
    col = mix(col, mould, smoothstep(0.15, 0.6, v_forest));
    // Stone.
    float rock = smoothstep(0.88, 0.7, n.y + (n2 - 0.5) * 0.12);
    if (rock > 0.0) {
        float soft = smoothstep(200.0, 900.0, dcam);
        // (The ground's own slow noises, read already, bend the layers.)
        float patchy = mapped ? gm.b : fbm3(w * 0.021 + 9.0);
        vec3 stone = stone_layers(v_pos.y * 0.21 + n1 * 3.6 + patchy * 1.4, soft);
        float fl = length(n.xz);
        vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
        vec2 fc = vec2(dot(w, vec2(t.x, -t.y)), v_pos.y);
        float grain = 0.5;
        if (detail > 0.0) {
            grain = mix(0.5, vnoise(fc * vec2(0.35, 0.9)) * 0.6 + vnoise(fc * vec2(1.6, 2.6)) * 0.4, detail);
        }
        col = mix(col, stone * (0.72 + 0.56 * grain), rock);
    }
    // Pale sand by the water, rippled.
    float shore = (1.0 - smoothstep(0.35, 1.5, v_pos.y - u_water + n1 * 0.8)) * smoothstep(0.7, 0.9, n.y);
    float ripples = 0.92 + 0.08 * sin(dot(w, vec2(0.9, 0.5)) * 4.0 + n2 * 9.0) * near;
    col = mix(col, vec3(0.6, 0.45, 0.38) * (0.8 + 0.3 * n3) * ripples, shore);
    col *= 1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.35, v_pos.y - u_water));
    float below = smoothstep(0.0, -3.0, v_pos.y - u_water);
    col = mix(col, col * vec3(0.35, 0.7, 0.75), below);
    col *= 1.0 - 0.25 * u_wet;

    vec3 nb = normalize(n + vec3(n2 - 0.5, 0.0, n3 - 0.5) * 0.45 * detail);
    float ao = 1.0 - 0.45 * smoothstep(0.3, 0.8, v_forest);
    float vis = sun_vis(v_pos, n);
    vec3 lit = shade(col, nb, ao, vis) + col * lamp_light(v_pos, n);
    // The bands' light, wandering along them.
    if (u_life > 0.02) {
        float vein = (1.0 - smoothstep(0.0, 0.03 + px, band)) * min(0.05 / px, 1.0);
        float wander = 0.25 + 0.75 * pow(0.5 + 0.5 * sin(u_time * 0.45 + w.x * 0.021 + w.y * 0.017 + n1 * 31.0), 3.0);
        vec3 hue = mix(GLOW, mix(vec3(0.5, 0.2, 0.95), EMBER, step(0.62, coarse)), smoothstep(0.5, 0.75, n1));
        // The flowers keep a little of the day.
        lit += fl4.rgb * fl4.a * (1.0 - rock) * u_life * 0.12;
        lit += hue * vein * wander * u_life * 0.5 * (1.0 - rock) * (1.0 - below) * (0.35 + 0.65 * some);
        // Motes of light in the mould under the trees (lost in daylight).
        if (near > 0.0 && u_life > 0.15) {
            vec2 cell = floor(w * 1.6);
            float h = hash12(cell);
            if (h > 0.86) {
                vec2 ff = fract(w * 1.6) - 0.5 - (vec2(hash12(cell + 1.7), hash12(cell + 5.1)) - 0.5) * 0.6;
                float on = 0.5 + 0.5 * sin(u_time * (0.6 + h) + h * 90.0);
                lit += mix(GLOW, EMBER, step(0.96, h)) * smoothstep(0.1, 0.02, length(ff)) * near * on * u_life * 1.4
                    * (0.35 + 0.65 * (1.0 - open_land)) * (1.0 - below);
            }
        }
        // Where the water laps, it shines.
        float lap = smoothstep(0.55, 0.05, abs(v_pos.y - u_water - 0.12 - 0.08 * sin(u_time * 0.9 + n1 * 30.0)));
        lit += GLOW * lap * u_life * 0.35;
    }
    float wave = pulse_wave(v_pos);
    if (wave > 0.002) lit += u_pulse_col * wave * (0.1 + 0.9 * n3 * n4) * (1.0 - below);
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// The road (in place of `ROAD_FS`): six-sided slabs of dark, polished
/// stone, a line of clear quartz along each edge that lights up after dark,
/// studs down the middle.
pub const OTHER_ROAD_FS: &str = r#"
uniform float u_wet;
in vec3 v_pos;
in vec2 v_uv;
out vec4 frag;
float band(float x, float lo, float hi, float h) {
    return max(min(x + h, hi) - max(x - h, lo), 0.0) / (2.0 * h);
}
// Six-sided slabs one unit across: how far inside its edge `p` is, and
// which slab.
vec3 slab(vec2 p) {
    const vec2 S = vec2(1.0, 1.7320508);
    vec2 a = mod(p, S) - S * 0.5;
    vec2 b = mod(p - S * 0.5, S) - S * 0.5;
    vec2 g = dot(a, a) < dot(b, b) ? a : b;
    vec2 q = abs(g);
    return vec3(0.5 - max(q.x, dot(q, vec2(0.5, 0.8660254))), floor((p - g) * 2.0 + 0.5));
}
// The planet as polished stone shows it: its disc, its bands and its rings,
// without the fine weather, which the slabs would break up anyway.
vec4 planet_mirrored(vec3 d) {
    float s = dot(d, u_planet);
    if (s < 0.905) return vec4(0.0);
    vec3 X = normalize(cross(vec3(0.0, 1.0, 0.0), u_planet));
    vec3 Y = cross(u_planet, X);
    vec3 U = X * 0.927 + Y * 0.375;
    vec3 V = Y * 0.927 - X * 0.375;
    vec2 q = vec2(dot(d, U), dot(d, V)) / (s * PLANET_R);
    vec3 L = vec3(dot(u_planet_sun, U), dot(u_planet_sun, V), -dot(u_planet_sun, u_planet));
    float r = length(q);
    float rr = length(vec2(q.x, q.y / RING_OPEN));
    float ring = smoothstep(RING_IN, 1.5, rr) * smoothstep(RING_OUT, 2.15, rr) * 0.7;
    if (r > 1.0 || q.y < 0.0) {
        if (r > 1.0) return vec4(vec3(0.74, 0.58, 0.49) * u_planet_lum, ring * smoothstep(0.02, 0.3, u_planet_lum));
    } else {
        ring = 0.0;
    }
    float z = sqrt(1.0 - r * r);
    float lat = q.y * 0.973 + z * RING_OPEN;
    float lit = smoothstep(-0.1, 0.55, dot(vec3(q, z), L));
    vec3 c = mix(vec3(0.66, 0.34, 0.21), vec3(0.9, 0.74, 0.54), 0.5 + 0.5 * sin(lat * 13.0 + 2.0 * sin(lat * 5.0)));
    c = mix(c * lit * (0.55 + 0.45 * z), vec3(0.74, 0.58, 0.49), ring);
    float solid = mix(0.12 + 0.88 * smoothstep(0.0, 0.25, lit), 1.0, u_night);
    return vec4(c * u_planet_lum, max(solid, ring) * smoothstep(0.02, 0.3, u_planet_lum));
}
void main() {
    float u = v_uv.x;
    float a = abs(u);
    float v = v_uv.y;
    float dcam = length(v_pos - u_cam);
    float detail = 1.0 - smoothstep(25.0, 110.0, dcam);
    float near = 1.0 - smoothstep(6.0, 45.0, dcam);
    float g = fbm3(vec2(u * 0.5, v * 0.13));
    float fine = mix(0.5, vnoise(vec2(u, v) * 14.0), detail);
    vec3 up = vec3(0.0, 1.0, 0.0);
    // The slabs: each its own shade and set a hair out of true.
    vec3 h = slab(vec2(u, v) / 1.02);
    float id = hash12(h.yz);
    vec3 stone = mix(vec3(0.035, 0.04, 0.058), vec3(0.075, 0.062, 0.085), id * id);
    stone = mix(vec3(0.05, 0.048, 0.068), stone, detail) * (0.75 + 0.35 * g + 0.2 * fine);
    // Gold runs through a few of them.
    if (id > 0.72 && near > 0.0) {
        float vein = smoothstep(0.02, 0.0, abs(vnoise_hash(vec2(u, v) * 1.7 + id * 40.0) - 0.5)) * near;
        stone = mix(stone, vec3(0.42, 0.27, 0.1), vein * 0.8);
    }
    float hw = max(fwidth(v) * 0.6, 0.004);
    float joint = (1.0 - smoothstep(0.018, 0.018 + hw, h.x)) * detail;
    vec3 col = mix(stone, vec3(0.014, 0.014, 0.02), joint * 0.85);
    // The quartz along the edges, and the studs.
    float hu = max(fwidth(u) * 0.75, 0.002);
    float edge = band(a, 2.8, 3.0, hu);
    float along = v / 6.0;
    float hv = max(fwidth(v) * 0.75, 0.002);
    float sv = (fract(along) - 0.5) * 6.0;
    float stud = band(abs(u) * 1.6 + abs(sv) * 0.55, -1.0, 0.16, max(hu, hv * 0.4));
    stud = mix(stud, 0.0, smoothstep(60.0, 200.0, dcam));
    float inlaid = max(edge, stud);
    col = mix(col, vec3(0.62, 0.58, 0.56) * (0.85 + 0.25 * fine), inlaid);
    // A kerb of pale stone, then the moss.
    if (a > 3.1) {
        vec3 kerb = vec3(0.25, 0.235, 0.26) * (0.7 + 0.35 * fine + 0.25 * hash12(vec2(floor(v / 0.8), sign(u))));
        kerb *= 1.0 - 0.6 * (1.0 - smoothstep(0.02, 0.05, abs(fract(v / 0.8) - 0.0))) * near;
        col = mix(col, kerb, smoothstep(3.14, 3.18 + hu, a));
    }
    vec2 w = world_xz(v_pos);
    vec3 gm;
    if (!ground_map(v_pos, gm)) gm = vec3(fbm(w * 0.012), 0.5, fbm3(w * 0.021 + 9.0));
    float n1 = gm.r;
    vec3 verge = grass_albedo(n1) * (0.72 + 0.4 * g + 0.2 * fine);
    if (a > 3.6) {
        // Flowers down to the kerb where the meadow is in flower, and pale
        // grit washed out from between the stones.
        vec4 b = bloom(n1, gm.b);
        float fleck = 0.5 * (vnoise(vec2(u, v) * 9.0) + vnoise(vec2(v, u) * 3.7));
        verge = mix(verge, b.rgb * (0.7 + 0.5 * fine), b.a * smoothstep(0.3, 0.75, fleck) * 0.8 * smoothstep(3.9, 4.6, a));
        verge = mix(verge, vec3(0.3, 0.26, 0.27) * (0.7 + 0.5 * fine), smoothstep(0.35, 0.7, vnoise(vec2(u, v) * vec2(2.6, 1.3)) + 0.35 - (a - 3.6) * 0.75) * 0.7);
    }
    col = mix(col, verge, smoothstep(3.6 + 0.3 * g, 4.05, a));
    float paved = 1.0 - smoothstep(3.0, 3.2, a);
    col *= 1.0 - 0.3 * u_wet * (1.0 - smoothstep(3.6, 4.2, a));

    float vis = sun_vis(v_pos, up);
    vec3 lamp = lamp_light(v_pos, up);
    vec3 lit = shade(col, up, 1.0, vis) + col * lamp;
    vec3 view = normalize(u_cam - v_pos);
    if (paved > 0.0) {
        // Polished: the sky shows in it, each slab a little differently.
        vec2 tilt = (fract(id * vec2(57.31, 91.73)) - 0.5) * 0.035 * detail;
        if (u_wet > 0.0) {
            tilt += (vec2(vnoise(vec2(u, v) * 2.5 + u_time * 0.5), vnoise(vec2(v, u) * 2.5 - u_time * 0.4)) - 0.5) * 0.12 * u_wet;
        }
        vec3 nr = normalize(vec3(tilt.x, 1.0, tilt.y));
        float fres = 0.04 + 0.96 * pow(1.0 - max(dot(view, nr), 0.0), 5.0);
        vec3 r = reflect(-view, nr);
        r.y = abs(r.y);
        vec3 mirror = sky_color(r);
        vec4 pl = planet_mirrored(r);
        mirror = mix(mirror, pl.rgb, 0.5 * pl.a);
        lit = mix(lit, mirror, fres * paved * (0.5 + 0.4 * u_wet) * (1.0 - 0.5 * joint));
        vec3 hv3 = normalize(view + u_sun);
        // (The sun's own glare: none where cloud or fog hides it.)
        float seen = 1.0 - smoothstep(0.55, 0.85, u_clouds);
        lit += u_sun_col * vis * seen * pow(max(dot(nr, hv3), 0.0), 380.0) * fres * 6.0 * paved;
    }
    // After dark the quartz carries light, and sparks of it run on ahead
    // of the rider.
    float ahead = v - u_rider_d;
    vec3 pc = u_pulse_col;
    if (inlaid > 0.0) {
        float run = fract(ahead / 34.0 - u_time * 0.55);
        float spark = pow(run, 14.0) * (1.0 - smoothstep(0.975, 1.0, run));
        spark *= smoothstep(-6.0, 4.0, ahead) * (1.0 - smoothstep(60.0, 220.0, ahead));
        float flow = 0.7 + 0.3 * sin(v * 0.12 - u_time * 1.4);
        lit += mix(GLOW, pc, exp(-abs(ahead) / 45.0)) * inlaid * u_life * (0.62 * flow + 2.6 * spark);
        lit += pc * inlaid * spark * 0.5 * (1.0 - u_life);
    }
    float wave = pulse_wave(v_pos);
    lit += pc * wave * mix(0.12 + 0.4 * fine * fine, joint * 2.2 + 0.1, paved);
    lit += lamp * inlaid * 0.9;
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// Seeds adrift in the air around you, one little quad each (the rain's
/// own quads): down that catches the sun by day, sparks after dark.
pub const SPORE_VS: &str = r#"
in vec2 a_corner;
in vec4 i_seed;
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec3 u_right;
out vec2 v_q;
out vec3 v_at;
out float v_fade;
out float v_kind;
void main() {
    vec3 box = vec3(56.0, 18.0, 56.0);
    float r = i_seed.w;
    float t = u_time;
    vec3 drift = vec3(0.5 + 0.5 * r, 0.10 + 0.14 * r, 0.25 - 0.4 * r) * t;
    drift += vec3(sin(t * (0.5 + r) + r * 60.0), 0.5 * sin(t * (0.8 + r) + r * 31.0), cos(t * (0.4 + r) + r * 17.0)) * 0.6;
    // Pinned to the world, so riding past them they stay where they float.
    vec3 here = vec3(u_cam.x + mod(u_origin.x, box.x), u_cam.y, u_cam.z - mod(u_origin.y, box.z));
    vec3 rel = mod(i_seed.xyz * box + drift - here, box) - box * 0.5;
    vec3 p = u_cam + rel;
    float dist = length(rel);
    v_kind = fract(r * 13.7);
    float size = (0.012 + 0.024 * fract(r * 7.3)) * (1.0 + dist * 0.022);
    p += (u_right * a_corner.x + vec3(0.0, 1.0, 0.0) * (a_corner.y * 2.0 - 1.0)) * size;
    v_q = vec2(a_corner.x, a_corner.y * 2.0 - 1.0);
    v_at = p;
    v_fade = smoothstep(27.0, 17.0, dist) * smoothstep(1.2, 3.5, dist)
        * (0.55 + 0.45 * sin(t * (1.0 + 2.0 * r) + r * 80.0));
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

pub const SPORE_FS: &str = r#"
in vec2 v_q;
in vec3 v_at;
in float v_fade;
in float v_kind;
out vec4 frag;
void main() {
    float d = dot(v_q, v_q);
    float a = exp(-d * 3.2) - 0.04;
    if (a <= 0.0) discard;
    vec3 hue = v_kind < 0.6 ? GLOW : (v_kind < 0.85 ? EMBER : vec3(0.75, 0.3, 0.95));
    vec3 view = normalize(v_at - u_cam);
    // Lit from behind, down shines.
    float back = 0.35 + 1.6 * pow(max(dot(view, u_sun), 0.0), 4.0);
    vec3 c = u_sun_col * back * 0.42 * (1.0 - u_night) + hue * u_life * 2.4;
    c += u_pulse_col * pulse_wave(v_at) * 2.0;
    c *= a * max(v_fade, 0.0);
    if (u_encode > 0.5) c = tonemap(c);
    frag = vec4(c, 1.0);
}
"#;

/// What is seen through (drawn last, blended): water falling from the
/// islands, and the film of light across a ring.
pub const VEIL_FS: &str = r#"
in vec3 v_pos;
in vec3 v_nrm;
in vec3 v_col;
in float v_mat;
in float v_h;
out vec4 frag;
void main() {
    vec3 c;
    float a;
    if (v_mat > 11.5) {
        // A jelly: clear but for its edges, its ribs, its heart and what
        // trails from it, all alight.
        vec3 n = normalize(v_nrm);
        vec3 view = normalize(u_cam - v_pos);
        float rim = pow(1.0 - abs(dot(n, view)), 2.2);
        float t = v_col.r;
        float ph = u_time * 1.15;
        vec2 w = world_xz(v_pos);
        // Each bloom of them its own colour.
        vec3 hue = mix(vec3(0.2, 0.75, 0.95), vec3(0.95, 0.35, 0.75), smoothstep(0.35, 0.65, vnoise(w * 0.006 + 3.0)));
        vec3 day = u_sun_col * 0.5 + ambient(vec3(0.0, 1.0, 0.0));
        if (v_col.b < 0.5) {
            float rib = pow(abs(cos(v_col.g * 3.14159265 * 12.0)), 24.0) * smoothstep(0.1, 0.5, t);
            float hem = smoothstep(0.86, 1.0, t);
            float beat = 0.6 + 0.4 * sin(ph - t * 2.0);
            c = mix(vec3(0.75, 0.8, 0.95), hue, 0.45) * day * 0.7 + hue * (rib + hem + 0.6 * rim) * beat * (0.25 + 1.6 * u_life);
            a = 0.09 + 0.62 * rim + 0.4 * rib + 0.4 * hem;
        } else if (v_col.b < 1.5) {
            c = mix(EMBER, hue, 0.35) * (0.3 * day + 0.5 + 2.2 * u_life) * (0.75 + 0.25 * sin(ph));
            a = 0.2 + 0.4 * rim;
        } else {
            float run = pow(0.5 + 0.5 * sin(ph * 1.6 - t * 9.0), 4.0);
            c = mix(vec3(0.8, 0.8, 0.95), hue, 0.6) * (day * 0.5 + u_life * (0.35 + 1.5 * run));
            a = 0.6 * (2.0 - t) * (0.55 + 0.45 * abs(v_col.g * 2.0 - 1.0));
        }
        a *= smoothstep(3.0, 9.0, length(v_pos - u_cam)) * (1.0 - clamp(fog_amount(v_pos), 0.0, 1.0));
    } else if (v_mat > 10.5) {
        // Falling water: threads of it running down, breaking up into
        // mist towards the foot.
        float t = v_col.r;
        float x = v_col.g;
        float thread = vnoise(vec2(x * 9.0, t * 7.0 - u_time * 0.34));
        thread = 0.6 * thread + 0.4 * vnoise(vec2(x * 23.0, t * 16.0 - u_time * 0.6));
        float mist = smoothstep(0.35, 1.0, t);
        a = mix(smoothstep(0.3, 0.62, thread), 0.5 * vnoise(vec2(x * 3.0, t * 5.0 - u_time * 0.15)), mist);
        a *= (1.0 - x * x) * smoothstep(1.0, 0.45, t) * 0.9;
        float vis = 0.8;
        c = vec3(0.86, 0.9, 0.92) * (u_sun_col * vis * 0.75 + ambient(vec3(0.0, 1.0, 0.0)) * 0.9);
        c += GLOW * u_life * (0.12 + 0.3 * smoothstep(0.55, 0.8, thread));
        a *= 1.0 - clamp(fog_amount(v_pos), 0.0, 1.0);
    } else {
        // The film: hardly there, brighter at its edge, ripples crossing
        // it; it opens as you come up to it.
        float r = v_col.r;
        vec2 q = v_pos.xy + v_pos.zx;
        float rip = vnoise(q * 0.9 + u_time * 0.7) * 0.6 + vnoise(q * 2.3 - u_time * 0.9) * 0.4;
        float line = smoothstep(0.09, 0.0, abs(fract(rip * 3.0 + r * 2.0 - u_time * 0.12) - 0.5));
        float away = length(v_pos.xz - u_rider.xz);
        float open = smoothstep(2.0, 26.0, away);
        c = mix(u_pulse_col, vec3(0.45, 0.35, 0.95), 0.35 + 0.35 * sin(r * 5.0 - u_time * 0.5));
        c *= 0.35 + 0.7 * u_life;
        a = (0.04 + 0.5 * pow(r, 7.0) + 0.2 * line * (0.35 + 0.65 * r)) * mix(0.25, 1.0, open);
        a *= smoothstep(320.0, 160.0, length(v_pos - u_cam)) * (0.55 + 0.45 * u_life);
    }
    if (u_encode > 0.5) c = tonemap(c);
    frag = vec4(min(c, vec3(64.0)), clamp(a, 0.0, 1.0));
}
"#;
