"""The rider's body: MakeHuman's base mesh shaped into a lean young racer,
bent into the riding pose the app's bones are at rest in.

MakeHuman's base mesh, shape targets, skeleton and skin weights, and the
"Skins 02" textures, are CC0 (public domain); they are fetched once, pinned
to one commit, into `.cache`.
"""
import hashlib
import io
import json
import os
import urllib.request
import zipfile

import numpy as np
from PIL import Image
from scipy.sparse import coo_matrix, diags

from shapes import unit

COMMIT = "a8bc2d54ff0ac92e78ff71431b1023eda42bf482"
BASE = f"https://raw.githubusercontent.com/makehumancommunity/makehuman/{COMMIT}/makehuman/data/"
SKINS = "https://files.makehumancommunity.org/asset_packs/skins02/skins02_cc0.zip"
SKINS_SHA256 = "1613f1ef3afca53094511d26620ed7cf1d2dedc29ed3d384d60bdebe250698ae"
HERE = os.path.dirname(os.path.abspath(__file__))
CACHE = os.environ.get("VELOFORGE_CACHE", os.path.join(HERE, ".cache"))

# The app's bones (`src/gfx/body.rs`): right side first.
PELVIS, SPINE, CHEST, NECK, HEAD = 0, 1, 2, 3, 4
THIGH, SHIN, FOOT = (5, 8), (6, 9), (7, 10)
UPPER_ARM, FOREARM, HAND = (11, 14), (12, 15), (13, 16)
BONES = 17
# Then each finger's joints, only while the hands are being closed.
FINGERS = [(f, k) for f in range(1, 6) for k in range(1, 4)]

MUSCLE, WEIGHT = 0.85, 0.35
HEIGHT = 1.853
_am, _xm = 1 - (MUSCLE - 0.5) * 2, (MUSCLE - 0.5) * 2
_mw, _aw = (0.5 - WEIGHT) * 2, 1 - (0.5 - WEIGHT) * 2
TARGETS = {
    # A man of 25, athletic and lean.
    "macrodetails/caucasian-male-young": 0.75,
    "macrodetails/african-male-young": 0.05,
    "macrodetails/asian-male-young": 0.05,
    "macrodetails/universal-male-young-averagemuscle-minweight": _am * _mw,
    "macrodetails/universal-male-young-maxmuscle-averageweight": _xm * _aw,
    "macrodetails/universal-male-young-maxmuscle-minweight": _xm * _mw,
    # A road cyclist's build: long in the back, slim in the waist and hips.
    "torso/torso-scale-vert-incr": 0.5,
    "measure/measure-waist-circ-decr": 0.5,
    "measure/measure-hips-circ-decr": 0.35,
    "buttocks/buttocks-volume-decr": 0.45,
    "neck/neck-scale-vert-decr": 0.3,
    # A lean, square face: strong jaw and chin, high cheekbones, deep brow.
    "head/head-square": 0.35,
    "head/head-rectangular": 0.25,
    "head/head-fat-decr": 0.35,
    "chin/chin-width-incr": 0.35,
    "chin/chin-prominent-incr": 0.30,
    "chin/chin-bones-incr": 0.45,
    "chin/chin-cleft-incr": 0.25,
    "cheek/l-cheek-bones-incr": 0.4,
    "cheek/r-cheek-bones-incr": 0.4,
    "cheek/l-cheek-inner-decr": 0.3,
    "cheek/r-cheek-inner-decr": 0.3,
    "nose/nose-scale-horiz-decr": 0.25,
    "nose/nose-greek-incr": 0.25,
    "mouth/mouth-lowerlip-volume-decr": 0.25,
    "eyebrows/eyebrows-trans-down": 0.3,
}


def fetch(path):
    local = os.path.join(CACHE, path)
    if not os.path.exists(local):
        os.makedirs(os.path.dirname(local), exist_ok=True)
        print("fetching", path)
        with urllib.request.urlopen(BASE + path) as r:
            data = r.read()
        with open(local, "wb") as f:
            f.write(data)
    with open(local, encoding="utf-8") as f:
        return f.read()


