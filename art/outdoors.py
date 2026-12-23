"""Close-ups for work outside: the coffee branch with its basket, the tree to fell, the rock to open."""
import math
import random

import numpy as np

from nature import _canopy
from px import Canvas, ramp, rgb
from ui import _big_leaf

TAU = 2 * math.pi
W, H = 480, 270
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)
BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[Y.astype(int) % 4, X.astype(int) % 4] + 0.5) / 16


def _noise(scale, seed, octaves=2, sx=1.0):
    out, total = np.zeros((H, W), np.float32), 0
    for o in range(octaves):
        s = scale / 2 ** o
        grid = np.random.default_rng(seed + o).random((int(H / s) + 3, int(W * sx / s) + 3))
        gx, gy = X * sx / s, Y / s
        ix, iy = gx.astype(int), gy.astype(int)
        fx, fy = gx - ix, gy - iy
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        out += ((grid[iy, ix] * (1 - fx) + grid[iy, ix + 1] * fx) * (1 - fy) + (grid[iy + 1, ix] * (1 - fx) + grid[iy + 1, ix + 1] * fx) * fy) / 2 ** o
        total += 1 / 2 ** o
    return out / total


def _tones(value, cols):
    """Dithered steps through the colours for values from 0 to 1."""
    index = np.clip(np.floor(value * (len(cols) - 1) + BAYER), 0, len(cols) - 1).astype(int)
    return np.array([rgb(c) for c in cols], np.uint8)[index]


def _put(c, mask, tones):
    c.a[..., :3][mask] = tones[mask] if isinstance(tones, np.ndarray) else rgb(tones)
    c.a[..., 3][mask] = 255


SHADE = ("152c38", "1a3a40", "1f4a44", "2a5c4b", "326a50", "3d7a56", "4f8f5a", "6ba05c")


def pick_scene():
    """Deep green out of focus, with light falling through from the upper left."""
    c = Canvas(W, H)
    light = 0.62 - 0.0011 * X - 0.0011 * Y + 0.32 * (_noise(90, 4) - 0.5) + 0.2 * (_noise(30, 9) - 0.5)
    rays = np.clip(np.sin((X * 0.9 + Y * 0.55) * 0.028 + 0.6), 0, 1) ** 3 * np.clip(1.1 - Y / 260, 0, 1)
    _put(c, np.ones((H, W), bool), _tones(np.clip(light + 0.2 * rays, 0, 0.98), SHADE))
    rnd = random.Random(9)
    for i in range(34):  # leaves far behind
        x, y, r, a = rnd.randrange(W), rnd.randrange(H), rnd.uniform(14, 34), rnd.uniform(0, TAU)
        u, v = (X - x) * math.cos(a) + (Y - y) * math.sin(a), -(X - x) * math.sin(a) + (Y - y) * math.cos(a)
        inside = (np.abs(u) < r) & (np.abs(v) < r * 0.36 * np.cos(np.clip(u / r, -1, 1) * math.pi / 2))
        _put(c, inside, _tones(np.clip(light * 0.9 + (0.13 if i % 3 else -0.12) - 0.004 * v, 0, 0.98), SHADE))
        _put(c, inside & (np.abs(v) < 0.8), _tones(np.clip(light * 0.9 + 0.03, 0, 0.98), SHADE))
    for _ in range(26):
        x, y, r = rnd.randrange(W), rnd.randrange(150), rnd.choice((2, 3, 5))
        spot = (np.hypot(X - x, Y - y) < r) & (BAYER > 0.45)
        _put(c, spot, "a5c95a")
    return {"pick_scene": (1, [c])}


def pick_sun():
    """Warm shafts from the upper left, laid over the scene while there is light."""
    wide = W + 120
    y, x = np.mgrid[0:H, 0:wide].astype(np.float32)
    shafts = sum(np.exp(-(((x * 0.52 + y - at) / width) ** 2)) for at, width in ((90, 24), (160, 13), (212, 28), (284, 10))) * np.clip(1.1 - y / 290 - x / 820, 0, 1)
    c = Canvas(wide, H)
    c.a[...] = (*rgb("f2ee9c"), 0)
    c.a[..., 3] = np.floor(np.clip(shafts, 0, 1) * 6 + np.tile(BAYER, (1, 2))[:, :wide]) / 6 * 84
    return {"pick_sun": (1, [c])}


def pick_leaves():
    """Leaves whose stalk sits in the middle of the frame: six that point up, six that hang."""
    out = []
    for i in range(12):
        rnd = random.Random(70 + i)
        c = Canvas(152, 152)
        up = i < 6
        a = (-1 if up else 1) * (1.05 + 0.5 * rnd.random()) + (0.2 if up else 0)
        if i % 2:
            a = (-math.pi if up else math.pi) - a
        _big_leaf(c, 76, 76, a, 46 + rnd.randrange(20), 11 + rnd.randrange(4), i)
        out.append(c.outline("leaf0"))
    return {"leaves": (1, out)}


