"""Things that give each part of the valley its own face."""
import math
import random

from nature import _canopy, _shadow
from px import Canvas, ramp, steam
from town import GLOW, TAU, _beam, _planks, _shingles, _window


def birch_tree():
    """White bark, airy crown."""
    def frame(f, n):
        t = TAU * f / n
        c = Canvas(64, 96)
        _shadow(c, 32, 90, 16, 4)
        tr = Canvas(64, 96)
        rnd = random.Random(5)
        for y in range(34, 91):
            half = 2.4 + 1.4 * max(0, (y - 82) / 8)
            for x in range(int(-half), int(half) + 1):
                tr.px(32 + x, y, "cream4" if x < 0 else "stone5" if x < 2 else "stone3")
        for _ in range(12):
            y, w = 40 + rnd.randrange(46), rnd.randrange(1, 4)
            tr.rect(30 + rnd.randrange(3), y, w, 1, "stone0")
        tr.line(32, 54, 21, 42, "stone5"); tr.line(33, 58, 43, 45, "stone4")
        c.blit(tr.outline("stone0"))
        rnd = random.Random(8)
        blobs = [(32, 16, 12), (22, 25, 11), (42, 26, 11), (31, 32, 13), (17, 38, 9), (47, 39, 9), (25, 45, 9), (40, 47, 8)]
        moved = [(round(x + rnd.randint(-1, 1) + math.sin(t + i * 0.8) * (1.8 - y / 50)), round(y + 0.6 * math.sin(t + i * 1.7)), r) for i, (x, y, r) in enumerate(blobs)]
        _canopy(c, moved, "birch", 12)
        return c
    return {"sway": (6, [frame(f, 8) for f in range(8)])}


def stump():
    c = Canvas(28, 24)
    _shadow(c, 14, 20, 11, 3)
    b = Canvas(28, 24)
    for y in range(9, 20):
        half = 7 + max(0, y - 15) * 0.5
        for x in range(int(14 - half), int(14 + half) + 1):
            b.px(x, y, "wood1" if (x * 3 + y) % 5 == 0 else "wood2" if x > 15 else "wood3")
    b.ellipse(14, 9, 7.6, 3.4, "wood4"); b.ellipse(14, 9, 5, 2.2, "wood5"); b.ellipse(14, 9, 2.4, 1.1, "wood4")
    c.blit(b.outline())
    c.rect(5, 17, 4, 2, "leaf3"); c.rect(18, 15, 4, 2, "leaf3"); c.px(6, 16, "leaf4")
    return {"stump": (1, [c])}


def log():
    c = Canvas(56, 26)
    _shadow(c, 28, 22, 24, 3)
    b = Canvas(56, 26)
    for x in range(6, 48):
        for y in range(8, 20):
            k = (y - 8) / 12
            b.px(x, y + (1 if x > 40 else 0), "wood4" if k < 0.18 else "wood3" if k < 0.5 else "wood2" if k < 0.8 else "wood1")
        if x % 7 == 0:
            b.rect(x, 10 + x % 5, 4, 1, "wood1")
    b.ellipse(48, 14.5, 4.4, 6.2, "wood4"); b.ellipse(48, 14.5, 2.6, 4, "wood5"); b.ellipse(48, 14.5, 1.2, 2, "wood3")
    b.rect(20, 3, 4, 6, "wood2"); b.rect(20, 3, 1, 6, "wood3")
    c.blit(b.outline())
    rnd = random.Random(3)
    for i in range(16):
        x = 8 + rnd.randrange(28)
        c.rect(x, 8 + rnd.randrange(3), 3, 1, "leaf3" if i % 3 else "leaf4")
    for x, y in ((14, 17), (17, 18), (30, 18)):
        c.rect(x, y, 3, 1, "gold2"); c.px(x + 1, y + 1, "cream3")
    return {"log": (1, [c])}


FORAGE = ("wood", "stone", "flower", "berry", "glowcap", "clay", "kaolin")


