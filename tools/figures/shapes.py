"""Shapes for the bike and rider: solids from signed distance fields, turned
and swept shapes, and flat plates with bevelled edges.

Metres, `x` forward, `y` up, `z` right. A `Part` is one shape with its own
texture coordinates (in metres on the surface, so that the atlas can give
every part the same sharpness) and the material painted on it.
"""
from dataclasses import dataclass, field
from typing import Callable

import mapbox_earcut as earcut
import numpy as np
import pyfqmr
import shapely
import shapely.geometry as sg
import xatlas
from scipy.spatial import cKDTree
from skimage import measure

TAU = 2 * np.pi


@dataclass
class Part:
    name: str
    pos: np.ndarray            # (n, 3)
    nrm: np.ndarray            # (n, 3)
    uv: np.ndarray             # (n, 2), metres along the surface
    tri: np.ndarray            # (m, 3)
    paint: Callable = None     # (Texels) -> Surface, see atlas.py
    chart: np.ndarray = None   # (m,) which chart each triangle is on
    bone: int = 0
    slots: int = 0             # which group of four colours its mask picks
    kind: int = 0              # how it is lit: see figure.rs
    density: float = 1.0       # sharpness against the atlas's own
    local: np.ndarray = None   # (n, k) anything else the paint wants to know
    copies: list = field(default_factory=lambda: [np.eye(4)])
    copy_bones: list = None    # a bone for each copy, if they differ
    true_nrm: Callable = None  # (points, normals) -> the exact normals there
    occlude: bool = True       # casts ambient shade on the others
    open: float = 0.0          # how much of the ambient shade on it to leave out
    bones: np.ndarray = None   # (n, 4) and weights, for skinned parts
    weights: np.ndarray = None

    def moved(self, m):
        self.pos = self.pos @ m[:3, :3].T + m[:3, 3]
        self.nrm = unit(self.nrm @ np.linalg.inv(m[:3, :3]))
        return self


def unit(v, axis=-1):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=axis, keepdims=True), 1e-12)


def move(x=0.0, y=0.0, z=0.0):
    m = np.eye(4)
    m[:3, 3] = [x, y, z]
    return m


def turn_z(a, c=(0.0, 0.0)):
    """Turned by `a` about an axle across the bike, the way wheels roll."""
    m = np.eye(4)
    co, si = np.cos(a), np.sin(a)
    m[:2, :2] = [[co, si], [-si, co]]
    m[:2, 3] = np.asarray(c) - m[:2, :2] @ np.asarray(c)
    return m


def mirror_z(part):
    """The same part on the other side of the bike, sharing its texture."""
    m = np.diag([1.0, 1.0, -1.0, 1.0])
    return m


# --- smooth curves ------------------------------------------------------

def spline(points, n):
    """`n` points along a smooth (centripetal Catmull-Rom) curve through
    `points`, whose further columns (sizes) are carried along."""
    p = np.asarray(points, float)
    if len(p) == 2:
        t = np.linspace(0, 1, n)[:, None]
        return p[0] * (1 - t) + p[1] * t
    d = np.linalg.norm(np.diff(p[:, :3], axis=0), axis=1) ** 0.5
    k = np.concatenate([[0], np.cumsum(np.maximum(d, 1e-6))])
    # Tangents by finite differences (non-uniform), then Hermite spans.
    m = np.zeros_like(p)
    for i in range(1, len(p) - 1):
        a, b = k[i] - k[i - 1], k[i + 1] - k[i]
        m[i] = ((p[i] - p[i - 1]) / a * b + (p[i + 1] - p[i]) / b * a) / (a + b)
    m[0] = 2 * (p[1] - p[0]) / (k[1] - k[0]) - m[1]
    m[-1] = 2 * (p[-1] - p[-2]) / (k[-1] - k[-2]) - m[-2]
    # Even steps along the length, not the parameter.
    fine = np.linspace(0, k[-1], max(16 * n, 200))
    q = hermite(p, m, k, fine)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q[:, :3], axis=0), axis=1))])
    return hermite(p, m, k, np.interp(np.linspace(0, s[-1], n), s, fine))


