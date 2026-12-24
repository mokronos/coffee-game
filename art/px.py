"""Tiny pixel-art toolkit: one shared palette, hard edges, no anti-aliasing."""
import math
from functools import lru_cache
from collections import Counter

import numpy as np

RAMPS = {  # dark -> light, hue-shifted: shadows lean purple, lights lean yellow
    "wood": ["3f2229", "6b3a2e", "96573a", "c4804a", "e3ab68", "f6d596"],
    "cream": ["9a6f63", "d0a184", "ecd0a8", "fbeccb", "fffaea"],
    "metal": ["2e3140", "4d5469", "7c879c", "b0bccb", "dfe8ee", "ffffff"],
    "red": ["5c1a2b", "8f2a35", "c2443f", "e5735a", "f7a98a"],
    "green": ["16332f", "23543f", "3a7a45", "69a34c", "a5c95a", "dbe38a"],
    "teal": ["173a45", "1f5a60", "2f8580", "5eb59a", "b0e2c0"],
    "coffee": ["2a120f", "4a2114", "74391d", "a5602e", "cf8f4f"],
    "skin": ["8f4a40", "d98c66", "f5bd92", "ffdcb8"],
    "hair": ["3a1c26", "5e2c2c", "8a4532", "b96a3e"],
    "blue": ["26345c", "3d5a94", "6b94c9"],
    "gold": ["8a4a26", "c07f2e", "efb845", "ffe58a"],
    "fire": ["d9431f", "f58a25", "ffd34d", "fff6c2"],
    "leaf": ["1d3b34", "2b5a3c", "437a3f", "6ba046", "9cc552", "d3e27a"],
    "birch": ["3d5a2c", "648238", "8fa845", "b5c456", "d9da74", "f2eda0"],
    "pine": ["152c38", "1d4447", "2a6055", "3f7f62", "68a578", "a4cf97"],
    "bloom": ["6b2f52", "a04a72", "d2749a", "f0a3bb", "fbd0d6", "fff0ee"],
    "amber": ["5c2a24", "94452a", "cc6b2f", "ea9a3e", "f7c65c", "fde79a"],
    "stone": ["39354a", "565269", "7b778c", "a19eac", "c6c4c8", "e6e4de"],
    "dirt": ["7a4b35", "9c6643", "b98253", "cf9d68", "e0b782", "efcf9f"],
    "water": ["1f4a6e", "2a6a8f", "3a8bab", "5cb0c4", "93d3d6", "d6f3ea"],
    "slate": ["2b2a45", "3e4265", "566089", "7584a8", "9fb0c8"],
    "brick": ["6b2a26", "8f3a2e", "b5533c", "d47a55", "eba77a"],
    "coal": ["17131c", "231f29", "322d3a", "4a4556", "6d6a80"],
    "iron": ["1f1c2b", "332f42", "4c485e", "6d6a80", "9693a6"],
}
INK = "2b1a24"
# instead of frames per second: moved by the wind
WIND = 0


@lru_cache(maxsize=None)
def rgb(c):
    """'wood3' -> ramp entry, or a raw hex string."""
    for name, ramp in RAMPS.items():
        if c.startswith(name) and c[len(name):].isdigit():
            c = ramp[int(c[len(name):])]
            break
    c = INK if c == "ink" else c
    return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.a = np.zeros((h, w, 4), np.uint8)

    def copy(self):
        c = Canvas(self.w, self.h)
        c.a = self.a.copy()
        return c

    def px(self, x, y, c, alpha=255):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h:
            self.a[y, x] = (*rgb(c), alpha)

    def rect(self, x, y, w, h, c):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.px(i, j, c)

    def line(self, x0, y0, x1, y1, c):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        n = int(math.ceil(n))
        for i in range(n + 1):
            self.px(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c)

    def ellipse(self, cx, cy, rx, ry, c):
        """c is a colour or f(nx, ny) -> colour, with nx, ny in -1..1."""
        inside = [(x, y) for y in range(int(cy - ry) - 1, int(cy + ry) + 2)
                  for x in range(int(cx - rx) - 1, int(cx + rx) + 2)
                  if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1]
        rows, cols = Counter(y for _, y in inside), Counter(x for x, _ in inside)
        for x, y in inside:
            if (rows[y] == 1 and rx > 2) or (cols[x] == 1 and ry > 2):
                continue  # lone nub at the pole
            self.px(x, y, c((x - cx) / rx, (y - cy) / ry) if callable(c) else c)

    def ascii(self, x, y, rows, key, flip=False):
        w = len(rows[0])
        for j, row in enumerate(rows):
            assert len(row) == w, f"row {j} is {len(row)} wide, expected {w}: {row}"
            for i, ch in enumerate(row[::-1] if flip else row):
                if ch != ".":
                    self.px(x + i, y + j, key[ch])

    def blit(self, o, x=0, y=0):
        x0, y0 = max(0, x), max(0, y)
        x1, y1 = min(self.w, x + o.w), min(self.h, y + o.h)
        if x0 >= x1 or y0 >= y1:
            return self
        src = o.a[y0 - y:y1 - y, x0 - x:x1 - x].astype(int)
        dst = self.a[y0:y1, x0:x1]
        d = dst.astype(int)
        k = src[..., 3:] / 255
        mixed = np.where(d[..., 3:] == 0, src[..., :3], src[..., :3] * k + d[..., :3] * (1 - k))
        out = np.concatenate([mixed, np.maximum(src[..., 3:], d[..., 3:])], axis=2).astype(np.uint8)
        dst[:] = np.where(src[..., 3:] > 0, out, dst)
        return self

    def outline(self, c="ink"):
        """1px outline around the silhouette."""
        m = self.a[:, :, 3] > 0
        g = np.zeros_like(m)
        g[1:] |= m[:-1]; g[:-1] |= m[1:]; g[:, 1:] |= m[:, :-1]; g[:, :-1] |= m[:, 1:]
        self.a[g & ~m] = (*rgb(c), 255)
        return self

    def flip(self):
        c = self.copy()
        c.a = c.a[:, ::-1].copy()
        return c


def ramp(name, t):
    """t in 0..1 -> ramp colour name."""
    n = len(RAMPS[name])
    return f"{name}{max(0, min(n - 1, int(t * n)))}"


def steam(c, x, y, height, t, seed=0.0, color="fffaea", width=2):
    """Looping S-curved ribbon that thickens, then thins out as it rises."""
    for i in range(height):
        k = i / (height - 1)
        sx = x + math.sin(2 * math.pi * (k * 0.9 - t + seed)) * (0.5 + 1.8 * k)
        pulse = 0.5 + 0.5 * math.sin(2 * math.pi * (k - t + seed * 2))
        alpha = int((235 if k < 0.35 else 170 if k < 0.7 else 95) * (0.65 + 0.35 * pulse))
        w = width if 0.12 < k < 0.72 else 1
        for d in range(w):
            c.px(int(round(sx)) + d, y - i, color, alpha if d == 0 else int(alpha * 0.6))


def pack(right, up, height):
    """Which way pixels face and how high they are, as the light reads it. relief.py explains the channels."""
    byte = lambda v: np.clip(np.round(v * 127 + 128), 0, 255).astype(np.uint8)
    return np.dstack([byte(right), byte(up), np.clip(np.round(height), 0, 255).astype(np.uint8), np.full(right.shape, 255, np.uint8)])