def skin_map(name):
    """A picture from the skins pack, as floats, the first row at the top."""
    pack = os.path.join(CACHE, "skins02_cc0.zip")
    if not os.path.exists(pack):
        os.makedirs(CACHE, exist_ok=True)
        print("fetching", SKINS)
        with urllib.request.urlopen(SKINS) as r:
            data = r.read()
        with open(pack, "wb") as f:
            f.write(data)
    data = open(pack, "rb").read()
    assert hashlib.sha256(data).hexdigest() == SKINS_SHA256, "the skins pack changed"
    im = Image.open(io.BytesIO(zipfile.ZipFile(io.BytesIO(data)).read(name)))
    return np.asarray(im.convert("RGB"), np.float32) / 255


def look_up(im, u, v):
    """The picture `im` at texture coordinates (v up), bilinear."""
    h, w = im.shape[:2]
    x = np.clip(u * w - 0.5, 0, w - 1.001)
    y = np.clip((1 - v) * h - 0.5, 0, h - 1.001)
    i, j = x.astype(int), y.astype(int)
    a, b = (x - i)[:, None], (y - j)[:, None]
    return ((im[j, i] * (1 - a) + im[j, i + 1] * a) * (1 - b)
            + (im[j + 1, i] * (1 - a) + im[j + 1, i + 1] * a) * b)


# --- the standing body -------------------------------------------------------

class Body:
    """Quads (`face`, with texture coordinates `corner` into `uv`), where
    each vertex is standing (`stand`) and riding (`pos`), and its weights."""


def our_bone(name):
    side = 1 if name.endswith(".L") else 0
    base = name.split(".")[0]
    for starts, bone in (
        (("root", "pelvis", "spine05"), PELVIS), (("spine04", "spine03"), SPINE),
        (("spine02", "spine01", "clavicle", "shoulder01", "breast"), CHEST), (("neck",), NECK),
        (("upperleg",), THIGH[side]), (("lowerleg",), SHIN[side]), (("foot", "toe"), FOOT[side]),
        (("upperarm",), UPPER_ARM[side]), (("lowerarm",), FOREARM[side]),
        (("wrist", "metacarpal"), HAND[side])):
        if base.startswith(starts):
            return bone
    if base.startswith("finger"):
        f, k = int(base[6]), int(base[8])
        return BONES + side * len(FINGERS) + FINGERS.index((f, k))
    return HEAD


def standing():
    verts, uvs, faces, corners, eye, group = [], [], [], [], [], None
    for line in fetch("3dobjs/base.obj").splitlines():
        t = line.split()
        if not t:
            continue
        if t[0] == "v":
            verts.append([float(x) for x in t[1:4]])
        elif t[0] == "vt":
            uvs.append([float(x) for x in t[1:3]])
        elif t[0] == "g":
            group = t[1]
        elif t[0] == "f" and group in ("body", "helper-r-eye", "helper-l-eye"):
            c = [x.split("/") for x in t[1:]]
            c = c + c[-1:] * (4 - len(c))
            faces.append([int(x[0]) - 1 for x in c])
            corners.append([int(x[1]) - 1 for x in c])
            eye.append(group != "body")
    v = np.array(verts)
    for name, w in TARGETS.items():
        for line in fetch(f"targets/{name}.target").splitlines():
            if line and line[0] != "#":
                i, *d = line.split()
                v[int(i)] += w * np.array(d, float)
    skel = json.loads(fetch("rigs/default.mhskel"))
    weights = json.loads(fetch("rigs/default_weights.mhw"))["weights"]
    # MakeHuman: decimetres, +x the body's left, +z forward.
    v = np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1) * 0.1
    joints = {k: v[i].mean(0) for k, i in skel["joints"].items()}
    face = np.array(faces)
    used = np.unique(face)
    new = np.full(len(v), -1)
    new[used] = np.arange(len(used))
    w = np.zeros((len(v), BONES + 2 * len(FINGERS)))
    for bone, ws in weights.items():
        ours = our_bone(bone)
        for i, x in ws:
            w[i, ours] += x
    b = Body()
    b.stand, b.w = v[used], w[used]
    b.face, b.uv, b.corner = new[face], np.array(uvs), np.array(corners)
    b.eyeball = np.zeros(len(used), bool)
    b.eyeball[b.face[np.array(eye)].ravel()] = True
    b.w[b.eyeball | (b.w.sum(1) < 1e-6)] = np.eye(b.w.shape[1])[HEAD]     # the eyeballs turn with the head
    b.w /= b.w.sum(1, keepdims=True)
    # On the ground, HEIGHT tall.
    low = b.stand[:, 1].min()
    k = HEIGHT / (b.stand[:, 1].max() - low)
    at = lambda p: (p - [0, low, 0]) * k
    b.stand = at(b.stand)
    b.joint = {n: at(p) for n, p in joints.items()}
    return b


