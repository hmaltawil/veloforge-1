#!/usr/bin/env python3
"""The race bike: modelled here from scratch, our own design, and painted
onto one texture. Writes assets/figures/bike.* (see atlas.py).

    tools/figures/bike.py [--fast] [OUT_DIR]

A modern aero road bike: deep one-piece carbon frame with dropped stays and
a seat tube cut round the wheel, 60 mm rims, a one-piece bar, disc brakes
and an electronic twelve-speed. The hubs, bottom bracket, crank, saddle and
hoods are where the rider's pose (`src/gfx/mesh.rs`) expects them.
"""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import shapely.affinity as sa

from atlas import Surface, build, plain, srgb
from brushes import mix, noise, smooth, words
from shapes import (TAU, Part, Tube, ball, box, circle, drum, grid, join, lathe, move, plate, poly, rod, smax, smin,
                    solid, spline, strap, sweep, turn_z, union, unit)

FAST = "--fast" in sys.argv

# Where things are (see mesh.rs): the hubs, the bottom bracket, the crank's
# length and how far out the pedals are.
HUB_Y, REAR_X, FRONT_X = 0.34, -0.432, 0.57
BB = np.array([-0.02, 0.28])
CRANK, PEDAL_Z = 0.17, 0.1
RIGHT_Z = np.array([0, 0, 1.0])

# What each part turns with (see figure.rs).
STILL, FRONT, REAR, CRANKS, PEDAL_R, PEDAL_L = range(6)
# Which group of four colours a mask picks from, and the slots in them.
FRAME_SET, BOTTLE_SET = 0, 1
MAIN, ACCENT, FLAME, DECAL = range(4)
# How a part is lit.
PLAIN, LACQUER, LAMP, LENS = 0, 3, 4, 5

BLACK = srgb("17181a")
RUBBER = srgb("1b1b1d")
ALLOY = srgb("8e9299")
WHITE = np.array([0.86, 0.87, 0.89])
STEEL = srgb("a9acb2")


def steer(y):
    """The steering axis at height `y`: 73 degrees."""
    return np.array([FRONT_X - 0.047 - (y - HUB_Y) * 0.306, y])


SEAT_DIR = unit([-0.145, 0.495])


def seat_line(s, off=0.0):
    """`s` metres up the seat tube from the bottom bracket, `off` in front."""
    return BB + SEAT_DIR * s + np.array([SEAT_DIR[1], -SEAT_DIR[0]]) * off


DOWN0, DOWN1 = np.array([-0.004, 0.282]), np.array([0.393, 0.745])
DOWN_DIR = unit(DOWN1 - DOWN0)


def down_line(s, off=0.0):
    return DOWN0 + DOWN_DIR * s + np.array([-DOWN_DIR[1], DOWN_DIR[0]]) * off


def st(p, z, a, b):
    return (p[0], p[1], z, a, b)


# --- frame and fork ----------------------------------------------------------

def carbon(rough=0.42, base=BLACK):
    """Bare carbon: near black, its sheen a little uneven."""
    def paint(t):
        g = noise(t.p, 90, 2)
        return Surface(base * (0.85 + 0.3 * g)[:, None], rough + 0.1 * (g - 0.5))
    return paint


def frame():
    down = Tube([st(down_line(0.0), 0, 0.034, 0.033), st(down_line(0.12), 0, 0.037, 0.0245),
                 st(down_line(0.36), 0, 0.0375, 0.0215), st(down_line(0.606), 0, 0.034, 0.022)],
                lead=(0.73, -0.69, 0), tail=0.62, square=2.3)
    head = Tube([st(steer(0.690), 0, 0.0375, 0.0272), st(steer(0.735), 0, 0.0368, 0.0268), st(steer(0.79), 0, 0.0335, 0.0245),
                 st(steer(0.846), 0, 0.031, 0.0225)], tail=0.8, square=2.2, ends=0.002)
    top = Tube([st((0.352, 0.823), 0, 0.0215, 0.0195), st((0.18, 0.8065), 0, 0.0165, 0.0175),
                st((0.0, 0.7905), 0, 0.0150, 0.0155), st((-0.155, 0.7775), 0, 0.0158, 0.0150)],
               lead=(0, 1, 0), square=3.2)
    seat = Tube([st(seat_line(0.02), 0, 0.040, 0.029), st(seat_line(0.10), 0, 0.037, 0.0195),
                 st(seat_line(0.25), 0, 0.031, 0.0165), st(seat_line(0.38), 0, 0.0265, 0.0165),
                 st(seat_line(0.515), 0, 0.0265, 0.0165)], tail=0.8, square=2.3, ends=0.002)
    stay = Tube([(-0.150, 0.655, 0.004, 0.0165, 0.010), (-0.196, 0.606, 0.0235, 0.0135, 0.0080),
                 (-0.262, 0.532, 0.0375, 0.0118, 0.0068), (-0.340, 0.4445, 0.0535, 0.0112, 0.0062),
                 (REAR_X + 0.010, 0.353, 0.0655, 0.0125, 0.0062)], lead=(0.7, -0.7, 0), square=2.6)
    chain = Tube([(-0.040, 0.279, 0.0270, 0.0225, 0.0120), (-0.105, 0.2865, 0.0345, 0.0185, 0.0078),
                  (-0.215, 0.3035, 0.0455, 0.0150, 0.0072), (-0.330, 0.3225, 0.0575, 0.0132, 0.0066),
                  (REAR_X, 0.338, 0.0665, 0.0140, 0.0062)], lead=(0, 1, 0), square=2.8)
    shell = drum((BB[0], BB[1], 0), RIGHT_Z, 0.0265, 0.0385, 0.004)
    drop = drum((REAR_X, HUB_Y - 0.001, 0.0668), RIGHT_Z, 0.0165, 0.0055, 0.0025)
    hanger = drum((REAR_X - 0.004, HUB_Y - 0.018, 0.068), RIGHT_Z, 0.0105, 0.004, 0.002)

    def f(q):
        d = smin(down(q), head(q), 0.030)
        d = smin(d, top(q), 0.022)
        d = smin(d, smin(seat(q), shell(q), 0.02), 0.030)
        # A web in the corner of the top and seat tubes.
        st_ = smin(stay(q), drop(q), 0.012)
        ch = smin(chain(q), smin(drop(q), hanger(q), 0.006), 0.012)
        d = smin(d, st_, 0.016)
        d = smin(d, ch, 0.016)
        # The back wheel's room: a slot, close round the tyre.
        r = np.hypot(q[:, 0] - REAR_X, q[:, 1] - HUB_Y)
        slot = smax(r - 0.3485, np.abs(q[:, 2]) - 0.0205, 0.012)
        d = smax(d, -slot, 0.008)
        # The fork's crown turns under the head tube, a hair in front of
        # the down tube.
        behind = -(q[:, 0] - steer(0.72)[0] + (q[:, 1] - 0.72) * 0.306) * 0.956 - 0.0300
        d = smax(d, -smax(behind, below_head(q) - 0.0005, 0.0010), 0.0009)
        axle = np.hypot(q[:, 0] - REAR_X, q[:, 1] - HUB_Y) - 0.0062
        return smax(d, -axle, 0.001)

    def paint(t):
        x, y, z = t.p.T
        n = len(x)
        mask = np.zeros((n, 4))
        base = np.ones((n, 3))
        rough = np.full(n, 0.20)
        s_seat = (t.p[:, :2] - BB) @ SEAT_DIR
        off = (t.p[:, :2] - BB) @ np.array([SEAT_DIR[1], -SEAT_DIR[0]])
        e = 0.0004
        # The top tube's colour: over the head tube's top, and down in front
        # of the seat tube.
        ahead = (x - steer(0.8)[0]) + (y - 0.8) * 0.306
        cut = 0.7880 - 0.05 * ahead
        blue = smooth(-e, e, y - cut) * smooth(0.27, 0.271, x)
        on_top = smooth(-e, e, y - (0.7225 + (x + 0.1) * 0.02)) * (x < 0.271)
        behind = smooth(0.0125 - e, 0.0125 + e, off)
        blue = np.maximum(blue, on_top * np.where(x < -0.05, behind, 1))
        patch = smooth(-e, e, s_seat - 0.405) * (1 - behind) * (x < -0.05)
        patch *= 1 - blue
        mask[:, ACCENT] = blue
        # (white above, a haze of the slot's colour rising into it)
        haze = 1 - smooth(0.408, 0.500, s_seat)
        mask[:, FLAME] = patch * haze
        bare = patch * (1 - haze)
        # The name, up the down tube, and small on the stays.
        side = np.sign(z)
        rel = t.p[:, :2] - DOWN0
        u, v = rel @ DOWN_DIR, rel @ np.array([-DOWN_DIR[1], DOWN_DIR[0]])
        flat = np.abs(t.n[:, 2]) > 0.35
        # (reads from the front wheel back on the left, from the back forward on the right)
        ink = words("VELOFORGE", side * (u - 0.318), side * v + 0.002 * side, 0.0400, 1.10, 0.25, 9) * flat
        a, b = np.array([-0.196, 0.606]), np.array([REAR_X + 0.010, 0.353])
        sd = unit(a - b)
        su, sv = (t.p[:, :2] - (a + b) / 2) @ sd, (t.p[:, :2] - (a + b) / 2) @ np.array([-sd[1], sd[0]])
        ink = np.maximum(ink, words("VELOFORGE", side * su, side * sv, 0.0105, 1.25, 0.25, 7) * (np.abs(sv) < 0.02)
                         * (np.abs(su) < 0.08) * (x < -0.2) * (y > 0.37) * flat * (side * t.n[:, 2] > 0))
        # On the patch, up it: the model.
        ink2 = words("AERO", s_seat - 0.455, -(off - 0.0) * side, 0.013, 1.1, 0.0) * (np.abs(s_seat - 0.455) < 0.05) * patch * flat
        # Along the top of the top tube, read from the saddle.
        up = t.n[:, 1] > 0.8
        ink3 = words("VELOFORGE", z * 0 + (x - 0.215), -z, 0.0085, 1.25, 0.0) * up * (np.abs(x - 0.215) < 0.09) * (y > 0.79)
        mask[:, DECAL] = np.clip(ink, 0, 1)
        # (both in a deep shade of what they are on, whatever its colour)
        tone = np.maximum(ink2, ink3)
        rest = 1 - np.clip(ink, 0, 1)
        mask[:, ACCENT] *= rest
        mask[:, FLAME] *= rest
        mask[:, MAIN] = np.clip(rest - mask[:, ACCENT] - mask[:, FLAME] - bare * rest, 0, 1)
        base = mix(mix(base, WHITE, bare), np.ones(3) * 0.10, tone)
        return Surface(base, rough, 0.0, mask)

    return solid("frame", f, (REAR_X - 0.05, 0.22, 0), (0.45, 0.875, 0.08), 0.0022 if FAST else 0.0012,
                 11000, paint, symmetric=True, bone=STILL, slots=FRAME_SET, kind=LACQUER, density=1.0)


