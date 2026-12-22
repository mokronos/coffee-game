"""Icons, frames, and the close-up of a coffee branch."""
import math
import random

from px import Canvas, ramp
from sprites import _leaf

TAU = 2 * math.pi


def panel():
    out = []
    for face, hi in (("5b3428", "6b3f30"), ("f3dfb8", "fbeccb")):
        c = Canvas(24, 24)
        c.rect(1, 0, 22, 24, "ink"); c.rect(0, 1, 24, 22, "ink")
        c.rect(1, 1, 22, 22, "wood3"); c.rect(1, 1, 22, 1, "wood5"); c.rect(1, 2, 1, 20, "wood4"); c.rect(1, 22, 22, 1, "wood1"); c.rect(22, 2, 1, 21, "wood2")
        c.rect(4, 4, 16, 16, "wood1"); c.rect(5, 5, 14, 14, face); c.rect(5, 5, 14, 1, _shade(face)); c.rect(5, 18, 14, 1, hi)
        for x, y in ((2, 2), (20, 2), (2, 20), (20, 20)):
            c.rect(x, y, 2, 2, "gold2"); c.px(x, y, "gold3")
        out.append(c)
    return {"frames": (1, out)}


def _shade(h):
    return "".join(f"{int(int(h[i:i + 2], 16) * 0.8):02x}" for i in (0, 2, 4))


def _bean(c, cx, cy, pal, r=4.5):
    c.ellipse(cx, cy, r, r * 0.76, lambda nx, ny: pal[2] if nx + ny < -0.5 else pal[1] if nx + ny < 0.6 else pal[0])
    for i in range(-3, 4):
        c.px(cx + i, cy + round(math.sin(i * 0.8)), pal[0])


BEANS = {"washed": ("c9a06a", "ecd0a8", "fffaea"), "green": ("5a7d3e", "93b05c", "c8dc8c"), "light": ("8a5228", "b9763d", "dca066"), "medium": ("4f2715", "7e4322", "a8672f"), "dark": ("20100e", "42221a", "6b3b28")}
VARIETY = {"valley": "leaf3", "cloud": "blue2", "ember": "fire0"}


def _heart(c, col, hi, x=0, y=0):
    for j, row in enumerate((".##.##.", "#######", "#######", ".#####.", "..###..", "...#...")):
        for i, ch in enumerate(row):
            if ch == "#":
                c.px(x + 4 + i, y + 5 + j, col)
    c.rect(x + 5, y + 6, 2, 1, hi)


