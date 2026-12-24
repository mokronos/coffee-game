"""Living landscape: trees, plants, animals and water. Everything loops."""
import math
import random

import numpy as np

from px import WIND, Canvas, ramp

TAU = 2 * math.pi


def _canopy(c, blobs, pal, seed, rim=None):
    """Leaf clusters painted back to front, each lit from the top left with leafy speckle."""
    rnd = random.Random(seed)
    speck = {(x, y): rnd.random() for x in range(-40, 41) for y in range(-40, 41)}
    layer = Canvas(c.w, c.h)
    for bx, by, r in blobs:
        for y in range(int(-r) - 1, int(r) + 2):
            for x in range(int(-r) - 1, int(r) + 2):
                s = speck[(x, y)]
                d = math.hypot(x, y * 1.12) / r
                if d > 0.88 + 0.16 * s:
                    continue
                t = 0.56 - 0.3 * x / r - 0.46 * y / r + (0.16 if s > 0.8 else -0.13 if s < 0.16 else 0)
                layer.px(bx + x, by + y, ramp(pal, max(0.17, min(0.99, t))))
    c.blit(layer.outline(rim or f"{pal}0"))


def _shadow(c, cx, cy, rx, ry, alpha=34):
    s = Canvas(c.w, c.h)
    s.ellipse(cx, cy, rx, ry, "1c2a3a")
    s.a[s.a[:, :, 3] > 0, 3] = alpha
    c.blit(s)


def bent(draw, frames=7):
    """Pictures from bent all the way to the left to all the way to the right. The game picks one for the wind of the moment."""
    return WIND, [draw(math.pi * (f / (frames - 1) - 0.5)) for f in range(frames)]


def mushrooms():
    frames = []
    for f in range(8):
        c = Canvas(26, 22)
        glow = 0.5 + 0.5 * math.sin(TAU * f / 8)
        for x, y, r in ((8, 11, 5), (16, 14, 4), (20, 9, 3)):
            m = Canvas(26, 22)
            m.rect(x - 1, y, 3, 20 - y - (2 if r < 4 else 0), "cream3"); m.px(x + 1, y + 3, "cream2")
            for j in range(-r, 1):
                w = math.sqrt(r * r - j * j)
                for i in range(int(-w), int(w) + 1):
                    m.px(x + i, y + j, "water4" if i + j < -r * 0.7 else "water3" if i < r * 0.4 else "water2")
            m.px(x - 1, y - r + 2, "water5"); m.px(x + 2, y - 2, "water5")
            c.blit(m.outline("water0"))
        for i in range(4):
            k = (f / 8 + i / 4) % 1
            c.px(5 + i * 5 + math.sin(k * 6 + i), 14 - k * 13, "d6f3ea", int(220 * (1 - k)))
        if glow > 0.6:
            c.px(8, 9, "d6f3ea"); c.px(16, 12, "d6f3ea")
        frames.append(c)
    return {"glow": (6, frames)}


def lily():
    frames = []
    for f in range(8):
        c = Canvas(26, 18)
        d = round(math.sin(TAU * f / 8) * 0.8)
        l = Canvas(26, 18)
        l.ellipse(9, 11 + d, 7.5, 4, lambda nx, ny: "leaf4" if ny < -0.2 else "leaf3")
        l.line(9, 11 + d, 15, 9 + d, "water1")
        l.ellipse(19, 7 - d, 5, 2.8, lambda nx, ny: "leaf4" if ny < 0 else "leaf2")
        c.blit(l.outline("leaf0"))
        for x, y, col in ((8, 6, "bloom4"), (6, 8, "bloom3"), (10, 8, "bloom3"), (8, 8, "gold3"), (7, 7, "bloom5"), (9, 7, "bloom4"), (5, 7, "bloom2"), (11, 7, "bloom2")):
            c.px(x, y + d, col)
        frames.append(c)
    return {"bob": (5, frames)}