# Where the fork turns under the head tube, up the steering axis.
JOINT = 0.710


def below_head(q):
    """How far above the joint of the fork and the head tube a point is."""
    return (q[:, 1] - (q[:, 0] - steer(JOINT)[0]) * 0.306 - JOINT) * 0.956


def fork_crown():
    return Tube([st(steer(0.750), 0, 0.0368, 0.0268), st(steer(0.700), 0, 0.0366, 0.0271), st(steer(0.672), 0, 0.0325, 0.0262)],
                tail=0.8, square=2.2, ends=0.002)


def headset():
    """The dark seal in the joints round the crown, so that no daylight
    shows through them."""
    ring = Tube([st(steer(0.694), 0, 0.0352, 0.0205), st(steer(JOINT + 0.012), 0, 0.0352, 0.0235)], tail=0.86, square=2.2, ends=0.001)
    return solid("headset", ring, (0.35, 0.65, 0), (0.47, 0.75, 0.04), 0.0016, 240, plain([0.006] * 3, 0.8),
                 symmetric=True, bone=STILL, density=0.3)


def fork():
    blade = Tube([(0.418, 0.700, 0.0140, 0.0300, 0.0130), (0.448, 0.634, 0.0268, 0.0280, 0.0098),
                  (0.488, 0.538, 0.0400, 0.0255, 0.0084), (0.533, 0.430, 0.0505, 0.0215, 0.0076),
                  (0.566, 0.350, 0.0560, 0.0170, 0.0070)], lead=(0.92, 0.38, 0), tail=0.75, square=2.3)
    crown = fork_crown()
    drop = drum((FRONT_X, HUB_Y, 0.0565), RIGHT_Z, 0.0165, 0.0062, 0.003)

    def f(q):
        d = smin(smin(blade(q), drop(q), 0.014), crown(q), 0.022)
        r = np.hypot(q[:, 0] - FRONT_X, q[:, 1] - HUB_Y)
        d = smax(d, -smax(r - 0.3500, np.abs(q[:, 2]) - 0.0195, 0.014), 0.008)
        d = smax(d, below_head(q), 0.0011)
        return smax(d, 0.0062 - np.hypot(q[:, 0] - FRONT_X, q[:, 1] - HUB_Y), 0.001)

    def paint(t):
        x, y, z = t.p.T
        # (along the blade, from the crown)
        s = (t.p[:, :2] - np.array([0.418, 0.700])) @ unit(np.array([0.566, 0.350]) - np.array([0.418, 0.700]))
        w = smooth(-0.0004, 0.0004, s - 0.038)
        mask = np.zeros((len(x), 4))
        # White, a haze of the slot's colour coming up it from the hub.
        haze = smooth(0.07, 0.35, s) * w
        mask[:, FLAME], mask[:, MAIN] = haze, 1 - w
        return Surface(mix(np.ones((len(x), 3)), WHITE, w - haze), np.full(len(x), 0.20), 0.0, mask)

    return solid("fork", f, (0.36, 0.30, 0), (0.62, 0.77, 0.075), 0.002 if FAST else 0.0011, 4200, paint,
                 symmetric=True, bone=STILL, slots=FRAME_SET, kind=LACQUER)


def bolts(places, r=0.0055, depth=0.003):
    """Small button-head bolts: (point, the way it faces, size)."""
    out = []
    for c, d, k in places:
        pr = [(0.0022 * k, 0.0012), (0.0022 * k, 0.0030 * k), (0.0042 * k, 0.0030 * k), (0.0056 * k, 0.0014 * k), (0.0058 * k, -0.002)]
        p = lathe("bolt", pr, 10, plain(srgb("26272a"), 0.35, 0.8), bone=STILL, density=0.6)
        d = unit(d)
        a = unit(np.cross([0, 0, 1.0], d)) if abs(d[2]) < 0.9 else np.array([1.0, 0, 0])
        m = np.eye(4)
        m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = a, np.cross(d, a), d, c
        out.append(p.moved(m))
        hole = lathe("bolt", [(0.0001, 0.0012), (0.0022 * k, 0.0012)], 6, plain([0.004] * 3, 0.8), faces=-1, density=0.6)
        out.append(hole.moved(m))
    return out


# --- saddle and seat post -------------------------------------------------------

POST_TOP = np.array([-0.165, 0.775]) + SEAT_DIR * 0.1624


# How far up the post is out: the saddle just meets the seat of the shorts.
RAISED = SEAT_DIR * 0.021


def seatpost():
    a = seat_line(0.47)
    return sweep("seatpost", [(a[0], a[1], 0, 0.0215, 0.0135), (*seat_line(0.6), 0, 0.021, 0.0132), (*(POST_TOP + RAISED - SEAT_DIR * 0.004), 0, 0.0205, 0.0130)],
                 28, 5, carbon(0.38), lead=(1, 0, 0), tail=0.75, square=2.2, density=0.8)


def seat_collar():
    """The black wedge that closes the seat tube round the post."""
    c0, c1 = seat_line(0.512), seat_line(0.530)
    return sweep("collar", [st(c0, 0, 0.0275, 0.0172), st((c0 + c1) / 2, 0, 0.0272, 0.0170), st(c1, 0, 0.0238, 0.0150)], 28, 5,
                 plain(srgb("121315"), 0.5), lead=(1, 0, 0), tail=0.8, square=2.3, density=0.6)