def icons():
    out = {}

    def icon(name, draw):
        c = Canvas(16, 16)
        draw(c)
        out[name] = (1, [c.outline()])

    icon("coin", lambda c: (c.ellipse(7.5, 7.5, 5.5, 5.5, lambda nx, ny: "gold3" if nx + ny < -0.6 else "gold2" if nx + ny < 0.5 else "gold1"), c.rect(7, 5, 2, 6, "gold1"), c.rect(6, 5, 1, 6, "gold3")))
    icon("milk", lambda c: (c.rect(4, 6, 8, 8, "cream4"), c.rect(5, 3, 6, 3, "blue2"), c.rect(5, 2, 6, 1, "blue1"), c.rect(10, 6, 2, 8, "metal4"), c.rect(4, 9, 8, 3, "blue2")))
    for v, col in VARIETY.items():
        icon(f"seed_{v}", lambda c: (c.rect(3, 4, 10, 10, "dirt4"), c.rect(3, 4, 10, 2, "dirt2"), c.rect(11, 6, 2, 8, "dirt3"), c.rect(5, 8, 5, 4, col), c.px(7, 7, col)))
        icon(f"cherry_{v}", lambda c: (c.line(8, 2, 5, 8, "leaf1"), c.line(8, 2, 11, 7, "leaf1"), c.ellipse(5, 10, 3, 3, "red2"), c.ellipse(11, 9, 3, 3, "red2"), c.px(4, 9, "red4"), c.px(10, 8, "red4"), c.rect(8, 1, 4, 2, col)))
        for form, pal in BEANS.items():
            icon(f"{form}_{v}", lambda c: (_bean(c, 5, 6, pal), _bean(c, 10, 10, pal), c.rect(11, 2, 3, 3, col)))
    icon("heart", lambda c: _heart(c, "red2", "red4"))
    icon("heart_empty", lambda c: _heart(c, "wood1", "wood2"))
    icon("sun", lambda c: (c.ellipse(7.5, 7.5, 3.6, 3.6, "gold2"), c.rect(6, 5, 2, 2, "gold3"), [c.rect(round(7 + 6 * math.cos(TAU * i / 8)), round(7 + 6 * math.sin(TAU * i / 8)), 2, 2, "gold2") for i in range(8)]))
    icon("moon", lambda c: (c.ellipse(7.5, 7.5, 5.5, 5.5, "gold3"), c.ellipse(10.5, 6, 4.6, 4.6, "slate1")))
    icon("drop", lambda c: (c.ellipse(7.5, 9.5, 4, 4, "water3"), c.rect(7, 2, 2, 5, "water3"), c.rect(6, 4, 4, 4, "water3"), c.rect(6, 9, 1, 3, "water5")))

    def cup(c, w, h, top):
        x = 7 - w // 2
        c.rect(x, 13 - h, w, h, "cream4"); c.rect(x + w - 2, 13 - h, 2, h, "cream2"); c.rect(x + 1, 13 - h, w - 2, 2, top); c.rect(x + w, 14 - h, 2, h - 3, "cream2"); c.rect(x - 1, 13, w + 2, 1, "cream2")
    icon("espresso", lambda c: cup(c, 6, 6, "coffee2"))
    icon("latte", lambda c: (cup(c, 10, 8, "coffee4"), c.rect(6, 5, 3, 1, "cream4")))
    icon("bag", lambda c: (c.rect(4, 5, 8, 9, "wood3"), c.rect(4, 3, 8, 2, "wood4"), c.rect(6, 8, 4, 3, "cream3")))
    icon("gear", lambda c: (c.ellipse(7.5, 7.5, 4.5, 4.5, "metal3"), [c.rect(round(6.5 + 5 * math.cos(TAU * i / 8)), round(6.5 + 5 * math.sin(TAU * i / 8)), 2, 2, "metal3") for i in range(8)], c.ellipse(7.5, 7.5, 1.8, 1.8, "iron1")))
    for i, col in enumerate(("cream1", "coffee4", "metal3", "gold2", "water4")):
        def star(c, col=col):
            pts = [(5.8 if k % 2 == 0 else 2.5, -math.pi / 2 + k * math.pi / 5) for k in range(10)]
            poly = [(7.5 + r * math.cos(a), 8 + r * math.sin(a)) for r, a in pts]
            for y in range(16):
                for x in range(16):
                    hit = False
                    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
                        if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                            hit = not hit
                    if hit:
                        c.px(x, y, col)
        icon(f"star{i}", star)
    return out


def bubble():
    out = []
    for f in range(2):
        c = Canvas(40, 28)
        b = Canvas(40, 28)
        b.rect(3, 1, 34, 20, "cream4"); b.rect(2, 2, 36, 18, "cream4"); b.rect(17, 21, 6, 1, "cream4"); b.rect(18, 22, 4, 1, "cream4"); b.rect(19, 23, 2, 1, "cream4")
        b.rect(3, 19, 34, 2, "cream3")
        c.blit(b.outline())
        out.append(c)
    small = Canvas(40, 28)
    b = Canvas(40, 28)
    b.rect(10, 5, 20, 15, "cream4"); b.rect(9, 6, 22, 13, "cream4"); b.rect(18, 20, 4, 1, "cream4"); b.rect(19, 21, 2, 1, "cream4")
    small.blit(b.outline())
    dots = [small.copy() for _ in range(4)]
    for f, c in enumerate(dots):
        for i in range(3):
            c.rect(14 + i * 5, 11 - (1 if i == f else 0), 3, 3, "coffee2" if i == f else "coffee4")
    return {"order": (1, out[:1]), "wait": (4, dots)}


def marker():
    frames = []
    for f in range(6):
        c = Canvas(14, 18)
        dy = round(1.6 + 1.6 * math.sin(TAU * f / 6))
        b = Canvas(14, 18)
        for i in range(5):
            b.rect(2 + i, 5 + i + dy, 10 - 2 * i, 1, "gold3" if i < 2 else "gold2")
        b.rect(5, 2 + dy, 4, 3, "gold3")
        frames.append(c.blit(b.outline()))
    return {"bob": (9, frames)}