def hermite(p, m, k, t):
    i = np.clip(np.searchsorted(k, t, side="right") - 1, 0, len(k) - 2)
    h = (k[i + 1] - k[i])[:, None]
    u = ((t - k[i])[:, None]) / h
    u2, u3 = u * u, u * u * u
    return ((2 * u3 - 3 * u2 + 1) * p[i] + (u3 - 2 * u2 + u) * h * m[i]
            + (-2 * u3 + 3 * u2) * p[i + 1] + (u3 - u2) * h * m[i + 1])


# --- signed distance fields ----------------------------------------------

def smin(a, b, k):
    k = np.maximum(k, 1e-9)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * h * k / 6


def smax(a, b, k):
    return -smin(-a, -b, k)


class Tube:
    """A tube along a curve: points (x, y, z, half depth, half width) with
    its depth towards `lead`. `tail` cuts the back off flat (an aero
    section: 0.55 leaves 55% of the back half); `square` is how boxy it is
    (2 an ellipse)."""

    def __init__(self, points, lead=(1, 0, 0), tail=None, square=2.0, n=220, ends=0.004):
        p = spline(points, n)
        self.p, self.size = p[:, :3], p[:, 3:5]
        self.t = unit(np.gradient(self.p, axis=0))
        self.step = np.linalg.norm(np.diff(self.p, axis=0), axis=1).mean()
        lead = np.asarray(lead, float)
        self.d = unit(lead - self.t * (self.t @ lead)[:, None])
        self.w = np.cross(self.t, self.d)
        self.tail, self.square, self.ends = tail, square, ends
        self.tree = cKDTree(self.p)

    def coords(self, q):
        """How far along, how deep and how wide each point is, and the
        section's sizes there."""
        n = len(self.p)
        _, i = self.tree.query(q)
        s = i.astype(float)
        for _ in range(2):
            i = np.clip(np.floor(s).astype(int), 0, n - 2)
            f = np.clip(s - i, 0, 1)[:, None]
            mix = lambda v: v[i] * (1 - f) + v[i + 1] * f
            rel = q - mix(self.p)
            over = (rel * mix(self.t)).sum(1)
            s = np.clip(s + over / self.step, 0, n - 1)
        i = np.clip(np.floor(s).astype(int), 0, n - 2)
        f = np.clip(s - i, 0, 1)[:, None]
        rel = q - mix(self.p)
        return s / (n - 1), (rel * mix(self.d)).sum(1), (rel * mix(self.w)).sum(1), (rel * mix(self.t)).sum(1), mix(self.size)

    def __call__(self, q):
        s, x, y, over, size = self.coords(q)
        a, b = size[:, 0], size[:, 1]
        n = self.square
        ax = a
        if self.tail is not None:
            # The back half is drawn long and thin, then cut off flat.
            ax = np.where(x < 0, a * 1.35, a)
        e = 1e-5
        def f(x, y):
            return ((np.abs(x) / ax) ** n + (np.abs(y) / b) ** n + 1e-12) ** (1 / n)
        v = f(x, y)
        gx = (f(x + e, y) - v) / e
        gy = (f(x, y + e) - v) / e
        d = (v - 1) / np.maximum(np.hypot(gx, gy), 0.35 / np.maximum(a, b))
        if self.tail is not None:
            d = smax(d, -x - a * self.tail, 0.35 * np.minimum(a, b))
        return smax(d, np.abs(over) - 1e-4, self.ends)


def box(c, half, r=0.002, axes=None):
    c, half = np.asarray(c, float), np.asarray(half, float)
    axes = np.eye(3) if axes is None else np.asarray(axes, float)

    def f(q):
        l = np.abs((q - c) @ axes.T) - (half - r)
        return np.linalg.norm(np.maximum(l, 0), axis=1) + np.minimum(l.max(1), 0) - r
    f.lo, f.hi = c - np.linalg.norm(half) - 0.01, c + np.linalg.norm(half) + 0.01
    return f