def saddle():
    xs = np.array([-0.341, -0.330, -0.305, -0.270, -0.230, -0.190, -0.150, -0.112, -0.092, -0.086])
    wide = np.array([0.036, 0.058, 0.0705, 0.0695, 0.0560, 0.0375, 0.0255, 0.0205, 0.0160, 0.010])
    high = np.array([0.9835, 0.9840, 0.9825, 0.9790, 0.9765, 0.9762, 0.9765, 0.9752, 0.9700, 0.964])

    fine = np.linspace(xs[0], xs[-1], 200)
    from scipy.interpolate import PchipInterpolator
    W, H = PchipInterpolator(xs, wide)(fine), PchipInterpolator(xs, high)(fine)

    def f(q):
        x, y, z = q[:, 0], q[:, 1], np.abs(q[:, 2])
        w, h = np.interp(x, fine, W), np.interp(x, fine, H)
        t = np.clip(z / w, 0, 1.3)
        # Domed across, its sides curving down; a hollow along the middle.
        top = h - (0.0065 + 0.010 * smooth(-0.16, -0.30, x)) * t ** 2.2 - 0.013 * smooth(0.72, 1.12, t)
        gutter = smooth(-0.325, -0.290, x) * (1 - smooth(-0.135, -0.108, x))
        top -= 0.0062 * gutter * (1 - smooth(0.0045, 0.0125, z))
        under = h - 0.022 - 0.004 * smooth(-0.2, -0.3, x) + 0.008 * smooth(-0.14, -0.1, x)
        under = under - 0.004 * t
        d = smax((y - top) * 0.92, (under - y) * 0.95, 0.007)
        ends = np.maximum(xs[0] - x, x - xs[-1])
        d = smax(d, (z - w) * 0.85, 0.010)
        return smax(d, ends, 0.010)

    def paint(t):
        x, y, z = t.p.T
        g = noise(t.p, 900, 2)
        az = np.abs(z)
        w = np.interp(x, fine, W)
        # Panels: a finely ribbed grip either side of the smooth hollow.
        panel = smooth(0.35, 0.40, az / w) * (1 - smooth(0.80, 0.85, az / w)) * smooth(-0.322, -0.312, x) * (1 - smooth(-0.2, -0.185, x))
        ribs = 0.5 + 0.5 * np.sin((x * 0.8 + az * 0.6) * TAU / 0.0026)
        base = mix(srgb("18191b"), srgb("232427"), panel) * (0.85 + 0.3 * g)[:, None]
        mark = words("VELOFORGE", (x + 0.262) * -1, z * 0 + (az - 0.052), 0.0065, 1.2) * 0
        return Surface(base, 0.62 - 0.1 * panel, 0.0, None, 0.00012 * g + 0.00022 * ribs * panel)

    top = solid("saddle", f, (-0.35, 0.93, 0), (-0.075, 0.995, 0.08), 0.0015 if FAST else 0.0009, 3200, paint, symmetric=True, density=0.9)
    parts = [top]
    for side in (1, -1):
        parts.append(sweep("rail", [(-0.302, 0.963, side * 0.036, 0.0036, 0.0036), (-0.275, 0.950, side * 0.024, 0.0036, 0.0036),
                                    (-0.215, 0.9445, side * 0.022, 0.0036, 0.0036), (-0.165, 0.9465, side * 0.022, 0.0036, 0.0036),
                                    (-0.108, 0.963, side * 0.010, 0.0036, 0.0036)], 8, 14, plain(BLACK, 0.3), density=0.35, caps=(False, False)))
    c = POST_TOP
    clamp = [box((c[0], c[1] + 0.008, 0), (0.017, 0.0065, 0.0185), 0.003), box((c[0], c[1] + 0.0195, 0), (0.019, 0.0042, 0.028), 0.003),
             rod((c[0] - 0.012, c[1] - 0.006, 0), (c[0] - 0.012, c[1] + 0.022, 0), 0.0035)]
    parts.append(solid("clamp", lambda q: np.minimum.reduce([g(q) for g in clamp]), np.r_[c - 0.03, -0.034], np.r_[c + 0.03, 0.034],
                       0.0012, 420, plain(srgb("1a1b1d"), 0.4, 0.3), density=0.5))
    up = np.eye(4)
    up[:2, 3] = RAISED
    for p in parts:
        p.copies = [up]
    return parts


# --- bars -------------------------------------------------------------------------

# What the hands hold (the right side's; `grips.py` fits the hand to it):
# the tape's path, from the tops to the end of the drop; the lever and the
# shift paddle behind it; and the hood.
TAPE = [(0.4455, 0.9242, 0.098, 0.0120, 0.0215), (0.4482, 0.9238, 0.130, 0.0128, 0.0170), (0.4590, 0.9225, 0.176, 0.0137, 0.0140),
    (0.4830, 0.9210, 0.1945, 0.0137, 0.0137), (0.5170, 0.9185, 0.1990, 0.0137, 0.0137), (0.5430, 0.9100, 0.2010, 0.0137, 0.0137),
    (0.5575, 0.8900, 0.2025, 0.0136, 0.0136), (0.5600, 0.8640, 0.2045, 0.0136, 0.0136), (0.5520, 0.8330, 0.2070, 0.0136, 0.0136),
    (0.5290, 0.8080, 0.2090, 0.0136, 0.0136), (0.4970, 0.7980, 0.2100, 0.0136, 0.0136), (0.4620, 0.7965, 0.2100, 0.0136, 0.0136)]
LEVER = [(0.5955, 0.9240, 0.1992, 0.0075, 0.0070), (0.6045, 0.9020, 0.1995, 0.0100, 0.0062), (0.6085, 0.8740, 0.2005, 0.0110, 0.0050),
    (0.6045, 0.8450, 0.2025, 0.0098, 0.0045), (0.5955, 0.8200, 0.2045, 0.0080, 0.0042), (0.5890, 0.8080, 0.2055, 0.0048, 0.0036)]
PADDLE = [(0.5900, 0.9080, 0.2010, 0.0070, 0.0030), (0.5930, 0.8800, 0.2035, 0.0105, 0.0026), (0.5905, 0.8560, 0.2045, 0.0070, 0.0022)]


def hood_shape():
    """The hood the hand rests on: from the bar out to a tall horn in front."""
    body = Tube([(0.5180, 0.9135, 0.1990, 0.0150, 0.0142), (0.5420, 0.9235, 0.1992, 0.0175, 0.0152), (0.5680, 0.9320, 0.1992, 0.0185, 0.0150),
                 (0.5865, 0.9450, 0.1985, 0.0200, 0.0146), (0.5960, 0.9640, 0.1978, 0.0190, 0.0140), (0.6004, 0.9815, 0.1971, 0.0160, 0.0125),
                 (0.6014, 0.9875, 0.1969, 0.0105, 0.0085)],
                lead=(0, 1, 0), square=2.3, ends=0.008)
    chin = Tube([(0.562, 0.927, 0.1992, 0.013, 0.0110), (0.589, 0.923, 0.1992, 0.014, 0.0105), (0.600, 0.915, 0.1992, 0.009, 0.0085)], lead=(0, 1, 0), square=2.6)

    return lambda q: smin(body(q), chin(q), 0.012)


def flat_bar():
    """The bar between the stem and the tape."""
    return Tube([(0.4430, 0.9245, 0.0, 0.0245, 0.0098), (0.4435, 0.9245, 0.055, 0.0238, 0.0095), (0.4460, 0.9242, 0.100, 0.0205, 0.0105),
                (0.4490, 0.9238, 0.135, 0.0150, 0.0112)], lead=(1, 0, 0), square=2.2)


