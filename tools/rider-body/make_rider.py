#!/usr/bin/env python3
"""Make the rider's body (assets/rider/body.bin) from MakeHuman's base mesh.

MakeHuman's base mesh, its shape targets, skeleton and skin weights were
released as CC0 (public domain) by the MakeHuman project in 2020 (see
assets/rider/README.md). This script fetches them (pinned to one commit),
shapes the neutral base mesh into a lean young man, keeps the body and the
eyeballs, turns MakeHuman's 160 bones' weights into the 17 bones VeloForge
poses (`src/gfx/body.rs`), and writes the standing mesh with the joints it
is posed by. `body.rs` bends it into the riding pose and paints the kit on.

    tools/rider-body/make_rider.py            # writes assets/rider/body.bin

The muscles' shading comes from the normal map of a CC0 skin from
MakeHuman's "Skins 02" asset pack (mindfront's "Aksel"): sampled at each
triangle corner, beside the corner's texture coordinates, for `body.rs` to
bend into the riding body's normals.

Python 3, standard library only.
"""
import hashlib
import io
import json
import os
import struct
import sys
import urllib.request
import zipfile
import zlib

COMMIT = "a8bc2d54ff0ac92e78ff71431b1023eda42bf482"
BASE = f"https://raw.githubusercontent.com/makehumancommunity/makehuman/{COMMIT}/makehuman/data/"
HERE = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(HERE, ".cache")
OUT = os.path.join(HERE, "..", "..", "assets", "rider", "body.bin")
# MakeHuman's "Skins 02" pack (CC0, see
# https://static.makehumancommunity.org/assets/assetpacks/skins02.html).
SKINS = "https://files.makehumancommunity.org/asset_packs/skins02/skins02_cc0.zip"
SKINS_SHA256 = "1613f1ef3afca53094511d26620ed7cf1d2dedc29ed3d384d60bdebe250698ae"
NORMAL_MAP = "skins/mindfront_aksel_skin/Aksel_Skin_NRM.png"
# The normal map is sampled this coarsely (texels across), about a vertex
# apart on the body: finer detail than the mesh can show would only flicker.
MAP_SIZE = 256

# The shape, as MakeHuman's macro sliders would make it: a man (gender 1) of
# 25 (age 0.5), 1.85 m tall, athletic and lean (muscle 0.85, weight 0.35), with MakeHuman's
# usual mix of the three ethnic shapes. Not its "ideal proportions": those
# square the shoulders and shorten the back, where riders in photos are
# narrow-shouldered and long in the back.
MUSCLE, WEIGHT = 0.85, 0.35
# Standing height, metres: MakeHuman's man of 1.80 m with his back made
# longer (below), his legs, arms and head left as they were.
HEIGHT = 1.853
_am, _xm = 1 - (MUSCLE - 0.5) * 2, (MUSCLE - 0.5) * 2
_mw, _aw = (0.5 - WEIGHT) * 2, 1 - (0.5 - WEIGHT) * 2
TARGETS = [
    ("macrodetails/caucasian-male-young.target", 1 / 3),
    ("macrodetails/african-male-young.target", 1 / 3),
    ("macrodetails/asian-male-young.target", 1 / 3),
    ("macrodetails/universal-male-young-averagemuscle-minweight.target", _am * _mw),
    ("macrodetails/universal-male-young-maxmuscle-averageweight.target", _xm * _aw),
    ("macrodetails/universal-male-young-maxmuscle-minweight.target", _xm * _mw),
    # A road cyclist's build: a longer back (hip joints to shoulder joints
    # 0.535 m, 1.22 times the thigh, as measured on riders side-on, where
    # MakeHuman's own man is 1.10), a slim waist and hips, a small seat, a
    # shorter neck.
    ("torso/torso-scale-vert-incr.target", 0.5),
    ("measure/measure-waist-circ-decr.target", 0.5),
    ("measure/measure-hips-circ-decr.target", 0.35),
    ("buttocks/buttocks-volume-decr.target", 0.45),
    ("neck/neck-scale-vert-decr.target", 0.3),
]