def ball(c, r):
    c, r = np.asarray(c, float), np.broadcast_to(np.asarray(r, float), 3)

    def f(q):
        k = np.linalg.norm((q - c) / r, axis=1)
        g = np.linalg.norm((q - c) / r ** 2, axis=1)
        return np.where(g < 1e-9, -r.min(), k * (k - 1) / np.maximum(g, 1e-9))
    f.lo, f.hi = c - r.max() - 0.01, c + r.max() + 0.01
    return f


def rod(a, b, ra, rb=None):
    a, b = np.asarray(a, float), np.asarray(b, float)
    rb = ra if rb is None else rb

    def f(q):
        t = np.clip((q - a) @ (b - a) / ((b - a) ** 2).sum(), 0, 1)
        return np.linalg.norm(q - a - t[:, None] * (b - a), axis=1) - (ra + (rb - ra) * t)
    r = max(ra, rb) + 0.01
    f.lo, f.hi = np.minimum(a, b) - r, np.maximum(a, b) + r
    return f


def drum(c, axis, r, half, k=0.0015):
    """A short cylinder with rounded edges about `axis`."""
    c, axis = np.asarray(c, float), unit(axis)

    def f(q):
        h = (q - c) @ axis
        rad = np.linalg.norm(q - c - h[:, None] * axis, axis=1)
        l = np.stack([rad - r + k, np.abs(h) - half + k], 1)
        return np.linalg.norm(np.maximum(l, 0), axis=1) + np.minimum(l.max(1), 0) - k
    f.lo, f.hi = c - np.hypot(r, half) - 0.01, c + np.hypot(r, half) + 0.01
    return f