def pick_basket():
    """Back and front of a wicker basket, so that cherries can lie between them."""
    back, front = Canvas(104, 84), Canvas(104, 84)
    b = Canvas(104, 84)
    for d in range(0, 181, 1):  # handle
        a = math.radians(d)
        for r, col in ((0, "wood3"), (1, "wood4"), (2, "wood2")):
            b.px(52 + (40 - r) * math.cos(a), 34 - (32 - r) * math.sin(a), col if int(d / 7) % 2 else "wood1" if r == 2 else "wood3")
    b.ellipse(52, 36, 43, 9, "wood1"); b.ellipse(52, 38, 39, 7, "wood0")
    back.blit(b.outline())
    f = Canvas(104, 84)
    for y in range(36, 80):
        k = (y - 36) / 43
        half = 43 - 9 * k ** 1.7
        for x in range(int(-half), int(half) + 1):
            if y < 36 + 9 * math.sqrt(max(0, 1 - (x / 43) ** 2)):
                continue
            bow = y - 5 * math.sqrt(max(0, 1 - (x / half) ** 2))
            row, col = int(bow // 5), int((math.asin(max(-1, min(1, x / half))) * 9 + 40))
            over = (row + col) % 2
            t = 0.62 - 0.3 * x / half - 0.18 * k + (0.14 if over else -0.1) - (0.18 if bow % 5 < 1 else 0)
            f.px(52 + x, y, ramp("wood", max(0.17, min(0.95, t))))
    for x in range(-43, 44):  # rim
        y = 36 + 9 * math.sqrt(max(0, 1 - (x / 43) ** 2))
        for j, col in enumerate(("wood5", "wood4", "wood3", "wood2")):
            f.px(52 + x, y - 1 + j, col if (x + 50) // 5 % 2 else ("wood4", "wood3", "wood2", "wood1")[j])
    front.blit(f.outline())
    return {"back": (1, [back]), "front": (1, [front])}


def _robin(pose, flap=0):
    c = Canvas(64, 56)
    b = Canvas(64, 56)
    lean = 5 if pose == "peck" else 0
    blue = lambda nx, ny: ramp("teal", 0.62 - 0.3 * ny - 0.2 * nx)
    if pose == "fly":
        tip = (-20, -6, 14, 4)[flap]
        b.ellipse(30, 28, 13, 8, blue); b.ellipse(33, 31, 9, 5, "amber3")
        for k in range(18):  # tail
            b.rect(6 + k, 27 - k // 9, 1, 5, "teal1" if k % 4 else "teal2")
        for k in range(15):  # wing
            y = 26 + tip * (k / 14) ** 1.2
            b.rect(24 + k, int(min(y, 26)), 1, int(abs(y - 26)) + 3, "teal1" if k % 3 == 0 else "teal2")
        hx, hy = 44, 22
    else:
        for k in range(17):
            b.rect(3 + k, 18 + k + (4 if lean else 0) - lean, 4, 3, "teal1" if k % 4 else "teal2")
        b.ellipse(28, 30, 13, 11, blue); b.ellipse(33, 33, 9, 8, "amber3"); b.ellipse(35, 36, 6, 5, "amber4")
        for j in range(8):  # wing
            b.rect(15 + j, 26 + j, 16 - j, 1, "teal1" if j % 3 else "teal2")
        hx, hy = 40 + lean, 17 + lean * 2
        b.rect(27, 41, 2, 7, "amber1"); b.rect(33, 41, 2, 7, "amber1"); b.rect(25, 47, 6, 1, "amber1"); b.rect(31, 47, 6, 1, "amber1")
    b.ellipse(hx, hy, 8.4, 7.8, blue); b.ellipse(hx + 2, hy + 3, 5.4, 4, "amber3")
    b.rect(hx + 8, hy - (0 if not lean else -2), 6, 2, "gold2"); b.rect(hx + 8, hy + 2 + (2 if lean else 0), 4, 1, "gold1")
    c.blit(b.outline())
    c.rect(hx + 2, hy - 3, 3, 3, "ink"); c.px(hx + 3, hy - 3, "ffffff")
    return c


def pick_bird():
    sit, peck = _robin("sit"), _robin("peck")
    return {"sit": (4, [sit, sit, sit, sit]), "peck": (6, [sit, peck, peck, sit]), "fly": (12, [_robin("fly", f) for f in range(4)])}


OUTDOORS = {
    "pick_scene": pick_scene, "pick_sun": pick_sun, "pick_leaves": pick_leaves, "pick_basket": pick_basket, "pick_bird": pick_bird,
}