# --- bending it ----------------------------------------------------------------

def basis(a, c, side):
    x = unit(c - a)
    z = unit(side - x * (side @ x))
    m = np.eye(4)
    m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = x, np.cross(z, x), z, a
    return m


def stand_segments(b):
    """The bones as `body.rs` has them, on the body as it stands."""
    j = lambda n, s: b.joint[f"{n}.{s}____head"]
    pair = lambda n: np.array([j(n, "R"), j(n, "L")])
    right = np.array([0, 0, 1.0])
    hip, sh = pair("upperleg01"), pair("upperarm01")
    hips = hip.mean(0)
    pelvis = hips + [-0.02, 0, 0]
    shoulders = sh.mean(0) - [0.01, -0.029, 0]
    back = unit(shoulders - pelvis)
    arch = unit(np.cross(right, back))
    ctrl = (pelvis + shoulders) / 2 + arch * 0.06
    curve = lambda t: (1 - t) ** 2 * pelvis + 2 * t * (1 - t) * ctrl + t * t * shoulders
    skull = b.stand[(b.w[:, HEAD] > 0.9) & ~b.eyeball]
    head = np.array([skull[:, 0].min() + 0.108 * 1.04, skull[:, 1].max() - 0.116 * 1.04, 0])
    fwd, up = np.array([1.0, 0, 0]), np.array([0, 1.0, 0])
    s = {PELVIS: (hips, curve(0.3), right), SPINE: (curve(0.3), curve(0.62), right),
         CHEST: (curve(0.62), shoulders, right), NECK: (shoulders + back * 0.02, head - up * 0.05, right),
         HEAD: (head, head + fwd * 0.1, right)}
    knee, ankle, ball = pair("lowerleg01"), pair("foot"), pair("toe3-1")
    elbow, wrist, knuckle = pair("lowerarm01"), pair("wrist"), pair("finger3-1")
    for k in range(2):
        s[THIGH[k]] = (hip[k], knee[k], right)
        s[SHIN[k]] = (knee[k], ankle[k], right)
        s[FOOT[k]] = (ankle[k], ball[k] + fwd * 0.09, right)
        s[UPPER_ARM[k]] = (sh[k], elbow[k], right)
        s[FOREARM[k]] = (elbow[k], wrist[k], right)
        s[HAND[k]] = (wrist[k], knuckle[k], np.array([-1.0, 0, 0]) * (1 - 2 * k))
    return s


def pose(name="rest"):
    with open(os.path.join(HERE, "poses.json")) as f:
        p = json.load(f)[name]
    return {k: np.array(v) if k not in ("frames", "skin", "bike")
            else np.array(v).reshape(-1, 4, 4).transpose(0, 2, 1) for k, v in p.items()}


def rest_lengths(r):
    ln = np.ones(BONES)
    sp = r["spine"]
    d = lambda a, c: np.linalg.norm(c - a)
    ln[PELVIS], ln[SPINE], ln[CHEST] = d(r["hips"][0], sp[1]), d(sp[1], sp[2]), d(sp[2], sp[3])
    ln[NECK] = d(r["neck_base"][0], r["head"][0] - r["head_axes"][1] * 0.05)
    for k in range(2):
        ln[THIGH[k]] = d(r["hip"][k], r["knee"][k])
        ln[SHIN[k]] = d(r["knee"][k], r["ankle"][k])
        ln[FOOT[k]] = d(r["ankle"][k], r["ball"][k] + r["foot_fwd"][k] * 0.09)
        ln[UPPER_ARM[k]] = d(r["shoulder"][k], r["elbow"][k])
        ln[FOREARM[k]] = d(r["elbow"][k], r["wrist"][k])
    return ln


