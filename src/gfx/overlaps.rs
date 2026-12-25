//! A check that no model has two surfaces in the same place: which of them
//! shows is then a matter of rounding, and changes from pixel to pixel and
//! from frame to frame as you ride by (z-fighting).

use super::math::*;
use super::{terrain, wonders};

/// Closer than this, two surfaces count as in the same place, in metres.
const APART: f32 = 0.003;
/// How much of a model may overlap like that, in square metres: a few spots
/// the size of a hand.
const ALLOWED: f32 = 0.03;
/// How many ways to look at an overlap, half from either side of it.
const LOOKS: usize = 48;

/// One triangle of a model.
struct Facet {
    p: [V3; 3],
    /// Which way it really faces, and which way it is lit as facing.
    n: V3,
    lit: V3,
    col: V3,
    mat: f32,
    lo: V3,
    hi: V3,
}

fn facets(v: &[f32]) -> Vec<Facet> {
    let mut out = Vec::new();
    for t in v.as_chunks::<{ 3 * super::mesh::VERTEX_STRIDE }>().0 {
        let at = |i: usize, o: usize| {
            let k = i * super::mesh::VERTEX_STRIDE + o;
            [t[k], t[k + 1], t[k + 2]]
        };
        let p = [at(0, 0), at(1, 0), at(2, 0)];
        let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if len(n) < 1e-7 {
            continue;
        }
        let mat = t[9];
        // (Smoke is worked out as it is drawn.)
        if (7.5..9.5).contains(&mat) {
            continue;
        }
        let bound = |f: fn(f32, f32) -> f32, by: f32| {
            [0, 1, 2].map(|k| f(f(p[0][k], p[1][k]), p[2][k]) + by)
        };
        out.push(Facet {
            p,
            n: norm(n),
            lit: norm(add(add(at(0, 3), at(1, 3)), at(2, 3))),
            col: at(0, 6),
            mat,
            lo: bound(f32::min, -APART),
            hi: bound(f32::max, APART),
        });
    }
    out
}

/// Whether the two look different enough to see one flicker through the
/// other: another colour or material, or lit from another side. Leaves are
/// a tangle of the same greens anyway.
fn differ(a: &Facet, b: &Facet) -> bool {
    if a.mat > 4.5 && b.mat > 4.5 {
        return false;
    }
    let tone = (0..3).any(|k| {
        let (x, y) = (a.col[k], b.col[k]);
        (x - y).abs() > 0.12 * (x.abs().max(y.abs()) + 0.02)
    });
    tone || (a.mat - b.mat).abs() > 0.005 || dot(a.lit, b.lit) < 0.97
}

/// The part of `a` that lies over `b`, both in `b`'s plane: its area and
/// middle.
fn shared(a: &Facet, b: &Facet) -> Option<(f32, V3)> {
    let mut poly = a.p.to_vec();
    for k in 0..3 {
        let (from, to) = (b.p[k], b.p[(k + 1) % 3]);
        let inside = |q: V3| dot(cross(sub(to, from), sub(q, from)), b.n);
        let mut kept = Vec::with_capacity(poly.len() + 1);
        for i in 0..poly.len() {
            let (u, v) = (poly[i], poly[(i + 1) % poly.len()]);
            let (iu, iv) = (inside(u), inside(v));
            if iu >= 0.0 {
                kept.push(u);
            }
            if (iu > 0.0 && iv < 0.0) || (iu < 0.0 && iv > 0.0) {
                kept.push(lerp(u, v, iu / (iu - iv)));
            }
        }
        poly = kept;
        if poly.len() < 3 {
            return None;
        }
    }
    let mut area = 0.0;
    for w in poly[1..].windows(2) {
        area += 0.5 * len(cross(sub(w[0], poly[0]), sub(w[1], poly[0])));
    }
    let sum = poly.iter().fold([0.0; 3], |s, &q| add(s, q));
    Some((area, scale(sum, 1.0 / poly.len() as f32)))
}