def solid(name, field_, lo, hi, cell, faces, paint, symmetric=False, angle=None, **kw):
    """Mesh a distance field: found on a grid of `cell`, thinned to about
    `faces` triangles, unwrapped; its normals are the field's own."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    if symmetric:
        lo[2] = -2 * cell
    axes = [np.arange(l, h + cell, cell) for l, h in zip(lo, hi)]
    shape = tuple(len(a) for a in axes)
    # A coarse look first: only cells near the surface are worked out finely.
    step = 6
    coarse = [a[::step] for a in axes]
    g = np.stack(np.meshgrid(*coarse, indexing="ij"), -1).reshape(-1, 3)
    d = field_(g).reshape([len(c) for c in coarse])
    near = np.abs(d) < cell * step * 1.8
    vol = np.repeat(np.repeat(np.repeat(d, step, 0), step, 1), step, 2)[:shape[0], :shape[1], :shape[2]]
    mask = np.repeat(np.repeat(np.repeat(near, step, 0), step, 1), step, 2)[:shape[0], :shape[1], :shape[2]]
    # (each coarse sample speaks for the cells after it: take the ones before too)
    grown = mask.copy()
    for ax in range(3):
        grown |= np.roll(grown, -step, ax)
    vol = vol.astype(np.float32)
    idx = np.argwhere(grown)
    out = np.empty(len(idx), np.float32)
    for i in range(0, len(idx), 2_000_000):
        j = idx[i:i + 2_000_000]
        out[i:i + 2_000_000] = field_(np.stack([axes[k][j[:, k]] for k in range(3)], 1))
    vol[grown] = out
    v, f, _, _ = measure.marching_cubes(vol, 0.0, spacing=(cell,) * 3)
    v += lo
    # skimage winds towards the inside of a field that grows outwards.
    f = f[:, ::-1]
    if symmetric:
        v, f = mirrored(v, f, cell)
    s = pyfqmr.Simplify()
    s.setMesh(v, f)
    s.simplify_mesh(target_count=faces, aggressiveness=4, preserve_border=False, verbose=False)
    v, f, _ = s.getMesh()
    v, f = np.asarray(v, float), np.asarray(f)
    normal = lambda q, n=None: gradient(field_, q, cell * 0.4) if not symmetric else sym_gradient(field_, q, cell * 0.4)
    for _ in range(3):   # back onto the surface, exactly
        qv = np.abs(v) * [0, 0, 1] + v * [1, 1, 0] if symmetric else v
        v = v - normal(v) * field_(qv)[:, None]
    n = normal(v)
    face = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    if (np.einsum("ij,ij->i", face, n[f].sum(1)) < 0).mean() > 0.5:
        f = f[:, ::-1]
    return unwrap(name, v, n, f, paint, true_nrm=normal, angle=angle, **kw)


def mirrored(v, f, cell):
    """The half with z >= 0, and its mirror image, joined."""
    import trimesh
    m = trimesh.Trimesh(v, f, process=True)
    m = m.slice_plane([0, 0, 0], [0, 0, 1])
    a, fa = np.asarray(m.vertices), np.asarray(m.faces)
    a[np.abs(a[:, 2]) < cell * 0.05, 2] = 0
    b = a * [1, 1, -1]
    t = trimesh.Trimesh(np.vstack([a, b]), np.vstack([fa, fa[:, ::-1] + len(a)]), process=True)
    t.merge_vertices(digits_vertex=6)
    return np.asarray(t.vertices), np.asarray(t.faces)


def gradient(f, q, e):
    k = np.array([[1, -1, -1], [-1, -1, 1], [-1, 1, -1], [1, 1, 1]], float)
    return unit(sum(f(q + e * s)[:, None] * s for s in k))


def sym_gradient(f, q, e):
    side = np.where(q[:, 2:] < 0, -1.0, 1.0)
    g = gradient(f, q * np.hstack([np.ones_like(side)] * 2 + [side]), e)
    g[:, 2:] *= side
    flat = np.abs(q[:, 2]) < 1e-5
    g[flat, 2] = 0
    return unit(g)


def unwrap(name, v, n, f, paint, angle=None, **kw):
    """Texture coordinates for any mesh, cut into charts by xatlas."""
    atlas = xatlas.Atlas()
    atlas.add_mesh(v.astype(np.float32), f.astype(np.uint32), n.astype(np.float32))
    co = xatlas.ChartOptions()
    co.max_cost = angle or 4.0
    co.normal_deviation_weight = 1.2
    co.normal_seam_weight = 0.5
    atlas.generate(chart_options=co)
    vm, tri, uv = atlas[0]
    part = Part(name, v[vm], n[vm], np.zeros((len(vm), 2)), tri.astype(int), paint, **kw)
    # Each chart back to metres, by the area it covers.
    size = np.array([atlas.width, atlas.height], float)
    uv = uv * size
    part.uv = uv
    part.chart = charts_of(part.tri, len(vm))
    a3 = areas(part.pos, part.tri)
    a2 = areas2(uv, part.tri)
    k = np.sqrt(a3.sum() / max(a2.sum(), 1e-12))
    part.uv = uv * k
    return part


def areas(p, t):
    return np.linalg.norm(np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]), axis=1) / 2


def areas2(p, t):
    a, b = p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]
    return np.abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) / 2


def charts_of(tri, n):
    """Triangles joined by shared vertices are one chart."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    i = np.concatenate([tri[:, 0], tri[:, 1]])
    j = np.concatenate([tri[:, 1], tri[:, 2]])
    _, lab = connected_components(coo_matrix((np.ones(len(i)), (i, j)), shape=(n, n)), directed=False)
    return lab[tri[:, 0]]


# --- turned, swept and flat shapes ------------------------------------------

def grid(name, p, n, uv, paint, local=None, **kw):
    """A sheet of quads through a grid of points (rows, columns)."""
    r, c = p.shape[:2]
    i = np.arange(r * c).reshape(r, c)
    a, b, d, e = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel()
    tri = np.concatenate([np.stack([a, b, e], 1), np.stack([a, e, d], 1)])
    p, n, uv = p.reshape(-1, 3), n.reshape(-1, 3), uv.reshape(-1, 2)
    tri = facing(p, n, tri)
    tri = tri[areas(p, tri) > 1e-12]
    part = Part(name, p, unit(n), uv, tri, paint, **kw)
    part.local = None if local is None else local.reshape(r * c, -1)
    part.chart = np.zeros(len(tri), int)
    return part