# VeloForge's bones (`body.rs`): right side first.
PELVIS, SPINE, CHEST, NECK, HEAD = 0, 1, 2, 3, 4
THIGH, SHIN, FOOT = (5, 8), (6, 9), (7, 10)
UPPER_ARM, FOREARM, HAND = (11, 14), (12, 15), (13, 16)


def our_bone(name):
    """The VeloForge bone a MakeHuman bone's weight goes to."""
    side = 1 if name.endswith(".L") else 0  # .L is the left: our second
    base = name.split(".")[0]
    if base in ("root", "pelvis", "spine05"):
        return PELVIS
    if base in ("spine04", "spine03"):
        return SPINE
    if base in ("spine02", "spine01", "clavicle", "shoulder01", "breast"):
        return CHEST
    if base.startswith("neck"):
        return NECK
    if base.startswith("upperleg"):
        return THIGH[side]
    if base.startswith("lowerleg"):
        return SHIN[side]
    if base == "foot" or base.startswith("toe"):
        return FOOT[side]
    if base.startswith("upperarm"):
        return UPPER_ARM[side]
    if base.startswith("lowerarm"):
        return FOREARM[side]
    if base in ("wrist",) or base.startswith("metacarpal") or base.startswith("finger"):
        return HAND[side]
    return HEAD  # head, jaw, eyes, the face's and tongue's bones


def fetch(path):
    local = os.path.join(CACHE, path)
    if not os.path.exists(local):
        os.makedirs(os.path.dirname(local), exist_ok=True)
        print("fetching", path, file=sys.stderr)
        with urllib.request.urlopen(BASE + path) as r:
            data = r.read()
        with open(local, "wb") as f:
            f.write(data)
    return open(local, encoding="utf-8").read()


def png_rgba(data):
    """The pixels of an 8-bit RGBA PNG, top row first, as rows of bytes."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos, idat = 8, b""
    while pos < len(data):
        n = int.from_bytes(data[pos : pos + 4], "big")
        kind, body = data[pos + 4 : pos + 8], data[pos + 8 : pos + 8 + n]
        if kind == b"IHDR":
            w, h = struct.unpack(">II", body[:8])
            assert body[8:13] == bytes([8, 6, 0, 0, 0]), "8-bit RGBA, not interlaced"
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw, bpp, stride = zlib.decompress(idat), 4, w * 4
    rows, prev = [], bytearray(stride)
    for y in range(h):
        f, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        if f == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 255
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 255
        elif f == 3:
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((left + prev[i]) >> 1)) & 255
        elif f == 4:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b, c = prev[i], prev[i - bpp] if i >= bpp else 0
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        rows.append(line)
        prev = line
    return w, h, rows


def normal_map():
    """The skin's normal map, averaged down to MAP_SIZE texels across:
    rows (top first) of (x, y, z) in -1..1, in the texture's own terms."""
    local = os.path.join(CACHE, "normal_map.json")
    if os.path.exists(local):
        return json.load(open(local))
    pack = os.path.join(CACHE, "skins02_cc0.zip")
    if not os.path.exists(pack):
        os.makedirs(CACHE, exist_ok=True)
        print("fetching", SKINS, file=sys.stderr)
        with urllib.request.urlopen(SKINS) as r:
            data = r.read()
        with open(pack, "wb") as f:
            f.write(data)
    data = open(pack, "rb").read()
    assert hashlib.sha256(data).hexdigest() == SKINS_SHA256, "the skins pack changed"
    w, h, rows = png_rgba(zipfile.ZipFile(io.BytesIO(data)).read(NORMAL_MAP))
    k = w // MAP_SIZE
    out = []
    for y in range(MAP_SIZE):
        row = []
        for x in range(MAP_SIZE):
            acc = [0, 0, 0]
            for yy in range(y * k, y * k + k):
                line = rows[yy]
                for xx in range(x * k * 4, (x * k + k) * 4, 4):
                    acc[0] += line[xx]
                    acc[1] += line[xx + 1]
                    acc[2] += line[xx + 2]
            row.append([round(c / (k * k) / 127.5 - 1.0, 4) for c in acc])
        out.append(row)
    json.dump(out, open(local, "w"))
    return out