def forage():
    """Finds lying around. A glint travels over each of them."""
    out = {}
    for name in FORAGE:
        frames = []
        for f in range(12):
            c = Canvas(28, 24)
            _shadow(c, 14, 20, 9, 2.4)
            b = Canvas(28, 24)
            s = math.sin(TAU * f / 12)
            if name == "wood":
                for (x0, y0, x1, y1, hi) in ((5, 18, 21, 12, "wood4"), (8, 12, 22, 18, "wood5"), (6, 15, 19, 18, "wood4")):
                    for d in range(3):
                        b.line(x0, y0 + d, x1, y1 + d, (hi, "wood3", "wood1")[d])
                b.line(15, 13, 18, 8, "wood3"); b.rect(18, 6, 3, 2, "leaf4")
            elif name == "stone":
                for x, y, rx, ry in ((9, 16, 5, 4), (18, 17, 5, 3.4), (14, 12, 5, 4)):
                    b.ellipse(x, y, rx, ry, lambda nx, ny: ramp("stone", 0.66 - 0.2 * nx - 0.38 * ny))
            elif name == "flower":
                for i, (x, y, col) in enumerate(((8, 10, "bloom3"), (13, 7, "gold2"), (18, 10, "9d8fe0"), (11, 13, "cream4"), (17, 14, "red3"))):
                    x += round(s * 0.8)
                    b.line(14, 20, x, y, "leaf2"); b.rect(x - 1, y, 3, 1, col); b.rect(x, y - 1, 1, 3, col); b.px(x, y, "gold3" if col != "gold2" else "wood2")
                b.rect(11, 17, 2, 1, "leaf4"); b.rect(16, 18, 2, 1, "leaf3")
            elif name == "berry":
                _canopy(b, [(9, 14, 6), (18, 14, 6), (14, 11, 6)], "leaf", 3)
                for x, y in ((7, 13), (11, 16), (12, 9), (16, 12), (19, 15), (21, 12), (15, 17)):
                    b.rect(x, y, 2, 2, "bloom0"); b.px(x, y, "bloom2")
            elif name == "glowcap":
                for x, y, r in ((9, 13, 4), (17, 11, 5), (21, 16, 3)):
                    b.rect(x - 1, y, 2, 20 - y, "cream3")
                    for j in range(-r, 1):
                        w = math.sqrt(r * r - j * j)
                        for i in range(int(-w), int(w) + 1):
                            b.px(x + i, y + j, "water5" if i + j < -r * 0.5 else "water4" if i < r * 0.5 else "water3")
            else:
                pal = "dirt" if name == "clay" else "stone"
                b.ellipse(14, 16, 10, 5.4, lambda nx, ny: ramp(pal, 0.5 - 0.18 * nx - 0.36 * ny) if name == "clay" else ("ffffff" if ny + nx < -0.6 else "cream4" if ny < 0.1 else "stone5"))
                b.ellipse(11, 11, 5, 4, lambda nx, ny: ("dirt3" if ny < 0 else "dirt1") if name == "clay" else ("ffffff" if ny < 0 else "e6e4de"))
                b.line(17, 12, 21, 15, "dirt0" if name == "clay" else "stone3"); b.line(8, 17, 12, 19, "dirt0" if name == "clay" else "stone3")
            c.blit(b.outline("pine0" if name == "berry" else "ink"))
            if f < 5:
                x, y = 7 + f * 3, 15 - f * 2
                for d in range(-1 - (f == 2), 2 + (f == 2)):
                    c.px(x + d, y, "ffffff"); c.px(x, y + d, "ffffff")
            if name == "glowcap":
                for i in range(3):
                    k = (f / 12 + i / 3) % 1
                    c.px(8 + i * 6 + math.sin(k * 6 + i), 10 - k * 9, "d6f3ea", int(220 * (1 - k)))
            frames.append(c)
        out[name] = (8, frames)
    return out