def glow():
    """Warm light falling off in dithered steps."""
    c = Canvas(128, 128)
    bayer = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
    for y in range(128):
        for x in range(128):
            d = math.hypot(x - 63.5, y - 63.5) / 64
            v = max(0, 1 - d) ** 1.5 * 6 + bayer[y % 4][x % 4] / 16 - 0.5
            if int(v) > 0:
                c.px(x, y, "ffd98a", min(255, int(v) * 34))
    return {"glow": (1, [c])}


def branch():
    c = Canvas(480, 270)
    for y in range(270):
        for x in range(480):
            v = math.sin(x * 0.021 + math.sin(y * 0.03) * 2) + math.sin(y * 0.045 + x * 0.008) + ((x * 7 + y * 13) % 11) / 22
            c.px(x, y, "1f4a44" if v < -0.7 else "2a5c4b" if v < 0.25 else "326a50" if v < 1.1 else "3d7a56")
    rnd = random.Random(9)
    for _ in range(46):
        x, y = rnd.randrange(480), rnd.randrange(270)
        c.ellipse(x, y, 5 + rnd.randrange(9), 4 + rnd.randrange(6), rnd.choice(("38715a", "2f6551", "44825c")))
    def path(x):
        return 118 + 22 * math.sin(x * 0.011) - x * 0.02
    leaves = Canvas(480, 270)
    for i, x in enumerate(range(26, 470, 37)):
        for side in (-1, 1):
            a = side * (0.95 + 0.25 * rnd.random()) + (0.25 if side > 0 else -0.2)
            one = Canvas(480, 270)
            _big_leaf(one, x, path(x), a, 66 + rnd.randrange(18), 15 + rnd.randrange(4), i + side)
            leaves.blit(one.outline())
    c.blit(leaves)
    b = Canvas(480, 270)
    for x in range(480):
        for j in range(-5, 6):
            b.px(x, path(x) + j, "wood4" if j < -3 else "wood3" if j < 0 else "wood2" if j < 4 else "wood1")
        if x % 37 in (24, 25, 26, 27):
            b.rect(x, int(path(x)) - 6, 1, 13, "wood3")
    c.blit(b.outline())
    return {"branch": (1, [c])}


def _big_leaf(c, x0, y0, angle, length, width, seed):
    ca, sa = math.cos(angle), math.sin(angle)
    for y in range(int(y0 - length - 4), int(y0 + length + 4)):
        for x in range(int(x0 - length - 4), int(x0 + length + 4)):
            u = ((x - x0) * ca + (y - y0) * sa) / length
            v = -(x - x0) * sa + (y - y0) * ca - 6 * math.sin(max(0, u) * 2.4)
            if not 0 <= u <= 1:
                continue
            half = width * math.sin(math.pi * u ** 0.8) * (1 - 0.25 * u) + 0.8 * math.sin(u * 46)
            if abs(v) > half:
                continue
            k = v / max(half, 1)
            vein = abs(v) < 0.9 or abs((u * 9 - abs(k) * 1.6) % 1) < 0.09
            t = 0.62 - 0.32 * k + (0.14 if (u * 9 - abs(k) * 1.6) % 1 < 0.5 else 0) - 0.12 * u
            c.px(x, y, "leaf5" if vein and k <= 0.1 else "leaf4" if vein else ramp("leaf", max(0.18, min(0.82, t))))


def big_cherry():
    stages = [("3f7f46", "69a34c", "a5c95a", "dbe38a"), ("7c9440", "b3b84a", "dcd866", "f6f0a0"), ("b5602c", "e58f3a", "f7bb5c", "fde2a0"),
              ("8f2230", "cf3a3c", "ee6a52", "fbb09a"), ("6b1730", "a52238", "cc3f4c", "ee8f88"), ("35182a", "5a2438", "7c3a48", "a8686c")]
    out = []
    for dark, base, light, shine in stages:
        c = Canvas(30, 34)
        b = Canvas(30, 34)
        b.rect(14, 2, 2, 9, "leaf1")
        b.ellipse(14.5, 20, 11, 11.5, lambda nx, ny: light if nx + ny < -0.75 else base if nx + ny * 0.9 < 0.55 else dark)
        b.ellipse(14.5, 30, 2.4, 1.2, dark)
        c.blit(b.outline())
        c.rect(8, 13, 4, 3, shine); c.rect(7, 16, 2, 3, shine); c.px(21, 26, light); c.px(20, 27, light)
        out.append(c)
    return {"ripening": (1, out)}


UI = {"panel": panel, "icons": icons, "bubble": bubble, "marker": marker, "glow": glow, "branch": branch, "big_cherry": big_cherry}
