"""What paint functions are made of: noise, soft edges and lettering."""
import functools
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(HERE, "..", "..", "assets", "fonts", "Inter-Bold.otf")


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    """From `a` to `b` by `t`; either may be one colour for every point."""
    t = np.asarray(t)
    if t.ndim == 1 and any(np.ndim(c) == 2 or np.shape(c) == (3,) for c in (a, b)):
        t = t[:, None]
    return a * (1 - t) + b * t


def _hash(i):
    h = (i[:, 0] * 374761393 + i[:, 1] * 668265263 + i[:, 2] * 2147483647) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / 0xFFFFFF


def noise(p, per_metre, octaves=1, seed=0):
    """Smooth noise in space, 0..1, about `per_metre` bumps to the metre."""
    out, amp, tot = 0.0, 1.0, 0.0
    q = np.asarray(p) * per_metre + seed * 17.31
    for _ in range(octaves):
        i = np.floor(q).astype(np.int64)
        f = q - i
        u = f * f * (3 - 2 * f)
        v = 0
        for c in range(8):
            o = np.array([c & 1, c >> 1 & 1, c >> 2 & 1])
            w = np.prod(np.where(o, u, 1 - u), axis=1)
            v = v + w * _hash(i + o)
        out = out + amp * v
        tot += amp
        amp *= 0.5
        q = q * 2.03 + 5.7
    return out / tot


@functools.lru_cache(None)
def lettering(text, wide=1.0, lean=0.0, heavy=0, font=FONT):
    """The words as a picture (its height the capitals'), and its shape."""
    f = ImageFont.truetype(font, 400)
    box = f.getbbox(text)
    cap = f.getbbox("H")
    h = cap[3] - cap[1]
    pad = 40
    im = Image.new("L", (box[2] - box[0] + 2 * pad, h + 2 * pad), 0)
    ImageDraw.Draw(im).text((pad - box[0], pad - cap[1]), text, font=f, fill=255)
    if heavy:
        im = im.filter(ImageFilter.GaussianBlur(heavy)).point(lambda v: min(255, max(0, (v - 40) * 6)))
    w = int(im.width * wide + abs(lean) * im.height)
    # Widened, and leant over to the right.
    im = im.transform((w, im.height), Image.AFFINE,
                      (1 / wide, lean / wide, -lean * im.height / wide, 0, 1, 0), Image.BICUBIC)
    return np.asarray(im, np.float32) / 255, h, pad


def words(text, u, v, height, wide=1.0, lean=0.0, heavy=0):
    """How much of each point (u along from the middle of the words, v up
    from their middle, metres) the words cover, `height` tall."""
    im, h, _ = lettering(text, wide, lean, heavy)
    k = h / height
    x = np.asarray(u) * k + im.shape[1] / 2
    y = im.shape[0] / 2 - np.asarray(v) * k
    i, j = np.floor(x - 0.5).astype(int), np.floor(y - 0.5).astype(int)
    fx, fy = x - 0.5 - i, y - 0.5 - j

    def at(a, b):
        ok = (a >= 0) & (a < im.shape[1]) & (b >= 0) & (b < im.shape[0])
        return np.where(ok, im[np.clip(b, 0, im.shape[0] - 1), np.clip(a, 0, im.shape[1] - 1)], 0)
    return ((at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fy)
            + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fy)