def facing(p, n, tri):
    f = np.cross(p[tri[:, 1]] - p[tri[:, 0]], p[tri[:, 2]] - p[tri[:, 0]])
    back = np.einsum("ij,ij->i", f, n[tri].sum(1)) < 0
    tri = tri.copy()
    tri[back] = tri[back][:, ::-1]
    return tri


def lathe(name, profile, segs, paint, c=(0, 0, 0), start=0.0, sweep=TAU, crease=0.6, closed=False, faces=0, **kw):
    """An outline of (radius, offset to the right) turned about an axle
    across the bike, `sweep` radians on from `start` (0 at the top, growing
    forward). Creased where the outline turns more than `crease` radians.
    It faces away from the axle, whichever way the outline is given; or,
    with `faces` 1 or -1, to the outside of an outline running rightwards,
    or to its inside (dished or flat pieces, and rings seen from within).
    `local` is the angle and how far along the outline."""
    pr = np.asarray(profile, float)
    if closed:
        pr = np.vstack([pr, pr[:1]])
    # (what the outline encloses with the axle: more than nothing if it
    # runs rightwards)
    area = (pr[:-1, 0] * pr[1:, 1] - pr[1:, 0] * pr[:-1, 1]).sum() + pr[-1, 0] * pr[-1, 1] - pr[0, 0] * pr[0, 1]
    if (faces or area) < 0:
        pr = pr[::-1]
    e = np.diff(pr, axis=0)
    ln = np.linalg.norm(e, axis=1)
    en = np.stack([e[:, 1], -e[:, 0]], 1) / ln[:, None]    # (dr, dz) turned
    s = np.concatenate([[0], np.cumsum(ln)])
    # Runs of the outline between creases, each its own strip.
    cuts = [0]
    for i in range(1, len(e)):
        if np.arccos(np.clip(en[i] @ en[i - 1], -1, 1)) > crease:
            cuts.append(i)
    cuts.append(len(e))
    th = start + np.linspace(0, sweep, segs + 1)
    parts = []
    for a, b in zip(cuts[:-1], cuts[1:]):
        q = pr[a:b + 1]
        nn = np.zeros_like(q)
        nn[:-1] += en[a:b]
        nn[1:] += en[a:b]
        if closed and a == 0 and b == len(e):
            nn[0] = nn[-1] = nn[0] + nn[-1]
        nn = unit(nn)
        rad = np.stack([np.sin(th), np.cos(th), 0 * th], 1)
        p = q[:, None, :1] * rad[None] + np.array([0, 0, 1.0]) * q[:, None, 1:]
        nr = nn[:, None, :1] * rad[None] + np.array([0, 0, 1.0]) * nn[:, None, 1:]
        mean_r = q[:, 0].max()
        uv = np.stack(np.broadcast_arrays((th - start)[None] * mean_r, s[a:b + 1, None]), -1).astype(float)
        loc = np.stack(np.broadcast_arrays(th[None], s[a:b + 1, None], q[:, :1], q[:, 1:]), -1)
        parts.append(grid(name, p + np.asarray(c, float), nr, uv, paint, loc, **kw))
    out = join(name, parts, paint, **kw)
    return out


def join(name, parts, paint, **kw):
    """Several pieces as one part, each keeping its charts."""
    pos, nrm, uv, tri, chart, loc, n, k = [], [], [], [], [], [], 0, 0
    width = max((p.local.shape[1] for p in parts if p.local is not None), default=0)
    for p in parts:
        pos.append(p.pos), nrm.append(p.nrm), uv.append(p.uv)
        tri.append(p.tri + n), chart.append(p.chart + k)
        if width:
            l = np.zeros((len(p.pos), width))
            if p.local is not None:
                l[:, :p.local.shape[1]] = p.local
            loc.append(l)
        n += len(p.pos)
        k += p.chart.max() + 1 if len(p.chart) else 0
    out = Part(name, np.vstack(pos), np.vstack(nrm), np.vstack(uv), np.vstack(tri), paint, **kw)
    out.chart = np.concatenate(chart)
    out.local = np.vstack(loc) if width else None
    return out


