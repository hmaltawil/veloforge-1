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

Python 3, standard library only.
"""
import json
import os
import struct
import sys
import urllib.request

COMMIT = "a8bc2d54ff0ac92e78ff71431b1023eda42bf482"
BASE = f"https://raw.githubusercontent.com/makehumancommunity/makehuman/{COMMIT}/makehuman/data/"
HERE = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(HERE, ".cache")
OUT = os.path.join(HERE, "..", "..", "assets", "rider", "body.bin")

# The shape, as MakeHuman's macro sliders would make it: a man (gender 1) of
# 25 (age 0.5), 1.80 m tall, fit and lean (muscle 0.7, weight 0.35), with MakeHuman's
# usual mix of the three ethnic shapes. Not its "ideal proportions": those
# square the shoulders and shorten the back, where riders in photos are
# narrow-shouldered and long in the back.
MUSCLE, WEIGHT = 0.7, 0.35
# Standing height, metres.
HEIGHT = 1.80
_am, _xm = 1 - (MUSCLE - 0.5) * 2, (MUSCLE - 0.5) * 2
_mw, _aw = (0.5 - WEIGHT) * 2, 1 - (0.5 - WEIGHT) * 2
TARGETS = [
    ("macrodetails/caucasian-male-young.target", 1 / 3),
    ("macrodetails/african-male-young.target", 1 / 3),
    ("macrodetails/asian-male-young.target", 1 / 3),
    ("macrodetails/universal-male-young-averagemuscle-minweight.target", _am * _mw),
    ("macrodetails/universal-male-young-maxmuscle-averageweight.target", _xm * _aw),
    ("macrodetails/universal-male-young-maxmuscle-minweight.target", _xm * _mw),
    # A road cyclist's build, from photos of riders: slim arms, a slim
    # waist and hips, a small seat, a shorter neck.
    ("measure/measure-upperarm-circ-decr.target", 0.25),
    ("measure/measure-bust-circ-decr.target", 0.3),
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


def main():
    verts, faces, group = [], [], None
    for line in fetch("3dobjs/base.obj").splitlines():
        if line.startswith("v "):
            verts.append([float(x) for x in line.split()[1:4]])
        elif line.startswith("g "):
            group = line.split()[1]
        elif line.startswith("f "):
            faces.append((group, [int(t.split("/")[0]) - 1 for t in line.split()[1:]]))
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
    for g, f in faces:
        if g not in parts:
            continue
        for i in f:
            if i not in keep:
                keep[i] = len(keep)
                part_of.append(parts[g])
        ids = [keep[i] for i in f]
        tris.append((ids[0], ids[1], ids[2]))
        if len(ids) == 4:
            tris.append((ids[0], ids[2], ids[3]))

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

    with open(OUT, "wb") as f:
        f.write(b"VFRB")
        f.write(struct.pack("<4I", 1, len(pos), len(tris), len(landmarks)))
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
