#!/usr/bin/env python3
"""Models and paints the rider: a lean racer in a race suit, vented helmet
and shield glasses, sitting on the bike the way the app's bones are at rest.

    tools/figures/rider.py [--fast] [OUT_DIR]      # default assets/figures

The body is MakeHuman's (`human.py`); everything worn is made here. The
rider's own colours come in when drawn, by slot (`figure.rs`, rider_slots):
the jersey's two colours, dark and light; gloves, socks, shoes, shorts; the
helmet, its rear band, the lens, the hair.
"""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numba
import numpy as np
import pyfqmr
from scipy.spatial import cKDTree

import human as H
from atlas import Surface, build, plain, srgb
from brushes import mix, noise, smooth, words
from shapes import Tube, box, drum, grid, poly, rod, smax, smin, solid, spline, sweep, unit, unwrap

FAST = "--fast" in sys.argv
SKIN, CLOTH, LENS, GLOVE = 1, 2, 5, 6
KIT_SET, GEAR_SET, HEAD_SET = 0, 1, 2
JERSEY, SECOND, DARK, LIGHT = range(4)
GLOVES, SOCKS, SHOES, SHORTS = range(4)
HELMET, BAND, TINT, HAIR = range(4)

# How the hands close on the hoods (`human.py`): each finger's joints
# (degrees) and how far it is spread, the thumb's (axis and degrees), and
# where the hand is. Worked out from the distance to the hood, the lever and
# the bar of `bike.py`: the pads of the fingers, the thumb and the palm lie
# on them, and nothing goes more than about a millimetre in.
CURLS = {2: (48, 73, 34, 0), 3: (45, 65, 33, 0), 4: (57, 57, 36, 0), 5: (45, 37, 32, 1)}
THUMB = [(-0.114, -0.461, 0.86, 16.8), (-0.553, -0.868, -0.072, 25.9), (-0.553, -0.868, -0.072, 26.6)]
HAND_AT = (-0.0235, -0.0063, 0.0037, 17.6, 66.9, -7.8)


# --- a fine surface to read from ------------------------------------------------

@numba.njit(parallel=True, cache=True)
def _nearest(p, near, start, fans, pos, tri, out_t, out_b):
    for i in numba.prange(len(p)):
        best = 1e30
        for q in range(near.shape[1]):
            v = near[i, q]
            for f in range(start[v], start[v + 1]):
                t = fans[f]
                a, b, c = pos[tri[t, 0]], pos[tri[t, 1]], pos[tri[t, 2]]
                ab, ac, ap = b - a, c - a, p[i] - a
                d00, d01, d11 = (ab * ab).sum(), (ab * ac).sum(), (ac * ac).sum()
                d20, d21 = (ap * ab).sum(), (ap * ac).sum()
                den = d00 * d11 - d01 * d01
                if den < 1e-20:
                    continue
                v1 = (d11 * d20 - d01 * d21) / den
                w1 = (d00 * d21 - d01 * d20) / den
                u1 = 1 - v1 - w1
                u1, v1, w1 = max(u1, 0.0), max(v1, 0.0), max(w1, 0.0)
                s = u1 + v1 + w1
                u1, v1, w1 = u1 / s, v1 / s, w1 / s
                d = p[i] - (a * u1 + b * v1 + c * w1)
                e = (d * d).sum()
                if e < best:
                    best = e
                    out_t[i] = t
                    out_b[i, 0], out_b[i, 1], out_b[i, 2] = u1, v1, w1


# How far apart (metres) two walls of a fold count as being, on top of the
# way between them, for facing opposite ways (half of it each).
FACING = 0.012