def house(pal, wall, door, seed):
    """Small village house."""
    def make():
        frames = []
        for f in range(4):
            c = Canvas(112, 128)
            _shadow(c, 56, 121, 50, 5)
            b = Canvas(112, 128)
            b.rect(20, 14, 10, 30, "stone2"); b.rect(18, 12, 14, 4, "stone3"); b.rect(18, 12, 14, 1, "stone5")
            b.rect(12, 64, 88, 56, wall)
            rnd = random.Random(seed)
            for _ in range(26):
                b.rect(14 + rnd.randrange(80), 70 + rnd.randrange(38), 5, 1, "cream4")
            b.rect(12, 110, 88, 10, "stone2")
            for i in range(0, 88, 8):
                b.rect(12 + i, 110 + (i // 8 % 2) * 5, 7, 4, "stone3"); b.rect(12 + i, 110 + (i // 8 % 2) * 5, 7, 1, "stone4")
            for x in (12, 95):
                _beam(b, x, 64, 5, 46)
            _beam(b, 12, 88, 88, 3)
            _shingles(b, 2, 26, 108, 42, pal, lambda k: round(15 * (1 - k)), seed)
            _beam(b, 15, 22, 82, 5)
            c.blit(b.outline())
            c.rect(12, 68, 88, 2, "wood0"); c.rect(12, 70, 88, 2, "cream1")
            d = Canvas(112, 128)
            x = 24 if seed % 2 else 68
            d.rect(x, 88, 18, 32, f"{door}2"); d.rect(x, 88, 18, 1, f"{door}3"); d.rect(x + 6, 88, 1, 32, f"{door}1"); d.rect(x + 12, 88, 1, 32, f"{door}1"); d.rect(x + 14, 104, 2, 2, "gold3")
            c.blit(d.outline())
            c.rect(x - 3, 119, 24, 3, "stone4")
            _window(c, 62 if seed % 2 else 24, 90, 26, 14, f, True)
            _window(c, 50, 48, 12, 9, f)
            steam(c, 25, 11, 10, f / 4, 0.2, "d8cfd6", width=2)
            frames.append(c)
        return {"idle": (4, frames)}
    return make


def fountain():
    frames = []
    for f in range(8):
        c = Canvas(84, 72)
        _shadow(c, 42, 64, 38, 7)
        b = Canvas(84, 72)
        b.ellipse(42, 54, 37, 13, "stone1"); b.ellipse(42, 50, 37, 13, "stone4"); b.ellipse(42, 50, 33, 10.6, "stone2"); b.ellipse(42, 51, 32, 10, "water2")
        for i in range(12):
            a = TAU * i / 12
            b.px(42 + 35 * math.cos(a), 50 + 12 * math.sin(a), "stone2")
        c.blit(b.outline())
        for i in range(3):
            r = ((f / 8 + i / 3) % 1)
            for d in range(0, 360, 6):
                x, y = 42 + (8 + 22 * r) * math.cos(math.radians(d)), 51 + (3 + 6 * r) * math.sin(math.radians(d))
                c.px(x, y, "water4", int(230 * (1 - r)))
        p = Canvas(84, 72)
        p.rect(39, 26, 7, 26, "stone3"); p.rect(39, 26, 2, 26, "stone5"); p.rect(44, 26, 2, 26, "stone1")
        p.ellipse(42, 26, 14, 5, "stone2"); p.ellipse(42, 24, 14, 5, "stone4"); p.ellipse(42, 24, 11, 3.4, "water3"); p.rect(40, 14, 5, 9, "stone4"); p.ellipse(42, 13, 3.4, 3, "stone5")
        c.blit(p.outline())
        for side in (-1, 1):
            for i in range(8):
                k = (f / 8 + i / 8) % 1
                c.rect(int(42 + side * (2 + 9 * k)), int(11 - 8 * math.sin(k * math.pi) + 12 * k), 1, 2, "water5" if i % 2 else "ffffff")
                c.rect(int(42 + side * (12 + 6 * k)), int(27 + 22 * k * k), 2, 2, "water5" if i % 3 else "water4")
        frames.append(c)
    return {"splash": (12, frames)}


def workshop():
    """Open carpenter's shed with a saw bench inside."""
    c = Canvas(148, 128)
    _shadow(c, 74, 121, 68, 5)
    b = Canvas(148, 128)
    _planks(b, 10, 54, 128, 44, 2, 9, seed=4)
    _beam(b, 10, 52, 128, 4)
    for x in (22, 40, 58):
        b.rect(x, 62, 3, 14, "wood4")
    b.rect(20, 60, 50, 2, "wood0")
    b.rect(20, 66, 7, 8, "metal3"); b.rect(20, 66, 7, 1, "metal5"); b.rect(38, 70, 8, 5, "metal2"); b.rect(56, 64, 7, 3, "metal3")
    for i in range(16):
        b.rect(84 + i * 2, 72 + i // 3, 2, 9 - i // 3, "metal3"); b.px(84 + i * 2, 81, "metal1")
    b.rect(80, 71, 6, 9, "wood4")
    for x in (8, 132):
        _beam(b, x, 50, 8, 71)
    _shingles(b, 0, 6, 148, 46, "amber", lambda k: round(10 * (1 - k)), 6)
    _beam(b, 9, 2, 130, 5)
    c.blit(b.outline())
    c.rect(1, 50, 146, 4, "wood2"); c.rect(1, 50, 146, 1, "wood4"); c.rect(16, 56, 116, 3, "wood0")
    return {"shed": (1, [c])}


def workbench():
    c = Canvas(72, 48)
    _shadow(c, 36, 43, 32, 4)
    b = Canvas(72, 48)
    b.rect(4, 18, 64, 9, "wood4"); b.rect(4, 18, 64, 2, "wood5"); b.rect(4, 26, 64, 2, "wood1")
    for x in (7, 59):
        b.rect(x, 27, 6, 16, "wood2"); b.rect(x, 27, 2, 16, "wood3")
    b.rect(13, 34, 46, 3, "wood2")
    b.rect(62, 14, 8, 8, "iron2"); b.rect(62, 14, 8, 1, "iron4")
    c.blit(b.outline())
    p = Canvas(72, 48)
    p.rect(14, 12, 32, 6, "wood5"); p.rect(14, 12, 32, 1, "cream3"); p.rect(14, 17, 32, 1, "wood3")
    for x in (20, 29, 38):
        p.rect(x, 14, 5, 1, "wood4")
    c.blit(p.outline())
    h = Canvas(72, 48)
    h.rect(46, 8, 3, 11, "wood3"); h.rect(43, 6, 9, 4, "metal2"); h.rect(43, 6, 9, 1, "metal4")
    c.blit(h.outline())
    rnd = random.Random(2)
    for _ in range(16):
        c.rect(6 + rnd.randrange(58), 40 + rnd.randrange(5), 2, 1, "wood5" if rnd.random() < 0.6 else "wood4")
    return {"bench": (1, [c])}


def woodpile():
    c = Canvas(60, 40)
    _shadow(c, 30, 36, 27, 3)
    b = Canvas(60, 40)
    for row, n in enumerate((6, 5, 4)):
        for i in range(n):
            x, y = 8 + row * 4.5 + i * 9, 31 - row * 8
            b.ellipse(x, y, 4.6, 4.4, "wood1"); b.ellipse(x, y, 3.8, 3.6, "wood4"); b.ellipse(x, y, 2.2, 2, "wood5"); b.px(x, y, "wood2")
    return {"pile": (1, [c.blit(b.outline())])}


def kiln():
    out = {}
    for tag, n in (("cold", 1), ("fire", 8)):
        frames = []
        for f in range(n):
            c = Canvas(76, 92)
            _shadow(c, 38, 86, 34, 5)
            b = Canvas(76, 92)
            rnd = random.Random(6)
            b.rect(32, 4, 13, 26, "9c4a3c")
            for y in range(4, 30, 5):
                b.rect(32, y + 4, 13, 1, "5c2a24"); b.rect(35 + (y // 5 % 2) * 5, y, 1, 4, "5c2a24")
            b.rect(30, 2, 17, 4, "stone3"); b.rect(30, 2, 17, 1, "stone5")
            for y in range(24, 87):
                k = (y - 24) / 62
                half = 31 * min(1, math.sin(min(1, k * 1.7 + 0.1) * math.pi / 2) ** 0.8)
                for x in range(int(-half), int(half) + 1):
                    row = (y - 24) // 6
                    joint = (y - 24) % 6 == 5 or (x + 40 + (row % 2) * 6) % 12 == 0
                    tone = random.Random(row * 97 + (x + 40 + (row % 2) * 6) // 12).choice(("a85543", "b5634c", "9c4a3c"))
                    lit = -x / 31 - k * 0.4
                    b.px(38 + x, y, "6e3530" if joint else tone if lit > -0.6 else "8f4238")
            c.blit(b.outline())
            c.ellipse(38, 74, 13, 14, "ink"); c.rect(25, 74, 27, 13, "ink")
            if tag == "fire":
                for i in range(9):
                    x = 27 + i * 2.7
                    h = 9 + 5 * math.sin(TAU * f / 8 + i * 1.9) + (4 if 2 < i < 6 else 0)
                    c.rect(int(x), int(86 - h), 3, int(h), "fire0"); c.rect(int(x), int(86 - h * 0.7), 3, int(h * 0.7), "fire1"); c.rect(int(x) + 1, int(86 - h * 0.4), 2, int(h * 0.4), "fire2")
                steam(c, 37, 3, 3, f / 8, 0, "d8cfd6", width=3)
            else:
                c.rect(28, 76, 21, 2, "iron3"); c.rect(28, 82, 21, 1, "iron2")
                for i in range(5):
                    c.rect(29 + i * 4, 84, 3, 2, "wood1")
            for i in range(7):
                a = math.pi + i * math.pi / 6
                c.rect(int(37 + 15 * math.cos(a)), int(73 + 15 * math.sin(a)), 3, 3, "c98a6a")
            frames.append(c)
        out[tag] = (10, frames)
    return out


def potters_wheel():
    out = {}
    for tag, n in (("still", 1), ("spin", 6)):
        frames = []
        for f in range(n):
            c = Canvas(56, 52)
            _shadow(c, 28, 47, 24, 4)
            b = Canvas(56, 52)
            for x in (8, 43):
                b.rect(x, 24, 5, 23, "wood2"); b.rect(x, 24, 1, 23, "wood4")
            b.rect(6, 22, 44, 5, "wood4"); b.rect(6, 22, 44, 1, "wood5"); b.rect(26, 27, 4, 14, "iron3")
            b.ellipse(28, 41, 17, 4.6, "stone2"); b.ellipse(28, 40, 17, 4.6, "stone4")
            b.ellipse(28, 19, 14, 4.4, "stone1"); b.ellipse(28, 17, 14, 4.4, "stone4")
            c.blit(b.outline())
            for i in range(3):
                a = TAU * (f / 6 / 3 + i / 3)
                c.px(28 + 11 * math.cos(a), 17 + 3.4 * math.sin(a), "stone2"); c.px(28 + 13 * math.cos(a), 40 + 3.4 * math.sin(a), "stone2")
            p = Canvas(56, 52)
            for y in range(6, 18):
                half = 6 - 1.6 * math.sin((y - 6) / 11 * math.pi) + (1 if y == 6 else 0)
                for x in range(int(-half), int(half) + 1):
                    p.px(28 + x, y, "dirt4" if x < -half * 0.4 else "dirt2" if x > half * 0.45 else "dirt3")
            p.ellipse(28, 6, 5, 1.6, "dirt1")
            c.blit(p.outline())
            c.rect(41, 16, 7, 6, "water4"); c.rect(41, 15, 7, 1, "wood1"); c.rect(41, 17, 1, 5, "ffffff")
            frames.append(c)
        out[tag] = (12, frames)
    return out


def pot_shelf():
    """Drying pots on a tall rack."""
    c = Canvas(72, 72)
    _shadow(c, 36, 67, 32, 4)
    b = Canvas(72, 72)
    b.rect(6, 6, 60, 60, "wood1")
    for x in (4, 64):
        b.rect(x, 4, 4, 63, "wood3"); b.rect(x, 4, 1, 63, "wood5")
    for y in (22, 42, 62):
        b.rect(4, y, 64, 4, "wood4"); b.rect(4, y, 64, 1, "wood5"); b.rect(4, y + 3, 64, 1, "wood2")
    c.blit(b.outline())
    rnd = random.Random(8)
    for y in (22, 42, 62):
        x = 10
        while x < 58:
            w, h, pal = rnd.randrange(6, 11), rnd.randrange(7, 13), rnd.choice(("dirt", "stone", "bloom", "blue", "dirt"))
            n = 2 if pal == "blue" else 4
            for j in range(h):
                half = w / 2 * (0.72 + 0.28 * math.sin(j / h * math.pi))
                for i in range(int(-half), int(half) + 1):
                    c.px(int(x + w / 2) + i, y - 1 - j, f"{pal}{n - (1 if i > half * 0.3 else 0)}")
            c.rect(int(x + w / 2 - w * 0.36), y - h - 1, int(w * 0.72), 1, "ink")
            x += w + rnd.randrange(2, 6)
    return {"rack": (1, [c])}


def scarecrow():
    frames = []
    for f in range(8):
        c = Canvas(44, 60)
        _shadow(c, 22, 56, 9, 2.5)
        s = math.sin(TAU * f / 8)
        b = Canvas(44, 60)
        b.rect(21, 26, 3, 30, "wood2"); b.rect(5, 25, 34, 3, "wood3")
        for y in range(23, 42):
            half = 8 + (y - 23) * 0.12
            for x in range(int(-half), int(half) + 1):
                b.px(22 + x + (round(s) if y > 36 else 0), y, "blue1" if (x + y) % 6 in (0, 1) else "blue2" if x < 3 else "3d5a94")
        for side in (-1, 1):
            b.rect(22 + side * 13 - 4, 23, 9, 6 + (1 if s * side > 0 else 0), "blue2" if side < 0 else "blue1")
            for i in range(3):
                b.rect(22 + side * (17 + i) - 1, 24 + i * 2, 3, 1, "gold2")
        b.ellipse(22, 16, 7, 6.5, lambda nx, ny: ramp("dirt", 0.8 - 0.25 * nx - 0.15 * ny))
        b.rect(9, 11, 27, 2, "gold1"); b.rect(15, 5, 14, 6, "gold2"); b.rect(15, 10, 14, 1, "red2")
        c.blit(b.outline())
        c.px(19, 16, "ink"); c.px(25, 16, "ink"); c.rect(19, 19, 7, 1, "wood1"); c.px(20, 20, "wood1"); c.px(24, 20, "wood1"); c.rect(17, 18, 1, 1, "red4"); c.rect(27, 18, 1, 1, "red4")
        frames.append(c)
    return {"sway": (6, frames)}


def hay():
    c = Canvas(40, 32)
    _shadow(c, 20, 28, 18, 3)
    b = Canvas(40, 32)
    rnd = random.Random(1)
    b.rect(4, 8, 32, 20, "gold2")
    for _ in range(90):
        x, y = 4 + rnd.randrange(29), 8 + rnd.randrange(20)
        b.rect(x, y, 3, 1, rnd.choice(("gold3", "gold1", "amber4", "gold3")))
    b.rect(4, 8, 32, 2, "gold3"); b.rect(12, 8, 2, 20, "red2"); b.rect(26, 8, 2, 20, "red2")
    return {"bale": (1, [c.blit(b.outline())])}


def coop():
    c = Canvas(72, 68)
    _shadow(c, 36, 62, 32, 4)
    b = Canvas(72, 68)
    for x in (12, 54):
        b.rect(x, 48, 5, 14, "wood2")
    _planks(b, 9, 26, 54, 26, 3, 7, seed=9)
    _shingles(b, 2, 6, 68, 22, "red", lambda k: round(9 * (1 - k)), 4)
    c.blit(b.outline())
    c.rect(29, 33, 15, 18, "ink"); c.rect(30, 34, 13, 17, "wood0"); c.rect(31, 47, 11, 4, "gold2"); c.rect(33, 46, 4, 1, "gold3")
    r = Canvas(72, 68)
    for i in range(11):
        r.rect(30 + i // 5, 51 + i, 13, 1, "wood4" if i % 3 else "wood2")
    c.blit(r.outline())
    _window(c, 14, 36, 9, 7)
    return {"coop": (1, [c])}


def laundry():
    frames = []
    for f in range(8):
        c = Canvas(96, 60)
        b = Canvas(96, 60)
        for x in (6, 87):
            _shadow(c, x + 1, 56, 5, 2)
            b.rect(x, 10, 3, 46, "wood3"); b.rect(x, 10, 1, 46, "wood5"); b.rect(x - 3, 10, 9, 2, "wood3")
        c.blit(b.outline())
        for x in range(8, 88):
            c.px(x, 13 + 3 * math.sin((x - 8) / 80 * math.pi), "cream2")
        for x0, w, h, hi, lo in ((16, 17, 24, "cream4", "cream2"), (39, 13, 19, "red3", "red2"), (58, 21, 21, "water4", "water3")):
            l = Canvas(96, 60)
            for x in range(w):
                wave = math.sin(TAU * f / 8 + (x0 + x) * 0.28)
                for y in range(h + round(1.4 * wave * 1)):
                    l.px(x0 + x + round(wave * y / h * 1.5), 16 + y, lo if wave < -0.2 else hi)
            c.blit(l.outline())
            c.rect(x0 + 2, 14, 2, 4, "wood4"); c.rect(x0 + w - 4, 14, 2, 4, "wood4")
        frames.append(c)
    return {"flutter": (7, frames)}


def mailbox():
    c = Canvas(24, 34)
    _shadow(c, 12, 31, 7, 2)
    b = Canvas(24, 34)
    b.rect(11, 16, 3, 15, "wood2"); b.rect(5, 8, 15, 9, "red2"); b.rect(5, 6, 15, 3, "red3"); b.rect(7, 5, 11, 1, "red3"); b.rect(5, 6, 2, 11, "red3"); b.rect(20, 4, 1, 6, "gold2"); b.rect(20, 4, 3, 3, "gold2")
    c.blit(b.outline())
    c.rect(9, 11, 7, 1, "red0")
    return {"box": (1, [c])}


def veg_bed():
    out = []
    for kind in range(3):
        c = Canvas(64, 34)
        b = Canvas(64, 34)
        b.rect(3, 11, 58, 20, "wood2"); b.rect(3, 11, 58, 1, "wood5"); b.rect(3, 26, 58, 5, "wood3"); b.rect(3, 26, 58, 1, "wood4"); b.rect(6, 14, 52, 12, "wood0")
        c.blit(b.outline())
        rnd = random.Random(kind)
        for i in range(7):
            x, y = 9 + i * 7, 21 + (i % 2) * 3
            if kind == 0:
                c.ellipse(x + 1, y, 3.6, 3, lambda nx, ny: "leaf4" if nx + ny < 0 else "leaf2"); c.px(x, y - 1, "leaf5")
            elif kind == 1:
                c.rect(x, y - 1, 3, 3, "fire1"); c.line(x + 1, y - 2, x - 1, y - 7, "leaf3"); c.line(x + 1, y - 2, x + 3, y - 7, "leaf4"); c.line(x + 1, y - 2, x + 1, y - 9, "leaf3")
            else:
                c.line(x + 1, y + 1, x + 1, y - 8, "leaf2"); c.rect(x, y - 4, 3, 1, "leaf4"); c.rect(x - 1 + rnd.randrange(2), y - 7, 3, 3, "red3"); c.px(x, y - 7, "red4")
        out.append(c)
    return {"beds": (1, out)}


def ruin():
    out = []
    for kind, (w, h) in enumerate(((20, 58), (22, 34), (60, 60))):
        c = Canvas(72, 72)
        _shadow(c, 36, 67, w / 2 + 6, 3.5)
        b = Canvas(72, 72)
        if kind < 2:
            top = 67 - h
            for y in range(top + (0 if kind == 0 else 4), 62):
                for x in range(-7, 8):
                    b.px(36 + x, y, "stone5" if x < -4 else "stone4" if x < 1 else "stone3" if x < 5 else "stone2") if (x + 7) % 4 else b.px(36 + x, y, "stone2")
            b.rect(26, 61, 21, 6, "stone3"); b.rect(26, 61, 21, 1, "stone5")
            if kind == 0:
                b.rect(25, top - 1, 23, 6, "stone4"); b.rect(25, top - 1, 23, 1, "stone5")
            else:
                for x in range(-7, 8):
                    b.rect(36 + x, top + 1 + (x * x * 7) % 5, 1, 5, "stone4")
        else:
            for y in range(8, 67):
                for x in range(8, 65):
                    nx = abs(x - 36) / 16
                    inside = abs(x - 36) < 16 and (y > 30 or nx * nx + ((30 - y) / 15) ** 2 < 1)
                    if inside or (x > 50 and y < 14 + (x - 50) * 1.4):
                        continue
                    row = y // 8
                    joint = y % 8 == 7 or (x + (row % 2) * 6) % 13 == 0
                    b.px(x, y, "stone1" if joint else ("stone3", "stone4", "stone3")[(row * 3 + (x + (row % 2) * 6) // 13) % 3])
        c.blit(b.outline("stone0"))
        rnd = random.Random(kind + 3)
        ys, xs = (b.a[..., 3] > 0).nonzero()
        for _ in range(46 if kind == 2 else 20):
            i = rnd.randrange(len(xs))
            c.rect(int(xs[i]), int(ys[i]), 3, 2, "leaf3" if rnd.random() < 0.7 else "leaf4"); c.px(int(xs[i]) + 1, int(ys[i]) + 2, "leaf1")
        out.append(c)
    return {"ruins": (1, out)}


RUNES = (  # carved one above the other
    ("..#..", ".#.#.", "#...#", ".#.#.", "..#.."),
    ("#...#", ".#.#.", "..#..", "..#..", "..#.."),
    (".###.", "#...#", "#.#.#", "#..##", ".#..."),
)


def standing_stone():
    """Waystone. Dark until its place is found, then the runes breathe light."""
    h = 34
    marks = {(14 + i, 15 + r * 8 + j) for r, rune in enumerate(RUNES) for j, row in enumerate(rune) for i, ch in enumerate(row) if ch == "#"}
    out = {}
    for name, n in (("dark", 1), ("lit", 8)):
        frames = []
        for f in range(n):
            glow = 0.5 + 0.5 * math.sin(TAU * f / 8)
            c = Canvas(32, 48)
            _shadow(c, 16, 44, 10, 3)
            b = Canvas(32, 48)
            for y in range(44 - h, 45):
                k = (y - 44 + h) / h
                half = 6 + 3 * k + math.sin(k * 5 + 1) * 0.8 - (3 if k < 0.08 else 0)
                for x in range(int(-half), int(half) + 1):
                    t = 0.62 - 0.28 * x / half - 0.18 * k + (0.1 if (x * 5 + y * 3) % 11 == 0 else 0)
                    d = min(math.hypot(16 + x - mx, y - my) for mx, my in marks) if name == "lit" else 9
                    if d < 1.6 + 1.1 * glow:  # light spilling onto the stone
                        b.px(16 + x, y, "water2" if d < 1.5 else "water1" if t > 0.3 else "teal1")
                    else:
                        b.px(16 + x, y, ramp("slate", t))
            c.blit(b.outline())
            for x, y in marks:
                c.px(x, y, "slate1" if name == "dark" else "ffffff" if glow > 0.72 else "water5" if glow > 0.3 else "water4")
            c.rect(9, 41, 5, 2, "leaf3"); c.rect(19, 42, 4, 2, "leaf3")
            if name == "lit":
                c.px(10, 41, "leaf5"); c.px(20, 42, "leaf5")
                for i in range(6):
                    k = (f / 8 + i / 6) % 1
                    x, y = 16 + ((i * 7) % 5 - 2) * 5.2 + 1.6 * math.sin(k * 7 + i), 38 - (i * 5) % 9 - 27 * k
                    c.px(x, y, "ffffff" if k < 0.5 else "water5", int(255 * (1 - k * 0.8)))
                    if k < 0.65:
                        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                            c.px(x + dx, y + dy, "water4", int(150 * (1 - k)))
            frames.append(c)
        out[name] = (6, frames)
    return out


def boat():
    frames = []
    for f in range(8):
        c = Canvas(64, 40)
        dy = round(0.8 * math.sin(TAU * f / 8))
        b = Canvas(64, 40)
        for y in range(14):
            half = 28 - max(0, y - 4) * 0.9 - (2 - y) * 2 * (y < 2)
            b.rect(int(32 - half), 18 + y + dy, int(half * 2), 1, "teal3" if y < 2 else "teal2" if y < 8 else "teal1")
        b.ellipse(32, 20 + dy, 24, 4, "wood1"); b.rect(18, 18 + dy, 5, 5, "wood3"); b.rect(38, 18 + dy, 5, 5, "wood3")
        c.blit(b.outline())
        c.line(20, 12 + dy, 48, 24 + dy, "wood4"); c.line(20, 13 + dy, 48, 25 + dy, "wood2")
        for i in range(4):
            c.rect(8 + i * 13 + (f + i) % 4, 33 + i % 2, 7, 1, "water5")
        frames.append(c)
    return {"bob": (5, frames)}


VALLEY = {
    "birch_tree": birch_tree, "stump": stump, "log": log, "forage": forage, "house_blue": house("slate", "cream3", "red", 3), "house_green": house("teal", "cream2", "amber", 4),
    "house_red": house("red", "cream3", "teal", 7), "fountain": fountain, "workshop": workshop, "workbench": workbench, "woodpile": woodpile, "kiln": kiln,
    "potters_wheel": potters_wheel, "pot_shelf": pot_shelf, "scarecrow": scarecrow, "hay": hay, "coop": coop, "laundry": laundry, "mailbox": mailbox, "veg_bed": veg_bed,
    "ruin": ruin, "standing_stone": standing_stone, "boat": boat,
}
