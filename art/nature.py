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


def _trunk(c, x, top, base, w):
    for y in range(top, base + 1):
        k = (y - top) / max(1, base - top)
        half = w / 2 + 2.4 * max(0, k - 0.72) / 0.28
        for i in range(int(-half), int(half) + 1):
            c.px(x + i, y, "wood1" if i > half * 0.35 else "wood3" if i < -half * 0.4 else "wood2")
        if y % 5 == 0:
            c.px(x, y, "wood0")
    c.px(x + 1, top + 6, "wood0"); c.px(x + 2, top + 6, "wood0")


def _shadow(c, cx, cy, rx, ry, alpha=80):
    s = Canvas(c.w, c.h)
    s.ellipse(cx, cy, rx, ry, "1c2a3a")
    s.a[s.a[:, :, 3] > 0, 3] = alpha
    c.blit(s)


def bent(draw, frames=7):
    """Pictures from bent all the way to the left to all the way to the right. The game picks one for the wind of the moment."""
    return WIND, [draw(math.pi * (f / (frames - 1) - 0.5)) for f in range(frames)]


def broadleaf(pal, seed):
    def frame(t):
        c = Canvas(72, 88)
        _shadow(c, 36, 82, 21, 5)
        t1 = Canvas(72, 88)
        _trunk(t1, 36, 46, 82, 7)
        t1.line(36, 58, 24, 46, "wood2"); t1.line(37, 60, 49, 48, "wood1")
        c.blit(t1.outline())
        rnd = random.Random(seed)
        blobs = [(36, 22, 15), (22, 30, 14), (50, 30, 14), (36, 36, 17), (17, 44, 12), (55, 44, 12), (28, 50, 12), (45, 51, 12)]
        moved = []
        for i, (x, y, r) in enumerate(blobs):
            x += rnd.randint(-2, 2); y += rnd.randint(-2, 2)
            sway = math.sin(t + i * 0.7) * (1.5 - y / 60)
            moved.append((round(x + sway), round(y + 0.6 * math.sin(t + i * 1.9)), r))
        _canopy(c, moved, pal, seed)
        return c
    return lambda: {"sway": bent(frame)}


def pine():
    def frame(t):
        c = Canvas(56, 100)
        _shadow(c, 28, 94, 16, 4)
        tr = Canvas(56, 100)
        _trunk(tr, 28, 74, 94, 5)
        c.blit(tr.outline())
        tiers = [(82, 25), (68, 22), (54, 18), (40, 14), (27, 10)]
        for i, (base, half) in enumerate(tiers):
            l = Canvas(56, 100)
            sway = round(math.sin(t - i * 0.5) * (0.3 + i * 0.35))
            height = 24
            for y in range(height):
                k = y / (height - 1)
                w = half * k ** 0.85
                jag = 2.2 * abs(((y * 0.42) % 1) - 0.5) * 2
                for x in range(int(-w - jag), int(w + jag) + 1):
                    drop = abs(x) * 0.16
                    v = 0.72 - 0.42 * k - 0.35 * x / max(6, half) + (0.16 if (x * 3 + y * 5) % 7 == 0 else 0)
                    if y > height - 4 and (x + i) % 5 in (1, 2):
                        continue
                    l.px(28 + x + sway, base - height + y + drop, ramp("pine", max(0.17, min(0.95, v))))
            c.blit(l.outline("pine0"))
        return c
    return {"sway": bent(frame)}


def bush():
    def frame(t):
        c = Canvas(40, 32)
        _shadow(c, 20, 28, 15, 3)
        s = math.sin(t)
        _canopy(c, [(12 + round(s), 17, 8), (28 + round(s), 17, 8), (20 + round(s * 1.2), 13, 9), (20, 21, 9)], "leaf", 5)
        for i, (x, y) in enumerate(((12, 15), (20, 9), (27, 16), (19, 20), (31, 21), (9, 22))):
            c.px(x + round(s), y, "bloom4"); c.px(x + 1 + round(s), y, "bloom3"); c.px(x + round(s), y + 1, "bloom2")
        return c
    return {"sway": bent(frame, 5)}


