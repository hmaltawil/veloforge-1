#!/usr/bin/env python3
"""Renders the finished figures in Blender (the `bpy` module), as a check on
them before they go in the app.

    tools/figures/preview.py DIR OUT-%.png [--view side,three,front,...]
        [--size 1600x1000] [--samples 48] [--only bike|rider] [--clay]
"""
import argparse
import json
import os

import bpy
import numpy as np
from mathutils import Matrix, Vector

from atlas import read, to_linear

ap = argparse.ArgumentParser()
ap.add_argument("dir")
ap.add_argument("out")
ap.add_argument("--view", default="side")
ap.add_argument("--size", default="1600x1000")
ap.add_argument("--samples", type=int, default=40)
ap.add_argument("--only")
ap.add_argument("--lod", type=int, default=0)
ap.add_argument("--clay", action="store_true")
ap.add_argument("--wire", action="store_true")
ap.add_argument("--pose", default="rest", help="one of poses.json's")
ap.add_argument("--raw", help="an .npz of pos and tri, drawn in clay beside the bike")
ap.add_argument("--paint", default="eceef0,1463d2,ff6414")
ap.add_argument("--kit", default="e8204e,1f5fe0,17181b,e9eaec,-,e2e4e8,1d1e21,202226,4d5055,b4d418,1c2230,1a1511",
                help="the rider's twelve slots (figure.rs, rider_slots)")
A = ap.parse_args()

# Where the camera is, what it looks at (forward, up, right), its lens (mm).
VIEWS = {
    "side": ((0.07, 0.75, 5.2), (0.07, 0.52, 0), 85), "ride": ((0.05, 1.0, 6.0), (0.05, 0.86, 0), 78),
    "left": ((0.07, 0.8, -5.2), (0.07, 0.52, 0), 85),
    "three": ((2.6, 1.25, 2.5), (0.05, 0.52, 0), 70), "back": ((-2.6, 1.3, 2.3), (0.0, 0.55, 0), 70),
    "ride3": ((3.0, 1.5, 2.9), (0.05, 0.85, 0), 62), "rideback": ((-3.2, 1.7, 1.6), (0.0, 0.9, 0), 62), "front": ((4.6, 1.2, 0.35), (0, 0.85, 0), 85),
    "drive": ((-0.12, 0.34, 1.5), (-0.20, 0.29, 0), 75), "bars": ((-0.05, 1.42, 0.75), (0.43, 0.89, 0), 70),
    "cluster": ((-0.9, 1.05, 0.9), (-0.15, 0.72, 0), 75), "fork": ((1.3, 0.75, 1.1), (0.48, 0.5, 0), 70), "rotor": ((0.9, 0.5, -1.0), (0.5, 0.38, 0), 80),
    "crown": ((0.62, 0.80, 1.5), (0.40, 0.735, 0), 210), "crown3": ((1.25, 0.95, 0.85), (0.41, 0.735, 0), 210), "crownl": ((0.0, 0.62, -1.3), (0.41, 0.735, 0), 210),
    "head": ((1.05, 1.62, 0.95), (0.18, 1.52, 0), 95), "headside": ((0.22, 1.55, 1.6), (0.22, 1.53, 0), 115), "headback": ((-1.1, 1.75, 0.7), (0.08, 1.52, 0), 95),
    "face": ((1.7, 1.56, 0.25), (0.2, 1.52, 0), 110), "chest": ((1.7, 1.25, 0.55), (0.15, 1.28, 0), 80), "back1": ((-1.5, 2.0, -0.3), (0.0, 1.25, 0), 75), "left1": ((0.2, 1.35, -2.4), (0.05, 1.2, 0), 75),
    "torso": ((0.0, 1.35, 2.2), (0.0, 1.22, 0), 80), "backup": ((-1.6, 1.9, 0.4), (-0.05, 1.25, 0), 75), "hands": ((1.15, 1.25, 0.75), (0.53, 0.94, 0.05), 85),
    "legs": ((0.15, 0.65, 2.2), (-0.02, 0.6, 0), 80), "feet": ((0.55, 0.45, 1.3), (0.1, 0.27, 0.08), 80), "hand1": ((0.72, 1.05, 0.95), (0.565, 0.945, 0.2), 95), "hand2": ((0.42, 1.25, -0.35), (0.565, 0.945, 0.19), 95),
    "hand3": ((1.35, 1.05, 0.12), (0.565, 0.945, 0.2), 95), "hand4": ((0.45, 1.65, 0.35), (0.56, 0.945, 0.2), 90),
    "hip": ((0.75, 1.30, 0.75), (-0.10, 1.06, 0.12), 140), "headtube": ((0.95, 1.2, 0.75), (0.345, 0.84, 0.0), 230), "inside": ((1.05, 1.13, 0.22), (0.535, 0.925, -0.195), 105), "indrop": ((1.05, 1.02, 0.18), (0.52, 0.86, -0.195), 105), "outdrop": ((0.75, 0.95, 0.85), (0.50, 0.85, 0.205), 105), "backdrop": ((-0.05, 1.05, 0.55), (0.50, 0.85, 0.205), 105), "horn": ((0.95, 1.12, 0.45), (0.598, 0.965, 0.197), 260), "hornr": ((0.25, 1.15, 0.45), (0.598, 0.965, 0.197), 260), "drops": ((1.25, 1.05, 0.95), (0.50, 0.85, 0.05), 80), "tops": ((0.95, 1.45, 0.75), (0.44, 0.93, 0.0), 80),
    "chase": ((-3.6, 1.75, 0.0), (0, 0.9, 0), 70),
}


