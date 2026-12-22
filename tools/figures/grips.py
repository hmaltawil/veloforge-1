"""How the rider's hands hold the bars: on the hoods, the tops, the hook of
the drops and along their bottom.

    python grips.py

The hand is laid on `bike.py`'s bar and its fingers closed until the palm,
the thumb and every finger lie on it, side by side and nothing inside
anything else (found by least squares, from the distance to the bar). Writes
`grips.json`, which `rider.py` closes the modelled hand by (on the hoods),
and `src/gfx/hands.rs`, which moves its fingers in the app. Run it after
changing the bars or the rest pose, then make the rider again; and once more
if the arms (`poses.json`) moved much with it.
"""
import json
import os
import sys
import multiprocessing
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from scipy.ndimage import distance_transform_edt, map_coordinates
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation

import bike as B
import human as H
from shapes import Tube, unit

HERE = os.path.dirname(os.path.abspath(__file__))
HAND_REACH = 0.058                       # (mesh.rs)
BAR_SHIFT = np.array([-0.05, 0.06, 0])   # (mesh.rs)
HOLDS = ["rest", "tops", "low", "sprint"]
NAMES = {"rest": "HOODS", "tops": "TOPS", "low": "HOOK", "sprint": "DROPS"}
RADIUS = {1: 0.0098, 2: 0.0086, 3: 0.0087, 4: 0.0082, 5: 0.0072}
# The start for each finger: its three joints' bend, and its spread.
START = {
    "rest": [(42, 55, 30, 0), (45, 60, 32, 0), (52, 62, 34, 0), (52, 60, 34, 0)],
    "tops": [(50, 70, 38, 0), (52, 74, 40, 0), (54, 74, 40, 0), (54, 70, 38, 0)],
    "low": [(55, 78, 42, 0), (58, 80, 44, 0), (60, 80, 44, 0), (60, 76, 42, 0)],
    "sprint": [(55, 78, 42, 0), (58, 80, 44, 0), (60, 80, 44, 0), (60, 76, 42, 0)],
}
# In the drops: how far out the thumb's last joint and tip may be, and how far
# forward the root of the index finger.
INSIDE = {2: 0.196, 3: 0.190}
BEHIND = {"low": 0.565, "sprint": 0.550}


class Bar:
    """The distance to all that a hand can touch, on a grid."""

    def __init__(self):
        tube = lambda p, **k: Tube(p, **k)
        solids = [B.hood_shape(), B.flat_bar(), tube(B.LEVER, lead=(1, 0, 0), square=2.5),
                  tube(B.PADDLE, lead=(1, 0, 0), square=3.0), tube(B.TAPE, lead=(0, 1, 0))]
        self.lo, self.cell = np.array([0.36, 0.70, 0.02]), 0.0025
        axes = [np.arange(a, b, self.cell) for a, b in zip(self.lo, (0.70, 1.04, 0.31))]
        g = np.stack(np.meshgrid(*axes, indexing="ij"), -1)
        d = np.minimum.reduce([s(g.reshape(-1, 3)) for s in solids]).reshape(g.shape[:3])
        # (inside, the shapes only say that it is: how deep is measured here)
        self.d = np.where(d <= 0, -distance_transform_edt(d <= 0, sampling=self.cell) + self.cell / 2, d)

    def __call__(self, p):
        return map_coordinates(self.d, ((p - self.lo) / self.cell).T, order=1, mode="nearest")