def quat(m):
    from scipy.spatial.transform import Rotation
    return Rotation.from_matrix(m[:3, :3]).as_quat()


def qmul(a, b):
    ax, ay, az, aw = np.moveaxis(a, -1, 0)
    bx, by, bz, bw = np.moveaxis(b, -1, 0)
    return np.stack([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)


def carry(p, w, mats):
    """`p` moved by the rigid `mats`, blended by `w` as dual quaternions."""
    q = np.array([quat(m) for m in mats])
    t = np.array([np.r_[m[:3, 3], 0] for m in mats])
    d = 0.5 * qmul(t, q)
    lead = q[w.argmax(1)]
    s = np.where(lead @ q.T < 0, -1, 1) * w
    Q, D = s @ q, s @ d
    l = np.linalg.norm(Q, axis=1, keepdims=True)
    Q, D = Q / l, D / l
    r, qw = Q[:, :3], Q[:, 3:]
    rot = p + 2 * np.cross(r, np.cross(r, p) + qw * p)
    return rot + 2 * (D[:, :3] * qw - r * D[:, 3:] + np.cross(r, D[:, :3]))


def turn_about(o, axis, a):
    from scipy.spatial.transform import Rotation
    m = np.eye(4)
    m[:3, :3] = Rotation.from_rotvec(unit(axis) * a).as_matrix()
    m[:3, 3] = o - m[:3, :3] @ o
    return m


def close_hands(b, curls, thumb):
    """The fingers closed round the brake hoods: each joint bent by its
    angle (degrees), still on the standing body."""
    n = len(FINGERS)
    mats = [np.eye(4)] * BONES
    for side, s in ((0, "R"), (1, "L")):
        sign = 1 - 2 * side
        # Bent about the line of the knuckles, towards the palm.
        k = lambda f, j: b.joint[f"finger{f}-{j}.{s}____head"]
        across = unit(k(5, 1) - k(2, 1))
        for f in range(1, 6):
            m = np.eye(4)
            for j in range(1, 4):
                if f == 1:
                    axis, a = np.array(thumb[j - 1][:3], float), thumb[j - 1][3]
                    # (given in the hand's own: along it, out of its back, across)
                    along = unit(k(3, 1) - b.joint[f"wrist.{s}____head"])
                    back = np.cross(across, along) * sign
                    axis = axis[0] * along * sign + axis[1] * back * sign + axis[2] * across
                    m = m @ turn_about(k(f, j), axis * sign, np.radians(a))
                else:
                    a, spread = curls[f][j - 1], curls[f][3] if j == 1 else 0
                    along = unit(k(f, 2) - k(f, 1))
                    back = np.cross(across, along) * sign
                    m = m @ turn_about(k(f, j), back, np.radians(spread) * sign) @ turn_about(k(f, j), across * sign, np.radians(-a))
                mats = mats + [m]
    moved = np.einsum("kij,nj->nki", np.array(mats)[:, :3, :3], b.stand) + np.array(mats)[None, :, :3, 3]
    out = (b.w[:, :, None] * moved).sum(1)
    w = b.w[:, :BONES].copy()
    for side in range(2):
        w[:, HAND[side]] += b.w[:, BONES + side * n:BONES + (side + 1) * n].sum(1)
    return out, w


def neighbours(n, tri):
    i = np.concatenate([tri[:, [0, 1, 2]].ravel(), tri[:, [1, 2, 0]].ravel()])
    j = np.concatenate([tri[:, [1, 2, 0]].ravel(), tri[:, [0, 1, 2]].ravel()])
    keep = i != j
    m = coo_matrix((np.ones(keep.sum()), (i[keep], j[keep])), shape=(n, n)).tocsr()
    m.data[:] = 1
    return diags(1 / np.maximum(np.asarray(m.sum(1)).ravel(), 1)) @ m


def triangles(quads):
    t = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
    return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


def normals(p, tri):
    f = np.cross(p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]])
    n = np.zeros_like(p)
    for k in range(3):
        np.add.at(n, tri[:, k], f)
    return unit(n)