class Source:
    """A fine mesh in the riding pose, with what is known at each vertex."""

    def __init__(self, mesh, normal=None, corner=None):
        self.m = mesh
        self.nrm = H.normals(mesh.pos, mesh.tri) if normal is None else normal
        self.corner = corner
        self.tree = cKDTree(mesh.pos)
        self.facing = cKDTree(np.hstack([mesh.pos, self.nrm * FACING]))
        order = np.argsort(mesh.tri.ravel(), kind="stable")
        self.fans = (order // 3).astype(np.int64)
        self.start = np.searchsorted(mesh.tri.ravel()[order], np.arange(len(mesh.pos) + 1))
        self.last = None

    def at(self, p, n=None):
        """The triangle nearest each point, and where on it. In a fold (the
        hip, two fingers side by side) the wall across it can be the nearer:
        `n`, the way each point faces, tells them apart."""
        key = (len(p), p[0, 0], p[-1, 2], p[len(p) // 2, 1], n is None)
        if self.last and self.last[0] == key:
            return self.last[1:]
        if n is None:
            _, near = self.tree.query(p, k=2, workers=-1)
        else:
            _, near = self.facing.query(np.hstack([p, n * FACING]), k=2, workers=-1)
        t, b = np.zeros(len(p), np.int64), np.zeros((len(p), 3))
        _nearest(np.ascontiguousarray(p, float), near, self.start, self.fans, self.m.pos, self.m.tri.astype(np.int64), t, b)
        self.last = (key, t, b)
        return t, b

    def of(self, p, values, n=None):
        t, b = self.at(p, n)
        return np.einsum("ij,ij...->i...", b, values[self.m.tri[t]])

    def texture(self, p, n=None):
        t, b = self.at(p, n)
        return np.einsum("ij,ijk->ik", b, self.corner[t])


def skinned(name, src, mesh, faces, paint, detail=None, rim=0.0, **kw):
    """`mesh` thinned to about `faces` triangles as a part that bends with
    the body, its normals and weights read from the fine `src`."""
    pos, tri = weld(mesh.pos, mesh.tri)
    if len(tri) > faces:
        s = pyfqmr.Simplify()
        s.setMesh(pos, tri)
        s.simplify_mesh(target_count=faces, aggressiveness=3, preserve_border=True, verbose=False)
        pos, tri, _ = s.getMesh()
        pos, tri = np.asarray(pos, float), np.asarray(tri).astype(int)
        t = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
        tri = tri[np.linalg.norm(t, axis=1) > 1e-12]
    rough = H.normals(pos, tri)
    n = unit(src.of(pos, src.nrm, rough))
    normal = detail or (lambda p, n: unit(src.of(p, src.nrm, n)))
    if rim:
        # A folded edge: a strip from each open edge back under itself.
        e = H.Mesh(pos, tri, np.zeros((len(pos), 1)), {}).border()
        ids = np.unique(e)
        new = np.full(len(pos), -1)
        new[ids] = len(pos) + np.arange(len(ids))
        pos = np.vstack([pos, pos[ids] - n[ids] * rim])
        out = np.zeros_like(n)
        d = unit(pos[e[:, 1]] - pos[e[:, 0]])
        side = np.cross(d, n[e[:, 0]])
        for k in range(2):
            np.add.at(out, e[:, k], side)
        # (its own corners, facing out along the cloth)
        base = len(pos)
        ring = np.concatenate([ids, new[ids]])
        pos2 = pos[ring]
        nn = np.tile(unit(out[ids]), (2, 1))
        at = np.full(base, -1)
        at[ring] = np.arange(len(ring))
        a, b = e[:, 0], e[:, 1]
        strip = np.concatenate([np.stack([at[b], at[a], at[new[a]]], 1), np.stack([at[b], at[new[a]], at[new[b]]], 1)])
        edge = unwrap(name, pos2, nn, strip, paint, **kw)
        pos = pos[:len(n)]
    part = unwrap(name, pos, n, tri, paint, true_nrm=normal, **kw)
    parts = [part]
    if rim:
        parts.append(edge)
    for q in parts:
        q.bones, q.weights = four(src.of(q.pos, src.m["w"], q.nrm if q is part else None))
    return parts


def four(w):
    """The four heaviest bones, their weights summing to 255."""
    b = np.argsort(-w, axis=1)[:, :4]
    x = np.take_along_axis(w, b, 1)
    x = x / x.sum(1, keepdims=True) * 255
    q = np.floor(x).astype(int)
    q[:, 0] += 255 - q.sum(1)
    b[q == 0] = 0
    return b.astype(np.uint8), q.astype(np.uint8)


def weld(pos, tri):
    _, first, inv = np.unique(np.round(pos * 1e6).astype(np.int64), axis=0, return_index=True, return_inverse=True)
    t = inv.ravel()[tri]
    return pos[first], t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


# --- the body -------------------------------------------------------------------

class Figure:
    """The body riding, finer than MakeHuman's, and where its parts are."""

    def __init__(self):
        b = H.ride(H.standing(), CURLS, THUMB, HAND_AT)
        self.joint, self.b = b.joint, b
        body = ~b.eyeball[b.face].any(1)
        face, corner = b.face[body], b.uv[b.corner[body]]
        self.eyes = [b.pos[b.eyeball & (b.stand[:, 2] * s > 0)].mean(0) for s in (1, -1)]
        extra = np.hstack([b.stand, b.w])
        pos, quads, extra = H.subdivide(b.pos, face, extra)
        c = np.concatenate([np.stack([corner[:, k], corner[:, [k, (k + 1) % 4]].mean(1), corner.mean(1),
                                      corner[:, [k, (k + 3) % 4]].mean(1)], 1) for k in range(4)])
        tri = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
        cor = np.concatenate([c[:, [0, 1, 2]], c[:, [0, 2, 3]]])
        good = (tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])
        at = {"q": slice(0, 3), "w": slice(3, 3 + H.BONES)}
        self.mesh = H.Mesh(pos, tri[good], extra, at).keep(np.ones(good.sum(), bool))
        r = H.pose()
        self.rest = r
        self.head = np.eye(4)
        self.head[:3, 0], self.head[:3, 1], self.head[:3, 2] = r["head_axes"]
        self.head[:3, 3] = r["head"][0]
        # Hair has some body to it: the back of the head and the nape stand
        # out a little, thinning to nothing at the hairline.
        h = self.to_head(self.mesh.pos)
        nape = smooth(-0.015, -0.060, h[:, 0]) * smooth(-0.082, -0.040, h[:, 1]) * smooth(0.078, 0.060, np.abs(h[:, 2]))
        nape *= self.mesh["w"][:, H.HEAD] > 0.05
        out = unit(h * [1, 0.15, 1])
        self.mesh.pos = self.mesh.pos + (out * (0.011 * nape)[:, None]) @ self.head[:3, :3].T
        self.skin = Source(self.mesh, corner=cor[good])

    def j(self, name, side=0):
        return self.joint[f"{name}.{'RL'[side]}____head"]

    def limb(self, q, w, a, b, bones, side):
        """How far along the standing limb from joint `a` to `b` each point
        is (0..1); far below zero off the limb."""
        p, e = self.j(a, side), self.j(b, side)
        t = (q - p) @ (e - p) / ((e - p) ** 2).sum()
        on = w[:, bones].sum(1) > 0.35
        return np.where(on, t, -9.0)

    def to_head(self, p):
        return (p - self.head[:3, 3]) @ self.head[:3, :3]

    def from_head(self, p):
        return np.asarray(p, float) @ self.head[:3, :3].T + self.head[:3, 3]


# Where the suit ends: shares of the upper arm and the thigh, and the collar.
SLEEVE, SHORT = 0.83, 0.80
SOCK_TOP = 0.52


def edges(f, q, w):
    """How far past the suit's sleeves, legs and collar each point of the
    body is (metres, below zero inside the suit), and which hem it is by."""
    arm = np.max([f.limb(q, w, "upperarm01", "lowerarm01", [H.UPPER_ARM[k], H.FOREARM[k], H.HAND[k]], k) for k in (0, 1)], 0)
    leg = np.max([f.limb(q, w, "upperleg01", "lowerleg01", [H.THIGH[k], H.SHIN[k], H.FOOT[k]], k) for k in (0, 1)], 0)
    neck = f.joint["neck01____head"]
    d = q - neck
    near = np.hypot(d[:, 0], d[:, 2]) < 0.16
    # The collar: up the back of the neck, lower in front, to a small V.
    v = 0.035 * smooth(0.03, 0.0, np.abs(q[:, 2])) * (d[:, 0] > 0.02)
    collar = np.where(near | (d[:, 1] > 0.05), d[:, 1] - 0.030 + 0.48 * np.clip(d[:, 0], -0.1, 0.2) + v, -1.0)
    return (arm - SLEEVE) * 0.26, (leg - SHORT) * 0.44, collar * 0.9


def loosened(pos, tri, cloth, rounds=80, most=0.03):
    """Tight cloth spans the hollows under it rather than following the skin
    down into them: lifted out wherever it lies below its neighbours."""
    near = H.neighbours(len(pos), tri)
    p = pos.copy()
    for _ in range(rounds):
        n = H.normals(p, tri)
        rise = ((near @ p - p) * n).sum(1)
        p = p + n * (np.maximum(rise, 0) * cloth * 0.5)[:, None]
        off = p - pos
        ln = np.linalg.norm(off, axis=1, keepdims=True)
        p = np.where(ln > most, pos + off / np.maximum(ln, 1e-9) * most, p)
    for _ in range(6):      # and it smooths over the small shapes
        p = p + (near @ p - p) * 0.4 * cloth[:, None]
        p = p - (near @ p - p) * 0.36 * cloth[:, None]
    return p


# --- skin -------------------------------------------------------------------------

def skin_parts(f, arm, leg, collar):
    m = f.mesh
    colour = H.skin_map("skins/toigo_light_skin_male_bronze/young_lightskinned_male_diffuse_Bronze.png")
    bumps = H.skin_map("skins/mindfront_aksel_skin/Aksel_Skin_NRM.png") * 2 - 1
    # The muscles' relief, in the skin's own directions.
    t, c = m.tri, f.skin.corner
    e1, e2 = m.pos[t[:, 1]] - m.pos[t[:, 0]], m.pos[t[:, 2]] - m.pos[t[:, 0]]
    d1, d2 = c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]
    s = np.sign(d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1])[:, None]
    across, up = np.zeros_like(m.pos), np.zeros_like(m.pos)
    for k in range(3):
        np.add.at(across, t[:, k], (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * s)
        np.add.at(up, t[:, k], (e2 * d1[:, :1] - e1 * d2[:, :1]) * s)
    across, up = unit(across), unit(up)
    src = f.skin

    def normal(p, way):
        n = unit(src.of(p, src.nrm, way))
        a, b = src.of(p, across, way), src.of(p, up, way)
        a = unit(a - n * (a * n).sum(1, keepdims=True))
        b = unit(b - n * (b * n).sum(1, keepdims=True))
        uv = src.texture(p, way)
        g = H.look_up(bumps, uv[:, 0], uv[:, 1])
        w = src.of(p, m["w"], way)
        deep = np.where(w[:, H.HEAD] + w[:, H.NECK] > 0.5, 0.35, 1.5)[:, None]
        return unit(n + (a * g[:, :1] + b * g[:, 1:2]) * deep)

    from atlas import to_linear
    mean = np.array([0.72, 0.36, 0.17])

    def paint(t):
        p = t.p
        uv = src.texture(p, t.n)
        c = to_linear(H.look_up(colour, uv[:, 0], uv[:, 1]))
        # Sun-browned rather than orange.
        c = (c / mean) ** 0.9 * np.array([0.44, 0.262, 0.186])
        grey = c @ [0.3, 0.6, 0.1]
        c = mix(np.stack([grey] * 3, 1), c, 0.88)
        c = c * (0.94 + 0.12 * noise(p, 900, 2, 3))[:, None]
        h = f.to_head(p)
        w = src.of(p, m["w"], t.n)
        face = smooth(0.4, 0.8, w[:, H.HEAD])
        rough = 0.50 + 0.10 * noise(p, 60, 2, 9)
        height = -0.00012 * smooth(0.55, 0.8, noise(p, 1500, 1, 5))
        # The beard's shadow, and lips.
        x, y, z = h.T
        jaw = face * smooth(-0.045, -0.062, y) * smooth(-0.01, 0.03, x) + face * smooth(0.030, 0.012, np.abs(z)) * smooth(-0.035, -0.045, y) * smooth(0.05, 0.08, x) * 0.7
        stub = np.clip(jaw, 0, 1) * (0.35 + 0.35 * noise(p, 1600, 1, 21))
        c = mix(c, c * np.array([0.55, 0.60, 0.68]), stub)
        hair, height2 = hairline(f, h, p, face)
        c = mix(c, srgb("1d1512") * (0.55 + 0.9 * strands(h))[:, None], hair)
        rough = mix(rough, 0.62, hair)
        brow = eyebrow(f, h, face)
        c = mix(c, srgb("1a120e"), brow * (0.5 + 0.5 * strands(h * [1, 1, 1.0])))
        mask = np.zeros((len(p), 4))
        return Surface(c, rough, 0.0, mask, height * (1 - hair) + height2)

    def region(field, faces, name, density):
        got = m.cut(field)
        return skinned(name, src, got, faces, paint, normal, density=density, kind=SKIN)
    k = 0.35 if FAST else 1.0
    out = []
    gap = 0.018      # how far the skin goes on under the cloth
    q, w = m["q"], m["w"]
    hand = (w[:, list(H.HAND)].sum(1) - 0.5) * 0.1
    away = lambda x: np.where(x < -0.5, 1.0, x)
    out += region(np.maximum(-collar - gap, np.where(arm > leg, 1, -1) * 0 - 1), int(9000 * k), "head", 1.9)
    out += region(np.maximum(-arm - gap, hand), int(2600 * k), "forearms", 0.95)
    out += region(-hand, int(6400 * k), "hands", 1.35)
    shin = np.max([f.limb(q, w, "lowerleg01", "foot", [H.SHIN[i], H.FOOT[i]], i) for i in (0, 1)], 0)
    sock = (shin - SOCK_TOP) * 0.44
    out += region(np.maximum(-leg - gap, sock - gap), int(3200 * k), "legs", 0.95)
    return out


def strands(h):
    """Fine lines along the way the hair lies (from the crown down)."""
    a = np.arctan2(h[:, 2], h[:, 1] + 0.03)
    q = np.stack([a * 0.09, h[:, 0] * 0.12, h[:, 1] * 0.10], 1)
    return noise(q, 1400, 2, 31)


def hairline(f, h, p, face):
    """How much hair covers each point of the head, and how it stands."""
    x, y, z = h.T
    az = np.abs(z)
    wob = 0.006 * (noise(p, 400, 2, 14) - 0.5)
    # Over the crown, round the ears with short sideburns, and down the
    # nape to a tapered edge.
    top = smooth(0.066, 0.076, y + wob * 2 + 0.3 * np.clip(x - 0.06, -1, 0))
    back = smooth(-0.012, -0.030, x + wob - 0.25 * np.clip(y, -0.06, 0.02) ) * smooth(-0.075, -0.045, y + wob * 3)
    temple = smooth(0.030, 0.016, x + wob - 0.25 * y) * smooth(0.012, 0.022, y + wob)
    burn = smooth(0.022, 0.012, x + wob) * smooth(0.000, 0.006, x + wob) * smooth(-0.030, -0.018, y + wob)
    ear = (az > 0.0755) & (x < 0.003) & (x > -0.045) & (y < 0.03)
    hair = np.clip(np.max([top, back, temple, burn], 0), 0, 1) * smooth(0.3, 0.6, face + (y > -0.09) * 0.4) * ~ear
    return hair, hair * 0.0012 * strands(h)


def eyebrow(f, h, face):
    e = f.to_head(np.array(f.eyes))
    az = np.abs(h[:, 2])
    along = np.clip((az - 0.012) / 0.044, 0, 1)
    arch = 1 - ((along - 0.55) / 0.5) ** 2
    brow = e[0, 1] + 0.020 + 0.005 * arch
    thick = 0.0055 - 0.003 * along
    return (smooth(1.25, 0.7, np.abs(h[:, 1] - brow) / thick) * (h[:, 0] > e[0, 0] - 0.02)
            * smooth(0.008, 0.013, az) * smooth(0.058, 0.050, az) * face)


def gloves(f):
    """Fingerless mitts over the hands, drawn only when worn (the shader
    folds them away otherwise)."""
    m = f.mesh
    q, w = m["q"], m["w"]
    past = np.full(len(q), 1.0)
    for k in (0, 1):
        s = "RL"[k]
        on = w[:, H.HAND[k]] + w[:, H.FOREARM[k]] > 0.6
        wrist = f.j("wrist", k)
        palm = unit(f.j("finger3-1", k) - wrist)
        cuff = -((q - wrist) @ palm) - 0.008                     # past the wrist
        tip = np.full(len(q), -1.0)
        joints = [(f.joint[f"finger{n}-1.{s}____head"], f.joint[f"finger{n}-2.{s}____head"]) for n in range(2, 6)]
        joints.append((f.joint[f"finger1-2.{s}____head"], f.joint[f"finger1-3.{s}____head"]))
        d = []
        for a, b in joints:
            t = np.clip((q - a) @ (b - a) / ((b - a) ** 2).sum(), 0, 1)
            d.append((np.linalg.norm(q - a - t[:, None] * (b - a), axis=1), (q - a) @ unit(b - a) - 0.62 * np.linalg.norm(b - a)))
        near = np.argmin([x[0] for x in d], 0)
        along = np.array([x[1] for x in d])[near, np.arange(len(q))]
        past = np.where(on, np.maximum(cuff, along), past)
    on = smooth(0.03, 0.0, past)
    fine = H.Mesh(m.pos + f.skin.nrm * (0.0013 * on)[:, None], m.tri, m.data, m.at)
    src = Source(fine)

    def paint(t):
        k = len(t.p)
        e = src.of(t.p, past)
        g = noise(t.p, 1500, 1, 91)
        mask = np.zeros((k, 4))
        mask[:, GLOVES] = 1
        hem = smooth(-0.0045, -0.0042, e)
        return Surface(np.ones((k, 3)) * (0.9 + 0.2 * g - 0.3 * hem)[:, None], np.full(k, 0.8), 0.0, mask,
                       0.0002 * g - 0.0005 * smooth(0.0012, 0, np.abs(e + 0.0045)))
    # (They cast no shade on the hands: those are mostly bare.)
    return skinned("gloves", src, fine.cut(past), 900 if FAST else 2600, paint, rim=0.0016, occlude=False, density=0.55, kind=GLOVE, slots=GEAR_SET)


# --- the race suit ------------------------------------------------------------------

HEM = 0.0        # the jersey's hem on the standing body, from the waist


def folds(p, along, scale, seed):
    """Creases in tight cloth: ridges lying along `along`."""
    a = unit(np.asarray(along, float))
    s = p - (p @ a)[:, None] * a * 0.86
    s = s + 0.010 * (noise(p, 28, 1, seed)[:, None] - 0.5)
    n = noise(s, scale, 1, seed + 1)
    return smooth(0.35, 0.0, np.abs(n - 0.5)) ** 2


def suit(f, arm, leg, collar):
    m = f.mesh
    q, w = m["q"], m["w"]
    past = np.max([arm, leg, collar], 0)
    pos = loosened(m.pos, m.tri, (past < 0.03).astype(float))
    n = H.normals(pos, m.tri)
    fine = H.Mesh(pos + n * 0.0014, m.tri, m.data, m.at)
    src = Source(fine)
    neck, waist = f.joint["neck01____head"], (f.j("upperleg01", 0) + f.j("upperleg01", 1)) / 2
    top, low = neck[1], waist[1] + 0.085
    sh = [f.j("upperarm01", k) for k in (0, 1)]
    half = abs(sh[0][2])

    def paint(t):
        d = src.of(t.p, np.hstack([q, np.stack([arm, leg, collar], 1)]), t.n)
        n0 = src.of(t.p, stand_n, t.n)
        s, y, x = -d[:, 2], d[:, 1] - low, d[:, 0]       # s: to the rider's left
        A, L, C = d[:, 3], d[:, 4], d[:, 5]
        k = (top - low) / 0.50                           # drawn for a 50 cm back
        u, v = s / k, y / k
        body = smooth(-0.004, 0.0, y - 0.018 * (1 - np.abs(s) / 0.17))     # above the hem's shallow V
        # --- the design: a black panel with a rounded end sweeping down
        # from the left shoulder, and a coloured tick rising across it.
        r = 0.080
        cu, cv = -0.045, 0.270
        along = ((u - cu) + (v - cv)) / 2 ** 0.5
        off = ((u - cu) - (v - cv)) / 2 ** 0.5
        round_ = np.hypot(u - cu, v - cv)
        soft = 0.0007
        edge = np.where(along < 0, round_ - r, -off - r)        # below zero: in the panel
        tu, tv = 0.092, 0.225
        a2 = -((u - tu) + (v - tv) * 1.0) / 2 ** 0.5
        o2 = ((u - tu) - (v - tv)) / 2 ** 0.5
        tick = np.where(a2 < 0, np.hypot(u - tu, v - tv), np.abs(o2)) - 0.056
        below = np.where(a2 > 0, o2 - 0.056, -1)                # under the tick
        dark = smooth(soft, -soft, edge)
        right = smooth(-0.01, 0.01, off)                        # the panel's side runs on down
        dark = np.maximum(dark, (along > 0) * (off > 0) * 1.0)
        dark = np.maximum(dark, smooth(-soft, soft, below) * (a2 > 0))
        dark = np.maximum(dark, ((u > tu) & (a2 < 0)) * 1.0)
        dark = np.minimum(dark, smooth(-soft, soft, tick))
        # The whole left sleeve is dark, the right one in colour.
        sleeve = A > -0.24
        dark = np.where(sleeve, (s > 0) * 1.0, dark)
        # --- the colours run from the jersey's at the shoulder to the
        # second at the waist and the sleeve's hem.
        g = smooth(0.17, 0.43, v + 0.10 * np.clip(-u, -0.2, 0.2))
        g = np.where(sleeve & (s < 0), np.minimum(1, smooth(-0.02, -0.15, A)) , g)
        g = np.clip(g + 0.05 * (noise(d[:, :3], 14, 2, 4) - 0.5), 0, 1)
        g = np.where(tick < 0.002, g * 0.06, g)
        # Contour lines over all of it, as on a map.
        hill = ((y * 0.75 + np.sqrt(s * s + 0.004) * 0.55 + x * 0.35) / 0.0072
                + 7.0 * noise(d[:, :3] * [0.7, 1, 1], 6.5, 1, 6) + 1.6 * noise(d[:, :3], 17, 1, 7))
        line = smooth(0.11, 0.05, np.abs(hill - np.round(hill)))
        weave = 0.96 + 0.08 * noise(d[:, :3], 2600, 1, 8)
        one = np.ones(len(u))
        mask = np.zeros((len(u), 4))
        col = 1 - dark
        fleck = line * 0.28
        mask[:, JERSEY] = col * np.clip(g + line * 0.34 * (0.5 - g) * (tick >= 0.002) + fleck * (tick < 0.002) * 0.5, 0, 1) * body
        mask[:, SECOND] = col * body - mask[:, JERSEY]
        mask[:, DARK] = dark * body * (1 - 0.10 * line)
        mask[:, LIGHT] = dark * body * 0.030 * line
        base = np.ones((len(u), 3)) * weave[:, None] * (1 + 0.55 * smooth(0.16, 0.0, v) * dark)[:, None]
        # Under the hem, the shorts: black.
        shorts = 1 - body
        mask[:, DARK] += shorts
        base = base * (1 - 0.45 * shorts)[:, None]
        # --- lettering
        chest = words("VELOFORGE", np.where(x > 0, 1, -1) * (u + 0.083), v - 0.405, 0.0095, 1.25) * (x > 0.0)
        nape = words("VELOFORGE", -(u), v - 0.455, 0.0140, 1.25) * (x < 0.0)
        arms = np.zeros(len(u))
        for i in (0, 1):
            ax = unit(f.j("lowerarm01", i) - f.j("upperarm01", i))
            on = A > -0.2
            fore = d[:, 0] - f.j("lowerarm01", i)[0]
            if i == 1:
                arms = np.maximum(arms, words("VF", -(A + 0.075), fore * 1.0, 0.040, 1.15, 0.2) * on * (s > 0) * (n0[:, 2] < 0))
        mark = np.zeros(len(u))
        for i in (0, 1):
            fore = (d[:, 0] - f.j("upperleg01", i)[0]) * (1 if i == 0 else -1)
            mark = np.maximum(mark, words("VF", fore - 0.005, -(L + 0.055), 0.028, 1.15, 0.2) * (n0[:, 2] * (1 - 2 * i) > 0.3) * (L > -0.2))
        ink = np.clip(chest * col + nape * body + arms + mark, 0, 1)
        mask *= (1 - ink)[:, None]
        mask[:, LIGHT] += ink
        # --- the zip, bands and seams
        height = np.zeros(len(u))
        front = (x > 0) & (y > -0.004) & (n0[:, 0] > 0.0)
        zip_ = smooth(0.0045, 0.0038, np.abs(s)) * front
        teeth = smooth(0.0017, 0.0012, np.abs(s)) * front
        mask *= (1 - zip_ * 0.95)[:, None]
        base = mix(base, np.full((len(u), 3), 0.10), zip_)
        base = mix(base, np.full((len(u), 3), 0.42) * (0.6 + 0.4 * (np.sin(y * 2 * np.pi / 0.0032) > 0))[:, None], teeth)
        height += 0.0006 * teeth - 0.0004 * smooth(0.002, 0.0, np.abs(np.abs(s) - 0.0055)) * front
        seam = lambda e: -0.0005 * smooth(0.0016, 0.0, np.abs(e))
        height += seam(A + 0.030) + seam(L + 0.045) + seam(C + 0.022) + seam(y - 0.018 * (1 - np.abs(s) / 0.17)) * (np.abs(A) < 9)
        grip = smooth(-0.045, -0.044, L)
        height += grip * 0.00025 * (np.sin(L * 2 * np.pi / 0.004) * 0.5 + 0.5)
        base = base * (1 + 0.5 * grip * shorts)[:, None]
        # Panels of the shorts.
        inner = np.abs(np.abs(s) - 0.045 - 0.10 * np.clip(-y, 0, 0.4))
        height += seam(inner) * shorts * (y > -0.35)
        # --- creases where the body bends: the groin and hip, the waist's
        # side, under the arms, inside the elbow.
        hip = f.j("upperleg01", 0)
        z = np.abs(d[:, 2])
        c1 = smooth(0.11, 0.02, np.abs(d[:, 1] - hip[1] - 0.02)) * smooth(-0.02, 0.05, x) * smooth(0.02, 0.07, z)
        c2 = smooth(0.13, 0.03, np.abs(y - 0.06)) * smooth(0.08, 0.13, z) * 0.7
        pit = np.array([sh[0][0], sh[0][1] - 0.05, half - 0.005])
        c3 = smooth(0.12, 0.03, np.linalg.norm(np.stack([d[:, 0], d[:, 1], z], 1) - pit, axis=1))
        c4 = smooth(-0.11, -0.03, A) * (A > -0.2) * 0.55
        c5 = smooth(-0.10, -0.02, L) * (L > -0.3) * smooth(0.0, -0.04, x - hip[0]) * 0.5
        c6 = smooth(0.16, 0.05, np.abs(y - 0.10)) * smooth(0.02, 0.08, x) * 0.6
        dd = d[:, :3]
        height += 0.0022 * (c1 * folds(dd, (0.3, 0.45, 1), 42, 40) + c2 * folds(dd, (1, 0.35, 0.2), 48, 44)
                            + c3 * folds(dd, (0.2, 0.7, 1), 50, 48) + c4 * folds(dd, (1, 0.2, 0.6), 55, 52)
                            + c5 * folds(dd, (0.5, 0.1, 1), 50, 56) + c6 * folds(dd, (0.1, 0.25, 1), 40, 60))
        height += 0.00006 * (noise(dd, 1100, 1, 70) - 0.5)
        rough = 0.62 + 0.10 * noise(dd, 90, 1, 71) - 0.14 * shorts - 0.25 * zip_
        return Surface(base, rough, 0.6 * teeth, mask, height)
    stand_n = H.normals(q, m.tri)
    got = fine.cut(past)
    return skinned("suit", src, got, 4200 if FAST else 13000, paint, rim=0.0028, density=1.0, kind=CLOTH, slots=KIT_SET), src


# --- socks and shoes ------------------------------------------------------------------

def in_foot(f, p, k):
    """Points in foot `k`'s own space: forward, up and outward from its ball."""
    r = f.rest
    return (p - r["ball"][k]) @ np.stack([r["foot_fwd"][k], r["foot_up"][k], [0, 0, 1.0 - 2 * k]]).T


def collar_line(x):
    """How high the shoe comes: low round the heel, up over the instep."""
    return 0.077 + 0.32 * np.clip(x + 0.165, 0, 0.09)


def socks(f):
    m = f.mesh
    q, w = m["q"], m["w"]
    t = np.max([f.limb(q, w, "lowerleg01", "foot", [H.SHIN[i], H.FOOT[i]], i) for i in (0, 1)], 0)
    up = (t - SOCK_TOP) * 0.44               # metres below the cuff
    # Down into the shoe, and cut off there.
    field = np.where(t < -5, 1.0, -up)
    for i in (0, 1):
        g = in_foot(f, m.pos, i)
        mine = w[:, [H.SHIN[i], H.FOOT[i]]].sum(1) > 0.35
        field = np.where(mine, np.maximum(field, collar_line(g[:, 0]) - 0.016 - g[:, 1]), field)
    on = np.max([smooth(0.2, 0.6, w[:, H.SHIN[i]] + w[:, H.FOOT[i]]) for i in (0, 1)], 0)
    n = f.skin.nrm
    fine = H.Mesh(m.pos + n * (0.0017 * on)[:, None], m.tri, m.data, m.at)
    src = Source(fine)

    def paint(tx):
        d = src.of(tx.p, np.hstack([q, up[:, None]]))
        u = d[:, 3]
        a = np.arctan2(d[:, 2] - np.sign(d[:, 2]) * abs(f.j("foot")[2]), d[:, 0] - f.j("foot")[0])
        cuff = smooth(0.026, 0.025, u)
        rib = 0.5 + 0.5 * np.cos(a * 60)
        h = 0.0004 * rib * (0.35 + 0.65 * cuff) - 0.0006 * smooth(0.0016, 0, np.abs(u - 0.0255))
        ankle = f.j("foot")[1]
        near = smooth(0.075, 0.01, np.abs(d[:, 1] - ankle - 0.03))
        h = h + 0.0026 * near * folds(d[:, :3], (1, 0.12, 0.9), 46, 80) * smooth(0.02, 0.06, u)
        h = h + 0.0001 * noise(d[:, :3], 1200, 1, 82)
        k = len(u)
        name = words("VELOFORGE", (d[:, 0] - f.j("foot")[0] + 0.004) * np.sign(d[:, 2]), -(u - 0.060), 0.0085, 1.1) * 0.0
        mask = np.zeros((k, 4))
        mask[:, SOCKS] = 1 - name
        return Surface(np.ones((k, 3)) * (0.95 + 0.05 * rib - 0.05 * near)[:, None], np.full(k, 0.82), 0.0, mask, h)
    return skinned("socks", src, fine.cut(field), 900 if FAST else 2600, paint, rim=0.0026, density=0.75, kind=CLOTH, slots=GEAR_SET)


def shoes(f):
    """One shoe (forward, up and outward from the ball of the foot, its
    sole on the pedal); its mirror image on the other foot."""
    r = f.rest
    # Along it: the underside and the top, its middle and half its width.
    last = np.array([
        (-0.203, 0.014, 0.050, 0.003, 0.020), (-0.188, 0.005, 0.070, 0.004, 0.0315), (-0.162, 0.002, 0.082, 0.005, 0.0375),
        (-0.130, 0.002, 0.094, 0.005, 0.0395), (-0.100, 0.003, 0.098, 0.004, 0.0390), (-0.070, 0.004, 0.090, 0.002, 0.0395),
        (-0.040, 0.001, 0.074, 0.000, 0.0440), (-0.010, -0.002, 0.060, -0.001, 0.0480), (0.020, -0.002, 0.049, -0.003, 0.0475),
        (0.045, 0.000, 0.041, -0.006, 0.0430), (0.068, 0.002, 0.041, -0.008, 0.0375), (0.084, 0.005, 0.036, -0.010, 0.0290), (0.096, 0.010, 0.029, -0.011, 0.0170)])
    x0, x1 = last[0, 0] - 0.004, last[-1, 0] + 0.006
    foot = np.column_stack([last[:, 0], (last[:, 1] + last[:, 2]) / 2, last[:, 3], (last[:, 2] - last[:, 1]) / 2, last[:, 4]])
    upper = Tube(foot, lead=(0, 1, 0), square=2.3, ends=0.012)
    collar = Tube([(-0.146, 0.035, 0.005, 0.046, 0.0385), (-0.139, 0.075, 0.004, 0.0475, 0.0400), (-0.128, 0.125, 0.003, 0.0480, 0.0400)],
                  lead=(1, 0, 0), square=2.1, ends=0.004)
    under = -0.002

    def body(q):
        d = smin(upper(q), collar(q), 0.030)
        return smax(d, q[:, 1] - collar_line(q[:, 0]), 0.004)

    def sole_line(x):
        """The sole's underside: level under the ball, sprung at the toe,
        a little arch, the heel's pad."""
        t = (x - x0) / (x1 - x0)
        return under - 0.0025 + 0.009 * smooth(0.80, 1.02, t) + 0.0045 * np.sin(np.clip((t - 0.14) / 0.42, 0, 1) * np.pi)

    def sole(q):
        base = sole_line(q[:, 0])
        return smax(smax(upper(q) - 0.0014, q[:, 1] - base - 0.0080, 0.0012), base - q[:, 1], 0.0022)

    def upper_f(q):
        return smax(body(q), sole_line(q[:, 0]) + 0.0050 - q[:, 1], 0.001)

    def upper_paint(t):
        x, y, z = t.p.T
        n = len(x)
        s = (x - x0) / (x1 - x0)
        h = 0.00012 * noise(t.p, 900, 1, 5)
        # A seam sweeping from the toe over the top, a grip strip of colour
        # at the heel on the outside, a pull tab.
        seam = np.abs(z - 0.016 + 0.55 * (x - 0.02) + 0.6 * np.clip(-x - 0.02, 0, 1) ** 1.2)
        line = smooth(0.0014, 0.0006, seam) * (y > 0.012) * (s > 0.38)
        lip = collar_line(x)
        edge = smooth(0.0075, 0.0070, lip - y)
        h = h - 0.0007 * line - 0.0005 * smooth(0.0012, 0, np.abs(lip - y - 0.0075))
        base = np.ones((n, 3)) * (1 - 0.35 * edge - 0.25 * line)[:, None]
        lean = x - x0 - 0.052 + 0.25 * y
        mask = np.zeros((n, 4))
        mask[:, SHOES] = 1
        for c, at in (("ff3b30", 0.0), ("ffcc00", 0.0052), ("2f6bff", 0.0104)):
            on = smooth(0.0025, 0.0022, np.abs(lean - at)) * (z > 0) * (1 - edge) * (y > under + 0.012)
            base = mix(base, srgb(c), on)
            mask[:, SHOES] *= 1 - on
        return Surface(base, 0.42 + 0.18 * edge + 0.06 * noise(t.p, 200, 1, 3), 0.0, mask, h)

    def sole_paint(t):
        x, y, z = t.p.T
        k = len(x)
        weave = 0.8 + 0.4 * ((np.floor(x / 0.003) + np.floor(z / 0.003)) % 2)
        under_ = smooth(0.0005, -0.0005, y - sole_line(x) - 0.0004)
        base = np.outer(0.020 * weave, [1, 1, 1.05])
        name = words("VELOFORGE", (x - x0 - 0.075), z, 0.012, 1.1) * under_
        return Surface(mix(base, np.full((k, 3), 0.35), name), np.full(k, 0.30), 0.0, None)
    cell = 0.0022 if FAST else 0.0011
    lo, hi = np.array([x0 - 0.01, under - 0.012, -0.065]), np.array([x1 + 0.012, 0.115, 0.065])
    out = [solid("shoe", upper_f, lo, hi, cell, 700 if FAST else 2600, upper_paint, density=0.9, slots=GEAR_SET),
           solid("sole", sole, lo, [hi[0], under + 0.03, hi[2]], cell, 300 if FAST else 900, sole_paint, density=0.5)]
    # The cleat under the ball, and the pad at the heel.
    c = -0.0062
    cleat = lambda q: smax(box((0.000, c, -0.002), (0.030, 0.0030, 0.020), 0.0025)(q), -box((-0.004, c - 0.004, -0.002), (0.010, 0.004, 0.05), 0.001)(q), 0.001)
    out.append(solid("cleat", cleat, (-0.036, c - 0.006, -0.03), (0.036, c + 0.006, 0.026), 0.0016, 160, plain(srgb("a8382c"), 0.5), density=0.4))
    for q in out:
        q.copies, q.copy_bones = [], list(H.FOOT)
        for k in (0, 1):
            m = np.eye(4)
            m[:3, 0], m[:3, 1], m[:3, 2] = r["foot_fwd"][k], r["foot_up"][k], [0, 0, 1 - 2 * k]
            m[:3, 3] = r["ball"][k]
            q.copies.append(m)
    return out


# --- the helmet and glasses --------------------------------------------------------------

def head_part(f, part, **_):
    part.copies, part.bone = [f.head], H.HEAD
    return part


C = np.array([-0.006, 0.017, 0.0])          # the helmet's middle, from the head's
FRONT, REAR, HIGH, WIDE = 0.131, 0.129, 0.119, 0.0950      # how far it reaches from there
LONG = FRONT + REAR


def shell(q, grow=0.0):
    """The helmet's outside: long and low, fuller at the back."""
    p = q - C
    x, y, z = p.T
    a = np.where(x > 0, FRONT, REAR) + grow
    b = HIGH + grow
    c = WIDE + grow - 0.010 * np.clip(x / 0.13, 0, 1) ** 2
    e = 2.25
    k = ((np.abs(x) / a) ** e + (np.abs(y) / b) ** e + (np.abs(z) / c) ** e + 1e-9) ** (1 / e)
    r = np.linalg.norm(p, axis=1)
    return (k - 1) * r / np.maximum(k, 1e-6) * 0.97


def rim(x):
    """How low the helmet comes (up from the head's middle)."""
    knots = [(-0.17, -0.008), (-0.115, -0.012), (-0.075, 0.002), (-0.03, 0.014), (0.03, 0.021), (0.08, 0.034), (0.13, 0.043)]
    k = np.array(knots)
    from scipy.interpolate import PchipInterpolator
    return PchipInterpolator(k[:, 0], k[:, 1], extrapolate=True)(np.clip(x, -0.17, 0.13))


# Drawn from the side, as in a picture 700 wide: along from the back, and up
# as a share of the helmet's height there (0 its rim, 1 its top line).
TOP_LINE = np.array([(0, 0.30), (35, 0.52), (125, 0.76), (225, 0.93), (355, 1.0), (495, 0.95), (595, 0.80), (665, 0.56), (693, 0.35)])
FRAME = [(118, 0.38), (133, 0.68), (190, 0.835), (350, 0.89), (500, 0.875), (605, 0.76), (668, 0.52), (680, 0.33), (655, 0.12), (600, 0.045), (530, 0.04), (400, 0.14), (260, 0.27)]
OPENING = [(168, 0.46), (200, 0.70), (350, 0.785), (495, 0.765), (590, 0.62), (640, 0.44), (632, 0.30), (545, 0.215), (400, 0.33), (270, 0.42)]
FINGER = [(232, 0.60), (236, 0.545), (400, 0.505), (560, 0.41), (640, 0.33), (662, 0.46), (560, 0.53), (400, 0.605), (250, 0.645)]
STRUTS = [((200, 0.30), (365, 0.86), 27), ((330, 0.20), (560, 0.86), 27), ((480, 0.14), (640, 0.62), 22)]
LOW = [[(150, 0.12), (165, 0.30), (225, 0.27), (262, 0.10), (240, 0.055), (170, 0.06)], [(285, 0.085), (252, 0.25), (330, 0.18), (395, 0.09), (380, 0.045), (310, 0.04)]]
BAND_EDGE = [(78, 0.40), (92, 0.455), (185, 0.40), (232, 0.29), (352, 0.075), (345, 0.03), (290, -0.06), (190, -0.13), (80, -0.05), (40, 0.05), (-20, 0.05), (-20, 0.20), (45, 0.20)]
BAND_HOLE = [(97, 0.31), (128, 0.315), (228, 0.10), (190, 0.0), (100, 0.045)]


def drawn(points, round_=5.0, res=2.0):
    """The signed distance (in the picture's units, below zero inside) to a
    shape drawn from the side."""
    from scipy.ndimage import distance_transform_edt, map_coordinates
    from shapely import contains_xy
    pts = [np.array(p, float) * [1, 330] for p in points]
    g = poly(pts, round_, 6)
    x, y = np.arange(-60, 760, res), np.arange(-90, 420, res)
    X, Y = np.meshgrid(x, y, indexing="ij")
    inside = contains_xy(g, X.ravel(), Y.ravel()).reshape(X.shape)
    d = (distance_transform_edt(~inside) - distance_transform_edt(inside)) * res
    from scipy.ndimage import gaussian_filter
    d = gaussian_filter(d, 0.8)
    return lambda u, v: map_coordinates(d, [(u + 60) / res, (v * 330 + 90) / res], order=1, mode="nearest")


def picture(q):
    """Where a point of the helmet is in that picture."""
    x = q[:, 0]
    u = (x - (C[0] - REAR)) / LONG * 693
    low = rim(x)
    e = 2.25
    a = np.where(x > C[0], FRONT, REAR)
    top = C[1] + HIGH * np.maximum(1 - np.abs((x - C[0]) / a) ** e, 0.0) ** (1 / e)
    # (near the ends the outline closes on the rim: keep some height there)
    return u, (q[:, 1] - low) / np.maximum(top - low, 0.045)


def helmet(f):
    unit_ = LONG / 693             # metres to one of the picture's units
    opening, finger, frame = drawn(OPENING, 8), drawn(FINGER, 6), drawn(FRAME, 14)
    lows = [drawn(p, 6) for p in LOW]
    band_, hole = drawn(BAND_EDGE, 5), drawn(BAND_HOLE, 5)

    def strut(u, v):
        out = np.full(len(u), 1e3)
        for (u0, v0), (u1, v1), half in STRUTS:
            a, b = np.array([u0, v0 * 330]), np.array([u1, v1 * 330])
            n = unit(np.array([-(b - a)[1], (b - a)[0]]))
            out = np.minimum(out, np.abs((u - a[0]) * n[0] + (v * 330 - a[1]) * n[1]) - half)
        return out

    def ridge(q):
        """The plate along the top, wider and flat towards the back: below
        zero on it."""
        x, _, z = q.T
        w = 0.0165 + 0.0115 * smooth(0.02, -0.045, x) - 0.010 * smooth(-0.075, -0.135, x)
        return np.abs(z) - w

    def base(q):
        x, y, z = q.T
        o = shell(q)
        d = smax(o + 0.0030, -(o + 0.0230), 0.004)
        d = smax(d, rim(x) - y, 0.005)
        u, v = picture(q)
        side = 0.030 - np.abs(z)                    # (the picture is of the sides)
        ho = np.maximum(opening(u, v) * unit_, side)
        st = strut(u, v) * unit_
        # Down to the struts, and between them right through.
        d = smax(d, -np.maximum(ho, -(o + 0.0095)), 0.003)
        d = smax(d, -smax(ho, -st, 0.004), 0.003)
        for l in lows:
            d = smax(d, -np.maximum(l(u, v) * unit_, 0.02 - np.abs(z)), 0.003)
        # The long openings beside the ridge, with a strut across each.
        r = ridge(q)
        gap = np.maximum(np.maximum(-r + 0.0015, np.abs(z) - (0.0405 - 0.05 * np.clip(x - 0.03, 0, 1))), 0.03 - y)
        for x_0, x_1, deep in ((-0.012, 0.052, 1), (0.066, 0.112, 1), (-0.092, -0.026, 1), (-0.02, 0.10, 0)):
            lean = 0.35 * (np.abs(z) - 0.03)
            g = smax(gap, np.maximum(x_0 + lean - x, x - x_1 - lean), 0.006)
            d = smax(d, -(g if deep else np.maximum(g, -(o + 0.0095))), 0.003)
        # The plate itself stands proud.
        plate_ = smax(np.maximum(o + 0.0012, -(o + 0.012)), np.maximum(r, np.maximum(-0.124 - x, x - 0.116)), 0.002)
        return np.minimum(d, smax(plate_, rim(x) - y, 0.005))

    def base_paint(t):
        q = t.p
        x, y, z = q.T
        k = len(x)
        o = shell(q)
        out = smooth(-0.0045, -0.0036, o)
        st = smooth(-0.0125, -0.0115, o) * (1 - out) * (t.n * unit(q - C)).sum(1) ** 2
        r = smooth(0.0006, -0.0002, ridge(q)) * smooth(-0.0026, -0.0020, o)
        cells = noise(q, 420, 1, 2)
        foam = srgb("17181a") * (0.7 + 0.6 * cells)[:, None]
        c = mix(foam, srgb("1b1c1f"), np.clip(out + st, 0, 1))
        c = mix(c, srgb("26282b"), r)
        # A small slider on the plate.
        w = (np.abs(z) < 0.0085) * (np.abs(x + 0.052) < 0.0105)
        notch = w * (np.abs(z) < 0.0062) * (np.abs(x + 0.052) < 0.0080)
        c = mix(c, srgb("0a0a0b"), notch * r)
        slot = r * smooth(0.0032, 0.0028, np.abs(z)) * (x < -0.066) * (x > -0.112)
        h = 0.0004 * cells * (1 - out) + (-0.0008 * notch + 0.0008 * notch * (np.sin(x * 2 * np.pi / 0.0024) > 0) - 0.0004 * slot) * r
        u, v = picture(q)
        side = np.sign(z)
        name = words("VELOFORGE", (u - 505) * unit_ * side, (v - 0.018) * 0.12, 0.0042, 1.5) * out * (np.abs(z) > 0.05) * 0.0
        rough = mix(np.full(k, 0.85), np.full(k, 0.42), np.clip(out + st + r, 0, 1))
        return Surface(mix(c, np.full((k, 3), 0.5), name), rough, 0.0, None, h)

    def frames(q):
        o = shell(q)
        u, v = picture(q)
        d2 = smin(np.maximum(frame(u, v), -opening(u, v)), finger(u, v), 10.0) * unit_
        d2 = np.maximum(d2, 0.026 - np.abs(q[:, 2]))
        d = smax(np.maximum(o, -(o + 0.0100)), d2, 0.0035)
        return smax(d, rim(q[:, 0]) + 0.0045 - q[:, 1], 0.003)

    def frame_paint(t):
        x, y, z = t.p.T
        k = len(x)
        u, v = picture(t.p)
        side = np.sign(z)
        lean = -0.13
        a, b = (u - 520) * unit_, (v - 0.148) * 0.118
        name = words("VELOFORGE", (a - lean * b) * side, b + 0.235 * a, 0.0108, 1.12, 0.15) * (np.abs(z) > 0.04) * smooth(-0.003, -0.001, shell(t.p))
        mask = np.zeros((k, 4))
        mask[:, HELMET] = 1
        return Surface(mix(np.ones((k, 3)), np.full((k, 3), 0.012), name), np.full(k, 0.40) + 0.05 * noise(t.p, 300, 1, 4), 0.0, mask)

    def band(q):
        o = shell(q)
        u, v = picture(q)
        # Round the back it is a level strip, lower in the middle.
        d2 = np.maximum(band_(u, v), -hole(u, v)) * unit_
        d = smax(np.maximum(o - 0.0022, -(o + 0.0090)), d2, 0.003)
        return smax(d, q[:, 0] + 0.012, 0.001)

    def band_paint(t):
        k = len(t.p)
        x, y, z = t.p.T
        u, v = picture(t.p)
        name = words("VF", (u - 205) * unit_ * np.sign(z), (v + 0.060) * 0.10, 0.0085, 1.2, 0.2) * (np.abs(z) > 0.03)
        mask = np.zeros((k, 4))
        mask[:, BAND] = 1
        return Surface(mix(np.ones((k, 3)), np.full((k, 3), 0.015), name), np.full(k, 0.42), 0.0, mask)
    cell = 0.0026 if FAST else 0.0011
    lo, hi = (-0.180, -0.035, -0.115), (0.140, 0.155, 0.115)
    out = [head_part(f, solid("helmet", base, lo, hi, cell, 5000 if FAST else 12000, base_paint, density=0.8)),
           head_part(f, solid("helmet frame", frames, lo, hi, cell, 1600 if FAST else 4200, frame_paint, density=1.0, slots=HEAD_SET)),
           head_part(f, solid("helmet band", band, (-0.185, -0.045, -0.115), (0.0, 0.10, 0.115), cell, 900 if FAST else 2200, band_paint, density=0.9, slots=HEAD_SET))]
    # The cradle's dial at the back of the head, and its arms.
    dial = lambda q: smin(drum((-0.108, -0.004, 0), (1, 0.35, 0), 0.0125, 0.0050)(q), np.minimum(
        Tube([(-0.106, -0.002, 0.0, 0.0085, 0.002), (-0.098, -0.002, 0.045, 0.007, 0.002), (-0.062, 0.010, 0.0765, 0.006, 0.002), (-0.03, 0.028, 0.086, 0.005, 0.002)], lead=(0, 1, 0))(np.abs(q) * [0, 0, 1] + q * [1, 1, 0]), 1), 0.004)
    out.append(head_part(f, solid("cradle", dial, (-0.14, -0.04, -0.10), (-0.01, 0.045, 0.10), 0.0018, 900, plain(srgb("0f1012"), 0.6), density=0.4)))
    return out


def glasses(f):
    eye = f.to_head(np.array(f.eyes)).mean(0)
    nose_x = eye[0]
    out = []
    # The shield: wrapped round the face, a notch over the nose.
    rows, cols = 13, 41
    th = np.linspace(-1.12, 1.12, cols)
    v = np.linspace(0, 1, rows)
    top = eye[1] + 0.0215 - 0.004 * (th / 1.12) ** 2
    zt = np.abs(th) / 1.12
    bottom = eye[1] - 0.0275 + 0.0035 * zt + 0.017 * smooth(0.62, 1.0, zt) + 0.0235 * smooth(0.215, 0.06, zt)
    y = top[None] * (1 - v[:, None]) + bottom[None] * v[:, None]
    lean = (y - eye[1]) * 0.16
    rx, rz = 0.060, 0.0760
    x = eye[0] + 0.0365 - rx + rx * np.cos(th)[None] ** 0.9 + lean
    z = np.broadcast_to(rz * np.sin(th)[None], y.shape)
    p = np.stack([x, y, z], -1)
    n = np.stack([np.cos(th) / rx, 0 * th - 0.16 * np.cos(th) / rx, np.sin(th) / rz], -1)
    n = np.broadcast_to(unit(n)[None], p.shape)
    uv = np.stack([np.broadcast_to(th[None] * 0.076, y.shape), y], -1)

    def lens(t):
        k = len(t.p)
        mask = np.zeros((k, 4))
        mask[:, TINT] = 1
        shade = 0.7 + 0.6 * smooth(eye[1] - 0.03, eye[1] + 0.02, t.p[:, 1])
        return Surface(np.ones((k, 3)) * shade[:, None], np.full(k, 0.06), 0.0, mask)
    front = grid("lens", p, n, uv, lens, slots=HEAD_SET, kind=LENS, density=0.6)
    back = grid("lens back", p - n * 0.0014, -n, uv, plain(srgb("0a0a0c"), 0.25), density=0.2)
    dark = plain(srgb("121316"), 0.38)
    rim_ = np.column_stack([p[0] + [0.0006, 0.0008, 0], np.full(cols, 0.0030), np.full(cols, 0.0021)])
    frame = sweep("frame", rim_[::2], 8, 40, dark, lead=(0, 1, 0), square=2.8, density=0.7)
    out = [front, back, frame]
    for s in (1, -1):
        a = p[1, -1 if s > 0 else 0]
        arm = [(a[0], a[1] - 0.001, a[2], 0.0060, 0.0018), (a[0] - 0.014, a[1] - 0.0015, s * 0.0755, 0.0055, 0.0017),
               (0.045, a[1] - 0.004, s * 0.0795, 0.0042, 0.0016), (0.004, a[1] - 0.007, s * 0.0815, 0.0034, 0.0016), (-0.030, a[1] - 0.019, s * 0.0800, 0.0030, 0.0016)]
        out.append(sweep("temple", arm, 8, 14, dark, lead=(0, 1, 0), square=3.0, density=0.6))
    # The nose piece.
    out.append(solid("nose piece", lambda q: np.minimum(*[rod((nose_x + 0.0245, eye[1] - 0.004, s * 0.006), (nose_x + 0.0165, eye[1] - 0.019, s * 0.0125), 0.0022)(q) for s in (1, -1)]),
                     (nose_x, eye[1] - 0.03, -0.02), (nose_x + 0.04, eye[1] + 0.005, 0.02), 0.0010, 160, plain(srgb("0c0c0e"), 0.7), density=0.3))
    return [head_part(f, q) for q in out]


def straps(f):
    """Webbing from the rim to the chin, lying on the skin and moving with
    it."""
    src = f.skin
    out = []
    web = plain(srgb("101114"), 0.8, height=lambda t: 0.0004 * np.sin(t.l[:, 0] * 2 * np.pi / 0.0022))

    def ribbon(knots, name, wide=0.0058, rings=26):
        k = np.array(knots, float)
        line = spline(np.column_stack([k, np.zeros((len(k), 2))]), rings)[:, :3]
        p = f.from_head(line)
        t, b = src.at(p)
        on = np.einsum("ij,ijk->ik", b, f.mesh.pos[f.mesh.tri[t]])
        n = unit(src.of(p, src.nrm))
        # On the skin where it is near; straight across where the skin
        # falls away (under the jaw).
        gap = ((p - on) * n).sum(1)
        lift = np.where(gap > 0.0022, np.minimum(gap, 0.012), 0.0022)
        p = on + n * lift[:, None]
        for _ in range(3):
            p[1:-1] = (p[:-2] + 2 * p[1:-1] + p[2:]) / 4
        t = unit(np.gradient(p, axis=0))
        for _ in range(4):
            n[1:-1] = unit(n[:-2] + 2 * n[1:-1] + n[2:])
        n = unit(n - t * (n * t).sum(1, keepdims=True))
        w = np.cross(t, n)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        th = 0.0008
        prof = [(-1, 0), (-0.96, 1), (0.96, 1), (1, 0)]
        pos = np.stack([p + w * (a * wide) + n * (h * th * 2 - th) for a, h in prof], 1)
        nr = np.stack([unit(n + w * a * 0.6) for a, h in prof], 1)
        uv = np.stack(np.broadcast_arrays(s[:, None], np.array([a * wide for a, _ in prof])[None]), -1)
        loc = np.stack(np.broadcast_arrays(s[:, None], np.array([a for a, _ in prof])[None]), -1)
        q = grid(name, pos, nr, uv, web, loc, density=0.6, kind=CLOTH)
        q.bones, q.weights = four(src.of(q.pos, f.mesh["w"]))
        out.append(q)
        return p
    for s in (1, -1):
        j = (0.016, -0.060, s * 0.069)
        ribbon([(0.040, 0.034, s * 0.082), (0.034, 0.005, s * 0.080), (0.026, -0.030, s * 0.076), j], "strap")
        ribbon([(-0.040, 0.018, s * 0.082), (-0.036, -0.010, s * 0.078), (-0.014, -0.040, s * 0.072), j], "strap")
        ribbon([j, (0.026, -0.082, s * 0.060), (0.040, -0.108, s * 0.036), (0.046, -0.120, 0.0)], "chin strap")
        c = f.from_head(np.array([j]))
        t, b = src.at(c)
        n = unit(src.of(c, src.nrm))[0]
        at = np.einsum("ij,ijk->ik", b, f.mesh.pos[f.mesh.tri[t]])[0] + n * 0.0045
        ax = np.stack([unit(np.cross([0, 1, 0], n)), unit(np.cross(n, np.cross([0, 1, 0], n))), n])
        q = solid("buckle", box(at, (0.0085, 0.0095, 0.0026), 0.002, ax), at - 0.016, at + 0.016, 0.0010, 90, plain(srgb("0b0b0d"), 0.35), density=0.4)
        q.bones, q.weights = four(np.repeat(src.of(c, f.mesh["w"]), len(q.pos), 0))
        out.append(q)
    return out


def parts(f):
    m = f.mesh
    arm, leg, collar = edges(f, m["q"], m["w"])
    jobs = [lambda: skin_parts(f, arm, leg, collar), lambda: suit(f, arm, leg, collar)[0], lambda: socks(f), lambda: shoes(f),
            lambda: helmet(f), lambda: glasses(f), lambda: straps(f), lambda: gloves(f)]
    only = [a[7:].split(",") for a in sys.argv if a.startswith("--part=")]
    if only:
        names = ["skin", "suit", "socks", "shoes", "helmet", "glasses", "straps", "gloves"]
        jobs = [j for j, n in zip(jobs, names) if n in only[0]]
    with ThreadPoolExecutor(3) as pool:
        made = list(pool.map(lambda j: j(), jobs))
    return [p for group in made for p in group]


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    out = args[0] if args else os.path.join(H.HERE, "..", "..", "assets", "figures")
    ps = parts(Figure())
    count = {}
    for p in ps:
        count[p.name] = count.get(p.name, 0) + len(p.tri) * len(p.copies)
    print(f"{sum(count.values())} triangles:", ", ".join(f"{k} {v}" for k, v in sorted(count.items(), key=lambda x: -x[1])))
    build(ps, 1024 if FAST else 2048, out, "rider", lods=(1.0, 0.4, 0.12), errors=(0, 0.002, 0.01))
