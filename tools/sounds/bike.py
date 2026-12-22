#!/usr/bin/env python3
"""Make `assets/sounds` from recordings of real bicycles.

    python3 tools/sounds/bike.py        (needs numpy, ffmpeg and curl)

Each chain and road is a few seconds that join up end to end; each freewheel
is 32 single clicks, which the app plays at the speed of the wheel. The files
are mono, a byte a sample (`pack`), each as loud as its peaks allow. The
loudness printed is what the levels in `src/sound/recorded.rs` are set from.
"""
import subprocess
import tempfile
from pathlib import Path

import numpy as np

RATE = 48000
OUT = Path(__file__).resolve().parents[2] / "assets" / "sounds"
CLICK = 1200  # samples in a freewheel click

# Freesound's number and author; from and to (s); nothing below or above (Hz).
LOOPS = {
    "chain-ridden": ((719482, 4921277), 14.2, 21.4, 300, None),
    "chain-mountain": ((130367, 233053), 18.6, 28.4, 500, None),
    "road-wet": ((160160, 1038806), 15.0, 24.5, 150, 9000),
    "road-soft": ((209206, 1598896), 23.0, 32.5, 150, 9000),
}
# As above, with how many clicks a second there are in the recording.
CLICKS = {
    "freewheel-ridden": ((719482, 4921277), 10.9, 12.8, 700, 31.5),
    "freewheel-mountain": ((130367, 233053), 75.0, 83.0, 700, 38),
}


def fetch(sound):
    number, author = sound
    url = f"https://cdn.freesound.org/previews/{number // 1000}/{number}_{author}-hq.mp3"
    path = Path(tempfile.gettempdir()) / f"freesound-{number}.mp3"
    if not path.exists():
        subprocess.run(["curl", "-sSfL", "-o", path, url], check=True)
    # The left side alone: both together can cancel out.
    raw = subprocess.run(
        ["ffmpeg", "-loglevel", "error", "-i", path, "-af", "pan=mono|c0=c0",
         "-ar", str(RATE), "-f", "f32le", "-"],
        check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).astype(float)


def between(x, low, high):
    spectrum = np.fft.rfft(x)
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / RATE), 1)
    spectrum /= np.sqrt(1 + (low / f) ** 6)
    if high:
        spectrum /= np.sqrt(1 + (f / high) ** 14)
    return np.fft.irfft(spectrum, len(x))


def level(x, secs):
    """How loud it is around each moment of a loop."""
    n = int(RATE * secs)
    window = np.hanning(n) / np.hanning(n).sum()
    return np.sqrt(np.convolve(np.pad(x**2, (n, n), "wrap"), window, "same")[n:-n])


def loop(sound, start, end, low, high):
    x = between(fetch(sound), low, high)[int(start * RATE):int(end * RATE)]
    # The end fades into the start.
    n = RATE // 2
    fade = np.sin(np.linspace(0, np.pi / 2, n))
    y = x[:-n].copy()
    y[:n] = x[:n] * fade + x[-n:] * fade[::-1]
    # No swell that would be heard coming round, and no stray knock.
    y /= level(y, 0.8) ** 0.85
    knock = level(y, 0.012)
    return y / np.maximum(1, knock / (3.5 * np.median(knock)))


def clicks(sound, start, end, low, per_sec):
    x = between(fetch(sound), low, None)[int(start * RATE):int(end * RATE)]
    near = np.convolve(abs(x), np.ones(96) / 96, "same")
    gap = RATE / per_sec
    found, at = [], 0
    while at + int(1.3 * gap) < len(x):
        peak = at + int(np.argmax(near[at:at + int(gap)]))
        a, n = peak - 96, int(min(0.85 * gap, CLICK))
        if a > 0 and a + n < len(x):
            c = x[a:a + n].copy()
            c[:48] *= np.linspace(0, 1, 48)
            c *= np.exp(-np.maximum(np.arange(n) / RATE - 0.006, 0) / 0.009)
            c[-200:] *= np.linspace(1, 0, 200)
            found.append(np.pad(c, (0, CLICK - n)))
        at = peak + int(0.6 * gap)
    size = np.array([np.sqrt((c**2).sum()) for c in found])
    usual = np.median(size)
    like = [c for c, s in zip(found, size) if 0.6 * usual < s < 1.6 * usual][:32]
    assert len(like) == 32
    return np.concatenate(like)


def loudness(x):
    """Decibels, as an ear weighs them."""
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / RATE), 1) ** 2
    a = 1.2589 * 12194**2 * f * f / (
        (f + 20.6**2) * np.sqrt((f + 107.7**2) * (f + 737.9**2)) * (f + 12194**2))
    power = 2 * (np.abs(np.fft.rfft(x)) * a) ** 2
    return 10 * np.log10(power.sum() / len(x) ** 2)


def pack(x):
    """Finer steps for quiet than for loud (mu-law)."""
    return np.round(128 + 127 * np.sign(x) * np.log1p(255 * abs(x)) / np.log(256)).astype(np.uint8)


def write(name, x):
    x = 0.98 * x / abs(x).max()
    (OUT / f"{name}.ulaw").write_bytes(pack(x).tobytes())
    print(f"{name}: {len(x) / RATE:.1f} s, {loudness(x):.1f} dB")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, how in LOOPS.items():
        write(name, loop(*how))
    for name, how in CLICKS.items():
        write(name, clicks(*how))