def ripple():
    """Drifting highlights for flat water."""
    out = {}
    for name, seed in (("a", 1), ("b", 2), ("c", 3)):
        rnd = random.Random(seed)
        lines = [(rnd.randint(2, 30), rnd.randint(1, 14), rnd.randint(4, 11), rnd.random()) for _ in range(4)]
        frames = []
        for f in range(10):
            c = Canvas(44, 22)
            for x, y, w, ph in lines:
                k = (f / 10 + ph) % 1
                live = math.sin(math.pi * k)
                n = round(w * live)
                yy = y + round(k * 6)
                for i in range(n):
                    c.px(x + (w - n) / 2 + i, yy + (1 if i in (0, n - 1) else 0), "water5" if live > 0.75 else "water4", 230)
            frames.append(c)
        out[name] = (7, frames)
    return out


def waterfall():
    frames = []
    rnd = random.Random(4)
    streaks = [(rnd.randint(4, 91), rnd.random(), rnd.randint(7, 18), rnd.choice(("water5", "water4", "water4", "water2"))) for _ in range(74)]
    puffs = [(rnd.randint(4, 91), rnd.random(), rnd.uniform(2.5, 5)) for _ in range(18)]
    for f in range(8):
        c = Canvas(96, 72)
        for y in range(0, 54):
            for x in range(3, 93):
                edge = min(x - 3, 92 - x)
                c.px(x, y, "water1" if edge < 3 else "water3" if (x // 9) % 3 else "water2")
        for x in range(3, 93):
            c.px(x, 0, "water5"); c.px(x, 1 + (x + f) % 2, "water4")
        for x, ph, ln, col in streaks:
            y0 = ((f / 8 + ph) % 1) * 70 - 14
            for k in range(ln):
                if 1 < y0 + k < 54:
                    c.px(x, y0 + k, col)
        for x, ph, r in puffs:
            k = (f / 8 + ph) % 1
            c.ellipse(x + math.sin(ph * 9) * 3 * k, 55 + 8 * k - 6 * math.sin(math.pi * k), max(1.2, r * (1 - k * 0.6)), max(1, r * 0.7 * (1 - k * 0.6)), "fffaea" if k < 0.5 else "water5")
        frames.append(c)
    return {"fall": (12, frames)}


def butterfly():
    out = {}
    for name, hi, lo in (("blue", "93d3d6", "3a8bab"), ("gold", "ffe58a", "efb845"), ("pink", "fbd0d6", "d2749a")):
        frames = []
        for w in (4, 3, 1, 3):
            c = Canvas(12, 10)
            for s in (-1, 1):
                for i in range(1, w + 1):
                    c.px(5.5 + s * i + (0.5 if s > 0 else -0.5), 3, hi); c.px(5.5 + s * i + (0.5 if s > 0 else -0.5), 4, hi)
                    if i < w:
                        c.px(5.5 + s * i + (0.5 if s > 0 else -0.5), 5, lo); c.px(5.5 + s * i + (0.5 if s > 0 else -0.5), 6, lo)
            c.rect(5, 2, 2, 6, "ink")
            frames.append(c)
        out[name] = (12, frames)
    return out


BIRD = {
    "stand": ["....kkk...", "...kbbbk..", "..kbbbekoo", ".kbbbccck.", "kbbdbcck..", ".kkbbcck..", "...kkkk...", "...k..k..."],
    "peck": ["..........", "..........", "..kkkkk...", ".kbbbbbkk.", "kbbdbbbek.", ".kbbbccckoo", "..kkkkkk.o", "...k..k..."],
    "fly1": [".kk.......", ".kbbk.....", "..kbbkkk..", "kkbbbbbek.", ".kbbbbccko", "..kkkkkk..", "..........", ".........."],
    "fly2": ["..........", "..........", "...kkkkk..", "kkbbbbbek.", ".kbbbbccko", "..kbbkkk..", ".kbbk.....", ".kk......."],
}


def bird():
    key = {"k": "ink", "b": "blue2", "d": "blue1", "c": "f7a98a", "e": "ink", "o": "gold2"}
    def draw(rows, dy=0):
        c = Canvas(14, 14)
        w = max(map(len, rows))
        c.ascii(1, 5 + dy, [r.ljust(w, ".") for r in rows], key)
        return c
    stand, peck = draw(BIRD["stand"]), draw(BIRD["peck"])
    return {"idle": (6, [stand] * 6 + [peck, stand, peck, peck, stand, stand]), "fly": (12, [draw(BIRD["fly1"], -2), draw(BIRD["fly2"])])}


HEN = [
    "..........kk..", ".........krrk.", "..kk....kwwwk.", ".kwwk..kwwewoo", ".kwwwkkkwwwrk.", ".kwwwwwwwwwk..",
    ".kwswwwwwwwk..", "..kwsssswwk...", "...kwwwwkk....", "....kkkk......", ".....o.o......", ".....o.oo.....",
]


def hen():
    key = {"k": "ink", "w": "fffaea", "s": "ecd0a8", "r": "red2", "e": "ink", "o": "gold2"}
    def draw(dy=0, peck=False, step=0):
        c = Canvas(20, 18)
        _shadow(c, 8, 16, 6, 1.6)
        rows = list(HEN)
        if step:
            rows[10] = ".....o..o....." if step > 0 else "......oo......"
            rows[11] = "....oo...oo..." if step > 0 else "......oo......"
        if peck:
            body = ["".join("." if i >= 8 and j < 5 else ch for i, ch in enumerate(r)) for j, r in enumerate(rows)]
            c.ascii(1, 4, body, key)
            c.ascii(9, 9, [".kkk..", "kwwwk.", "kwewoo", "kwwrk.", ".kkk.."], key)
        else:
            c.ascii(1, 4 + dy, rows, key)
        return c
    return {"idle": (5, [draw(), draw(), draw(-1), draw(), draw(peck=True), draw(peck=True), draw(), draw(peck=True), draw(), draw()]),
            "walk": (8, [draw(0, step=1), draw(-1), draw(0, step=-1), draw(-1)])}


DUCK = ["......kkk...", ".....kgggk..", ".....kgegoo.", ".kk..kgggk..", "kwwkkkwwk...", "kwbbbbwwwk..", ".kwwbbwwwk..", "..kkkkkkk..."]


def duck():
    key = {"k": "ink", "g": "green2", "e": "ink", "o": "gold2", "w": "dfe8ee", "b": "b0bccb"}
    frames = []
    for f in range(8):
        c = Canvas(22, 18)
        dy = round(0.7 * math.sin(TAU * f / 8))
        for i in range(3):
            w = 7 + ((f + i * 3) % 8)
            c.line(10 - w, 14 + i % 2, 10 - w + 3, 14 + i % 2, "water4"); c.line(10 + w - 3, 14 + i % 2, 10 + w, 14 + i % 2, "water4")
        c.ascii(4, 5 + dy, DUCK, key)
        c.rect(5, 13, 9, 1, "water2")
        frames.append(c)
    return {"swim": (7, frames)}


def fog():
    rng = np.random.default_rng(3)
    c = Canvas(220, 70)
    y, x = np.mgrid[0:70, 0:220]
    field = np.zeros((70, 220))
    for _ in range(26):
        cx, cy, r = rng.uniform(30, 190), rng.uniform(22, 48), rng.uniform(12, 26)
        field += np.exp(-(((x - cx) / (r * 1.7)) ** 2 + ((y - cy) / (r * 0.6)) ** 2))
    bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[y % 4, x % 4] / 16
    level = np.clip(field * 1.5 + bayer * 0.8 - 0.6, 0, 3).astype(int)
    c.a[..., :3] = (226, 238, 236)
    c.a[..., 3] = np.array([0, 34, 58, 80])[level]
    return {"fog": (1, [c])}


def cloud_shadow():
    c = Canvas(260, 130)
    for x, y, rx, ry in ((80, 70, 62, 34), (140, 54, 70, 40), (190, 76, 56, 32), (120, 86, 74, 32)):
        c.ellipse(x, y, rx, ry, "1c2a4a")
    c.a[c.a[..., 3] > 0, 3] = 34
    return {"shadow": (1, [c])}


NATURE = {
    "mushrooms": mushrooms, "lily": lily,
    "ripple": ripple, "waterfall": waterfall, "butterfly": butterfly, "bird": bird, "hen": hen, "duck": duck, "fog": fog,
    "cloud_shadow": cloud_shadow,
}