def tuft():
    out = {}
    for name, flower in (("grass", None), ("daisy", ("fffaea", "gold2")), ("poppy", ("e5735a", "5c1a2b")), ("bell", ("9d8fe0", "fbd0d6")), ("wheat", ("efcf9f", "cf9d68"))):
        def frame(t):
            c = Canvas(18, 18)
            s = math.sin(t)
            for i, (x, h, lean) in enumerate(((5, 7, -2), (7, 10, -1), (9, 12, 0), (11, 10, 1), (13, 7, 2))):
                if flower and i in (0, 4):
                    h -= 2
                for k in range(h):
                    u = k / h
                    c.px(x + (lean + s * 1.6) * u * u * 1.3, 16 - k, "leaf4" if u > 0.6 else "leaf3" if u > 0.25 else "leaf1")
            if flower:
                for x, h, lean in ((7, 10, -1), (9, 13, 0), (12, 9, 1)):
                    fx, fy = round(x + (lean + s * 1.6) * 1.3), 16 - h
                    for dx, dy in ((0, -1), (-1, 0), (1, 0), (0, 1)):
                        c.px(fx + dx, fy + dy, flower[0])
                    c.px(fx, fy, flower[1])
            return c
        out[name] = bent(frame, 5)
    return out


def reeds():
    def frame(t):
        c = Canvas(24, 32)
        s = math.sin(t)
        for i, (x, h) in enumerate(((4, 16), (7, 23), (11, 27), (14, 20), (18, 24), (20, 14))):
            lean = (i - 2.5) * 0.6 + s * 2
            for k in range(h):
                c.px(x + lean * (k / h) ** 2, 30 - k, "leaf3" if k > h * 0.4 else "leaf1")
            if h > 19:
                tx = x + lean
                for k in range(6):
                    c.px(tx, 30 - h + k, "wood2"); c.px(tx + 1, 30 - h + k, "wood1")
        return c
    return {"sway": bent(frame, 5)}


def rock():
    out = []
    for w, h, seed in ((22, 15, 1), (34, 22, 2), (16, 11, 3)):
        c = Canvas(40, 28)
        cx, cy = 20, 25 - h // 2
        _shadow(c, 20, 25, w / 2 + 2, 3)
        rnd = random.Random(seed)
        bumps = [rnd.uniform(0.86, 1.04) for _ in range(9)]
        l = Canvas(40, 28)
        for y in range(28):
            for x in range(40):
                nx, ny = (x - cx) / (w / 2), (y - cy) / (h / 2)
                a = (math.atan2(ny, nx) / TAU + 0.5) * 9
                r = bumps[int(a) % 9] * (1 - a % 1) + bumps[(int(a) + 1) % 9] * (a % 1)
                if math.hypot(nx, ny) < r:
                    facet = 0.12 if nx + ny * 0.4 < -0.1 else -0.12 if nx > 0.3 else 0
                    l.px(x, y, ramp("stone", max(0.2, min(0.95, 0.52 - 0.42 * ny - 0.12 * nx + facet))))
        for i in range(3):
            l.px(cx - 4 + i, cy + 2 + i, "stone1")
        for i in range(w // 3):
            l.px(cx - w // 4 + i, cy - h // 2 + 2 + (i % 2), "leaf3")
        out.append(c.blit(l.outline("stone0")))
    return {"rocks": (1, out)}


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


def wild_coffee():
    from sprites import _cherry, _leaf
    frames = []
    for f in range(8):
        c = Canvas(40, 40)
        s = math.sin(TAU * f / 8)
        _shadow(c, 20, 36, 11, 3)
        for k, (ang, ln) in enumerate(((-160, 14), (-20, 14), (-130, 15), (-50, 15), (-95, 15), (165, 11), (15, 11))):
            _leaf(c, 20, 30, math.radians(ang + s * 4), ln, 3.6, -1 if k > 4 else 0)
        for x, y in ((14, 24), (24, 22), (19, 17), (28, 28)):
            _cherry(c, x + round(s * 0.7), y, "gold")
        for i in range(3):
            k = (f / 8 + i / 3) % 1
            c.px(10 + i * 10, 26 - 22 * k, "ffe58a", int(255 * (1 - k)))
        frames.append(c)
    empty = Canvas(40, 40)
    _shadow(empty, 20, 36, 9, 3)
    _leaf(empty, 20, 34, math.radians(-150), 9, 2.6, -1); _leaf(empty, 20, 34, math.radians(-30), 9, 2.6, -1); _leaf(empty, 20, 34, math.radians(-90), 8, 2.4, 0)
    return {"ripe": (6, frames), "picked": (1, [empty])}


NATURE = {
    "oak": broadleaf("leaf", 1), "birch": broadleaf("leaf", 9), "blossom": broadleaf("bloom", 4), "maple": broadleaf("amber", 6),
    "pine": pine, "bush": bush, "tuft": tuft, "reeds": reeds, "rock": rock, "mushrooms": mushrooms, "lily": lily,
    "ripple": ripple, "waterfall": waterfall, "butterfly": butterfly, "bird": bird, "hen": hen, "duck": duck, "fog": fog,
    "cloud_shadow": cloud_shadow, "wild_coffee": wild_coffee,
}