def sample(m, u, v):
    """The normal map at texture coordinates (u, v), bilinear, as (x, y)."""
    n = len(m)
    fx, fy = u * n - 0.5, (1.0 - v) * n - 0.5
    x0, y0 = int(fx // 1), int(fy // 1)
    tx, ty = fx - x0, fy - y0
    out = [0.0, 0.0, 0.0]
    for dy, wy in ((0, 1 - ty), (1, ty)):
        for dx, wx in ((0, 1 - tx), (1, tx)):
            px = m[min(max(y0 + dy, 0), n - 1)][min(max(x0 + dx, 0), n - 1)]
            for c in range(3):
                out[c] += px[c] * wx * wy
    l = sum(c * c for c in out) ** 0.5 or 1.0
    return out[0] / l, out[1] / l


def main():
    verts, faces, group, uvs = [], [], None, []
    for line in fetch("3dobjs/base.obj").splitlines():
        if line.startswith("v "):
            verts.append([float(x) for x in line.split()[1:4]])
        elif line.startswith("vt "):
            uvs.append([float(x) for x in line.split()[1:3]])
        elif line.startswith("g "):
            group = line.split()[1]
        elif line.startswith("f "):
            corners = [t.split("/") for t in line.split()[1:]]
            faces.append(
                (group, [int(c[0]) - 1 for c in corners], [int(c[1]) - 1 for c in corners])
            )
    for path, w in TARGETS:
        for line in fetch("targets/" + path).splitlines():
            if line and not line.startswith("#"):
                i, dx, dy, dz = line.split()
                v = verts[int(i)]
                v[0] += w * float(dx)
                v[1] += w * float(dy)
                v[2] += w * float(dz)

    skel = json.loads(fetch("rigs/default.mhskel"))
    weights = json.loads(fetch("rigs/default_weights.mhw"))["weights"]

    def joint(name):
        idx = skel["joints"][name]
        return [sum(verts[i][k] for i in idx) / len(idx) for k in range(3)]

    # Keep the body and the eyeballs; number their vertices afresh.
    parts = {"body": 0, "helper-r-eye": 1, "helper-l-eye": 2}
    keep = {}
    part_of = []
    tris = []
    # Each triangle's corners' texture coordinates.
    tri_uvs = []
    for g, f, t in faces:
        if g not in parts:
            continue
        for i in f:
            if i not in keep:
                keep[i] = len(keep)
                part_of.append(parts[g])
        ids = [keep[i] for i in f]
        tris.append((ids[0], ids[1], ids[2]))
        tri_uvs.append((uvs[t[0]], uvs[t[1]], uvs[t[2]]))
        if len(ids) == 4:
            tris.append((ids[0], ids[2], ids[3]))
            tri_uvs.append((uvs[t[0]], uvs[t[2]], uvs[t[3]]))

    # Weights per our bone: the four heaviest, summing to 255.
    acc = [dict() for _ in keep]
    for bone, ws in weights.items():
        ours = our_bone(bone)
        for i, w in ws:
            if i in keep:
                a = acc[keep[i]]
                a[ours] = a.get(ours, 0.0) + w
    old_of = {n: o for o, n in keep.items()}
    bones, wts = [], []
    for n, a in enumerate(acc):
        if part_of[n] != 0:
            a = {HEAD: 1.0}  # the eyeballs turn with the head
        top = sorted(a.items(), key=lambda x: -x[1])[:4]
        total = sum(w for _, w in top) or 1.0
        q = [round(255 * w / total) for _, w in top]
        q[0] += 255 - sum(q)
        b = [x for x, _ in top]
        while len(b) < 4:
            b.append(0)
            q.append(0)
        bones.append(b)
        wts.append(q)

    # MakeHuman: decimetres, +x the body's left, +y up, +z forward.
    # VeloForge: metres, x forward, y up, z right.
    def ours(p):
        return (p[2] * 0.1, p[1] * 0.1, -p[0] * 0.1)

    pos = [ours(verts[old_of[n]]) for n in range(len(keep))]
    # Stand the body on the ground, HEIGHT tall (the size of rider the
    # bikes are drawn for: a 56 cm frame).
    low = min(p[1] for p in pos)
    k = HEIGHT / (max(p[1] for p in pos) - low)
    pos = [(p[0] * k, (p[1] - low) * k, p[2] * k) for p in pos]

    def j(name):
        p = ours(joint(name))
        return (p[0] * k, (p[1] - low) * k, p[2] * k)

    # The landmarks `body.rs` poses it by, right then left where paired.
    names = []
    for side in ("R", "L"):
        names += [
            f"upperleg01.{side}____head",  # hip
            f"lowerleg01.{side}____head",  # knee
            f"foot.{side}____head",  # ankle
            f"toe3-1.{side}____head",  # ball of the foot
            f"upperarm01.{side}____head",  # shoulder
            f"lowerarm01.{side}____head",  # elbow
            f"wrist.{side}____head",  # wrist
            f"finger3-1.{side}____head",  # knuckles
            f"eye.{side}____head",  # the eye's centre
        ]
    names += [
        "neck01____head",
        "head____head",
        "head____tail",
        "spine05____head",
        "oris01____head",  # the upper lip
        "oris05____head",  # the lower lip
    ]
    landmarks = [j(n) for n in names]

    # Each triangle corner: its texture coordinates, and the normal map
    # there (its x and y; z makes it a unit vector), in hundredths.
    m = normal_map()
    corners = []
    for t in tri_uvs:
        for u, v in t:
            nx, ny = sample(m, u, v)
            corners.append((round(u * 65535), round(v * 65535), round(nx * 100), round(ny * 100)))

    with open(OUT, "wb") as f:
        f.write(b"VFRB")
        f.write(struct.pack("<4I", 2, len(pos), len(tris), len(landmarks)))
        for p in pos:
            f.write(struct.pack("<3f", *p))
        for b in bones:
            f.write(struct.pack("<4B", *b))
        for w in wts:
            f.write(struct.pack("<4B", *w))
        f.write(bytes(part_of))
        for t in tris:
            f.write(struct.pack("<3H", *t))
        for p in landmarks:
            f.write(struct.pack("<3f", *p))
        for c in corners:
            f.write(struct.pack("<2H2b", *c))
    print(f"wrote {OUT}: {len(pos)} vertices, {len(tris)} triangles", file=sys.stderr)
    d = lambda a, b: sum((a[k] - b[k]) ** 2 for k in range(3)) ** 0.5
    L = dict(zip(names, landmarks))
    print("height", round(max(p[1] for p in pos), 3))
    print("thigh", round(d(L["upperleg01.R____head"], L["lowerleg01.R____head"]), 3),
          "shin", round(d(L["lowerleg01.R____head"], L["foot.R____head"]), 3),
          "upper arm", round(d(L["upperarm01.R____head"], L["lowerarm01.R____head"]), 3),
          "forearm", round(d(L["lowerarm01.R____head"], L["wrist.R____head"]), 3),
          "hips", round(d(L["upperleg01.R____head"], L["upperleg01.L____head"]), 3),
          "shoulders", round(d(L["upperarm01.R____head"], L["upperarm01.L____head"]), 3))
    hip = [(L["upperleg01.R____head"][k] + L["upperleg01.L____head"][k]) / 2 for k in range(3)]
    sh = [(L["upperarm01.R____head"][k] + L["upperarm01.L____head"][k]) / 2 for k in range(3)]
    print("hips to shoulders", round(d(hip, sh), 3), "hip", [round(x, 3) for x in hip], "shoulders", [round(x, 3) for x in sh])
    print("head joint", [round(x, 3) for x in L["head____head"]], "top", [round(x, 3) for x in L["head____tail"]], "eye", [round(x, 3) for x in L["eye.R____head"]])


if __name__ == "__main__":
    main()