class Hand:
    """The right hand of the standing body, its joints and what moves them."""

    def __init__(self):
        b = H.standing()
        self.J = lambda f, j: b.joint[f"finger{f}-{j}.R____head"]
        J, wrist = self.J, b.joint["wrist.R____head"]
        cols = [H.HAND[0]] + [H.BONES + i for i in range(len(H.FINGERS))]
        w = b.w[:, cols]
        on = w.sum(1) > 0.97
        self.v, self.w = b.stand[on], w[on] / w[on].sum(1, keepdims=True)
        self.across = unit(J(5, 1) - J(2, 1))
        self.along = unit(J(3, 1) - wrist)
        self.back = np.cross(self.across, self.along)
        n = H.normals(b.stand, H.triangles(b.face))[on]
        self.bone = {(f, j): 1 + H.FINGERS.index((f, j)) for f, j in H.FINGERS}
        # The thumb's end bends about the widest way across it.
        end = self.v[self.w[:, self.bone[1, 3]] > 0.9]
        to = unit(end.mean(0) - J(1, 3))
        flat = (end - end.mean(0)) - np.outer((end - end.mean(0)) @ to, to)
        wide = np.linalg.eigh(flat.T @ flat)[1][:, 2]
        self.thumb = unit(wide - to * (wide @ to))
        if np.cross(self.thumb, to) @ (J(3, 1) - J(1, 3)) < 0:
            self.thumb = -self.thumb
        self.tip = {f: self.v[self.w[:, self.bone[f, 3]] > 0.9] for f in range(1, 6)}
        self.tip = {f: t[np.argsort((t - J(f, 3)) @ unit(t.mean(0) - J(f, 3)))[-8:]].mean(0) for f, t in self.tip.items()}
        palmar = n @ self.back < -0.3
        inner = n @ -np.cross(self.thumb, to) < -0.2
        inner = inner if inner.any() else palmar
        part = lambda f, j: self.w[:, self.bone[f, j]] > 0.6
        self.pads = {(f, j): part(f, j) & palmar for f in range(2, 6) for j in (1, 2, 3)}
        self.pads[1, 3] = part(1, 3) & (n @ np.cross(self.thumb, to) > 0.2)
        self.palm = (self.w[:, 0] > 0.9) & palmar
        # The hand's frame: from its wrist, along it and towards the little
        # finger. So it bends on the forearm at the wrist.
        z = unit(self.across - self.along * (self.across @ self.along))
        self.frame = np.eye(4)
        self.frame[:3] = np.stack([self.along, np.cross(z, self.along), z, wrist], 1)
        self.unbind = np.linalg.inv(self.frame)

    def fingers(self, bend):
        """Each finger bone's movement on the standing body. `bend`: four
        fingers' (three joints, spread), then the thumb's (its root's turn,
        a vector, and its two joints), in radians."""
        out, J = [], self.J
        root = bend[16:19]
        a = np.linalg.norm(root) + 1e-9
        m = H.turn_about(J(1, 1), root / a, a)
        out.append(m)
        for j, x in ((2, bend[19]), (3, bend[20])):
            m = m @ H.turn_about(J(1, j), self.thumb, x)
            out.append(m)
        for i, f in enumerate((2, 3, 4, 5)):
            b = bend[4 * i:4 * i + 4]
            back = np.cross(self.across, unit(J(f, 2) - J(f, 1)))
            m = H.turn_about(J(f, 1), back, b[3])
            for j in (1, 2, 3):
                m = m @ H.turn_about(J(f, j), self.across, -b[j - 1])
                out.append(m)
        return np.array(out)

    def place(self, m, fin):
        """The skin's points and each finger's joints and tip, with the hand
        moved by `m` and its fingers by `fin`."""
        all_ = np.concatenate([[np.eye(4)], fin])
        p = np.einsum("nk,nkj->nj", self.w, np.einsum("kij,nj->nki", all_[:, :3, :3], self.v) + all_[None, :, :3, 3])
        dot = lambda t, q: t[:3, :3] @ q + t[:3, 3]
        chain = {}
        for f in range(1, 6):
            k = 3 * (f - 1)
            pts = [self.J(f, 1), dot(fin[k], self.J(f, 2)), dot(fin[k + 1], self.J(f, 3)), dot(fin[k + 2], self.tip[f])]
            chain[f] = np.array(pts) @ m[:3, :3].T + m[:3, 3]
        return p @ m[:3, :3].T + m[:3, 3], chain


def soft(d, k=0.0025):
    """About the least of `d`, smoothly."""
    return -k * np.log(np.exp(-np.clip(d, -0.05, 0.08) / k).mean() + 1e-30)


T = np.linspace(0, 1, 5)[:, None]