def mush(rest, bent, tri, rounds=24):
    """`bent` smoothed, with `rest`'s own detail over its smoothed self put
    back: joints bend like flesh, and nothing else changes."""
    near = neighbours(len(rest), tri)

    def smooth(p):
        for _ in range(rounds):
            p = 0.5 * p + 0.5 * (near @ p)
        return p
    first = np.zeros(len(rest), int)
    first[tri[:, 0]], first[tri[:, 1]], first[tri[:, 2]] = tri[:, 1], tri[:, 2], tri[:, 0]

    def frames(p):
        n = normals(p, tri)
        e = p[first] - p
        t = unit(e - n * (e * n).sum(1, keepdims=True))
        return np.stack([t, np.cross(n, t), n], 1)
    a, c = smooth(rest), smooth(bent)
    fa, fc = frames(a), frames(c)
    local = np.einsum("nij,nj->ni", fa, rest - a)
    return c + np.einsum("nij,ni->nj", fc, local)


def ride(b, curls, thumb, hand_at):
    """The body bent into the riding pose (`b.pos`)."""
    r = pose()
    stand, w = close_hands(b, curls, thumb)
    seg = stand_segments(b)
    ln = rest_lengths(r)
    mats, stretched = [], np.zeros_like(stand)
    for i in range(BONES):
        a, c, side = seg[i]
        bind = basis(a, c, side)
        now = r["frames"][i].copy()
        now[:3, :3] = now[:3, :3] / np.linalg.norm(now[:3, :3], axis=0)
        k = 1.0 if i == HEAD or i in HAND else ln[i] / np.linalg.norm(c - a)
        if i in HAND:
            now = hand_frame(now, HAND.index(i), hand_at)
        q = (stand - bind[:3, 3]) @ bind[:3, :3]
        stretched += w[:, i:i + 1] * ((q * [k, 1, 1]) @ bind[:3, :3].T + bind[:3, 3])
        mats.append(now @ np.linalg.inv(bind))
    b.hand_mats = [mats[h] for h in HAND]
    bent = carry(stretched, w, mats)
    tri = triangles(b.face)
    soft = mush(stand, bent, tri)
    # The hands and head only turned: they stay exactly as they were.
    keep = np.clip(w[:, list(HAND) + [HEAD]].sum(1) * 2 - 1, 0, 1)[:, None]
    b.pos = soft * (1 - keep) + bent * keep
    b.w = w
    b.tri = tri
    return b


def hand_frame(m, k, at):
    """The hand's frame on the hood: `at` moves it (forward, up, outward)
    and turns it (degrees: nose down, rolled inward, toed in)."""
    from scipy.spatial.transform import Rotation
    side = 1 - 2 * k
    out = m.copy()
    nose, roll, toe = np.radians(at[3:])
    # z, right: nose down is a turn about -z.
    turn = (Rotation.from_rotvec([0, side * toe, 0]) * Rotation.from_rotvec([0, 0, -nose])
            * Rotation.from_rotvec([side * roll, 0, 0])).as_matrix()
    # From level: along forward, across (index to little finger) outward.
    x, z = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
    out[:3, 0], out[:3, 2] = turn @ x, turn @ z
    out[:3, 1] = np.cross(out[:3, 2], out[:3, 0])
    out[:3, 3] += [at[0], at[1], side * at[2]]
    return out


# --- finer, and cut ------------------------------------------------------------