def cockpit():
    s0, s1 = steer(0.905), steer(0.946)
    clamp = Tube([st(steer(0.904), 0, 0.0245, 0.0200), st(steer(0.943), 0, 0.0235, 0.0195)], lead=(1, 0, 0), tail=0.95, square=2.8, ends=0.003)
    stem = Tube([(0.343, 0.9255, 0, 0.0165, 0.0190), (0.395, 0.9255, 0, 0.0145, 0.0165), (0.440, 0.9245, 0, 0.0115, 0.0180)], lead=(0, 1, 0), square=2.8)
    bar = flat_bar()

    def f(q):
        a = np.abs(q[:, 2])
        qq = np.column_stack([q[:, 0], q[:, 1], a])
        return smin(smin(clamp(qq), stem(qq), 0.012), bar(qq), 0.034)

    def paint(t):
        x, y, z = t.p.T
        g = noise(t.p, 90, 2)
        name = words("VELOFORGE", z, x - 0.4425, 0.0085, 1.25, 0.0) * (t.n[:, 1] > 0.7) * (x > 0.42)
        return Surface(mix(BLACK * (0.85 + 0.3 * g)[:, None], srgb("6f7278"), name), 0.40 + 0.08 * (g - 0.5) - 0.1 * name)

    parts = [solid("cockpit", f, (0.30, 0.895, 0), (0.475, 0.955, 0.14), 0.0016 if FAST else 0.0010, 3200, paint, symmetric=True, density=0.8)]
    parts.append(sweep("spacers", [st(steer(0.841), 0, 0.0322, 0.0234), st(steer(0.862), 0, 0.0268, 0.0208), st(steer(0.9045), 0, 0.0248, 0.0200)],
                       28, 6, lambda t: Surface(np.tile(srgb("131416"), (len(t.p), 1)), np.full(len(t.p), 0.45), 0.0, None,
                                                -0.0006 * (np.abs((t.p[:, 1] + (t.p[:, 0] - 0.35) * 0.306) - 0.8765) < 0.0006)),
                       lead=(1, 0, 0), tail=0.9, square=2.5, density=0.6))
    cap = lathe("cap", [(0.0001, 0.0045), (0.012, 0.0045), (0.0145, 0.003), (0.0150, -0.003)], 24, plain(srgb("0c0d0f"), 0.18), density=0.6)
    ax = unit(np.array([-0.306, 1.0, 0]))
    m = np.eye(4)
    m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = np.cross(RIGHT_Z, ax), RIGHT_Z, ax, [*steer(0.944), 0]
    parts.append(cap.moved(m))
    back = unit(np.array([-1, -0.3, 0]))
    parts += bolts([((*(steer(y) - np.array([0.0232, 0.0])), 0.0), back, 0.8) for y in (0.915, 0.932)])

    # The tape: wound round from the tops to the ends of the drops.
    def tape(t):
        s, a = t.l[:, 0], t.l[:, 1]
        turn = (s / 0.021 + a) % 1.0
        ridge = smooth(0.0, 0.10, turn) * (1 - 0.35 * turn)
        g = noise(t.p, 1500, 2)
        wrinkle = noise(t.p, 260, 2)
        edge = smooth(0.0, 0.05, turn) * (1 - smooth(0.95, 1.0, turn))
        base = srgb("1d1e20") * (0.75 + 0.35 * edge + 0.15 * g)[:, None]
        k = np.floor(s / 0.021 + a)
        mark = words("VF", (turn - 0.55) * 0.021 * 0 + (a - 0.0) * 0.08 - 0.012, (turn - 0.55) * 0.021, 0.0075, 1.3, 0.2) * (k % 2 == 0)
        return Surface(mix(base, srgb("060607"), mark), 0.66 - 0.35 * mark, 0.0, None, 0.0007 * ridge + 0.00010 * g + 0.00025 * wrinkle)

    t0 = sweep("tape", TAPE, 14, 44, tape, lead=(0, 1, 0), density=0.95, caps=(True, False))
    end = np.array(TAPE[-1][:3])
    plug = lathe("plug", [(0.0001, 0.0035), (0.0095, 0.0035), (0.0130, 0.0018), (0.0136, -0.001)], 14, plain(srgb("0b0b0c"), 0.25), density=0.6)
    m = np.eye(4)
    m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = [0, 0, 1], [0, 1, 0], [-1, 0, 0], end
    plug.moved(m)

    def hood_paint(t):
        x, y, z = t.p.T
        g = noise(t.p, 1200, 2)
        grip = smooth(0.545, 0.553, x) * (1 - smooth(0.945, 0.952, y)) * smooth(0.55, 0.75, np.abs(t.n[:, 2]))
        lines = 0.5 + 0.5 * np.cos((x * 0.55 + y * 0.83) * TAU / 0.0032)
        return Surface(srgb("1c1d1f") * (0.85 + 0.3 * g)[:, None], np.full(len(x), 0.68), 0.0, None, 0.00008 * g + 0.0003 * lines * grip)

    hood = solid("hood", hood_shape(), (0.50, 0.885, 0.175), (0.625, 1.0, 0.223), 0.0014 if FAST else 0.0008, 1700, hood_paint, density=0.9)
    lever = sweep("lever", LEVER,
                  14, 16, plain(srgb("0e0f11"), 0.26), lead=(1, 0, 0), square=2.5, density=0.7)
    paddle = sweep("paddle", PADDLE,
                   8, 7, plain(srgb("131417"), 0.4), lead=(1, 0, 0), square=3.0, density=0.5)
    both = np.diag([1.0, 1.0, -1.0, 1.0])
    for p in (t0, plug, hood, lever, paddle):
        p.copies = [np.eye(4), both]
        parts.append(p)

    # A computer out in front on its mount, and a light under it.
    def face(t):
        x, y, z = t.p.T
        up = t.n[:, 1] > 0.6
        inside = up * (1 - smooth(0.0205, 0.0210, np.abs(z))) * (1 - smooth(0.0275, 0.0280, np.abs(x - 0.5475)))
        base = mix(np.tile(srgb("101113"), (len(x), 1)), srgb("20262b"), inside)
        ink = 0 * x
        for text, uz, ux, h in (("37.2", 0.0, 0.565, 0.0085), ("251", -0.009, 0.549, 0.0060), ("91", 0.010, 0.549, 0.0060), ("142", -0.009, 0.535, 0.0060), ("1:24", 0.010, 0.535, 0.0060)):
            ink = np.maximum(ink, words(text, z - uz, x - ux, h) * inside)
        return Surface(mix(base, srgb("dfe7e8"), ink), np.where(inside > 0.5, 0.30, 0.45), 0.0)
    comp = box((0.5475, 0.9455, 0), (0.034, 0.0068, 0.0255), 0.0045)
    parts.append(solid("computer", comp, (0.505, 0.93, -0.034), (0.59, 0.96, 0.034), 0.0012, 420, face, density=2.6))
    parts.append(sweep("mount", [(0.4600, 0.9225, 0.010, 0.0030, 0.0055), (0.5000, 0.9230, 0.009, 0.0030, 0.0060), (0.5450, 0.9345, 0.0, 0.0032, 0.0110)], 8, 8,
                       plain(BLACK, 0.4), density=0.4))
    lamp = lathe("light", [(0.0115, -0.040), (0.0118, -0.004), (0.0112, 0.0)], 16, plain(srgb("141517"), 0.4), density=0.5)
    glass = lathe("glass", [(0.0001, -0.0012), (0.0085, -0.0012), (0.0112, 0.0)], 16, plain([0.95, 0.9, 0.78], 0.2), faces=-1, kind=LAMP, density=0.5)
    m = np.eye(4)
    m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = [0, 0, -1], [0, 1, 0], [1, 0, 0], [0.5700, 0.9240, 0]
    parts += [lamp.moved(m), glass.moved(m)]
    # And a red one on the seat post.
    c = seat_line(0.565) - np.array([0.0245, 0.0])
    ax = np.array([*SEAT_DIR, 0])
    axes = np.array([np.cross(ax, RIGHT_Z), ax, RIGHT_Z])
    case = box((*c, 0), (0.006, 0.021, 0.0095), 0.0035, axes)

    def red(t):
        r = (t.p - np.array([*c, 0])) @ axes.T
        on = (t.n @ axes[0] < -0.5) & (np.abs(r[:, 1]) < 0.0175)
        return Surface(np.where(on[:, None], [0.75, 0.02, 0.012], srgb("121315")), np.where(on, 0.2, 0.5))
    parts.append(solid("rear light", case, np.r_[c - 0.028, -0.014], np.r_[c + 0.028, 0.014], 0.0011, 260, red, kind=LAMP, density=0.6))
    return parts


# --- wheels -------------------------------------------------------------------------

RIM_IN, RIM_OUT = 0.2535, 0.3160