fn hits(f: &Facet, from: V3, dir: V3) -> bool {
    let (e1, e2) = (sub(f.p[1], f.p[0]), sub(f.p[2], f.p[0]));
    let h = cross(dir, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-9 {
        return false;
    }
    let s = sub(from, f.p[0]);
    let u = dot(s, h) / a;
    let q = cross(s, e1);
    let v = dot(dir, q) / a;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dot(e2, q) / a > 1e-5
}

/// In how many of `LOOKS` directions nothing of the model hides `at`, on a
/// surface facing `n`.
fn seen(all: &[Facet], at: V3, n: V3) -> usize {
    let side = if n[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = norm(cross(n, side));
    let w = cross(n, u);
    (0..LOOKS)
        .filter(|&k| {
            let n = if k % 2 == 0 { n } else { scale(n, -1.0) };
            let z = 0.25 + 0.7 * (k as f32 + 0.5) / LOOKS as f32;
            let r = (1.0 - z * z).sqrt();
            let a = (k / 2) as f32 * 2.399_963;
            let across = add(scale(u, a.cos() * r), scale(w, a.sin() * r));
            let from = add(at, scale(n, APART + 0.002));
            let dir = add(scale(n, z), across);
            !all.iter().any(|f| hits(f, from, dir))
        })
        .count()
}

/// How much of the model shows two surfaces in the same place, and where
/// the worst of it is.
fn overlap(v: &[f32]) -> (f32, String) {
    let all = facets(v);
    // Pairs that may touch: sorted along x, each with those that begin
    // before it ends.
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|&a, &b| all[a].lo[0].total_cmp(&all[b].lo[0]));
    let (mut total, mut spots, mut worst) = (0.0, 0, (0.0, String::new()));
    for (i, &a) in order.iter().enumerate() {
        let a = &all[a];
        for &b in &order[i + 1..] {
            let b = &all[b];
            if b.lo[0] > a.hi[0] {
                break;
            }
            let apart = (1..3).any(|k| a.lo[k] > b.hi[k] || b.lo[k] > a.hi[k]);
            if apart || dot(a.n, b.n).abs() < 0.9995 || !differ(a, b) {
                continue;
            }
            let Some((area, at)) = shared(a, b) else {
                continue;
            };
            let gap = |f: &Facet| dot(sub(at, f.p[0]), f.n).abs();
            // (Undersides below the ground are never seen.)
            let buried = at[1] < -0.2 && b.n[1].abs() > 0.9;
            if area < 5e-4 || gap(a).max(gap(b)) > APART || buried {
                continue;
            }
            if seen(&all, at, b.n) < LOOKS / 8 {
                continue;
            }
            spots += 1;
            total += area;
            if area > worst.0 {
                worst = (area, format!("{area:.3} m2 at {at:.2?} facing {:.2?}", b.n));
            }
        }
    }
    (
        total,
        format!("{total:.3} m2 in {spots} spots, {}", worst.1),
    )
}

#[test]
fn no_model_has_two_surfaces_in_the_same_place() {
    type Make = Box<dyn Fn() -> super::mesh::Mesh + Sync>;
    let mut models: Vec<(String, Make)> = Vec::new();
    for (i, o) in terrain::OBJECTS.iter().enumerate() {
        models.push((format!("object {i}"), Box::new(o.model)));
    }
    for f in &terrain::FAR_MODELS {
        let name = format!("object {} from far off", f.kind);
        models.push((name, Box::new(f.model)));
    }
    for i in 0..wonders::MODELS {
        let make = move || wonders::model(i);
        models.push((format!("wonder {i}"), Box::new(make)));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((name, make)) = models.get(i) else {
                    return;
                };
                let (area, what) = overlap(&make().v);
                if area > ALLOWED {
                    bad.lock().unwrap().push(format!("{name}: {what}"));
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "surfaces in one place:\n{}", bad.join("\n"));
}

#[test]
fn an_overlap_is_found() {
    let mut m = super::mesh::Mesh::default();
    m.cuboid([0.0; 3], [1.0; 3], [0.5; 3]);
    let (alone, _) = overlap(&m.v);
    assert_eq!(alone, 0.0);
    // A door level with the wall, then one standing out from it.
    let mut level = m.v.clone();
    let mut door = super::mesh::Mesh::default();
    door.cuboid([0.2, 0.1, 0.9], [0.6, 0.8, 1.0], [0.1; 3]);
    level.extend(&door.v);
    assert!((overlap(&level).0 - 0.28).abs() < 0.01);
    let mut proud = m.v.clone();
    let mut door = super::mesh::Mesh::default();
    door.cuboid([0.2, 0.1, 0.9], [0.6, 0.8, 1.01], [0.1; 3]);
    proud.extend(&door.v);
    assert!(overlap(&proud).0 < 0.01);
}