def apart(a, b):
    """The least distance between two fingers' bones, joint by joint."""
    pa = np.concatenate([a[i] * (1 - T) + a[i + 1] * T for i in range(1, 3)])
    pb = np.concatenate([b[i] * (1 - T) + b[i + 1] * T for i in range(1, 3)])
    return soft(np.linalg.norm(pa[:, None] - pb[None], axis=2).ravel(), 0.0008)


def frames(name):
    """The hand's and the forearm's frame in a pose, in the bike's terms."""
    p = H.pose(name)
    out = np.linalg.inv(p["bike"][0]) @ p["frames"][[H.HAND[0], H.FOREARM[0]]]
    out[:, :3, :3] /= np.linalg.norm(out[:, :3, :3], axis=1, keepdims=True)
    return out


def solve(job):
    name, seed = job
    hand, bar = solve.hand, solve.bar
    now, arm = frames(name)
    rng = np.random.default_rng(seed)
    deg = np.radians
    prior = np.concatenate([np.ravel(deg(np.array(START[name], float))), [0, 0, 0], deg([20, 25])])
    sig = np.concatenate([np.tile(deg([15, 15, 12, 4]), 4), deg([22, 22, 22, 22, 22])])
    first = name == "rest"
    centre = now[:3, 3] + now[:3, 0] * HAND_REACH

    def moved(d):
        m = np.eye(4)
        m[:3, :3] = Rotation.from_rotvec(d[3:6]).as_matrix()
        m[:3, 3] = centre + d[:3] - m[:3, :3] @ centre
        return m

    def cost(x, full=False):
        frame = moved(x) @ now
        p, ch = hand.place(frame @ hand.unbind, hand.fingers(x[6:]))
        d = bar(p)
        on = {k: soft(d[v]) for k, v in hand.pads.items()}
        touch = [on[f, j] * w for f in range(2, 6) for j, w in ((1, 0.35), (2, 0.8), (3, 1.0))] + [on[1, 3], soft(d[hand.palm]) * 1.5]
        near = []
        for f in (2, 3, 4):
            want = RADIUS[f] + RADIUS[f + 1]
            for i, w in ((2, 1.0), (3, 1.0)):
                gap = np.linalg.norm(ch[f][i] - ch[f + 1][i]) - want
                near.append(gap / (0.0012 if gap < 0 else 0.004 if not first or f != 3 else 0.012) * w)
            near.append(min(apart(ch[f], ch[f + 1]) - want + 0.0015, 0) / 0.0010)
        for f in (2, 3, 4, 5):
            near.append(min(apart(ch[1], ch[f]) - RADIUS[1] - RADIUS[f] + 0.001, 0) / 0.0010)
        # The thumb comes round to the index finger, and lies along it.
        meet = np.linalg.norm(ch[1][3] - (ch[2][2] + ch[2][3]) / 2) - 0.022
        near.append(max(meet, 0) / 0.008)
        if name in ("low", "sprint"):
            # In the drops it lies on the inside of the bar with the
            # fingertips, not round the outside; and the hand is behind the bend.
            near += [max(ch[1][i][2] - INSIDE[i], 0) / 0.004 for i in (2, 3)]
            near.append(max(ch[2][1][0] - BEHIND[name], 0) / 0.006)
        b = x[6:22].reshape(4, 4)
        even = np.diff(b[:, :3], axis=0) / deg(14)
        like = (b[:, 2] - 0.55 * b[:, 1]) / deg(10)
        bend = np.degrees(np.arccos(np.clip(frame[:3, 0] @ arm[:3, 0], -1, 1)))
        hold = np.array([0.012, 0.012, 0.012] if first else [0.030, 0.030, 0.020])
        if full:
            return frame, ch, d, on, bend, near
        return np.concatenate([np.minimum(d + 0.0012, 0) / 0.0014, np.clip(touch, -0.01, 0.03) / 0.003, near, even.ravel() * 0.6, like,
                               (x[6:] - prior) / sig * 0.5, x[:3] / hold, x[3:6] / deg(16 if first else 35), [max(0, bend - 12) / 5]])

    x0 = np.concatenate([rng.normal(0, 0.008 if first else 0.016, 3), rng.normal(0, 0.15 if first else 0.3, 3), prior + rng.normal(0, 0.12, len(prior)) * sig / deg(15)])
    if seed == 0:
        x0 = np.concatenate([np.zeros(6), prior])
    # What a hand can do.
    low = np.concatenate([[-np.inf] * 6, np.tile(deg([5, 10, 5, -6]), 4), deg([-35, -35, -35, -5, -5])])
    high = np.concatenate([[np.inf] * 6, np.tile(deg([82, 105, 68, 6]), 4), deg([35, 35, 35, 55, 65])])
    s = least_squares(cost, np.clip(x0, low + 0.01, high - 0.01), bounds=(low, high), max_nfev=60, x_scale=np.concatenate([[0.01] * 3, [0.2] * 3, sig]))
    return s.cost, s.x, cost(s.x, True), centre