class Mesh:
    """Triangles whose vertices carry the riding position and `data`
    (columns named in `at`): what paint and clothes are worked out from."""

    def __init__(self, pos, tri, data, at):
        self.pos, self.tri, self.data, self.at = pos, tri, data, at

    def __getitem__(self, name):
        return self.data[:, self.at[name]]

    def copy(self):
        return Mesh(self.pos.copy(), self.tri.copy(), self.data.copy(), self.at)

    def keep(self, mask):
        """Only the triangles in `mask`."""
        t = self.tri[mask]
        ids, inv = np.unique(t, return_inverse=True)
        return Mesh(self.pos[ids], inv.reshape(-1, 3), self.data[ids], self.at)

    def cut(self, f):
        """Only where `f` (a value a vertex) is below zero, cut cleanly
        through the triangles across it."""
        f = np.where(np.abs(f) < 1e-9, -1e-9, f)
        s = f[self.tri] < 0
        whole = self.tri[s.all(1)]
        part = self.tri[s.any(1) & ~s.all(1)]
        ps = f[part] < 0
        lone = np.where(ps.sum(1) == 1, ps.argmax(1), (~ps).argmax(1))
        r = np.arange(len(part))
        a, b, c = part[r, lone], part[r, (lone + 1) % 3], part[r, (lone + 2) % 3]
        both = np.vstack([np.stack([a, b], 1), np.stack([a, c], 1)])
        key = np.sort(both, 1)
        e, inv = np.unique(key, axis=0, return_inverse=True)
        inv = inv.ravel()
        t = (f[e[:, 0]] / (f[e[:, 0]] - f[e[:, 1]]))[:, None]
        n = len(self.pos)
        pos = np.vstack([self.pos, self.pos[e[:, 0]] * (1 - t) + self.pos[e[:, 1]] * t])
        data = np.vstack([self.data, self.data[e[:, 0]] * (1 - t) + self.data[e[:, 1]] * t])
        ab, ac = n + inv[:len(part)], n + inv[len(part):]
        one = ps.sum(1) == 1
        tri = [whole, np.stack([a, ab, ac], 1)[one], np.stack([ab, b, c], 1)[~one], np.stack([ab, c, ac], 1)[~one]]
        out = Mesh(pos, np.concatenate(tri), data, self.at)
        out = out.keep(np.ones(len(out.tri), bool))
        out.rim = None
        return out

    def border(self):
        """Its open edges, as (from, to) in the triangles' own direction."""
        e = np.concatenate([self.tri[:, [0, 1]], self.tri[:, [1, 2]], self.tri[:, [2, 0]]])
        key = {(a, b) for a, b in e.tolist()}
        return np.array([(a, b) for a, b in key if (b, a) not in key])


def subdivide(pos, face, extra):
    """One round of Catmull-Clark on quads: `extra` is carried linearly.
    Texture seams must already be split (as separate columns per corner)."""
    n, m = len(pos), len(face)
    fp, fe = pos[face].mean(1), extra[face].mean(1)
    e = np.concatenate([face[:, [0, 1]], face[:, [1, 2]], face[:, [2, 3]], face[:, [3, 0]]])
    key = np.sort(e, 1)
    ed, inv = np.unique(key, axis=0, return_inverse=True)
    inv = inv.ravel()
    side = np.tile(np.arange(m), 4)
    count = np.bincount(inv, minlength=len(ed))
    mid, mide = pos[ed].mean(1), extra[ed].mean(1)
    fsum = np.zeros((len(ed), 3))
    np.add.at(fsum, inv, fp[side])
    inner = count == 2
    ep = np.where(inner[:, None], (pos[ed].sum(1) + fsum) / 4, mid)
    # Vertices.
    F, R, val = np.zeros((n, 3)), np.zeros((n, 3)), np.zeros(n)
    for k in range(4):
        np.add.at(F, face[:, k], fp)
        np.add.at(val, face[:, k], 1)
    F /= np.maximum(val, 1)[:, None]
    ev = np.zeros(n)
    for k in range(2):
        np.add.at(R, ed[:, k], mid)
        np.add.at(ev, ed[:, k], 1)
    R /= np.maximum(ev, 1)[:, None]
    k = np.maximum(val, 1)[:, None]
    vp = (F + 2 * R + (k - 3) * pos) / k
    rim = np.zeros(n, bool)
    b = ed[~inner]
    rim[b.ravel()] = True
    bs, bn = np.zeros((n, 3)), np.zeros(n)
    for a, c in ((0, 1), (1, 0)):
        np.add.at(bs, b[:, a], pos[b[:, c]])
        np.add.at(bn, b[:, a], 1)
    vp[rim] = pos[rim] * 0.75 + bs[rim] / np.maximum(bn[rim], 1)[:, None] * 0.25
    E = n + inv.reshape(4, m)
    C = n + len(ed) + np.arange(m)
    quads = np.concatenate([np.stack([face[:, k], E[k], C, E[(k + 3) % 4]], 1) for k in range(4)])
    return np.vstack([vp, ep, fp]), quads, np.vstack([extra, mide, fe])