def sweep(name, points, sides, rings, paint, lead=(0, 1, 0), square=2.0, tail=None, caps=(True, True), **kw):
    """A tube along a curve of (x, y, z, half depth, half width). `local` is
    how far along it (metres) and round it (0..1), and across the section."""
    p = spline(points, rings)
    t = unit(np.gradient(p[:, :3], axis=0))
    # Carried along the curve without twisting.
    d = np.zeros((rings, 3))
    lead = np.asarray(lead, float)
    d[0] = unit(lead - t[0] * (lead @ t[0]))
    for i in range(1, rings):
        d[i] = unit(d[i - 1] - t[i] * (d[i - 1] @ t[i]))
    w = np.cross(t, d)
    a = np.linspace(0, TAU, sides + 1)
    c, s = np.cos(a), np.sin(a)
    e = 2 / square
    u, v = np.sign(c) * np.abs(c) ** e, np.sign(s) * np.abs(s) ** e
    if tail is not None:
        u = np.where(u < 0, np.maximum(u * 1.35, -tail), u)
    pos = p[:, None, :3] + d[:, None] * (p[:, 3, None] * u)[..., None] + w[:, None] * (p[:, 4, None] * v)[..., None]
    du = np.gradient(pos, axis=1)
    du[:, 0] = du[:, -1] = pos[:, 1] - pos[:, -2]
    dv = np.gradient(pos, axis=0)
    n = np.cross(du, dv)
    out = pos - p[:, None, :3]
    flip = np.einsum("ijk,ijk->ij", n, out) < 0
    n[flip] *= -1
    n = unit(n)
    along = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p[:, :3], axis=0), axis=1))])
    girth = np.concatenate([np.zeros((rings, 1)), np.cumsum(np.linalg.norm(np.diff(pos, axis=1), axis=2), axis=1)], 1)
    mean = girth[:, -1].max()
    uv = np.stack(np.broadcast_arrays(along[:, None], girth / np.maximum(girth[:, -1:], 1e-9) * mean), -1)
    loc = np.stack(np.broadcast_arrays(along[:, None], a[None] / TAU, u[None], v[None]), -1)
    parts = [grid(name, pos, n, uv, paint, loc, **kw)]
    for end, on in ((0, caps[0]), (rings - 1, caps[1])):
        if on:
            nn = -t[0] if end == 0 else t[-1]
            ring = pos[end, :-1]
            pp = np.vstack([ring, p[end, :3]])
            k = sides
            tri = np.stack([np.arange(k), (np.arange(k) + 1) % k, np.full(k, k)], 1)
            q = pp - p[end, :3]
            uu = np.stack([q @ d[end], q @ w[end]], 1)
            nrm = np.repeat(nn[None], k + 1, 0)
            cap = Part(name, pp, nrm, uu, facing(pp, nrm, tri), paint, chart=np.zeros(k, int), **kw)
            cap.local = np.tile([along[end], 0, 0, 0], (k + 1, 1)).astype(float)
            parts.append(cap)
    return join(name, parts, paint, **kw)


def plate(name, poly, z0, z1, paint, bevel=0.0, back=True, crease=0.7, tol=2e-5, **kw):
    """A flat plate cut to `poly` (a shapely shape in x and y) from `z0` to
    `z1`, its edges bevelled. Lit smoothly round its curves."""
    poly = poly.simplify(tol)
    polys = list(poly.geoms) if hasattr(poly, "geoms") else [poly]
    parts = []
    for pg in polys:
        pg = sg.polygon.orient(pg)
        inner = pg.buffer(-bevel, join_style=2) if bevel > 0 else pg
        if inner.is_empty:
            inner, b = pg, 0.0
        else:
            b = bevel
        for z, s, on in ((z1, 1.0, True), (z0, -1.0, back)):
            if on:
                for g in (inner.geoms if hasattr(inner, "geoms") else [inner]):
                    v, f = triangulate(g)
                    p = np.column_stack([v, np.full(len(v), z)])
                    n = np.tile([0, 0, s], (len(v), 1))
                    parts.append(Part(name, p, n, v.copy(), facing(p, n, f), paint, chart=np.zeros(len(f), int)))
        for ring in [pg.exterior, *pg.interiors]:
            parts.append(wall(name, np.asarray(ring.coords)[:-1], z0, z1, b, back, crease, paint))
    return join(name, parts, paint, **kw)