def start():
    solve.hand, solve.bar = Hand(), Bar()


def best(pool, name, n=10):
    return min(pool.map(solve, [(name, i) for i in range(n)]), key=lambda r: r[0])


def tell(name, r):
    c, x, (frame, ch, d, on, bend, near), _ = r
    print(f"{NAMES[name]}: cost {c:.1f}, deepest {d.min() * 1000:.1f} mm, wrist bent {bend:.0f}, off the bar (mm):",
          " ".join(f"{f}{'abc'[j - 1]} {v * 1000:.1f}" for (f, j), v in sorted(on.items())))
    print("   bends", np.round(np.degrees(x[6:22])).astype(int).reshape(4, 4).tolist(), "thumb", np.round(np.degrees(x[22:])).astype(int).tolist())


def main():
    with ProcessPoolExecutor(4, multiprocessing.get_context("spawn"), start) as pool:
        got = {n: best(pool, n) for n in HOLDS}
    write(got)


def write(got):
    hand = Hand()
    for n in HOLDS:
        tell(n, got[n])
    inv = np.linalg.inv
    # (at rest the fingers are as on the hoods, where the hand is modelled)
    shut = hand.fingers(got["rest"][1][6:])
    to = hand.unbind
    with open(os.path.join(HERE, "grips.json"), "w") as f:
        json.dump({"hand": to.round(6).tolist(), "bend": got["rest"][1][6:].round(5).tolist()}, f)
        f.write("\n")
    pivots = []
    for f in range(1, 6):
        for j in (1, 2, 3):
            q = hand.J(f, j)
            if j > 1:
                m = shut[3 * (f - 1) + j - 2]
                q = m[:3, :3] @ q + m[:3, 3]
            pivots.append(to[:3, :3] @ q + to[:3, 3])
    rows = []
    for n in HOLDS:
        x, frame = got[n][1], got[n][2][0]
        move = [to @ a @ inv(s) @ inv(to) for a, s in zip(hand.fingers(x[6:]), shut)]
        turns = [Rotation.from_matrix((inv(move[i - 1]) @ move[i] if i % 3 else move[i])[:3, :3]).as_rotvec() for i in range(15)]
        rows.append((NAMES[n], frame[:3, 3] + frame[:3, 0] * HAND_REACH - BAR_SHIFT, frame[:3, 0], frame[:3, 2], turns))
    v3 = lambda v: "[" + ", ".join(f"{x:.4f}" for x in np.asarray(v) + 0.0) + "]"
    out = ["//! How the rider's hands hold the bars. Made by `tools/figures/grips.py`",
           "//! (nothing here is edited by hand).", "", "use super::math::V3;", "use super::mesh::{on_bars, Grip};", "",
           "/// The finger joints of the right hand at rest, in its bone's frame: thumb to",
           "/// little finger, three each from the root.", "pub const PIVOTS: [V3; 15] = ["]
    out += [f"    {v3(p)}," for p in pivots] + ["];", ""]
    for name, at, reach, side, turns in rows:
        out += [f"pub const {name}: Grip = Grip {{", f"    at: on_bars({v3(at)}),", f"    reach: {v3(reach)},", f"    side: {v3(side)},", "    turns: ["]
        out += [f"        {v3(t)}," for t in turns] + ["    ],", "};", ""]
    with open(os.path.join(HERE, "..", "..", "src", "gfx", "hands.rs"), "w") as f:
        f.write("\n".join(out[:-1]) + "\n")


if __name__ == "__main__":
    sys.exit(main())
