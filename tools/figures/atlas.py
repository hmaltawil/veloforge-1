"""Paints parts onto one texture atlas and writes them out for the app.

Each part's surface is unrolled in metres (`Part.uv`); `build` packs every
chart at the same sharpness (times the part's own), works out what is
painted at each texel (`Part.paint`), its exact normal, any fine relief and
how much of the sky its surroundings hide, and writes

    <name>.bin         vertices and the index lists of each level of detail
    <name>-colour.jpg  colour (sRGB)
    <name>-surface.jpg roughness, metalness, ambient shade
    <name>-normal.jpg  normals, as signed square roots
    <name>-mask.png    how much of each of its four slots' colour a texel has

See `src/gfx/figure.rs` for the other end.
"""
import io
import os
import struct
import zlib
from dataclasses import dataclass

import meshoptimizer
import numba
import numpy as np
from embreex import rtcore_scene
from embreex.mesh_construction import TriangleMesh
from PIL import Image
from scipy import ndimage

from shapes import areas, areas2, unit

SS = 2              # samples across a texel
PAD = 5             # texels round each chart


@dataclass
class Texels:
    """The points a paint function colours: position and normal in the
    part's own space, and its `local` coordinates."""
    p: np.ndarray
    n: np.ndarray
    l: np.ndarray


@dataclass
class Surface:
    """What is painted there. `mask` is how much of the part's four slot
    colours show (their rest is `base`, which also shades the slots)."""
    base: np.ndarray
    rough: np.ndarray
    metal: np.ndarray = 0.0
    mask: np.ndarray = None
    height: np.ndarray = None      # metres of relief


def srgb(*hexes):
    """Linear colours from sRGB hex strings."""
    out = [[int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)] for h in hexes]
    out = to_linear(np.array(out))
    return out[0] if len(hexes) == 1 else out


def to_linear(c):
    c = np.asarray(c, float)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def plain(base, rough, metal=0.0, slot=None, height=None):
    """One colour all over; with `slot`, that slot's colour, times `base`."""
    base = np.asarray(base, float)

    def paint(t):
        k = len(t.p)
        mask = None
        if slot is not None:
            mask = np.zeros((k, 4))
            mask[:, slot] = 1
        return Surface(np.tile(base, (k, 1)), np.full(k, rough), np.full(k, metal), mask,
                       None if height is None else height(t))
    return paint


# --- packing ------------------------------------------------------------

def chart_boxes(part):
    """Turn each chart to lie along its longest side; its boxes (metres)."""
    from scipy.spatial import ConvexHull, QhullError
    out = []
    for c in range(part.chart.max() + 1):
        ids = np.unique(part.tri[part.chart == c])
        if len(ids) == 0:
            out.append((ids, 0, 0))
            continue
        q = part.uv[ids]
        try:
            h = q[ConvexHull(q).vertices]
        except QhullError:
            h = q
        e = np.diff(np.vstack([h, h[:1]]), axis=0)
        best = None
        for a in np.unique(np.round(np.arctan2(e[:, 1], e[:, 0]), 4)):
            r = np.array([[np.cos(a), np.sin(a)], [-np.sin(a), np.cos(a)]])
            z = h @ r.T
            s = np.ptp(z, axis=0)
            if best is None or s[0] * s[1] < best[0]:
                best = (s[0] * s[1], r, s)
        _, r, s = best
        if s[1] > s[0]:
            r = np.array([[0, 1], [-1, 0]]) @ r
        q = q @ r.T
        q -= q.min(0)
        part.uv[ids] = q * part.density
        s = q.max(0) * part.density
        out.append((ids, s[0], s[1]))
    return out


@numba.njit
def skyline(w, h, size):
    """Place boxes (tallest first) as low as they fit; -1 if they do not."""
    top = np.zeros(size, np.int64)
    x = np.full(len(w), -1, np.int64)
    y = np.full(len(w), -1, np.int64)
    for i in range(len(w)):
        best, bx = size + 1, -1
        a = 0
        while a + w[i] <= size:
            m = 0
            for k in range(a, a + w[i]):
                if top[k] > m:
                    m = top[k]
            if m < best:
                best, bx = m, a
            a += 1
            # skip on along level ground
            while a + w[i] <= size and a > 0 and top[a] == top[a - 1] and top[min(a + w[i] - 1, size - 1)] >= top[a - 1]:
                a += 1
        if bx < 0 or best + h[i] > size:
            return x, y, False
        x[i], y[i] = bx, best
        for k in range(bx, bx + w[i]):
            top[k] = best + h[i]
    return x, y, True