def triangulate(g):
    rings = [np.asarray(g.exterior.coords)[:-1]] + [np.asarray(r.coords)[:-1] for r in g.interiors]
    v = np.vstack(rings)
    ends = np.cumsum([len(r) for r in rings]).astype(np.uint32)
    return v, earcut.triangulate_float64(v, ends).reshape(-1, 3).astype(int)


def wall(name, r, z0, z1, b, back, crease, paint):
    k = len(r)
    e = np.roll(r, -1, 0) - r
    ln = np.linalg.norm(e, axis=1)
    en = np.stack([e[:, 1], -e[:, 0]], 1) / np.maximum(ln, 1e-12)[:, None]
    prev = np.roll(en, 1, 0)
    corner = np.arccos(np.clip((en * prev).sum(1), -1, 1)) > crease
    soft = unit(en + prev)
    # (the bevel's inner edge, mitred)
    mitre = soft / np.maximum((soft * en).sum(1), 0.4)[:, None]
    start = np.where(corner[:, None], en, soft)
    end = np.where(np.roll(corner, -1)[:, None], en, np.roll(soft, -1, 0))
    levels = [(z1, b), (z1 - b, 0.0), (z0 + b, 0.0), (z0, b)] if b > 0 else [(z1, 0.0), (z0, 0.0)]
    if not back and b > 0:
        levels = levels[:3]
    s = np.concatenate([[0], np.cumsum(ln)])
    pos, nrm, uv, tri = [], [], [], []
    h = 0.0
    for (za, ia), (zb, ib) in zip(levels[:-1], levels[1:]):
        if abs(za - zb) < 1e-9:
            continue
        tilt = 0.0 if ia == ib else (1.0 if ia > ib else -1.0)
        i = np.arange(k)
        j = (i + 1) % k
        width = np.hypot(za - zb, ia - ib)
        for q, m, nn, z, ins, ss, hh in (
            (r[i], mitre[i], start, za, ia, s[:-1], h), (r[j], mitre[j], end, za, ia, s[1:], h),
            (r[j], mitre[j], end, zb, ib, s[1:], h + width), (r[i], mitre[i], start, zb, ib, s[:-1], h + width)):
            pos.append(np.column_stack([q - m * ins, np.full(k, z)]))
            nrm.append(unit(np.column_stack([nn, np.full(k, tilt)])))
            uv.append(np.column_stack([ss, np.full(k, hh)]))
        h += width
    n = len(pos) // 4
    pos, nrm, uv = np.vstack(pos), np.vstack(nrm), np.vstack(uv)
    for g in range(n):
        o = g * 4 * k
        i = np.arange(k)
        a, b_, c, d = o + i, o + k + i, o + 2 * k + i, o + 3 * k + i
        tri += [np.stack([a, b_, c], 1), np.stack([a, c, d], 1)]
    tri = facing(pos, nrm, np.vstack(tri))
    return Part(name, pos, nrm, uv, tri, paint, chart=np.zeros(len(tri), int))


def circle(c, r, n=48):
    a = np.linspace(0, TAU, n, endpoint=False)
    return sg.Polygon(np.stack([c[0] + r * np.sin(a), c[1] + r * np.cos(a)], 1))


def poly(points, round_=0.0, res=4):
    g = sg.Polygon(points)
    if round_ > 0:
        g = g.buffer(-round_, quad_segs=res).buffer(2 * round_, quad_segs=res).buffer(-round_, quad_segs=res)
    return g


def strap(points, width, res=6):
    """A band along a line of points, `width` wide with round ends."""
    return sg.LineString(points).buffer(width / 2, quad_segs=res)


def union(*shapes):
    return shapely.union_all(list(shapes))
