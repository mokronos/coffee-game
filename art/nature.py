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


FALL = {"width": 148, "over": 12, "drop": 36, "below": 40}


def waterfall():
    """The river goes over the edge, breaks on a ledge and boils in the pool. Every pattern comes round after the last frame."""
    count = 16
    width, over, drop, below = FALL["width"], FALL["over"], FALL["drop"], FALL["below"]
    rng = np.random.default_rng(12)
    tones = ["1f4a6e", "2a6a8f", "3a8bab", "4a9fb9", "5cb0c4", "93d3d6", "d6f3ea", "fffaea"]
    x = np.arange(width) - width / 2 + 0.5

    def strands(fine, turns):
        """Threads of water, `turns` of them below each other, that can be scrolled round."""
        rough = rng.random((turns, width // fine + 2))
        return np.repeat(rough, fine, axis=1)[:, :width]

    layers = [(strands(4, 5), 1, 0.4), (strands(2, 6), 2, 0.36), (strands(1, 9), 3, 0.24)]

    def falling(bands, speed, fallen, turn):
        """One layer at this depth of the fall, soft from one thread to the next."""
        at = (fallen * 2.2 - turn * speed) * len(bands) / speed
        low = math.floor(at)
        return bands[low % len(bands)] * (low + 1 - at) + bands[(low + 1) % len(bands)] * (at - low)

    sides = np.repeat(rng.integers(0, 4, width // 2 + 1), 2)[:width]
    puffs = [(rng.uniform(-43, 43), rng.random(), rng.choice((2.5, 3.5, 4.5, 7.0)), rng.uniform(-1, 1)) for _ in range(38)]
    drops = [(rng.uniform(-42, 42), rng.random(), rng.uniform(-9, 9), rng.uniform(7, 17)) for _ in range(30)]
    gaps = rng.random((5, 64)) > 0.36
    rocks = ((-24, 17, 7, 5), (19, 24, 9, 6), (-4, 30, 5, 4))
    frames = []
    for f in range(count):
        c = Canvas(width, over + drop + below)
        turn = f / count
        for row in range(over + drop + 2):
            y = row - over
            fallen = np.sqrt(max(0.0, y) / drop)
            half = 42 + 2.5 * fallen - np.where(y > 2, sides, 0)
            streaks = sum(falling(bands, speed, fallen, turn) * weight for bands, speed, weight in layers)
            for i in np.nonzero(abs(x) < half)[0]:
                edge = half[i] - abs(x[i])
                if y < 0:
                    # Still smooth, but already in a hurry.
                    if edge < 3:
                        continue
                    near = 1 + y / over
                    run = (row / over - turn * 2 + layers[1][0][i % 6, i]) % 1
                    tone = 2 + 2 * near + (run < 0.3 * near)
                    if near < 0.35 and (i * 7 + row * 3) % 5 / 5 > near * 2.6:
                        continue
                else:
                    tone = 3.4 + (streaks[i] - 0.5) * 9.5 + 1.1 * fallen - (edge < 3) * 1.6 - (edge < 7) * 0.7
                    if y < 3:
                        tone = 6.8 - y - (streaks[i] < 0.42) * 1.4
                for rx, ry, rw, rh in rocks:
                    off, rise = (x[i] - rx) / rw, (y - ry) / rh
                    if 1 <= off ** 2 + rise ** 2 < 2.1 and rise < 0.35:
                        tone = 7 - (streaks[i] < 0.45)
                    elif abs(off) < 0.9 and 0 < rise < 2.6:
                        tone -= 2.4 * (1 - rise / 2.6)
                c.px(i, row, tones[int(np.clip(tone, 0, 7))])
        for rx, ry, rw, rh in rocks:
            c.ellipse(width / 2 + rx, over + ry, rw, rh, lambda nx, ny: f"stone{int(np.clip(2.3 - 1.9 * ny - 0.8 * nx, 0, 4))}")
        # thin threads beside it that run down the bare rock
        for place, seed in ((-54, 1), (-49, 3), (51, 5), (57, 2)):
            for y in range(1, drop):
                if (y * 0.045 * (2 - y / drop) - turn * 2 + seed * 0.21) % 0.5 < 0.36:
                    c.px(width / 2 + place + round(math.sin(y * 0.3 + seed)), over + y, tones[5 if (y + seed) % 3 else 6])
        base = over + drop
        for row in range(base - 2, base + below):
            y = (row - base) * 1.7
            for i in range(width):
                far = math.hypot(x[i] / 1.55, y)
                ring = (far / 13 - turn) % 1
                fade = 1 - far / 46
                if row > base + 3 and x[i] < 38 and fade > 0 and far > 12 and ring < 0.17 and gaps[int(far / 13 - turn) % 5, int((math.atan2(y, x[i]) + math.pi) * 10) % 64]:
                    c.px(i, row, tones[6 if fade > 0.55 else 5], int(110 + 145 * fade))
        for px, phase, size, drift in puffs:
            k = (turn + phase) % 1
            r = size * math.sin(math.pi * min(1, k * 0.8 + 0.2)) ** 0.7
            u, v = width / 2 + px + drift * 5 * k, base + 1 + 9 * k * k - (1 + size * 0.75) * math.sin(math.pi * k)
            c.ellipse(u, v + 1.4, max(1.2, r * 1.1), max(1, r * 0.62), tones[5])
            c.ellipse(u, v, max(1.2, r), max(1, r * 0.56), tones[7] if k < 0.62 else tones[6])
        for px, phase, way, high in drops:
            k = (turn * 2 + phase) % 1
            c.px(width / 2 + px + way * k, base + 2 - high * 4 * k * (1 - k), tones[7 if k < 0.7 else 6])
        frames.append(c)
    return {"fall": (16, frames)}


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


def rainbow():
    """An arch that stands on the ground with its right foot in the middle of the lower edge."""
    c = Canvas(720, 300)
    y, x = np.mgrid[0:300, 0:720]
    far = np.hypot((x - 180) / 180, (y - 300) / 290)
    bands = ["e06a6a", "ee9a5c", "f5d76e", "8fce7e", "6fb6de", "7f86d6", "b583cf"]
    for i, colour in enumerate(bands):
        outer = 1 - i * 0.022
        ring = (far <= outer) & (far > outer - 0.022)
        fade = np.clip((300 - y) / 26, 0, 1)
        c.a[ring, :3] = [int(colour[k:k + 2], 16) for k in (0, 2, 4)]
        c.a[ring, 3] = (np.round(fade * 6) / 6 * 120)[ring]
    return {"rainbow": (1, [c])}


def jar():
    """What stands at the end of a rainbow."""
    frames = []
    for f in range(6):
        c = Canvas(28, 30)
        c.ellipse(14, 27, 9, 2.2, "1c2a4a")
        c.a[c.a[..., 3] > 0, 3] = 70
        b = Canvas(28, 30)
        b.ellipse(14, 19, 8, 7.5, lambda nx, ny: ramp("brick", 0.62 - 0.3 * nx - 0.25 * ny)); b.rect(8, 10, 13, 3, "brick3"); b.rect(8, 12, 13, 1, "brick1")
        b.ellipse(14, 9, 5.5, 2.6, "gold2")
        for px, py in ((10, 8), (14, 7), (17, 9), (13, 9)):
            b.rect(px, py, 2, 1, "gold3")
        c.blit(b.outline())
        px, py = ((9, 6), (18, 4), (13, 3))[f // 2]
        if f % 2 == 0:
            c.px(px, py, "ffffff"); c.px(px - 1, py, "fff6c2"); c.px(px + 1, py, "fff6c2"); c.px(px, py - 1, "fff6c2"); c.px(px, py + 1, "fff6c2")
        else:
            c.px(px, py, "fff6c2")
        frames.append(c)
    return {"glint": (5, frames)}


def puddle():
    """What the rain leaves behind: a bit of sky in a hollow."""
    rng = np.random.default_rng(7)
    frames = []
    for rx, ry in ((17, 6), (12, 5), (21, 7), (9, 4), (15, 7)):
        c = Canvas(52, 22)
        turns = rng.uniform(0, 6.28, 3)
        for y in range(22):
            for x in range(52):
                nx, ny = (x - 25.5) / rx, (y - 10.5) / ry
                a = np.arctan2(ny, nx)
                edge = 0.86 + 0.13 * np.sin(2 * a + turns[0]) + 0.09 * np.sin(3 * a + turns[1]) + 0.05 * np.sin(5 * a + turns[2])
                far = np.hypot(nx, ny) / edge
                if far > 1:
                    continue
                rim = far > 1 - 1.3 / ry
                if rim:
                    c.px(x, y, "4a5a78" if ny < 0 else "cfe6ee", 120 if ny < 0 else 150)
                else:
                    c.px(x, y, "8fb6cc" if ny > 0.1 else "6f97b4", 165)
        for dx, dy, w in ((-0.4, -0.25, 6), (0.15, 0.3, 4)):
            for i in range(w):
                c.px(26 + dx * rx + i, 11 + dy * ry, "eaf6f8", 190)
        frames.append(c)
    return {"puddle": (1, frames)}


def seed_fluff():
    """A dandelion seed on its way."""
    frames = []
    for f in range(4):
        c = Canvas(9, 11)
        lean = (0, 1, 0, -1)[f]
        c.line(4, 4, 4 - lean, 9, "b9a98a"); c.px(4 - lean, 9, "7e5a3a"); c.px(4 - lean, 10, "7e5a3a")
        for x, y in ((1, 2), (2, 1), (4, 0), (6, 1), (7, 2), (3, 3), (5, 3), (4, 2)):
            c.px(x + lean * (y < 2), y, "ffffff", 235)
        frames.append(c)
    return {"drift": (5, frames)}


def loose_leaf():
    """A leaf that tumbles through the air."""
    out = {}
    for tag, dark, light in (("green", "437a3f", "9cc552"), ("gold", "c07a2c", "f0c05a"), ("red", "8f3a2f", "de7a4a")):
        frames = []
        for rows in (("..ba", ".bba", "ab..", "a..."), ("....", "abba", ".bb.", "...."), ("a...", "bb..", ".bba", "...b"), (".b..", ".ba.", ".ba.", "..a.")):
            c = Canvas(6, 6)
            c.ascii(1, 1, rows, {"a": dark, "b": light})
            frames.append(c)
        out[tag] = (9, frames)
    return out


NATURE = {
    "puddle": puddle, "seed_fluff": seed_fluff, "loose_leaf": loose_leaf,
    "rainbow": rainbow, "jar": jar,
    "mushrooms": mushrooms, "lily": lily,
    "ripple": ripple, "waterfall": waterfall, "butterfly": butterfly, "bird": bird, "hen": hen, "duck": duck, "fog": fog,
    "cloud_shadow": cloud_shadow,
}