def pack(parts, size):
    boxes = [(p, *b) for p in parts for b in chart_boxes(p) if len(b[0])]
    w0 = np.array([b[2] for b in boxes])
    h0 = np.array([b[3] for b in boxes])
    order = np.argsort(-h0, kind="stable")
    lo, hi = 50.0, 9000.0
    best = None
    for _ in range(16):
        k = (lo * hi) ** 0.5
        w = np.ceil(w0 * k).astype(np.int64) + 2 * PAD
        h = np.ceil(h0 * k).astype(np.int64) + 2 * PAD
        ok = w.max() <= size
        if ok:
            x, y, ok = skyline(w[order], h[order], size)
        if ok:
            best, lo = (k, x, y), k
        else:
            hi = k
    k, x, y = best
    for i, o in enumerate(order):
        part, ids = boxes[o][0], boxes[o][1]
        part.uv[ids] = part.uv[ids] * k + [x[i] + PAD, y[i] + PAD]
    print(f"atlas: {len(boxes)} charts at {k:.0f} texels a metre, "
          f"{(w0 * h0).sum() * k * k / size ** 2:.0%} full")
    return k


# --- painting ---------------------------------------------------------------

@numba.njit
def raster(uv, tri, size, ids, bary):
    for t in range(len(tri)):
        a, b, c = uv[tri[t, 0]], uv[tri[t, 1]], uv[tri[t, 2]]
        d = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(d) < 1e-12:
            continue
        x0 = max(int(np.floor(min(a[0], b[0], c[0]) - 1)), 0)
        x1 = min(int(np.ceil(max(a[0], b[0], c[0]) + 1)), size)
        y0 = max(int(np.floor(min(a[1], b[1], c[1]) - 1)), 0)
        y1 = min(int(np.ceil(max(a[1], b[1], c[1]) + 1)), size)
        for y in range(y0, y1):
            for x in range(x0, x1):
                px, py = x + 0.5 - a[0], y + 0.5 - a[1]
                v = (px * (c[1] - a[1]) - py * (c[0] - a[0])) / d
                w = (py * (b[0] - a[0]) - px * (b[1] - a[1])) / d
                if v >= -1e-6 and w >= -1e-6 and v + w <= 1 + 1e-6:
                    ids[y, x] = t
                    bary[y, x, 0] = 1 - v - w
                    bary[y, x, 1] = v
                    bary[y, x, 2] = w


def tangents(part):
    """The direction texture u grows in at each vertex, and which side v is."""
    p, uv, t = part.pos, part.uv, part.tri
    e1, e2 = p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]
    d1, d2 = uv[t[:, 1]] - uv[t[:, 0]], uv[t[:, 2]] - uv[t[:, 0]]
    det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]
    s = np.sign(det)
    tu = (e1 * d2[:, 1:2] - e2 * d1[:, 1:2]) * s[:, None]
    tv = (e2 * d1[:, :1] - e1 * d2[:, :1]) * s[:, None]
    tan, bit = np.zeros_like(p), np.zeros_like(p)
    for k in range(3):
        np.add.at(tan, t[:, k], tu)
        np.add.at(bit, t[:, k], tv)
    n = part.nrm
    tan = tan - n * (tan * n).sum(1, keepdims=True)
    bad = np.linalg.norm(tan, axis=1) < 1e-12
    tan[bad] = np.cross(n[bad], [0.3, 0.5, 0.8])
    tan = unit(tan)
    side = np.where((np.cross(n, tan) * bit).sum(1) < 0, -1.0, 1.0)
    return tan, side


def signed_root(x):
    return np.sign(x) * np.sqrt(np.abs(x))