with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "poses.json")) as f:
    POSE = {k: np.array(v).reshape(-1, 4, 4).transpose(0, 2, 1)
            for k, v in json.load(f)[A.pose].items() if k in ("skin", "bike")}


def hexes(s):
    """Linear colours; "-" is one not worn."""
    return [np.full(3, -1.0) if h == "-" else to_linear(np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])) for h in s.split(",")]


def load(name):
    v, lists = read(os.path.join(A.dir, name + ".bin"))
    return v, lists[min(A.lod, len(lists) - 1)]


def add(name, slots, bones=None):
    v, tri = load(name)
    pos = v["pos"].astype(float)
    nrm = v["nrm"][:, :3] / 32767.0
    if name == "rider" and slots[4][0] < 0:
        tri = tri[v["kind"][tri[:, 0], 1] != 6]     # no gloves
    if bones is not None:
        w = v["weights"] / 255.0
        m = np.einsum("nk,nkij->nij", w, np.array(bones)[v["bones"]])
        pos = np.einsum("nij,nj->ni", m[:, :3, :3], pos) + m[:, :3, 3]
        nrm = np.einsum("nij,nj->ni", m[:, :3, :3], nrm)
    # Blender: z up. (x, y, z) -> (x, -z, y)
    turn = lambda p: np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
    me = bpy.data.meshes.new(name)
    me.from_pydata(turn(pos).tolist(), [], tri.tolist())
    me.polygons.foreach_set("use_smooth", np.ones(len(tri), bool))
    me.update()
    me.uv_layers.new(name="uv")
    uv = me.uv_layers["uv"]
    t = v["uv"][tri.ravel()] / 65535.0
    uv.data.foreach_set("uv", np.stack([t[:, 0], 1 - t[:, 1]], 1).astype(np.float32).ravel())
    me.attributes.new("custom_normal", "FLOAT_VECTOR", "POINT")
    me.attributes["custom_normal"].data.foreach_set("vector", turn(nrm).astype(np.float32).ravel())
    sets = v["kind"][:, 0]
    for k in range(4):
        col = np.array([np.r_[slots[min(s * 4 + k, len(slots) - 1)], 1.0] for s in range(len(slots) // 4)])[np.minimum(sets, len(slots) // 4 - 1)]
        me.attributes.new(f"slot{k}", "FLOAT_COLOR", "POINT")
        at = me.attributes[f"slot{k}"]
        at.data.foreach_set("color", col.astype(np.float32).ravel())
    me.attributes.new("kind", "FLOAT", "POINT")
    kind = me.attributes["kind"]
    kind.data.foreach_set("value", v["kind"][:, 1].astype(np.float32))
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material(name))
    if A.wire:
        w = ob.modifiers.new("w", "WIREFRAME")
        w.thickness, w.use_replace = 0.0006, False
    return ob


def raw(path):
    d = np.load(path)
    p = d["pos"]
    me = bpy.data.meshes.new("raw")
    me.from_pydata(np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).tolist(), [], d["tri"].tolist())
    me.polygons.foreach_set("use_smooth", np.ones(len(d["tri"]), bool))
    me.materials.append(bpy.data.materials.new("raw"))
    me.materials[0].use_nodes = True
    b = next(n for n in me.materials[0].node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value, b.inputs["Roughness"].default_value = (0.5, 0.42, 0.38, 1), 0.5
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("raw", me))


def material(name):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nd, ln = nt.nodes, nt.links
    bsdf = next(n for n in nd if n.type == "BSDF_PRINCIPLED")
    if A.clay:
        bsdf.inputs["Base Color"].default_value = (0.42, 0.42, 0.42, 1)
        bsdf.inputs["Roughness"].default_value = 0.55
        return m

    def tex(suffix, data):
        n = nd.new("ShaderNodeTexImage")
        n.image = bpy.data.images.load(os.path.abspath(os.path.join(A.dir, name + suffix)))
        n.image.colorspace_settings.name = "Non-Color" if data else "sRGB"
        n.image.alpha_mode = "CHANNEL_PACKED"
        return n

    def op(kind, a, b=None, **kw):
        n = nd.new("ShaderNodeMath" if kind != "VEC" else "ShaderNodeVectorMath")
        n.operation = kw.get("op", kind) if kind == "VEC" else kind
        for i, x in enumerate((a, b)):
            if x is None:
                continue
            if isinstance(x, (int, float)):
                n.inputs[i].default_value = x
            else:
                ln.new(x, n.inputs[i])
        return n.outputs[0]
    base, surf, mask = tex("-colour.jpg", False), tex("-surface.jpg", True), tex("-mask.png", True)
    sep = nd.new("ShaderNodeSeparateColor")
    ln.new(mask.outputs[0], sep.inputs[0])
    w = [sep.outputs[0], sep.outputs[1], sep.outputs[2], mask.outputs["Alpha"]]
    total = op("ADD", op("ADD", w[0], w[1]), op("ADD", w[2], w[3]))
    rest = op("SUBTRACT", 1.0, total)
    comb = nd.new("ShaderNodeCombineXYZ")
    for i in range(3):
        ln.new(rest, comb.inputs[i])
    acc = comb.outputs[0]
    for k in range(4):
        at = nd.new("ShaderNodeAttribute")
        at.attribute_name = f"slot{k}"
        sc = nd.new("ShaderNodeVectorMath")
        sc.operation = "SCALE"
        ln.new(at.outputs["Color"], sc.inputs[0])
        ln.new(w[k], sc.inputs["Scale"])
        acc = op("VEC", acc, sc.outputs[0], op="ADD")
    s2 = nd.new("ShaderNodeSeparateColor")
    ln.new(surf.outputs[0], s2.inputs[0])
    col = op("VEC", acc, base.outputs[0], op="MULTIPLY")
    dark = nd.new("ShaderNodeVectorMath")
    dark.operation = "SCALE"
    ln.new(col, dark.inputs[0])
    ln.new(op("ADD", 0.35, op("MULTIPLY", s2.outputs[2], 0.65)), dark.inputs["Scale"])
    ln.new(dark.outputs[0], bsdf.inputs["Base Color"])
    ln.new(s2.outputs[0], bsdf.inputs["Roughness"])
    ln.new(s2.outputs[1], bsdf.inputs["Metallic"])
    nm = nd.new("ShaderNodeNormalMap")
    ln.new(normals(name), nm.inputs["Color"])
    ln.new(nm.outputs[0], bsdf.inputs["Normal"])
    at = nd.new("ShaderNodeAttribute")
    at.attribute_name = "kind"
    if name == "bike":
        ln.new(op("COMPARE", at.outputs["Fac"], 3.0), bsdf.inputs["Coat Weight"])
        bsdf.inputs["Coat Roughness"].default_value = 0.05
        for i in bsdf.inputs["Coat Weight"].links[0].from_node.inputs[2:3]:
            i.default_value = 0.1
    else:
        c = op("COMPARE", at.outputs["Fac"], 1.0)
        ln.new(op("MULTIPLY", c, 0.12), bsdf.inputs["Subsurface Weight"])
        bsdf.inputs["Subsurface Radius"].default_value = (0.02, 0.008, 0.004)
        bsdf.inputs["Subsurface Scale"].default_value = 0.5
    return m


def normals(name):
    """The app's normal map as Blender reads one."""
    from PIL import Image
    a = np.asarray(Image.open(os.path.join(A.dir, name + "-normal.jpg")), float)[..., :2]
    s = (a - 128) / 127
    xy = s * np.abs(s)
    z = np.sqrt(np.clip(1 - (xy ** 2).sum(-1), 0, 1))
    n = np.dstack([xy[..., 0], xy[..., 1] * 1.0, z])
    im = bpy.data.images.new(name + "n", a.shape[1], a.shape[0], float_buffer=True, alpha=True)
    im.colorspace_settings.name = "Non-Color"
    px = np.ones((*a.shape[:2], 4), np.float32)
    # v runs down the picture, and Blender's tangent space has it running up.
    px[..., :3] = n * [0.5, -0.5, 0.5] + 0.5
    im.pixels.foreach_set(px[::-1].ravel())
    t = nt_image = bpy.data.materials[name].node_tree.nodes.new("ShaderNodeTexImage")
    t.image = im
    return nt_image.outputs[0]


def studio():
    sc = bpy.context.scene
    for o in list(sc.collection.all_objects):
        bpy.data.objects.remove(o)
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value, bg.inputs[1].default_value = (0.95, 0.97, 1, 1), 0.75
    me = bpy.data.meshes.new("floor")
    r = 30
    me.from_pydata([(-r, -r, 0), (r, -r, 0), (r, r, 0), (-r, r, 0)], [], [(0, 1, 2, 3)])
    fl = bpy.data.objects.new("floor", me)
    m = bpy.data.materials.new("floor")
    m.use_nodes = True
    b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value, b.inputs["Roughness"].default_value = (0.82, 0.83, 0.85, 1), 0.6
    me.materials.append(m)
    sc.collection.objects.link(fl)
    for loc, size, power, col in (((1.5, -3.5, 4.5), 2.5, 260, (1, 0.97, 0.93)), ((-4, 1.5, 3), 3, 130, (0.9, 0.95, 1)), ((3.5, 3.0, 2.5), 2, 90, (1, 1, 1))):
        l = bpy.data.lights.new("l", "AREA")
        l.size, l.energy, l.color = size, power, col
        o = bpy.data.objects.new("l", l)
        o.location = loc
        o.rotation_euler = (Vector((0, 0, 0.6)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(o)


studio()
paint = hexes(A.paint)
kit = hexes(A.kit)
ink = np.full(3, 0.012) if paint[0] @ [0.2, 0.7, 0.1] > 0.12 else np.full(3, 0.8)
smoke = to_linear(np.full(3, 0.30))
if A.only != "rider":
    add("bike", [*paint, ink, smoke, smoke * 0.6, smoke, np.full(3, 0.7)], POSE["bike"])
if A.only != "bike" and os.path.exists(os.path.join(A.dir, "rider.bin")):
    add("rider", kit, POSE["skin"])
if A.raw:
    raw(A.raw)
sc = bpy.context.scene
b = lambda p: Vector((p[0], -p[2], p[1]))
cam = bpy.data.cameras.new("c")
o = bpy.data.objects.new("c", cam)
sc.collection.objects.link(o)
sc.camera = o
sc.render.engine = "CYCLES"
sc.cycles.samples = A.samples
sc.cycles.use_denoising = True
sc.cycles.max_bounces = 5
sc.render.use_persistent_data = True
sc.view_settings.view_transform = "Khronos PBR Neutral"
sc.render.resolution_x, sc.render.resolution_y = map(int, A.size.split("x"))
for name in A.view.split(","):
    eye, at, lens = VIEWS[name]
    cam.lens = lens
    o.location = b(eye)
    o.rotation_euler = (b(at) - b(eye)).to_track_quat("-Z", "Y").to_euler()
    sc.render.filepath = os.path.abspath(A.out.replace("%", name))
    bpy.ops.render.render(write_still=True)
import sys
sys.stdout.flush()
os._exit(0)      # (bpy can crash tidying up after itself)
