"""Real recordings from `recordings/`, listed with their sources in CREDITS.md."""
import subprocess
from functools import cache
from pathlib import Path

import numpy as np

from dsp import SR, band, db, padded, samples, shape

FOLDER = Path(__file__).resolve().parent / "recordings"


@cache
def recording(name):
    """Both channels of a clip; a mono one comes out twice."""
    command = ["ffmpeg", "-v", "error", "-i", str(FOLDER / f"{name}.ogg"), "-ar", str(SR), "-ac", "2", "-f", "f32le", "-"]
    raw = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").astype(float).reshape(-1, 2).T


def clip(name, start, seconds, lo, hi, order=3):
    """A stretch of a recording between two frequencies, at a peak of one."""
    x = recording(name)[:, samples(start):samples(start + seconds)]
    x = np.stack([padded(side, band(lo, hi, order)) for side in x])
    return x / np.max(np.abs(x))


def ring(x, seconds):
    """Joins the end to the start: what is longer than `seconds` fades over into the beginning at equal power."""
    n = samples(seconds)
    out, rest = x[..., :n].copy(), x[..., n:]
    turn = np.linspace(0, np.pi / 2, rest.shape[-1])
    out[..., :len(turn)] = out[..., :len(turn)] * np.sin(turn) + rest * np.cos(turn)
    return out


def faded(x, into=0.04, out=0.04):
    """Eases a stretch in and out."""
    x = x.copy()
    for part, seconds in ((x, into), (x[..., ::-1], out)):
        n = samples(seconds)
        part[..., :n] *= 0.5 - 0.5 * np.cos(np.linspace(0, np.pi, n))
    return x


def hush(x, below, calm=-14):
    """Turns the sound down by `calm` dB wherever it stays under `below` dB of its peak, so that the hiss between calls goes."""
    level = np.sqrt(np.maximum(shape(np.mean(x ** 2, axis=0), lambda f: np.exp(-(f / 6) ** 2)), 0))
    heard = np.clip((20 * np.log10(level / level.max() + 1e-9) - below) / 8, 0, 1)
    return x * shape(db(calm) + (1 - db(calm)) * heard, lambda f: np.exp(-(f / 3) ** 2))


def sparser(x, top):
    """Lifts drops and crackles out of the hiss behind them, and rounds off those over `top` times the usual level."""
    level = np.sqrt(np.maximum(shape(x ** 2, lambda f: np.exp(-(f / 60) ** 2)), 0))
    x = x * np.sqrt(level)
    limit = top * np.sqrt(np.median(x ** 2))
    return limit * np.tanh(x / limit)


def placed(x, pan):
    """Moves a sound to the left (-1) or right (1)."""
    return x * np.sqrt([[1 - pan], [1 + pan]])