def build(parts, size, out, name, seed_ao=1, lods=(1.0, 0.35, 0.1), errors=(0, 0.003, 0.012),
          ao_reach=0.14, quality=92, crop=None):
    for p in parts:
        p.uv = np.asarray(p.uv, float).copy()
    k = pack(parts, size)
    big = size * SS
    colour = np.zeros((big, big, 3), np.float32)
    surf = np.zeros((big, big, 3), np.float32)
    normal = np.zeros((big, big, 2), np.float32)
    mask = np.zeros((big, big, 4), np.float32)
    cover = np.zeros((big, big), bool)
    ao = ambient(parts, size, k, ao_reach)
    for part in parts:
        tan, side = tangents(part)
        part.tan, part.side = tan, side
        ids = np.full((big, big), -1, np.int32)
        bary = np.zeros((big, big, 3), np.float32)
        raster(part.uv * SS, part.tri.astype(np.int64), big, ids, bary)
        yy, xx = np.nonzero(ids >= 0)
        if len(yy) == 0:
            continue
        t = part.tri[ids[yy, xx]]
        b = bary[yy, xx].astype(float)
        at = lambda v: np.einsum("ij,ij...->i...", b, v[t])
        p, n, tn = at(part.pos), unit(at(part.nrm)), at(tan)
        loc = at(part.local) if part.local is not None else np.zeros((len(p), 0))
        s = part.paint(Texels(p, n, loc))
        true = n
        if part.true_nrm is not None:
            true = np.concatenate([part.true_nrm(p[i:i + 400000], n[i:i + 400000]) for i in range(0, len(p), 400000)])
            off = (true * n).sum(1) < 0.3      # a neighbour's surface: keep ours
            true[off] = n[off]
        tn = unit(tn - n * (tn * n).sum(1, keepdims=True))
        bt = np.cross(n, tn) * side[t[:, 0]][:, None]
        if s.height is not None:
            gu, gv = slope(s.height, yy, xx, ids, k * SS * part.density)
            true = unit(true - gu[:, None] * tn - gv[:, None] * bt)
        colour[yy, xx] = s.base
        surf[yy, xx, 0] = s.rough
        surf[yy, xx, 1] = s.metal
        normal[yy, xx, 0] = (true * tn).sum(1)
        normal[yy, xx, 1] = (true * bt).sum(1)
        if s.mask is not None:
            mask[yy, xx] = s.mask
        cover[yy, xx] = True
    # Down to texels, by what covers them, then spread past the edges.
    w = shrink(cover[..., None].astype(np.float32))
    def finish(a):
        a = shrink(a * cover[..., None]) / np.maximum(w, 1e-6)
        return a
    colour, surf, normal, mask = map(finish, (colour, surf, normal, mask))
    surf[..., 2] = ao
    empty = w[..., 0] <= 0
    near = ndimage.distance_transform_edt(empty, return_distances=False, return_indices=True)
    colour, surf, normal, mask = (a[near[0], near[1]] for a in (colour, surf, normal, mask))
    os.makedirs(out, exist_ok=True)
    path = os.path.join(out, name)
    jpg = dict(quality=quality, subsampling=0, optimize=True)
    img8(to_srgb(colour)).save(path + "-colour.jpg", **jpg)
    img8(surf).save(path + "-surface.jpg", **jpg)
    nm = signed_root(np.clip(normal, -1, 1))
    nm = np.round(nm * 127 + 128) / 255
    img8(np.dstack([nm, np.full(nm.shape[:2], 128 / 255)])).save(path + "-normal.jpg", **{**jpg, "quality": 94})
    img8(mask).save(path + "-mask.png")
    export(parts, size, path + ".bin", lods, errors)
    print({f: f"{os.path.getsize(path + f) / 1e6:.2f} MB" for f in
           (".bin", "-colour.jpg", "-surface.jpg", "-normal.jpg", "-mask.png")})


def img8(a):
    return Image.fromarray(np.clip(np.round(a * 255), 0, 255).astype(np.uint8))