def wheel(bone, x):
    c = (x, HUB_Y, 0)
    half = turn_z(np.pi, (x, HUB_Y))
    r0, r1 = 0.3275, 0.0142
    a = np.linspace(-0.90 * np.pi, 0.90 * np.pi, 15)
    tyre_profile = np.stack([r0 + r1 * np.cos(a) * np.where(np.cos(a) > 0, 1.02, 1.0), r1 * np.sin(a)], 1)

    def tyre(t):
        th, s = t.l[:, 0], t.l[:, 1]
        r, z = t.l[:, 2], t.l[:, 3]
        around = np.arctan2(z, r - r0)        # 0 on the tread, +-pi/2 the walls
        w = np.abs(around)
        # Slanted grooves on the shoulders, none where it rolls straight.
        pitch = 0.030
        u = (th * r0 + 0.018 * w) / pitch % 1.0
        groove = (np.abs(u - 0.5) < 0.045) * smooth(0.45, 0.55, w) * (1 - smooth(1.15, 1.25, w))
        g = noise(t.p, 700, 2)
        casing = smooth(1.25, 1.35, w)
        base = mix(srgb("202123"), srgb("161617"), casing) * (0.85 + 0.3 * g)[:, None]
        sgn = np.sign(z)
        uu = ((th - 0.9) * r0) * sgn
        ink = words("VELOFORGE  28-622", uu, (w - 1.95) * -r1 * 1.0, 0.0048, 1.15) * (w > 1.5) * 0.75
        return Surface(mix(base, srgb("b9bcc0"), ink), 0.82 - 0.12 * casing, 0.0, None, -0.0006 * groove + 0.00006 * g)

    def rim(t):
        th, r, z = t.l[:, 0], t.l[:, 2], t.l[:, 3]
        g = noise(t.p, 110, 2)
        cloud = noise(t.p, 45, 2, 3)
        base = srgb("26272a") * (0.8 + 0.4 * g)[:, None]
        rough = 0.46 + 0.10 * (cloud - 0.5)
        side = np.sign(z)
        rm = (RIM_IN + RIM_OUT) / 2 + 0.003
        # Gloss black letters on the matt carbon, tall round the rim.
        ink = words("VELOFORGE", (th - np.pi * 0.5) * rm * side, r - rm, 0.0310, 1.35, 0.20, 9) * (np.abs(z) > 0.004)
        small = words("AERO 60", (th - np.pi * 0.87) * rm * side, r - rm, 0.0075, 1.3) * (np.abs(z) > 0.004)
        edge = smooth(0.3118, 0.3124, r)
        base = mix(mix(base, srgb("040405"), ink), srgb("a7aab0"), small)
        base = mix(base, srgb("0c0c0e"), edge)
        return Surface(base, mix(mix(rough, 0.13, ink), 0.6, edge))

    prof = [(0.3165, -0.0100), (0.3128, -0.0136), (0.3040, -0.0146), (0.2900, -0.0148), (0.2760, -0.0134), (0.2640, -0.0098), (0.2565, -0.0052), (RIM_IN, 0.0)]
    prof = prof + [(r, -z) for r, z in prof[-2::-1]]
    segs = 34
    parts = [lathe("tyre", tyre_profile, segs, tyre, c, 0, np.pi, crease=3, density=0.85),
             lathe("rim", prof, segs, rim, c, 0, np.pi, crease=3, faces=-1, density=1.05)]
    for p in parts:
        p.copies = [np.eye(4), half]
    # The hub: a slim barrel between two flanges, and its axle's ends.
    rear = bone == REAR
    out = 0.0605 if rear else 0.0500
    fl, fr = (-0.034, 0.0185) if rear else (-0.031, 0.036)
    hub = [(0.006, -out), (0.0110, -out), (0.0125, fl - 0.010), (0.0145, fl - 0.004), (0.0215, fl - 0.002), (0.0215, fl + 0.002), (0.0140, fl + 0.006), (0.0118, 0),
           (0.0140, fr - 0.006), (0.0225, fr - 0.002), (0.0225, fr + 0.002), (0.0150, fr + 0.004), (0.0110, out), (0.006, out)]
    parts.append(lathe("hub", hub, 24, plain(srgb("141518"), 0.32, 0.4), c, density=0.45, crease=0.9))
    # Bladed spokes, crossing in pairs either side of the hub.
    n = 24 if rear else 20
    for k in range(2):
        z = fr if k == 0 else fl
        for s in (1, -1):
            ang = (0.5 * s + (0 if k == 0 else 1.0)) * TAU / n
            a0 = ang - 1.15 * s
            p0 = [x + np.sin(a0) * 0.0205, HUB_Y + np.cos(a0) * 0.0205, z + 0.0006 * s]
            p1 = [x + np.sin(ang) * 0.2560, HUB_Y + np.cos(ang) * 0.2560, 0.0025 * np.sign(z)]
            lead = [np.cos(ang), -np.sin(ang), 0]
            sp = sweep("spoke", [(*p0, 0.0013, 0.0009), (*p1, 0.0013, 0.0009)], 4, 2, plain(srgb("16171a"), 0.35, 0.3), lead=lead, square=2.0, caps=(False, False), density=0.12)
            sp.copies = [turn_z(i * 2 * TAU / n, (x, HUB_Y)) for i in range(n // 2)]
            sp.occlude = False
            parts.append(sp)
    # The valve.
    v = sweep("valve", [(x, HUB_Y + 0.2560, 0, 0.0030, 0.0030), (x, HUB_Y + 0.2300, 0, 0.0029, 0.0029), (x, HUB_Y + 0.2290, 0, 0.0021, 0.0021), (x, HUB_Y + 0.2130, 0, 0.0021, 0.0021)], 8, 8,
              plain(srgb("202124"), 0.35, 0.6), lead=(1, 0, 0), density=0.35)
    v.moved(turn_z(TAU / n / 2 * 0, (x, HUB_Y)))
    parts.append(v)
    parts += rotor(x, -0.0505 if rear else -0.0445)
    if rear:
        parts += cassette()
    for p in parts:
        p.bone = bone
    return parts


def rotor(x, z):
    c = np.array([x, HUB_Y])
    ring = circle(c, 0.080, 80).difference(circle(c, 0.0645, 64))
    slots = []
    for k in range(18):
        a = k * TAU / 18
        d, t = np.array([np.sin(a), np.cos(a)]), np.array([np.cos(a), -np.sin(a)])
        slots.append(strap([c + d * 0.0685 - t * 0.0035, c + d * 0.0760 + t * 0.0035], 0.0036, 2))
        slots.append(circle(c + (d * np.cos(0.17) + t * np.sin(0.17)) * 0.0800, 0.0042, 8))
    ring = ring.difference(union(*slots))
    arms = [strap([c + np.array([np.sin(a), np.cos(a)]) * 0.020, c + np.array([np.sin(a + 0.35), np.cos(a + 0.35)]) * 0.0665], 0.0085, 3) for a in np.arange(5) * TAU / 5]
    carrier = union(*arms, circle(c, 0.0215, 24), circle(c, 0.0672, 60).difference(circle(c, 0.0622, 60))).difference(circle(c, 0.0100, 16))

    def steel(t):
        g = noise(t.p * [1, 1, 0] + 3, 400, 2)
        r = np.hypot(*(t.p[:, :2] - c).T)
        brushed = noise(np.stack([r, r * 0, r * 0], 1), 4000)
        return Surface(STEEL * (0.8 + 0.25 * brushed + 0.1 * g)[:, None], 0.30 + 0.1 * g, 1.0)
    return [plate("rotor", ring, z - 0.0009, z + 0.0009, steel, tol=1e-4, density=0.55),
            plate("carrier", carrier, z - 0.0016, z + 0.0014, plain(srgb("121316"), 0.4, 0.4), tol=2e-4, density=0.45)]


PITCH = 0.0127
COGS = [30, 27, 24, 21, 19, 17, 16, 15, 14, 13, 12, 11]
COG_Z0, COG_STEP = 0.0230, 0.0029
IN_USE = COGS.index(17)


def pitch_radius(teeth):
    return PITCH / (2 * np.sin(np.pi / teeth))


def sprocket(c, teeth, inner, turn=0.0, tooth=0.0042, fine=True):
    """A toothed ring: rounded pockets for the chain's rollers between
    short, blunt teeth."""
    r = pitch_radius(teeth)
    pts = []
    shape = [(0.0, -0.0040), (0.16, -0.0033), (0.27, -0.0008), (0.38, tooth * 0.75), (0.45, tooth), (0.55, tooth), (0.62, tooth * 0.75), (0.73, -0.0008), (0.84, -0.0033)]
    if not fine:
        shape = [(0.0, -0.0036), (0.22, -0.0025), (0.42, tooth * 0.95), (0.58, tooth * 0.95), (0.78, -0.0025)]
    for k in range(teeth):
        for f, d in shape:
            a = (k + f) / teeth * TAU + turn
            pts.append([c[0] + np.sin(a) * (r + d), c[1] + np.cos(a) * (r + d)])
    g = poly(pts)
    return g.difference(circle(c, inner, max(24, teeth))) if inner else g


def cassette():
    c = np.array([REAR_X, HUB_Y])
    parts = []

    def metal(t):
        r = np.hypot(*(t.p[:, :2] - c).T)
        g = noise(t.p, 300, 2)
        return Surface(ALLOY * (0.75 + 0.35 * g)[:, None], 0.33 + 0.12 * g, 1.0)
    for i, n in enumerate(COGS):
        z = COG_Z0 + i * COG_STEP
        r = pitch_radius(n)
        inner = pitch_radius(COGS[i + 1]) - 0.0075 if i + 1 < len(COGS) else 0.012
        parts.append(plate("cog", sprocket(c, n, max(inner, 0.011), 0.3 * i, 0.0036, fine=False), z - 0.0008, z + 0.0008, metal, back=i == 0, tol=1e-5, density=0.42))
    end = COG_Z0 + 11 * COG_STEP
    parts.append(lathe("lockring", [(0.0085, end + 0.0030), (0.0150, end + 0.0030), (0.0165, end + 0.0018), (0.0165, end)], 20, plain(srgb("2a2b2f"), 0.35, 0.8), (REAR_X, HUB_Y, 0), density=0.4))
    return parts


# --- drivetrain -----------------------------------------------------------------------

BIG, SMALL = 50, 34
BIG_Z, SMALL_Z = 0.0480, 0.0412
PULLEY_UP, PULLEY_LOW = np.array([REAR_X + 0.012, 0.2435]), np.array([REAR_X + 0.050, 0.1660])


def crankset():
    """The chainrings, spider and both arms, the right one straight up."""
    c = BB
    parts = []

    def black(rough):
        def paint(t):
            g = noise(t.p, 250, 2)
            r = np.hypot(*(t.p[:, :2] - c).T)
            return Surface(srgb("141518") * (0.85 + 0.3 * g)[:, None], rough + 0.08 * (g - 0.5), 0.35)
        return paint

    def teeth(n):
        edge = pitch_radius(n)

        def paint(t):
            g = noise(t.p, 250, 2)
            r = np.hypot(*(t.p[:, :2] - c).T)
            worn = smooth(edge - 0.006, edge - 0.002, r) * (np.abs(t.n[:, 2]) < 0.7)
            return Surface(mix(srgb("15161a") * (0.85 + 0.3 * g)[:, None], srgb("77797f"), worn), 0.36 + 0.08 * (g - 0.5), 0.3 + 0.6 * worn)
        return paint
    arms = [np.pi / 4 + k * np.pi / 2 for k in range(4)]
    big = union(sprocket(c, BIG, 0.0790), *[circle(c + np.array([np.sin(a), np.cos(a)]) * 0.0765, 0.0078, 20) for a in arms])
    small = union(sprocket(c, SMALL, 0.0520, 0.05), *[circle(c + np.array([np.sin(a), np.cos(a)]) * 0.0560, 0.0070, 16) for a in arms])
    parts.append(plate("big ring", big, BIG_Z - 0.0011, BIG_Z + 0.0011, teeth(BIG), bevel=0.0004, density=0.75))
    parts.append(plate("small ring", small, SMALL_Z - 0.0010, SMALL_Z + 0.0010, teeth(SMALL), density=0.6))

    zc = BIG_Z + 0.0045
    arm_z = 0.0665

    def f(q):
        x, y, z = q[:, 0] - c[0], q[:, 1] - c[1], q[:, 2]
        r = np.hypot(x, y)
        d = np.maximum(r - 0.026, np.abs(z - zc - 0.002) - 0.0048)
        d = smax(r - 0.026, np.abs(z - zc - 0.002) - 0.0048, 0.003)
        for a in arms:
            u = x * np.sin(a) + y * np.cos(a)
            v = np.abs(x * np.cos(a) - y * np.sin(a))
            w = 0.0165 - 0.0070 * smooth(0.02, 0.075, u)
            thick = 0.0046 - 0.0014 * smooth(0.03, 0.08, u)
            arm = smax(smax(v - w, np.abs(z - zc) - thick, 0.003), np.maximum(-u, u - 0.0830), 0.004)
            d = smin(d, arm, 0.018)
        # The arm itself: broad at the axle, hollowed along its face.
        k = np.clip(y / CRANK, -0.3, 1.3)
        w = 0.0190 - 0.0060 * smooth(0.0, 0.55, k) + 0.0010 * smooth(0.8, 1, k)
        line = arm_z - 0.0045 * (1 - smooth(0.0, 0.7, k))
        bar = smax(np.abs(x) - w, np.abs(z - line) - 0.0072 + 0.0008 * smooth(0.6, 1, k), 0.007)
        bar = smax(bar, np.hypot(x, np.maximum(y - CRANK, 0)) - w, 0.002)
        bar = smax(bar, np.hypot(x, np.minimum(y, 0)) - 0.0190, 0.002)
        return smin(d, bar, 0.010)

    def paint(t):
        g = noise(t.p, 250, 2)
        x, y, z = t.p.T
        name = words("VELOFORGE", (y - c[1] - 0.092), -(x - c[0]), 0.0088, 1.2) * (t.n[:, 2] > 0.7)
        return Surface(mix(srgb("131417") * (0.85 + 0.3 * g)[:, None], srgb("5c5f66"), name), 0.38 + 0.08 * (g - 0.5), 0.25)
    parts.append(solid("right crank", f, (c[0] - 0.09, c[1] - 0.09, 0.040), (c[0] + 0.09, c[1] + 0.20, 0.080), 0.0016 if FAST else 0.0011, 2600, paint, density=0.8))

    def fl(q):
        x, y, z = q[:, 0] - c[0], -(q[:, 1] - c[1]), -q[:, 2]
        k = np.clip(y / CRANK, -0.3, 1.3)
        w = 0.0190 - 0.0060 * smooth(0.0, 0.55, k) + 0.0010 * smooth(0.8, 1, k)
        line = arm_z - 0.0065 * (1 - smooth(0.0, 0.8, k))
        bar = smax(np.abs(x) - w, np.abs(z - line) - 0.0075, 0.007)
        bar = smax(bar, np.hypot(x, np.maximum(y - CRANK, 0)) - w, 0.002)
        return smax(bar, np.hypot(x, np.minimum(y, 0)) - 0.0190, 0.002)

    def paint_l(t):
        s = paint(Texels_flip(t))
        return s
    parts.append(solid("left crank", fl, (c[0] - 0.03, c[1] - 0.20, -0.080), (c[0] + 0.03, c[1] + 0.03, -0.048), 0.0016 if FAST else 0.0011, 900, paint_l, density=0.8))
    parts.append(lathe("axle", [(0.0140, 0.047), (0.0140, -0.055)], 16, plain(srgb("1b1c1f"), 0.4, 0.6), (c[0], c[1], 0), density=0.25))
    parts += [p for p in bolts([((c[0], c[1], arm_z + 0.0024), RIGHT_Z, 1.9), ((c[0], c[1], -arm_z - 0.0008), -RIGHT_Z, 1.6)])]
    parts += bolts([((c[0] + np.sin(a) * 0.0765, c[1] + np.cos(a) * 0.0765, zc + 0.0026), RIGHT_Z, 0.85) for a in arms])
    for side, y in ((1, c[1] + CRANK), (-1, c[1] - CRANK)):
        parts.append(sweep("pedal axle", [(c[0], y, side * 0.066, 0.0062, 0.0062), (c[0], y, side * 0.082, 0.0060, 0.0060), (c[0], y, side * 0.120, 0.0042, 0.0042)], 10, 3,
                           plain(STEEL, 0.25, 1.0), lead=(0, 1, 0), density=0.35))
    for p in parts:
        p.bone = CRANKS
    return parts


def Texels_flip(t):
    """The left arm painted like the right: turned half round."""
    from atlas import Texels
    p = np.stack([t.p[:, 0], 2 * BB[1] - t.p[:, 1], -t.p[:, 2]], 1)
    return Texels(p, np.stack([t.n[:, 0], -t.n[:, 1], -t.n[:, 2]], 1), t.l)


def pedals():
    """A road pedal, its axle at the origin (`x` towards the toe)."""
    def f(q):
        x, y, z = q.T
        w = 0.0300 - 0.010 * smooth(0.012, 0.052, x) - 0.006 * smooth(0.0, -0.040, x)
        d = smax(np.abs(z) - w, np.abs(y + 0.003) - 0.0075 + 0.0035 * smooth(0.02, 0.05, np.abs(x)), 0.004)
        d = smax(d, np.maximum(x - 0.050, -0.040 - x), 0.006)
        # Open in the middle behind the axle, as they are.
        hole = smax(np.abs(z) - 0.0125, np.abs(x + 0.022) - 0.0085, 0.003)
        d = smax(d, -hole, 0.002)
        return smin(d, np.hypot(x, y + 0.002) + np.maximum(np.abs(z) - 0.031, 0) - 0.0092, 0.006)

    def paint(t):
        x, y, z = t.p.T
        g = noise(t.p, 300, 2)
        plate_ = (t.n[:, 1] > 0.8) * (np.abs(z) < 0.022) * (np.abs(x - 0.004) < 0.013)
        return Surface(mix(srgb("151619") * (0.85 + 0.3 * g)[:, None], STEEL, plate_), 0.42 - 0.1 * plate_, plate_ * 1.0)
    p = solid("pedal", f, (-0.055, -0.022, -0.045), (0.065, 0.018, 0.045), 0.0016 if FAST else 0.0011, 900, paint, density=0.55)
    p.copies = [np.eye(4), np.diag([1.0, 1.0, -1.0, 1.0])]
    p.copy_bones = [PEDAL_R, PEDAL_L]
    return [p]


def belt():
    """The chain's way round: over the big ring, under it to the lower
    pulley, up over the front of the upper one, round the back of the cog.
    Its points a link apart, the way it runs, and how far out it is."""
    cog_z = COG_Z0 + IN_USE * COG_STEP
    pr = 0.0222
    # Centre, radius (negative where the chain bends the other way), depth.
    wheels = [(BB, pitch_radius(BIG), BIG_Z), (PULLEY_LOW, pr, cog_z), (PULLEY_UP, -pr, cog_z), (np.array([REAR_X, HUB_Y]), pitch_radius(COGS[IN_USE]), cog_z)]
    n = len(wheels)
    touch = []
    for i in range(n):
        (c1, r1, _), (c2, r2, _) = wheels[i], wheels[(i + 1) % n]
        d = c2 - c1
        D = np.linalg.norm(d)
        e = d / D
        k = (r1 - r2) / D
        # (clockwise from the right: the chain is on the left of its travel's middle)
        nn = e * k + np.array([-e[1], e[0]]) * np.sqrt(1 - k * k)
        touch.append((c1 + nn * r1, c2 + nn * r2))
    pts = []
    for i in range(n):
        c, r, z = wheels[i]
        a, b = touch[i - 1][1], touch[i][0]
        t0, t1 = np.arctan2(*(a - c)[::-1]), np.arctan2(*(b - c)[::-1])
        if r > 0:
            while t1 > t0:
                t1 -= TAU
        else:
            while t1 < t0:
                t1 += TAU
        for t in np.linspace(t0, t1, 60):
            pts.append([c[0] + abs(r) * np.cos(t), c[1] + abs(r) * np.sin(t), z])
        q = touch[i][1]
        for f in np.linspace(0, 1, 40)[1:-1]:
            pts.append([*(b + (q - b) * f), z + (wheels[(i + 1) % n][2] - z) * f])
    pts = np.array(pts + pts[:1])
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    links = int(round(s[-1] / PITCH / 2)) * 2
    at = np.linspace(0, s[-1], links + 1)
    q = np.stack([np.interp(at, s, pts[:, k]) for k in range(3)], 1)
    print(f"chain: {links} links, pitch {s[-1] / links * 1000:.2f} mm")
    return q


def chain():
    q = belt()
    h = PITCH / 2
    eight = []
    for a in np.linspace(-0.5 * np.pi, 0.5 * np.pi, 5):
        eight.append((h + 0.0042 * np.cos(a), 0.0042 * np.sin(a)))
    eight.append((0, 0.0031))
    eight += [(-x, -y) for x, y in eight[:5]]
    eight.append((0, -0.0031))
    g = poly(eight)

    def gold(tone):
        def paint(t):
            x, y = np.abs(t.p[:, 0]), t.p[:, 1]
            pin = np.hypot(x - h, y)
            r = 1 - smooth(0.0016, 0.0019, pin)
            ring = smooth(0.0019, 0.0021, pin) * (1 - smooth(0.0021, 0.0026, pin))
            base = mix(np.tile(tone, (len(x), 1)), srgb("9b9da1"), r) * (1 - 0.6 * ring)[:, None]
            return Surface(base, 0.33 + 0.1 * ring, 1.0)
        return paint
    outer = join("outer link", [plate("o", g, z0, z1, gold(srgb("b3a978")), back=b, crease=0.9) for z0, z1, b in ((0.0021, 0.0031, False), (-0.0031, -0.0021, True))], gold(srgb("b3a978")), density=0.9)
    inner = join("inner link", [plate("o", g, z0, z1, gold(srgb("9a9068")), back=b, crease=0.9) for z0, z1, b in ((0.0010, 0.0020, False), (-0.0020, -0.0010, True))], gold(srgb("9a9068")), density=0.9)
    for k, p in enumerate((outer, inner)):
        ms = []
        for i in range(k, len(q) - 1, 2):
            a, b = q[i], q[i + 1]
            d = unit(b - a)
            m = np.eye(4)
            up = unit(np.cross(RIGHT_Z, d))
            m[:3, 0], m[:3, 1], m[:3, 2], m[:3, 3] = d, up, np.cross(d, up), (a + b) / 2
            ms.append(m)
        p.copies = ms
        p.occlude = False
    return [outer, inner]


def derailleurs():
    cog_z = COG_Z0 + IN_USE * COG_STEP
    parts = []
    dark = plain(srgb("141518"), 0.36, 0.25)
    up, low = PULLEY_UP, PULLEY_LOW
    # The body: a knuckle under the hanger, the parallelogram, the cage's pivot.
    hang = np.array([REAR_X - 0.006, HUB_Y - 0.019])
    k1 = hang + [-0.012, -0.034]
    body = [drum((*hang, 0.0735), RIGHT_Z, 0.0095, 0.006, 0.002), Tube([(*hang, 0.0750, 0.008, 0.005), (*k1, 0.0755, 0.010, 0.0075)], lead=(1, 0, 0), square=3),
            Tube([(*k1, 0.0740, 0.0125, 0.0100), (*(up + [-0.010, 0.012]), 0.0640, 0.0125, 0.0100), (*(up + [0.002, 0.002]), 0.0560, 0.0120, 0.0080)], lead=(0.4, 0.9, 0), square=3.4),
            drum((*up, cog_z + 0.0145), RIGHT_Z, 0.0115, 0.0065, 0.002), box((k1[0] - 0.004, k1[1] + 0.001, 0.0775), (0.014, 0.0105, 0.0075), 0.003)]

    def f(q):
        d = body[0](q)
        for g in body[1:]:
            d = smin(d, g(q), 0.004)
        return d
    parts.append(solid("rear derailleur", f, (REAR_X - 0.055, 0.215, 0.036), (REAR_X + 0.04, 0.34, 0.094), 0.0016 if FAST else 0.0011, 1500,
                       lambda t: Surface(srgb("151619") * (0.85 + 0.3 * noise(t.p, 300, 2))[:, None], 0.38, 0.2), density=0.7))
    mid = (up + low) / 2 + np.array([0.004, -0.003])
    side = union(strap([up, mid, low], 0.017, 5), circle(up, 0.0125, 20), circle(low, 0.0135, 20)).difference(union(circle(mid + [0.0, 0.006], 0.0032, 10), circle(mid - [-0.006, 0.010], 0.0030, 10)))
    for z in (cog_z + 0.0068, cog_z - 0.0082):
        parts.append(plate("cage", side, z, z + 0.0014, dark, tol=1.5e-4, density=0.5))
    for p in (up, low):
        parts.append(plate("pulley", sprocket(p, 11, 0.0048, 0.1, 0.0036, fine=False), cog_z - 0.0011, cog_z + 0.0011, plain(srgb("1d1e21"), 0.5), density=0.35))
        parts += bolts([((*p, cog_z + 0.0078), RIGHT_Z, 0.75)])
    # The front one: its cage curved round over the big ring, and its motor.
    c = BB
    r = pitch_radius(BIG)
    arc = lambda rr, a0, a1, n: [(c[0] + np.sin(a) * rr, c[1] + np.cos(a) * rr) for a in np.linspace(a0, a1, n)]
    cage = poly(arc(r + 0.0035, -0.78, -0.18, 10) + arc(r + 0.0165, -0.18, -0.55, 9))
    for z in (BIG_Z + 0.0060, SMALL_Z - 0.0075):
        parts.append(plate("front cage", cage, z, z + 0.0012, dark, tol=1.5e-4, density=0.45))
    m = np.array([-0.058, 0.4100])
    fd = [box((m[0] + 0.004, m[1] + 0.008, 0.0300), (0.0135, 0.0125, 0.0120), 0.0035), box((m[0] + 0.005, m[1] - 0.004, 0.0440), (0.0075, 0.0095, 0.0100), 0.003)]
    parts.append(solid("front derailleur", lambda q: smin(fd[0](q), fd[1](q), 0.005), (-0.085, 0.385, 0.010), (-0.025, 0.438, 0.060), 0.0013, 420,
                       plain(srgb("141518"), 0.38, 0.2), density=0.6))
    # Disc brake calipers, and the hoses into the frame.
    for hub, ang, z, hose in (((FRONT_X, HUB_Y), -0.92, -0.0480, [(0.512, 0.424, -0.050), (0.506, 0.450, -0.049), (0.500, 0.480, -0.045), (0.494, 0.520, -0.040)]),
                              ((REAR_X, HUB_Y), 1.02, -0.0520, [(REAR_X + 0.092, 0.385, -0.056), (REAR_X + 0.118, 0.372, -0.058), (REAR_X + 0.138, 0.345, -0.055), (REAR_X + 0.155, 0.318, -0.051)])):
        d = np.array([np.sin(ang), np.cos(ang)])
        t = np.array([d[1], -d[0]])
        c = np.array(hub) + d * 0.0760
        ax = np.array([[*t, 0], [*d, 0], [0, 0, 1.0]])
        shapes = [box((*c, z), (0.0290, 0.0150, 0.0150), 0.005, ax), box((*(c + d * 0.010), z - 0.002), (0.0200, 0.0110, 0.0115), 0.004, ax), drum((*(c + t * 0.006), z - 0.014), RIGHT_Z, 0.0105, 0.004, 0.002)]
        slot = box((*(c - d * 0.012), z), (0.040, 0.016, 0.0022), 0.0005, ax)
        parts.append(solid("caliper", lambda q, s=shapes, sl=slot: smax(smin(smin(s[0](q), s[1](q), 0.005), s[2](q), 0.004), -sl(q), 0.001), np.r_[c - 0.045, z - 0.024], np.r_[c + 0.045, z + 0.020],
                           0.0014, 620, plain(srgb("16171a"), 0.42, 0.2), density=0.6))
        parts.append(sweep("hose", [(*p, 0.0024, 0.0024) for p in hose], 6, 10, plain(srgb("0e0e10"), 0.5), density=0.25, caps=(False, False)))
    parts += bolts([((FRONT_X, HUB_Y, 0.0628), RIGHT_Z, 1.25), ((REAR_X, HUB_Y, 0.0726), RIGHT_Z, 1.25), ((FRONT_X, HUB_Y, -0.0628), -RIGHT_Z, 1.1), ((REAR_X, HUB_Y, -0.0726), -RIGHT_Z, 1.1)])
    parts.append(lathe("bearing cups", [(0.0155, 0.0410), (0.0235, 0.0410), (0.0245, 0.0400), (0.0245, 0.0370)], 20, plain(srgb("1a1b1e"), 0.35, 0.6), (BB[0], BB[1], 0), density=0.35))
    parts[-1].copies = [np.eye(4), np.diag([1.0, 1.0, -1.0, 1.0])]
    return parts


# --- bottles ----------------------------------------------------------------------------

def bottles():
    prof = [(0.0001, 0.0), (0.0295, 0.0), (0.0350, 0.0035), (0.0365, 0.012), (0.0365, 0.096), (0.0345, 0.103), (0.0338, 0.110), (0.0345, 0.117), (0.0365, 0.124), (0.0365, 0.140),
            (0.0340, 0.150), (0.0300, 0.1555)]
    lid = [(0.0322, 0.1520), (0.0322, 0.1660), (0.0300, 0.1700), (0.0180, 0.1765), (0.0135, 0.1790), (0.0110, 0.1800), (0.0100, 0.1880), (0.0112, 0.1900), (0.0112, 0.1960), (0.0075, 0.1985), (0.0001, 0.1985)]

    def body(t):
        th, z = t.l[:, 0], t.l[:, 3]
        a = (th + np.pi) % TAU - np.pi
        g = noise(t.p, 60, 2)
        base = np.ones((len(z), 3)) * (0.95 + 0.05 * g)[:, None]
        # A darker lower half, and the name up both sides.
        base = base * mix(0.62, 1.0, smooth(0.0705, 0.0710, z))[:, None]
        ink = 0
        for s in (np.pi / 2, -np.pi / 2):
            d = (a - s + np.pi) % TAU - np.pi
            ink = np.maximum(ink, words("VELOFORGE", z - 0.046, d * 0.0365, 0.0105, 1.05) * (np.abs(d) < 0.6))
        mask = np.zeros((len(z), 4))
        mask[:, 0], mask[:, 3] = 1 - ink, ink
        return Surface(base, np.full(len(z), 0.34), 0.0, mask)

    def cap(t):
        z = t.l[:, 3]
        ribs = (0.5 + 0.5 * np.cos(t.l[:, 0] * 48)) * (z < 0.166) * (z > 0.153)
        nozzle = smooth(0.1795, 0.1800, z)
        mask = np.zeros((len(z), 4))
        mask[:, 1] = 1 - nozzle
        return Surface(mix(np.ones((len(z), 3)), srgb("1a1b1d"), nozzle), np.full(len(z), 0.45), 0.0, mask, 0.0005 * ribs)
    parts = [lathe("bottle", prof, 28, body, slots=BOTTLE_SET, density=0.95, crease=0.9), lathe("bottle cap", lid, 22, cap, slots=BOTTLE_SET, density=0.7, crease=0.9)]
    wire = 0.0024
    r = 0.0388
    # The cage: a cup under the bottle and a wing up each side to a band.
    dark = carbon(0.4)
    y0 = -0.064      # (the frame's side of the bottle, in its own space)
    wings = []
    for s in (1, -1):
        wings.append(sweep("cage", [(s * 0.008, y0 + 0.020, 0.052, wire, 0.0050), (s * 0.026, -0.030, 0.034, wire, 0.0052), (s * 0.0385, -0.006, 0.012, wire, 0.0055), (s * 0.033, 0.022, 0.006, wire, 0.0055),
                                    (0.0, 0.0400, 0.004, wire, 0.0055)], 8, 18, dark, lead=(s * 0.2, 1.0, 0.0), density=0.5))
        wings.append(sweep("cage", [(s * 0.036, 0.013, 0.010, wire, 0.0045), (s * 0.0385, 0.006, 0.050, wire, 0.0045), (s * 0.0385, -0.004, 0.090, wire, 0.0045), (s * 0.030, -0.026, 0.104, wire, 0.0045), (s * 0.010, y0 + 0.020, 0.100, wire, 0.0045)],
                           8, 18, dark, lead=(s, 0, 0), density=0.5))
    spine = solid("cage plate", box((0, y0 + 0.0195, 0.076), (0.0125, 0.0030, 0.036), 0.0025), (-0.02, y0 + 0.01, 0.034), (0.02, y0 + 0.03, 0.118), 0.0012, 160, dark, density=0.4)
    parts += wings + [spine]

    def place(base, along, out):
        m = np.eye(4)
        along, out = np.array([*along, 0]), np.array([*out, 0])
        m[:3, 2], m[:3, 1], m[:3, 0] = along, out, np.cross(out, along)
        m[:3, 3] = [*base, 0]
        return m
    dn = np.array([-DOWN_DIR[1], DOWN_DIR[0]])
    sn = np.array([SEAT_DIR[1], -SEAT_DIR[0]])
    ms = [place(down_line(0.215, 0.0705), DOWN_DIR, dn), place(seat_line(0.135, 0.0630), SEAT_DIR, sn)]
    for p in parts:
        p.copies = ms
    return parts


def parts():
    makers = [frame, fork, headset, seatpost, seat_collar, saddle, cockpit, lambda: wheel(REAR, REAR_X), lambda: wheel(FRONT, FRONT_X),
              crankset, pedals, chain, derailleurs, bottles]
    with ThreadPoolExecutor(4) as pool:
        made = list(pool.map(lambda m: m(), makers))
    out = [p for m in made for p in (m if isinstance(m, list) else [m])]
    out += bolts([((*(seat_line(s) + np.array([-0.0218, -0.002])), 0), (-1, -0.28, 0), 0.8) for s in (0.44, 0.47)])
    return out


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    here = os.path.dirname(os.path.abspath(__file__))
    out = args[0] if args else os.path.join(here, "..", "..", "assets", "figures")
    ps = parts()
    print(f"{len(ps)} parts, {sum(len(p.tri) * len(p.copies) for p in ps)} triangles")
    big = sorted(ps, key=lambda p: -len(p.tri) * len(p.copies))[:14]
    print(", ".join(f"{p.name} {len(p.tri) * len(p.copies)}" for p in big))
    build(ps, 1024 if FAST else 2048, out, "bike")
