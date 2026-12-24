"""Makes every sound of the game in assets/sounds, from synthesis and from the recordings in CREDITS.md. Usage: make.py [name ...]"""
import subprocess
import sys
import time
from pathlib import Path

import numpy as np

from ambience import AMBIENCE
from dsp import SR, db, high, loudness, low, padded, ring_length, rng, samples, shape
from effects import EFFECTS, LOOPS
from music import MUSIC
from ogg import cut
from songs import SONGS

OUT = Path(__file__).resolve().parent.parent / "assets" / "sounds"


def one_shot(name):
    x = EFFECTS[name](rng(name))
    x = padded(x, lambda f: high(35)(f) * low(5200)(f))
    rise, fall = samples(0.001), min(samples(0.03), len(x) // 4)
    x[:rise] *= np.linspace(0, 1, rise)
    x[-fall:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, fall))
    # A moment of silence first, so that the encoder's blur before a hard strike has somewhere to go.
    x = np.pad(x, (samples(0.004), 0))
    return x * db(-6) / np.max(np.abs(x))


def loop(name):
    x = shape(LOOPS[name](rng(name)), high(35))
    return x * db(-6) / np.max(np.abs(x))


def ambience(name):
    x = shape(AMBIENCE[name](rng(name)), high(35))
    return level(x, -26, -6)


def music(name):
    return level((MUSIC | SONGS)[name](), -18, -1.5)


def level(x, target, ceiling):
    """Sets the loudness and rounds off what little would still go over the ceiling."""
    for _ in range(2):
        x = x * db(target - loudness(x))
        top, knee = db(ceiling), db(ceiling - 4)
        over = np.abs(x) > knee
        x[over] = np.sign(x[over]) * (knee + (top - knee) * np.tanh((np.abs(x[over]) - knee) / (top - knee)))
    return x


def encode(name, x, quality, ring):
    n, lead = ring_length(x.shape[-1]), 32768
    if ring:
        if n != x.shape[-1]:
            x = np.fft.irfft(np.fft.rfft(x), n) * n / x.shape[-1]
        x = np.take(x, np.arange(-lead, n + lead), axis=-1, mode="wrap")
    command = ["ffmpeg", "-v", "error", "-f", "f32le", "-ar", str(SR), "-ac", str(x.ndim), "-i", "-", "-c:a", "libvorbis",
               "-q:a", str(quality), "-fflags", "+bitexact", "-flags", "+bitexact", "-f", "ogg", "-"]
    data = subprocess.run(command, input=np.ascontiguousarray(x.T).astype("<f4").tobytes(), capture_output=True, check=True).stdout
    if ring:
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", "-", "-f", "f32le", "-"], input=data, capture_output=True, check=True).stdout
        data = cut(data, np.frombuffer(raw, "<f4").reshape(-1, x.ndim).T, lead, n)
    (OUT / f"{name}.ogg").write_bytes(data)


KINDS = [(EFFECTS, one_shot, 4, False), (LOOPS, loop, 4, True), (AMBIENCE, ambience, 3, True), (MUSIC | SONGS, music, 4, True)]


def main(wanted):
    known = [name for kind, *_ in KINDS for name in kind]
    if unknown := set(wanted) - set(known):
        sys.exit(f"unknown: {', '.join(sorted(unknown))}")
    OUT.mkdir(parents=True, exist_ok=True)
    for kind, render, quality, ring in KINDS:
        for name in kind:
            if not wanted or name in wanted:
                began = time.monotonic()
                encode(name, render(name), quality, ring)
                print(f"{name} {time.monotonic() - began:.1f}s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