def shrink(a):
    h, w, c = a.shape
    return a.reshape(h // SS, SS, w // SS, SS, c).mean((1, 3))


def slope(height, yy, xx, ids, per_metre):
    """How steeply the relief climbs along each texture axis, looking only
    at samples on the same part."""
    g = np.full(ids.shape, np.nan, np.float32)
    g[yy, xx] = height
    out = []
    for ax in (1, 0):
        a, b = np.roll(g, 1, ax), np.roll(g, -1, ax)
        va, vb, v = a[yy, xx], b[yy, xx], g[yy, xx]
        d = np.where(np.isnan(va), vb - v, np.where(np.isnan(vb), v - va, (vb - va) / 2))
        out.append(np.nan_to_num(d) * per_metre)
    return out


def ambient(parts, size, k, reach, rays=96):
    """How much of the sky each texel sees, the parts round it in the way
    (within `reach`): worked out at half the atlas's sharpness."""
    scene = rtcore_scene.EmbreeScene()
    for p in parts:
        if p.occlude:
            for m in p.copies:
                v = p.pos @ m[:3, :3].T + m[:3, 3]
                TriangleMesh(scene, v[p.tri].astype(np.float32))
    half = size // 2
    out = np.ones((half, half), np.float32)
    have = np.zeros((half, half), bool)
    rng = np.random.default_rng(7)
    for p in parts:
        ids = np.full((half, half), -1, np.int32)
        bary = np.zeros((half, half, 3), np.float32)
        raster(p.uv / 2, p.tri.astype(np.int64), half, ids, bary)
        yy, xx = np.nonzero(ids >= 0)
        if len(yy) == 0:
            continue
        t = p.tri[ids[yy, xx]]
        b = bary[yy, xx].astype(float)
        pos = np.einsum("ij,ijk->ik", b, p.pos[t])
        n = unit(np.einsum("ij,ijk->ik", b, p.nrm[t]))
        m = p.copies[0]
        pos, n = pos @ m[:3, :3].T + m[:3, 3], unit(n @ np.linalg.inv(m[:3, :3]))
        a = unit(np.cross(n, np.where(np.abs(n[:, :1]) < 0.7, [[1.0, 0, 0]], [[0, 1.0, 0]])))
        c = np.cross(n, a)
        seen = np.zeros(len(pos))
        spin = rng.random(len(pos)) * 2 * np.pi
        for r in range(rays):
            u = (r + 0.5) / rays
            ph = spin + r * 2.399963
            d = (a * np.cos(ph)[:, None] + c * np.sin(ph)[:, None]) * np.sqrt(u) + n * np.sqrt(1 - u)
            hit = scene.run((pos + n * 0.0006).astype(np.float32), d.astype(np.float32),
                            dists=np.full(len(pos), reach, np.float32), query="OCCLUDED")
            seen += np.asarray(hit) < 0
        out[yy, xx] = seen / rays * (1 - p.open) + p.open
        have[yy, xx] = True
    near = ndimage.distance_transform_edt(~have, return_distances=False, return_indices=True)
    out = ndimage.gaussian_filter(out[near[0], near[1]], 0.7)
    return ndimage.zoom(out, 2, order=1)


# --- the file -----------------------------------------------------------------

def export(parts, size, path, lods, errors):
    """Every copy of every part as one mesh, and lighter index lists of it."""
    verts, tris, base = [], [], 0
    thin = [[] for _ in lods]
    for p in parts:
        n = len(p.pos)
        for ci, m in enumerate(p.copies):
            r = m[:3, :3]
            pos = p.pos @ r.T + m[:3, 3]
            nrm = unit(p.nrm @ np.linalg.inv(r))
            tan = unit(p.tan @ r.T)
            flip = np.linalg.det(r) < 0
            side = p.side * (-1 if flip else 1)
            bone = p.copy_bones[ci] if p.copy_bones else p.bone
            v = np.zeros(n, VERTEX)
            v["pos"], v["uv"] = pos, np.clip(np.round(p.uv / size * 65535), 0, 65535)
            v["nrm"][:, :3] = np.round(nrm * 32767)
            v["tan"][:, :3] = np.round(tan * 127)
            v["tan"][:, 3] = np.round(side * 127)
            if p.bones is not None:
                v["bones"], v["weights"] = p.bones, p.weights
            else:
                v["bones"][:, 0], v["weights"][:, 0] = bone, 255
            v["kind"][:, 0], v["kind"][:, 1] = p.slots, p.kind
            tri = p.tri[:, ::-1] if flip else p.tri
            verts.append(v)
            for l, (share, err) in enumerate(zip(lods, errors)):
                thin[l].append(simplify(pos, nrm, tri, share, err, p.name) + base)
            base += n
    v = np.concatenate(verts)
    # Corners alike in every way are one.
    _, keep, same = np.unique(v.view(np.dtype((np.void, VERTEX.itemsize))), return_index=True, return_inverse=True)
    v = v[keep]
    lists = [same.ravel()[np.concatenate(t)] for t in thin]
    lists = [l[(l[:, 0] != l[:, 1]) & (l[:, 1] != l[:, 2]) & (l[:, 0] != l[:, 2])] for l in lists]
    # Vertices in the order the lists first use them (finest first).
    used = np.unique(np.concatenate([l.ravel() for l in lists]))
    remap = np.full(len(v), -1, np.int64)
    order = lists[0].ravel()
    _, first = np.unique(order, return_index=True)
    seq = order[np.sort(first)]
    rest = np.setdiff1d(used, seq)
    seq = np.concatenate([seq, rest])
    remap[seq] = np.arange(len(seq))
    v = v[seq]
    lists = [remap[l].astype(np.uint32) for l in lists]
    # Each vertex's bytes as the difference from the last one's, column by
    # column, and each index likewise: deflate packs that far tighter.
    rows = np.frombuffer(v.tobytes(), np.uint8).reshape(len(v), -1)
    delta = np.diff(rows, axis=0, prepend=np.zeros((1, rows.shape[1]), np.uint8)).astype(np.uint8)
    body = struct.pack("<II", len(v), len(lists)) + b"".join(struct.pack("<I", l.size) for l in lists)
    body += delta.T.tobytes()
    for l in lists:
        d = np.diff(l.ravel().astype(np.int64), prepend=0)
        z = ((d << 1) ^ (d >> 63)).astype("<u4")        # small either way
        body += np.frombuffer(z.tobytes(), np.uint8).reshape(-1, 4).T.tobytes()
    with open(path, "wb") as f:
        f.write(b"VFFG" + struct.pack("<II", 2, len(body)) + zlib.compress(body, 9))
    print(f"{path}: {len(v)} vertices, triangles {[len(l) for l in lists]}")


VERTEX = np.dtype([("pos", "<f4", 3), ("nrm", "<i2", 4), ("tan", "i1", 4), ("uv", "<u2", 2),
                   ("bones", "u1", 4), ("weights", "u1", 4), ("kind", "u1", 4)])


def simplify(pos, nrm, tri, share, err, name):
    if share >= 1.0:
        return tri.astype(np.int64)
    idx = tri.astype(np.uint32).ravel()
    dst = np.zeros_like(idx)
    p = np.ascontiguousarray(pos.astype(np.float32))
    # Corners apart only in their texture are one point to the simplifier.
    target = max(int(len(tri) * share) * 3, 0)
    count = meshoptimizer.simplify(dst, idx, p, target_index_count=target, target_error=err,
                                   options=meshoptimizer.SIMPLIFY_ERROR_ABSOLUTE | meshoptimizer.SIMPLIFY_PRUNE)
    return dst[:count].reshape(-1, 3).astype(np.int64)


def read(path):
    """What `export` wrote: the vertices, and each index list."""
    raw = open(path, "rb").read()
    body = zlib.decompress(raw[12:])
    n, lods = struct.unpack_from("<II", body)
    counts = struct.unpack_from(f"<{lods}I", body, 8)
    at = 8 + 4 * lods
    size = VERTEX.itemsize
    d = np.frombuffer(body, np.uint8, n * size, at).reshape(size, n).T
    v = np.frombuffer(np.cumsum(d, axis=0, dtype=np.uint8).tobytes(), VERTEX)
    at += n * size
    lists = []
    for c in counts:
        z = np.frombuffer(np.frombuffer(body, np.uint8, 4 * c, at).reshape(4, c).T.tobytes(), "<u4").astype(np.int64)
        lists.append(np.cumsum((z >> 1) ^ -(z & 1)).reshape(-1, 3))
        at += 4 * c
    return v, lists
