"""The wilder parts of the valley: old trees, stones of every kind, undergrowth, and small scenes along the paths."""
import math
import random

from nature import TAU, _canopy, _shadow, _trunk, bent
from px import RAMPS, WIND, Canvas, ramp

RAMPS |= {
    "cedar": ["12282e", "1c3d38", "2c5941", "47774a", "6f9a57", "a3bf6c"],
    "willow": ["23483a", "38693f", "5c8c46", "85ad50", "b1cb66", "dde694"],
    "moor": ["1f2f37", "2f4a46", "456650", "66855a", "8ea467", "bcc383"],
    "heath": ["4a2b52", "6d3f72", "96588f", "bd7aac", "dda6c4", "f5d5e0"],
    "lav": ["3d3a78", "5d57a6", "8179cb", "a9a2e6", "cfcaf7"],
    "sand": ["6b4a42", "8f6650", "b58862", "d2a878", "e8c899", "f7e2ba"],
    "bark": ["2c1a22", "4c2a2a", "743f31", "9a5a3e", "bd7d53", "dba877"],
    "ash": ["3b3442", "5c5360", "847a80", "aca29f", "d3cabf"],
    "ironleaf": ["1a1f2b", "2a3340", "3b4a52", "52665f", "75876d", "a8b487"],
    "moonleaf": ["2c3a63", "45608f", "6b8fb8", "9cc0d8", "cfe6ee", "f7fff4"],
    "ironbark": ["17131f", "26202f", "3a3040", "544452", "705a63", "93787a"],
    "moonbark": ["4b4f73", "747aa0", "a0a8c6", "c9d0e2", "e8edf4", "ffffff"],
    "ore": ["2a2030", "4a2f38", "7a4038", "a8583f", "c98260", "e8b896"],
    "sky": ["141a38", "232d5c", "36498a", "5573b8", "8fb0e4", "d8ecff"],
    "gem": ["3a2f73", "5c4bb0", "8773da", "b5a4f3", "e2d9ff"],
}


def _sway(draw):
    return {"sway": bent(draw)}


def _moved(blobs, t, height, most=1.6):
    """Leaf clusters pushed by the wind, the top more than the bottom."""
    out = []
    for i, (x, y, r) in enumerate(blobs):
        push = most * (1 - y / height)
        out.append((round(x + push * math.sin(t + i * 0.7)), round(y + 0.6 * math.sin(t + i * 1.9)), r))
    return out


def _bole(c, x, top, base, w, pal="bark", flare=5, lean=0):
    """A thick old trunk with furrowed bark and spreading roots."""
    for y in range(top, base + 1):
        k = (y - top) / max(1, base - top)
        half = w / 2 * (0.72 + 0.28 * k) + flare * max(0, k - 0.8) ** 1.4 / 0.105
        cx = x + lean * (1 - k) ** 1.5
        for i in range(int(-half), int(half) + 1):
            across = i / half
            furrow = (i * 5 + int(3 * math.sin(y * 0.13 + i * 0.9))) % 7 == 0
            c.px(cx + i, y, ramp(pal, max(0.17, min(0.9, 0.62 - 0.36 * across - (0.17 if furrow else 0) + (0.1 if (y * 3 + i * 11) % 23 == 0 else 0)))))


CEDAR = [(45, 14, 9), (38, 25, 11), (54, 28, 11), (46, 36, 13), (29, 43, 12), (61, 45, 12), (45, 52, 15), (23, 61, 12), (67, 63, 12), (36, 68, 13), (55, 71, 13), (45, 80, 11)]


def _cedar(t, mark=False, leaf="cedar", bark="bark"):
    c = Canvas(92, 150)
    _shadow(c, 45, 143, 25, 5)
    b = Canvas(92, 150)
    _bole(b, 45, 58, 143, 15, bark)
    b.line(43, 96, 28, 84, f"{bark}2"); b.line(43, 97, 28, 85, f"{bark}1"); b.line(48, 102, 64, 88, f"{bark}1")
    c.blit(b.outline())
    if mark:  # the forester's ribbon: this one may go
        c.rect(37, 117, 16, 4, "red2"); c.rect(37, 117, 16, 1, "red4"); c.rect(37, 120, 16, 1, "red1"); c.rect(39, 121, 3, 5, "red2"); c.rect(39, 121, 1, 5, "red3")
    for tier in (CEDAR[7:], CEDAR[3:7], CEDAR[:3]):
        _canopy(c, _moved(tier, t, 120), leaf, 21 + len(tier))
    for x, y in ((33, 141), (57, 142), (38, 143)):
        c.rect(x, y, 4, 2, "leaf3"); c.px(x + 1, y - 1, "leaf4")
    return c


def cedar():
    return _sway(_cedar)


def timber(leaf="cedar", bark="bark", wood=("wood2", "wood4", "wood5"), mark=True):
    """A tree that can be felled, what is left of it, and the part that falls."""
    core, ring, pale = wood
    stump = Canvas(92, 150)
    _shadow(stump, 45, 143, 20, 4)
    b = Canvas(92, 150)
    _bole(b, 45, 127, 143, 20, bark, flare=4)
    b.ellipse(45, 127, 9.6, 3.8, ring); b.ellipse(45, 127, 7, 2.6, pale); b.ellipse(45, 127, 4, 1.5, ring); b.px(45, 127, core)
    b.line(38, 125, 41, 122, pale); b.rect(40, 121, 2, 5, ring)
    stump.blit(b.outline())
    for i, (x, y) in enumerate(((27, 143), (62, 144), (31, 146), (67, 140), (24, 139))):
        stump.rect(x, y, 3, 1, pale if i % 2 else ring)
    s = Canvas(92, 150)
    s.line(62, 142, 62, 131, "wood2"); _canopy(s, [(62, 128, 4), (59, 132, 4), (65, 132, 4)], leaf, 3)
    stump.blit(s)
    tree = _cedar(0, mark, leaf, bark)
    falling = tree.copy()
    falling.a[127:] = 0
    falling.ellipse(45, 126, 7.5, 2.4, ring); falling.ellipse(45, 126, 5, 1.5, pale); falling.px(45, 126, core)
    return {"timber": (1, [tree, stump, falling])}


def notches():
    """Cuts in the trunk: from the side small and deep, from the front small and deep. The side cuts open to the left."""
    out = []
    for depth in (4, 8):
        c = Canvas(20, 14)
        for i in range(depth):
            half = (depth - i) * 0.62
            for y in range(int(7 - half), int(7 + half) + 1):
                c.px(i, y, "wood5" if y < 7 else "wood4")
            c.px(i, int(7 - half) - 1, "bark0"); c.px(i, int(7 + half) + 1, "bark0")
        c.px(depth, 7, "bark0")
        out.append(c)
    for w, h in ((8, 3), (13, 5)):
        c = Canvas(20, 14)
        c.ellipse(10, 7, w / 2 + 1, h / 2 + 1, "bark0"); c.ellipse(10, 7, w / 2, h / 2, "wood4"); c.ellipse(10, 6.4, w / 2 - 1, h / 2 - 1, "wood5"); c.rect(int(10 - w / 4), 7, w // 2, 1, "wood3")
        out.append(c)
    return {"cut": (1, out)}


def hand_tools():
    """Axe and pickaxe, standing on the end of the handle: the old ones of the farm, then copper, iron and star."""
    out = []
    for back, side, face, edge, wood in (("stone2", "stone2", "stone3", "stone5", "wood"), ("amber1", "amber2", "amber3", "amber5", "wood"), ("metal1", "metal2", "metal3", "metal5", "ironbark"), ("sky1", "sky2", "sky3", "sky5", "moonbark")):
        axe = Canvas(24, 26)
        axe.rect(11, 5, 2, 20, f"{wood}3"); axe.rect(11, 5, 1, 20, f"{wood}4"); axe.rect(11, 22, 2, 3, f"{wood}2")
        for y, x1 in ((4, 17), (5, 18), (6, 19), (7, 19), (8, 19), (9, 18), (10, 16)):
            axe.rect(10, y, x1 - 10, 1, face if y < 8 else side); axe.rect(x1 - 2, y, 2, 1, edge)
        axe.rect(9, 5, 2, 5, back)
        pick = Canvas(24, 26)
        pick.rect(11, 4, 2, 21, f"{wood}3"); pick.rect(11, 4, 1, 21, f"{wood}4"); pick.rect(11, 22, 2, 3, f"{wood}2")
        for x in range(2, 22):
            y = 3 + round(((x - 11.5) / 9.5) ** 2 * 5)
            pick.rect(x, y, 1, 3 if 6 < x < 17 else 2, face); pick.px(x, y, edge)
        pick.rect(10, 2, 4, 5, side); pick.rect(10, 2, 4, 1, edge)
        out += [axe.outline(), pick.outline()]
    return {"tools": (1, out)}


def soft_spot():
    """A chalk ring where the next blow counts for more."""
    out = []
    for r, tone in ((4.4, "fff4dc"), (5.0, "ffe58a"), (5.6, "ffd34d"), (5.0, "ffe58a")):
        c = Canvas(15, 15)
        for i in range(40):
            if i % 10 < 7:
                a = i / 40 * TAU
                c.px(round(7 + r * math.cos(a)), round(7 + r * math.sin(a)), tone)
        c.px(7, 7, tone); c.px(6, 7, tone); c.px(8, 7, tone); c.px(7, 6, tone); c.px(7, 8, tone)
        out.append(c)
    return {"pulse": (6, out)}


def willow():
    def frame(t):
        c = Canvas(100, 100)
        _shadow(c, 50, 93, 30, 5)
        b = Canvas(100, 100)
        _bole(b, 50, 42, 93, 12, flare=4, lean=5)
        b.line(49, 60, 32, 42, "bark2"); b.line(50, 61, 33, 43, "bark1"); b.line(52, 58, 70, 40, "bark1")
        c.blit(b.outline())
        rnd = random.Random(4)
        strands = [(8 + i * 3.5 + rnd.uniform(-1, 1), rnd.uniform(0.7, 1.05), rnd.random()) for i in range(25)]

        def curtain(front):
            l = Canvas(100, 100)
            for x, long, ph in strands:
                if (ph > 0.45) != front:
                    continue
                k = (x - 50) / 44
                top = 24 + 16 * k * k + (8 if front else 0)
                reach = int((82 - top) * long * (0.72 if front and abs(k) < 0.4 else 1))
                for i in range(reach):
                    u = i / reach
                    sx = x + 2.6 * u * math.sin(t + ph * 5 - u * 2.2) + k * 3 * u
                    tone = (0.76 if front else 0.5) - 0.32 * u - 0.12 * k + (0.14 if (i + int(ph * 9)) % 5 == 0 else 0)
                    l.px(sx, top + i, ramp("willow", max(0.17, min(0.95, tone))))
                    if i % 4 < 2 and u < 0.95:
                        l.px(sx + (1 if i % 8 < 4 else -1), top + i, ramp("willow", max(0.17, min(0.9, tone - 0.1))))
            c.blit(l.outline("willow0"))
        curtain(False)
        _canopy(c, _moved([(50, 17, 14), (32, 24, 13), (68, 24, 13), (18, 34, 10), (82, 34, 10), (50, 30, 15)], t, 110, 1.2), "willow", 15)
        curtain(True)
        return c
    return _sway(frame)


def moor_pine():
    """Bent by the wind from the west for a hundred years."""
    def frame(t):
        c = Canvas(84, 76)
        _shadow(c, 34, 70, 20, 4)
        b = Canvas(84, 76)
        points = [(33, 70), (31, 60), (36, 50), (33, 42), (42, 33), (54, 27)]
        for (x0, y0), (x1, y1), w in zip(points, points[1:], (5, 4, 4, 3, 2)):
            for d in range(-w // 2, w // 2 + 1):
                b.line(x0 + d, y0, x1 + d, y1, "bark4" if d < -w * 0.2 else "bark2" if d > w * 0.25 else "bark3")
        for x0, y0, x1, y1 in ((34, 47, 19, 38), (37, 39, 26, 26), (44, 32, 64, 33), (31, 68, 24, 71), (35, 68, 42, 71)):
            b.line(x0, y0, x1, y1, "bark2"); b.line(x0, y0 + 1, x1, y1 + 1, "bark1")
        c.blit(b.outline())
        for blobs in ([(15, 36, 6), (22, 35, 7), (28, 37, 5)], [(60, 34, 7), (69, 34, 6), (53, 35, 5)], [(24, 22, 7), (33, 19, 8), (42, 20, 7)], [(47, 23, 7), (57, 20, 8), (67, 23, 6), (52, 15, 6)]):
            _canopy(c, _moved(blobs, t, 90, 1.8), "moor", 8 + len(blobs))
        return c
    return _sway(frame)


def _spire(pal, width, seed, tall=108):
    """Poplars and cypresses: a flame of leaves."""
    def frame(t):
        w = 44
        c = Canvas(w, tall)
        _shadow(c, 22, tall - 6, 11, 3)
        b = Canvas(w, tall)
        _trunk(b, 22, tall - 26, tall - 6, 5)
        c.blit(b.outline())
        rnd = random.Random(seed)
        blobs = []
        steps = 11
        for i in range(steps):
            k = i / (steps - 1)
            r = 3.5 + width * math.sin(math.pi * min(1, 0.12 + 0.74 * k)) ** 0.9
            blobs.append((22 + rnd.uniform(-1.6, 1.6), 10 + k * (tall - 42), r))
        _canopy(c, _moved([(round(x), round(y), r) for x, y, r in blobs[::-1]], t, tall + 20, 2.2), pal, seed)
        return c
    return lambda: _sway(frame)


def fruit_tree():
    def frame(t):
        c = Canvas(64, 70)
        _shadow(c, 32, 64, 17, 4)
        b = Canvas(64, 70)
        _trunk(b, 32, 38, 64, 5)
        b.line(32, 48, 22, 38, "wood2"); b.line(33, 50, 43, 40, "wood1")
        c.blit(b.outline())
        blobs = _moved([(32, 17, 11), (21, 25, 11), (43, 25, 11), (32, 30, 13), (17, 35, 8), (47, 36, 8)], t, 80)
        _canopy(c, blobs, "leaf", 31)
        for i, (x, y) in enumerate(((20, 20), (32, 13), (42, 20), (27, 28), (38, 31), (15, 33), (48, 34), (31, 37), (24, 38))):
            x += round(math.sin(t + i * 0.7) * (1 - y / 80))
            c.rect(x, y, 3, 3, "red2"); c.px(x, y, "red4"); c.px(x + 2, y + 2, "red1"); c.px(x + 1, y - 1, "leaf1")
        return c
    return _sway(frame)


def hollow_oak():
    """Older than the village. Somebody lives in it."""
    def frame(t):
        c = Canvas(116, 116)
        _shadow(c, 58, 108, 36, 6)
        b = Canvas(116, 116)
        _bole(b, 58, 52, 108, 25, flare=9)
        for x0, y0, x1, y1, w in ((52, 62, 28, 44, 4), (64, 62, 90, 44, 4), (58, 58, 58, 36, 5)):
            for d in range(w):
                b.line(x0 + d, y0, x1 + d, y1, "bark3" if d < 1 else "bark2" if d < 3 else "bark1")
        c.blit(b.outline())
        c.ellipse(58, 82, 7, 10, "bark4"); c.ellipse(58, 83, 6, 9, "bark0"); c.ellipse(58, 84, 5, 8, "ink")
        if math.sin(t) > -0.8:
            for x in (55, 60):
                c.rect(x, 80, 2, 2, "gold3"); c.px(x + 1, 81, "ink")
        c.px(58, 83, "gold1")
        for x, y in ((38, 105), (75, 106), (46, 97), (68, 91)):
            c.rect(x, y, 5, 2, "leaf3"); c.rect(x + 1, y - 1, 2, 1, "leaf4")
        blobs = [(58, 20, 17), (36, 26, 16), (80, 26, 16), (20, 39, 14), (96, 39, 14), (46, 38, 17), (72, 38, 17), (30, 50, 12), (86, 50, 12), (58, 48, 11)]
        _canopy(c, _moved(blobs, t, 120, 1.4), "leaf", 44)
        for i, x in enumerate((23, 33, 83, 92)):
            for k in range(8 + i % 2 * 4):
                c.px(x + math.sin(t + k * 0.25) * k * 0.12, 58 + k, "willow4" if k % 3 else "willow3")
        return c
    return _sway(frame)


def snag():
    c = Canvas(60, 80)
    _shadow(c, 30, 74, 13, 3)
    b = Canvas(60, 80)

    def limb(x, y, a, long, w):
        for i in range(int(long)):
            half = max(0.5, w * (1 - i / long * 0.55) / 2)
            px, py = x + math.cos(a) * i, y + math.sin(a) * i
            for d in range(int(-half), int(half) + 1):
                b.px(px + d, py, "ash3" if d < -half * 0.3 else "ash1" if d > half * 0.4 else "ash2")
        return x + math.cos(a) * long, y + math.sin(a) * long
    x, y = limb(30, 74, -1.62, 34, 7)
    a = limb(x, y, -2.1, 18, 4); limb(*a, -1.5, 11, 2); limb(*a, -2.8, 9, 2)
    d = limb(x, y, -1.1, 22, 4); limb(*d, -1.7, 10, 2); limb(*d, -0.5, 10, 2)
    limb(29, 54, -0.6, 14, 3); limb(30, 48, -2.7, 12, 2)
    b.rect(25, 72, 11, 3, "ash1"); b.rect(25, 72, 3, 3, "ash3")
    c.blit(b.outline("ash0"))
    for x, y in ((34, 58), (25, 66)):
        c.rect(x, y, 5, 2, "amber3"); c.rect(x, y, 4, 1, "amber5"); c.rect(x + 1, y + 2, 3, 1, "amber1")
    return {"snag": (1, [c])}


def arch():
    """Two trees that grew towards each other."""
    def frame(t):
        c = Canvas(148, 116)
        _shadow(c, 20, 108, 15, 4); _shadow(c, 128, 108, 15, 4)
        b = Canvas(148, 116)
        for side in (-1, 1):
            for i in range(74):
                k = i / 73
                x = 74 + side * (54 - 34 * k ** 2.1)
                half = 4.6 - 2.2 * k + 3 * max(0, 0.12 - k) / 0.12
                for d in range(int(-half), int(half) + 1):
                    b.px(x + d, 108 - i, "wood3" if d < -1 else "wood1" if d > 1 else "wood2")
        c.blit(b.outline())
        blobs = [(74, 20, 15), (52, 22, 14), (96, 22, 14), (34, 32, 14), (114, 32, 14), (66, 34, 12), (84, 34, 12), (20, 46, 12), (128, 46, 12), (46, 40, 11), (102, 40, 11)]
        _canopy(c, _moved(blobs, t, 120, 1.3), "leaf", 52)
        rnd = random.Random(6)
        for i in range(26):
            x, y = 16 + rnd.randrange(116), 14 + rnd.randrange(38)
            if c.a[y, x, 3]:
                x += round(math.sin(t + i))
                c.rect(x, y, 2, 2, "bloom4"); c.px(x, y, "bloom5"); c.px(x + 1, y + 2, "bloom2")
        for x, long in ((60, 12), (74, 9), (90, 14)):
            for k in range(long):
                c.px(x + math.sin(t + k * 0.3) * k * 0.12, 44 + k, "leaf4" if k % 3 else "bloom4")
        return c
    return _sway(frame)


def swing():
    """An oak with a swing. The wind sits in it, until somebody else does."""
    from nature import broadleaf
    tree = broadleaf("leaf", 1)()["sway"][1]

    def frame(leaves, s):
        c = Canvas(96, 90)
        c.blit(leaves, 0, 0)
        b = Canvas(96, 90)
        b.line(38, 46, 82, 40, "wood2"); b.line(38, 47, 82, 41, "wood1")
        c.blit(b.outline())
        y = 72 - round(s * s * 0.04)
        for x in (66, 77):
            c.line(x, 42, x + s, y, "cream2")
        seat = Canvas(96, 90)
        seat.rect(round(63 + s), y, 18, 3, "wood4"); seat.rect(round(63 + s), y, 18, 1, "wood5")
        c.blit(seat.outline())
        return c
    ride = [frame(tree[3], SWING * math.sin(TAU * f / 20)) for f in range(20)]
    return {"sway": (WIND, [frame(leaves, 2 * (f / 3 - 1)) for f, leaves in enumerate(tree)]), "ride": (10, ride)}


# how far the seat goes, see SWING in touch.rs
SWING = 9


def _stone(c, cx, base, w, h, tone, seed, facets=9, ink="stone0"):
    """An angular stone with a flat foot, lit from the top left. `tone(x, y, light)` gives its colour."""
    rnd = random.Random(seed)
    corners = []
    for i in range(facets):
        a = TAU * (i + rnd.uniform(-0.28, 0.28)) / facets
        r = rnd.uniform(0.84, 1.04)
        corners.append((r * math.cos(a), min(0.66, r * math.sin(a))))
    ridge = (rnd.uniform(-0.3, 0.0), rnd.uniform(-0.42, -0.2))
    planes = []
    for (x0, y0), (x1, y1) in zip(corners, corners[1:] + corners[:1]):
        mx, my = (x0 + x1) / 2 - ridge[0], (y0 + y1) / 2 - ridge[1]
        planes.append(0.56 - (0.2 * mx + 0.33 * my) / math.hypot(mx, my) + rnd.uniform(-0.06, 0.06))
    l = Canvas(c.w, c.h)
    top = min(y for _, y in corners)
    for y in range(int(base - h) - 1, base + 1):
        for x in range(int(cx - w / 2) - 2, int(cx + w / 2) + 3):
            nx, ny = (x - cx) / (w / 2), 0.66 - (base - y) / h * (0.66 - top)
            for i, (x0, y0) in enumerate(corners):
                x1, y1 = corners[(i + 1) % facets]
                area = (x0 - ridge[0]) * (y1 - ridge[1]) - (x1 - ridge[0]) * (y0 - ridge[1])
                u = ((nx - ridge[0]) * (y1 - ridge[1]) - (x1 - ridge[0]) * (ny - ridge[1])) / area
                v = ((x0 - ridge[0]) * (ny - ridge[1]) - (nx - ridge[0]) * (y0 - ridge[1])) / area
                if u >= 0 and v >= 0 and u + v <= 1:
                    grain = 0.05 if (x * 7 + y * 13 + seed) % 11 == 0 else -0.05 if (x * 5 + y * 3 + seed) % 13 == 0 else 0
                    l.px(x, y, tone(x, y, max(0.2, min(0.97, planes[i] - 0.1 * (u + v - 0.5) + grain))))
                    break
    c.blit(l.outline(ink))
    return l


def _mossy(l, c, seed, depth):
    rnd = random.Random(seed)
    solid = l.a[:, :, 3] > 0
    for x in range(c.w):
        column = [y for y in range(c.h) if solid[y, x]]
        if len(column) > 3:
            for k in range(1, 1 + round(depth * (0.5 + 0.7 * rnd.random()))):
                if k < len(column) - 2:
                    c.px(x, column[k], "leaf4" if k == 1 else "leaf3" if k < depth * 0.6 else "leaf2")


def boulder():
    out = []
    for w, h, seed, more in ((38, 30, 3, None), (50, 38, 12, (14, 12)), (28, 24, 21, (11, 9))):
        c = Canvas(64, 48)
        _shadow(c, 32, 44, w / 2 + 3, 4)
        l = _stone(c, 32, 44, w, h, lambda x, y, v: ramp("stone", v), seed)
        _mossy(l, c, seed, h * 0.3)
        c.line(30, 24 + (44 - h) // 3, 34, 32 + (44 - h) // 6, "stone1"); c.line(34, 32 + (44 - h) // 6, 32, 37, "stone1")
        if more:
            _mossy(_stone(c, 32 + w // 2, 46, *more, lambda x, y, v: ramp("stone", v), seed + 1), c, seed + 1, 3)
        c.rect(32 - w // 2 + 2, 43, 3, 2, "leaf4"); c.rect(32 + w // 4, 44, 4, 1, "leaf3")
        out.append(c)
    return {"stones": (1, out)}


def slab():
    """Sandstone, laid down in layers."""
    out = []
    for seed, layers in ((1, ((44, 9), (36, 8), (30, 7), (18, 5))), (5, ((34, 8), (30, 7), (14, 5))), (9, ((52, 9), (24, 7)))):
        c = Canvas(64, 44)
        _shadow(c, 32, 40, layers[0][0] / 2 + 2, 3)
        rnd = random.Random(seed)
        y = 40
        for w, h in layers:
            b = Canvas(64, 44)
            x0 = 32 - w // 2 + rnd.randrange(-4, 5)
            for j in range(h):
                inset = 2 if j == 0 or j == h - 1 else rnd.randrange(2)
                for i in range(x0 + inset, x0 + w - inset):
                    k = (i - x0) / w
                    band = 0.72 if j < 2 else 0.44 + 0.12 * math.sin(j * 2.1 + seed + i * 0.09)
                    b.px(i, y - h + j, ramp("sand", max(0.17, min(0.97, band - 0.2 * k + (0.1 if j == 0 else 0)))))
            c.blit(b.outline("sand0"))
            y -= h - 1
        c.rect(14, 38, 4, 2, "leaf3"); c.rect(46, 39, 3, 1, "leaf4")
        out.append(c)
    return {"stones": (1, out)}


def _veined(seed):
    rnd = random.Random(seed)
    lines = [(rnd.uniform(0, 60), rnd.uniform(-0.5, 0.5), rnd.uniform(1.0, 1.9)) for _ in range(3)]

    def tone(x, y, v):
        for off, slope, w in lines:
            d = abs(x - off - slope * (y - 24) * 2 - 2.5 * math.sin(y * 0.5 + off))
            if d < w:
                return ramp("amber", min(0.95, v + 0.12)) if (x + y * 2) % 9 else "teal3"
        return ramp("stone", v * 0.92)
    return tone


def copper_rock():
    out = []
    for w, h, seed in ((36, 27, 4), (26, 20, 8)):
        c = Canvas(56, 40)
        _shadow(c, 28, 36, w / 2 + 2, 3)
        _stone(c, 28, 36, w, h, _veined(seed), seed)
        out.append(c)
    return {"stones": (1, out)}


def ore_rock(rock=None, spots=("amber1", "amber4", "amber5"), ramp_of="stone"):
    """Something worth breaking: whole, broken, and the two steps in between."""
    dark, lit, bright = spots
    whole = Canvas(64, 52)
    _shadow(whole, 32, 47, 25, 4)
    _stone(whole, 32, 47, 46, 36, rock or _veined(17), 17, 11)
    whole.line(30, 14, 34, 24, "stone0"); whole.line(34, 24, 30, 31, "stone0"); whole.line(34, 24, 41, 28, "stone0")
    for x, y in ((21, 25), (39, 20), (28, 36), (44, 36)):
        whole.rect(x, y, 3, 2, lit); whole.px(x, y, bright); whole.px(x + 2, y + 2, dark)
    whole.line(47, 42, 47, 36, "gem2"); whole.line(48, 42, 49, 34, "gem3"); whole.line(50, 42, 52, 38, "gem1"); whole.px(49, 35, "gem4")
    cracked = []
    for lines in ((((22, 18), (27, 27), (22, 34)), ((45, 22), (40, 30), (44, 38))), (((14, 32), (22, 34), (28, 44)), ((30, 31), (35, 40), (33, 46)), ((41, 28), (50, 31)))):
        c = (cracked[-1] if cracked else whole).copy()
        for line in lines:
            for (x0, y0), (x1, y1) in zip(line, line[1:]):
                c.line(x0 + 1, y0, x1 + 1, y1, "stone4"); c.line(x0, y0, x1, y1, "ink"); c.line(x0, y0 + 1, x1, y1 + 1, "stone0")
        cracked.append(c)
    open_ = Canvas(64, 52)
    _shadow(open_, 32, 47, 22, 3)
    for x, w, h, s in ((19, 17, 11, 1), (44, 19, 12, 2), (31, 14, 7, 3)):
        _stone(open_, x, 47, w, h, lambda x, y, v: ramp(ramp_of, v * 0.95), s, 7)
    for x, y in ((28, 40), (36, 43), (24, 48), (51, 48)):
        open_.rect(x, y, 3, 2, f"{ramp_of}4"); open_.px(x, y + 2, f"{ramp_of}1")
    return {"ore": (1, [whole, open_, *cracked])}


def iron_rock():
    """Rust runs down it, and grey metal looks out."""
    rnd = random.Random(5)
    runs = [(rnd.uniform(8, 54), rnd.uniform(1.4, 3)) for _ in range(6)]

    def tone(x, y, v):
        rust = any(abs(x - at - 1.6 * math.sin(y * 0.4 + at)) < w * min(1, (y - 12) / 18) for at, w in runs)
        return ramp("ore", v * 0.95) if rust else ramp("iron", min(0.95, v * 1.05))
    return ore_rock(tone, ("iron0", "metal3", "metal5"), "iron")


def sky_rock():
    """It came from above: blue-black glass with sparks in it."""
    def tone(x, y, v):
        spark = (x * 7 + y * 13) % 31 == 0
        return "sky5" if spark and v > 0.4 else ramp("sky", v * (0.95 + 0.12 * math.sin(x * 0.3 + y * 0.5)))
    return ore_rock(tone, ("sky0", "sky4", "sky5"), "sky")


def crystal():
    frames = []
    for f in range(8):
        c = Canvas(44, 46)
        _shadow(c, 22, 42, 15, 3)
        _stone(c, 22, 42, 30, 10, lambda x, y, v: ramp("stone", v * 0.9), 5, 8)
        for x, h, lean, w in ((12, 18, -5, 3), (32, 20, 6, 3), (17, 27, -2, 4), (27, 24, 3, 4), (22, 34, 0, 5)):
            b = Canvas(44, 46)
            for i in range(h):
                k = i / h
                half = w * (1 if k < 0.72 else (1 - k) / 0.28)
                for d in range(int(-half), int(half) + 1):
                    b.px(x + lean * k + d, 39 - i, "gem4" if d == int(-half) or k > 0.93 else "gem3" if d < 0 else "gem2" if d < half * 0.6 else "gem1")
            c.blit(b.outline("gem0"))
        for i, (x, y) in enumerate(((15, 18), (27, 20), (22, 9), (34, 24))):
            if (f + i * 2) % 8 < 2:
                n = 1 + (f + i * 2) % 8
                for d in range(-n, n + 1):
                    c.px(x + d, y, "ffffff"); c.px(x, y + d, "ffffff")
        frames.append(c)
    return {"glint": (6, frames)}


def cairn():
    out = []
    for seed, pile in ((1, ((22, 9), (18, 8), (13, 7), (10, 6), (6, 5))), (4, ((17, 8), (13, 7), (8, 6)))):
        c = Canvas(36, 48)
        _shadow(c, 18, 44, 13, 3)
        rnd = random.Random(seed)
        y = 44
        for i, (w, h) in enumerate(pile):
            b = Canvas(36, 48)
            x = 18 + rnd.uniform(-1.5, 1.5)
            b.ellipse(x, y - h / 2, w / 2, h / 2, lambda nx, ny: ramp("stone", 0.6 - 0.3 * ny - 0.18 * nx + 0.06 * (i % 2)))
            c.blit(b.outline("stone0"))
            y -= h - 2
        c.rect(9, 41, 4, 2, "leaf3"); c.rect(22, 38, 3, 1, "leaf4")
        out.append(c)
    return {"stones": (1, out)}


def fern():
    def draw(pal, seed):
        def frame(t):
            c = Canvas(34, 26)
            _shadow(c, 17, 23, 10, 2)
            for a, long in ((-2.75, 13), (-0.4, 13), (-2.35, 16), (-0.8, 16), (-1.95, 17), (-1.2, 17), (-1.57, 15)):
                bend = 0.07 * math.sin(t + a * 2)
                x, y = 17.0, 23.0
                for i in range(int(long)):
                    k = i / long
                    drop = a + bend + (0.95 if a > -1.57 else -0.95) * k * k * (abs(a + 1.57) > 0.1)
                    x += math.cos(drop); y += math.sin(drop)
                    side = max(0, 3.2 * math.sin(math.pi * min(1, k * 0.85 + 0.15)))
                    if i % 2 == 0 and i > 2:
                        for d in range(1, int(side) + 1):
                            c.px(x - math.sin(drop) * d, y + math.cos(drop) * d, f"{pal}2" if d > 1 else f"{pal}3"); c.px(x + math.sin(drop) * d, y - math.cos(drop) * d, f"{pal}4" if d > 1 else f"{pal}3")
                    c.px(x, y, f"{pal}4" if k > 0.35 else f"{pal}2")
            return c.outline(f"{pal}0")
        return bent(frame, 5)[1]
    return {"green": (WIND, draw("leaf", 1)), "rust": (WIND, draw("amber", 2)), "dark": (WIND, draw("cedar", 3))}


def heather():
    def draw(pal, seed):
        def frame(t):
            c = Canvas(34, 24)
            _shadow(c, 17, 21, 12, 2)
            rnd = random.Random(seed)
            for i in range(30):
                x = 17 + (rnd.random() - 0.5) * 25
                h = 6 + 9 * (1 - ((x - 17) / 14) ** 2) * rnd.uniform(0.6, 1.05)
                base = 21 - rnd.randrange(3)
                for k in range(int(h)):
                    u = k / h
                    px = x + math.sin(t + x * 0.3) * u * 1.2 + (x - 17) * u * 0.14
                    c.px(px, base - k, f"{pal}{min(5, 2 + int(u * 3.6) - (i % 3 == 0))}" if u > 0.36 else "moor2" if u > 0.15 else "moor1")
            return c.outline(f"{pal}0")
        return bent(frame, 5)[1]
    return {"purple": (WIND, draw("heath", 1)), "violet": bent(_lavender_bush, 5), "pale": (WIND, draw("heath", 7))}


def _lavender_bush(t):
    c = Canvas(34, 24)
    _shadow(c, 17, 21, 11, 2)
    for i in range(13):
        x = 6 + i * 1.85
        h = 14 - abs(i - 6) * 0.8 - (i % 2) * 2
        for k in range(int(h)):
            u = k / h
            px = x + math.sin(t + i * 0.4) * u * 1.4 + (i - 6) * u * 0.35
            if u > 0.52:
                c.px(px, 21 - k, "lav3" if k % 2 else "lav2"); c.px(px + 1, 21 - k, "lav2" if k % 2 else "lav1")
            else:
                c.px(px, 21 - k, "willow3" if u > 0.2 else "willow1")
    return c.outline("lav0")


def clover():
    """Low things that cover the ground: clover, toadstools, pebbles, fallen leaves."""
    out = {}
    rnd = random.Random(3)
    c = Canvas(30, 16)
    for i in range(22):
        x, y = 4 + rnd.randrange(22), 3 + rnd.randrange(10)
        for dx, dy in ((0, 0), (1, 0), (0, 1), (-1, 1)):
            c.px(x + dx, y + dy, "leaf4" if dy == 0 else "leaf2")
    for x, y in ((8, 4), (16, 8), (22, 5), (12, 11)):
        c.rect(x, y, 2, 2, "bloom4"); c.px(x, y, "fffaea")
    out["clover"] = (1, [c])
    c = Canvas(30, 16)
    for x, y, r in ((8, 9, 3), (15, 7, 4), (22, 11, 3)):
        b = Canvas(30, 16)
        b.rect(x, y, 2, 5 if r > 3 else 4, "cream3")
        for j in range(-r, 1):
            w = math.sqrt(r * r - j * j)
            for i in range(int(-w), int(w) + 1):
                b.px(x + i, y + j, "red3" if i + j < -r * 0.5 else "red2")
        b.px(x - 1, y - 1, "fffaea"); b.px(x + 1, y - r + 1, "fffaea"); b.px(x + r - 1, y, "fffaea")
        c.blit(b.outline())
    out["toadstool"] = (1, [c])
    c = Canvas(30, 16)
    for i in range(8):
        x, y, r = 4 + rnd.randrange(22), 4 + rnd.randrange(9), rnd.choice((1.2, 1.8, 2.4))
        b = Canvas(30, 16)
        b.ellipse(x, y, r, r * 0.75, lambda nx, ny: "stone4" if ny < 0 else "stone3")
        c.blit(b.outline("stone1"))
    out["pebbles"] = (1, [c])
    c = Canvas(30, 16)
    for i in range(16):
        x, y = 3 + rnd.randrange(24), 3 + rnd.randrange(10)
        col = rnd.choice(("amber2", "amber3", "amber4", "red3"))
        c.px(x, y, col); c.px(x + 1, y, col); c.px(x + 1, y + 1, "amber1")
    out["leaves"] = (1, [c])
    return out


# --- small scenes ------------------------------------------------------------

def giant_log():
    """A cedar that came down long ago, and everybody who lives on it now."""
    c = Canvas(128, 52)
    _shadow(c, 62, 45, 58, 5)
    b = Canvas(128, 52)
    for x in range(8, 108):
        mid = 30 + 2 * math.sin(x * 0.05)
        half = 11 + 2.5 * x / 108
        for y in range(int(mid - half), int(mid + half) + 1):
            k = (y - mid) / half
            furrow = (y * 3 + int(2 * math.sin(x * 0.12))) % 7 == 0
            b.px(x, y, ramp("bark", max(0.17, min(0.9, 0.55 - 0.4 * k - (0.16 if furrow else 0)))))
    b.ellipse(108, 31, 7, 13.5, "wood3"); b.ellipse(108, 31, 5.6, 11.6, "wood5"); b.ellipse(108, 31, 4, 8.4, "wood4"); b.ellipse(108, 31, 2.6, 5.4, "wood5"); b.ellipse(108, 31, 1.4, 2.4, "wood2")
    b.line(30, 20, 24, 8, "bark3"); b.line(31, 20, 25, 8, "bark2"); b.line(70, 19, 76, 9, "bark2"); b.line(71, 19, 77, 9, "bark1")
    c.blit(b.outline())
    rnd = random.Random(8)
    for x in range(12, 100):
        if math.sin(x * 0.19) + rnd.random() > 0.35:
            top = int(30 + 2 * math.sin(x * 0.05) - 11 - 2.5 * x / 108)
            for k in range(rnd.randrange(2, 6)):
                c.px(x, top + k, "leaf4" if k == 0 else "leaf3" if k < 3 else "leaf2")
    for x, y in ((40, 34), (46, 38), (52, 33), (84, 36), (90, 40)):
        c.rect(x, y, 6, 2, "amber4"); c.rect(x + 1, y - 1, 4, 1, "amber5"); c.rect(x + 1, y + 2, 4, 1, "amber1")
    for x in (60, 66):
        c.rect(x, 12, 1, 6, "cream3"); c.rect(x - 1, 11, 3, 2, "red2"); c.px(x - 1, 11, "fffaea")
    return {"log": (1, [c])}


def trunk_bridge():
    """Half a trunk laid flat, to walk on."""
    c = Canvas(64, 34)
    b = Canvas(64, 34)
    for x in range(3, 61):
        for y in range(6, 28):
            k = (y - 6) / 22
            seam = (x * 2 + int(3 * math.sin(y * 0.8))) % 29 == 0
            b.px(x, y, "bark1" if k > 0.88 or k < 0.06 else "bark2" if k > 0.8 else "wood2" if seam or y % 6 == 0 else "wood4" if y % 6 == 1 else "wood3")
    c.blit(b.outline())
    for x, y in ((6, 6), (22, 5), (48, 6), (54, 25), (14, 26)):
        c.rect(x, y, 6, 2, "leaf3"); c.rect(x + 1, y, 3, 1, "leaf4")
    c.rect(36, 2, 2, 4, "cream3"); c.rect(35, 1, 4, 2, "amber4"); c.rect(41, 4, 1, 3, "cream3"); c.rect(40, 3, 3, 1, "amber4")
    return {"flat": (1, [c])}


def cart():
    """Lost a wheel, and nobody came back for it."""
    c = Canvas(80, 56)
    _shadow(c, 38, 50, 32, 4)
    b = Canvas(80, 56)
    for i in range(46):
        y = 24 + round(i * 0.17)
        for j in range(15):
            b.px(14 + i, y + j, "wood5" if j == 0 else "wood1" if j % 5 == 4 else "wood3" if i % 15 else "wood2")
    b.line(60, 38, 77, 47, "wood3"); b.line(60, 39, 77, 48, "wood2")
    c.blit(b.outline())
    w = Canvas(80, 56)
    w.ellipse(24, 40, 10, 10, "wood2"); w.ellipse(24, 40, 7.5, 7.5, "wood1")
    for i in range(6):
        a = TAU * i / 6 + 0.3
        w.line(24, 40, 24 + 8 * math.cos(a), 40 + 8 * math.sin(a), "wood4")
    w.ellipse(24, 40, 2, 2, "iron3")
    c.blit(w.outline())
    w = Canvas(80, 56)
    w.ellipse(60, 49, 12, 4, "wood2"); w.ellipse(60, 48.5, 9, 2.6, "leaf2"); w.line(50, 48, 70, 49, "wood3"); w.line(60, 46, 60, 51, "wood3")
    c.blit(w.outline())
    _canopy(c, [(24, 21, 6), (33, 20, 7), (43, 22, 6), (51, 26, 5)], "leaf", 9)
    for x, y, col in ((21, 17, "bloom4"), (28, 21, "gold3"), (35, 15, "fffaea"), (41, 19, "bloom4"), (47, 23, "lav3"), (52, 24, "gold3")):
        c.rect(x, y, 2, 2, col)
    return {"cart": (1, [c])}


def stone_lantern():
    frames = []
    for f in range(4):
        c = Canvas(28, 44)
        _shadow(c, 14, 40, 9, 3)
        b = Canvas(28, 44)
        b.rect(8, 36, 13, 5, "stone2"); b.rect(8, 36, 13, 1, "stone4"); b.rect(12, 24, 5, 12, "stone3"); b.rect(12, 24, 2, 12, "stone4")
        b.rect(8, 21, 13, 3, "stone3"); b.rect(8, 21, 13, 1, "stone5"); b.rect(9, 13, 11, 8, "stone2")
        b.rect(11, 14, 7, 6, "gold3" if f % 2 else "gold2"); b.rect(13, 15 + f % 2, 3, 4, "fire3")
        for i in range(6):
            b.rect(4 + i, 12 - i, 21 - 2 * i, 1, "stone4" if i < 2 else "stone3")
        b.rect(13, 4, 3, 3, "stone4")
        c.blit(b.outline())
        c.rect(5, 11, 6, 2, "leaf3"); c.rect(5, 11, 4, 1, "leaf4"); c.rect(8, 38, 4, 2, "leaf3")
        frames.append(c)
    return {"glow": (5, frames)}


def fairy_ring():
    frames = []
    for f in range(8):
        c = Canvas(76, 48)
        c.ellipse(38, 27, 26, 13, "leaf2"); c.ellipse(38, 27, 23, 11, "leaf3"); c.ellipse(38, 27, 17, 7, "leaf4")
        spots = sorted(((38 + 28 * math.cos(TAU * i / 11), 28 + 14 * math.sin(TAU * i / 11), i) for i in range(11)), key=lambda p: p[1])
        for x, y, i in spots:
            x, y = round(x), round(y)
            b = Canvas(76, 48)
            r = 3 + i % 2
            b.rect(x, y - 1, 2, 5, "cream3")
            for j in range(-r, 1):
                w = math.sqrt(r * r - j * j)
                for k in range(int(-w), int(w) + 1):
                    b.px(x + k, y + j - 1, "bloom4" if k + j < -r * 0.5 else "bloom3" if k < r * 0.5 else "bloom2")
            c.blit(b.outline("bloom0"))
        for i in range(6):
            k = (f / 8 + i / 6) % 1
            c.px(22 + i * 6 + 2 * math.sin(k * 6 + i), 34 - 26 * k, "ffe58a", int(230 * (1 - k)))
        frames.append(c)
    return {"glow": (6, frames)}


def picnic():
    c = Canvas(64, 44)
    b = Canvas(64, 44)
    for y in range(24):
        for x in range(44):
            sx = 8 + x + (24 - y) // 4
            check = (x // 6 + y // 5) % 2
            b.px(sx, 14 + y, "red3" if check else "cream4")
    c.blit(b.outline("red1"))
    b = Canvas(64, 44)
    b.rect(34, 15, 15, 9, "wood4"); b.rect(34, 15, 15, 2, "wood5")
    for i in range(0, 15, 3):
        b.rect(34 + i, 18, 1, 6, "wood2")
    b.line(35, 15, 41, 8, "wood3"); b.line(41, 8, 48, 15, "wood3")
    c.blit(b.outline())
    b = Canvas(64, 44)
    b.ellipse(20, 29, 5, 3, "cream4"); b.rect(18, 26, 4, 2, "gold2"); b.rect(29, 28, 4, 4, "teal3"); b.rect(29, 28, 4, 1, "coffee3")
    c.blit(b.outline())
    return {"blanket": (1, [c])}


def beehives():
    frames = []
    for f in range(8):
        c = Canvas(72, 48)
        _shadow(c, 36, 43, 32, 3)
        for x, top in ((5, 0), (27, 1), (49, 2)):
            b = Canvas(72, 48)
            col = ("gold", "teal", "bloom")[top]
            b.rect(x + 2, 38, 3, 6, "wood1"); b.rect(x + 13, 38, 3, 6, "wood1")
            for j in range(3):
                b.rect(x, 14 + j * 8, 18, 8, f"{col}2" if j != 1 else f"{col}3"); b.rect(x, 14 + j * 8, 18, 1, f"{col}3" if j != 1 else "cream4"); b.rect(x + 14, 15 + j * 8, 4, 7, f"{col}1")
            b.rect(x - 2, 10, 22, 4, "metal2"); b.rect(x - 2, 10, 22, 1, "metal4"); b.rect(x + 5, 35, 8, 2, "ink")
            c.blit(b.outline())
        for i in range(7):
            a = TAU * (f / 8 + i / 7)
            x, y = 36 + (12 + 4 * i) * math.cos(a + i), 20 + (5 + i) * math.sin(a * 2 + i)
            c.px(x, y, "ink"); c.px(x + 1, y, "gold2"); c.px(x, y - 1, "ffffff", 200)
        frames.append(c)
    return {"buzz": (9, frames)}


def _flames(c, x0, foot, count, tall, f, spread=2.6):
    """Tongues of two pixels, with frame f of 8."""
    for i in range(count):
        x = x0 + i * 2
        h = max(2, tall - abs(i - (count - 1) / 2) * spread + tall * .27 * math.sin(TAU * f / 8 + i * 2.2))
        c.rect(x, round(foot - h), 2, round(h), "fire0"); c.rect(x, round(foot - h * 0.72), 2, round(h * 0.72), "fire1")
        if count * .22 < i < count * .78:
            c.rect(x, round(foot - h * 0.42), 2, round(h * 0.42), "fire2")


def campfire():
    def ring(cold):
        c = Canvas(48, 44)
        _shadow(c, 24, 38, 18, 4)
        for i in range(9):
            a = TAU * i / 9
            b = Canvas(48, 44)
            b.ellipse(24 + 14 * math.cos(a), 34 + 5 * math.sin(a), 3, 2.4, lambda nx, ny: "stone4" if ny < 0 else "stone2")
            c.blit(b.outline("stone0"))
        if cold:
            c.ellipse(24, 34, 9, 3, "stone3"); c.ellipse(23, 33, 6, 2, "stone4")
            c.line(17, 35, 29, 31, "2c2833"); c.line(17, 34, 29, 30, "4a4556"); c.line(31, 35, 20, 31, "2c2833"); c.rect(22, 32, 2, 1, "6d6a80")
        else:
            c.line(15, 36, 32, 29, "wood2"); c.line(15, 35, 32, 28, "wood3"); c.line(33, 36, 16, 29, "wood1"); c.line(33, 35, 16, 28, "wood3")
        return c
    frames = []
    for f in range(8):
        c = ring(False)
        _flames(c, 16, 34, 9, 15, f)
        for i in range(4):
            k = (f / 8 + i / 4) % 1
            c.px(20 + i * 3 + 3 * math.sin(k * 7 + i), 22 - 20 * k, "fire2", int(255 * (1 - k)))
        frames.append(c)
    return {"fire": (10, frames), "cold": (1, [ring(True)])}


def flare():
    """Flames on something small that burns."""
    frames = []
    for f in range(8):
        c = Canvas(28, 22)
        _flames(c, 5, 21, 9, 12, f, 2.2)
        k = f / 8
        c.px(9 + 3 * math.sin(k * 9), 11 - 10 * k, "fire2", int(255 * (1 - k))); c.px(17 + 2 * math.sin(k * 7), 8 - 8 * ((k + .5) % 1), "fire1", int(255 * (1 - (k + .5) % 1)))
        frames.append(c)
    return {"burn": (10, frames)}


def fish():
    """Shadows of fish below the surface, swimming to the right: a trout and small fry."""
    out = {}
    for tag, long, col, back in (("trout", 8, "1f5f80", "2b7593"), ("fry", 4, "27708f", "2b7593")):
        frames = []
        for f in range(8):
            c = Canvas(24, 12)
            for x in range(-long, long + 1):
                k = (x + long) / (2 * long)
                bend = (1 - k) ** 1.5 * 2.2 * math.sin(TAU * f / 8 - 3 * (1 - k))
                half = long * .32 * math.sin(math.pi * min(1, k * .86 + .1)) ** .8
                for y in range(round(5.5 + bend - half), round(5.5 + bend + half) + 1):
                    c.px(12 + x, y, back if y < 5.5 + bend - half * .4 else col, 190)
            swing = 2.6 * math.sin(TAU * f / 8 - 3.4)
            for d in (-1, 0, 1):
                c.px(12 - long - 1, round(5.5 + swing + d * 1.4), col, 190)
            frames.append(c)
        out[tag] = (10, frames)
    return out


def splash_ring():
    """A ring that spreads on water, and a smaller one for drops on the ground."""
    out = {}
    for tag, most, col in (("ring", 13, "d6f3ea"), ("drop", 5, "dfeef2")):
        frames = []
        for f in range(6):
            c = Canvas(32, 16)
            k = (f + 1) / 6
            for i in range(64):
                a = TAU * i / 64
                c.px(round(16 + most * k * math.cos(a)), round(8 + most * k * .45 * math.sin(a)), col, int(230 * (1 - k) + 25))
            if tag == "drop" and f < 2:
                c.rect(15, 5 - 2 * f, 1, 2, col); c.px(17, 6 - f, col)
            frames.append(c)
        out[tag] = (12, frames)
    return out


def tent():
    c = Canvas(92, 68)
    _shadow(c, 46, 62, 42, 5)
    b = Canvas(92, 68)
    for y in range(12, 62):
        k = (y - 12) / 49
        half = 4 + 34 * k + 2 * math.sin(k * math.pi)
        for x in range(int(-half), int(half) + 1):
            fold = (x * 3 + y) % 23 == 0
            b.px(46 + x, y, "cream1" if fold else "cream2" if x > half * 0.45 else "cream3" if x > -half * 0.5 else "cream4")
        for x in range(int(-half * 0.3), int(half * 0.3) + 1):
            if k > 0.18:
                b.px(46 + x, y, "ink" if abs(x) < half * 0.3 - 2 else "cream1")
    b.rect(45, 6, 3, 8, "wood3")
    c.blit(b.outline())
    c.line(10, 61, 4, 65, "wood3"); c.line(82, 61, 88, 65, "wood3")
    b = Canvas(92, 68)
    b.rect(48, 5, 11, 6, "red2"); b.rect(48, 5, 11, 1, "red3"); b.rect(57, 7, 2, 2, "ink")
    c.blit(b.outline())
    c.rect(39, 56, 14, 5, "teal2"); c.rect(39, 56, 14, 1, "teal3"); c.rect(39, 54, 5, 2, "cream4")
    return {"tent": (1, [c])}


def sawbuck():
    """A trunk on trestles, half sawn through."""
    c = Canvas(84, 46)
    _shadow(c, 42, 41, 36, 4)
    b = Canvas(84, 46)
    for x in (18, 60):
        b.line(x - 7, 41, x + 6, 16, "wood3"); b.line(x - 6, 41, x + 7, 16, "wood2"); b.line(x + 7, 41, x - 6, 16, "wood4"); b.line(x + 8, 41, x - 5, 16, "wood2")
    c.blit(b.outline())
    b = Canvas(84, 46)
    for x in range(6, 74):
        for y in range(12, 27):
            k = (y - 12) / 15
            b.px(x, y, ramp("bark", max(0.17, 0.78 - 0.55 * k - (0.15 if (x + y * 5) % 11 == 0 else 0))))
    b.ellipse(74, 19, 4, 7.4, "wood5"); b.ellipse(74, 19, 2, 4, "wood4")
    c.blit(b.outline())
    c.rect(41, 9, 1, 11, "ink")
    b = Canvas(84, 46)
    for i in range(34):
        b.rect(26 + i, 6 + abs(i - 17) // 8, 1, 4, "metal4"); b.px(26 + i, 10 + abs(i - 17) // 8, "metal2" if i % 2 else "metal4")
    b.rect(23, 2, 3, 7, "wood4"); b.rect(60, 2, 3, 7, "wood4")
    c.blit(b.outline())
    rnd = random.Random(2)
    for _ in range(26):
        c.rect(30 + rnd.randrange(26), 38 + rnd.randrange(6), 2, 1, "wood5" if rnd.random() < 0.6 else "cream3")
    return {"saw": (1, [c])}


def axe_stump():
    from valley import stump
    c = Canvas(36, 40)
    c.blit(stump()["stump"][1][0], 4, 15)
    b = Canvas(36, 40)
    b.line(19, 23, 30, 5, "wood4"); b.line(20, 23, 31, 5, "wood3"); b.rect(12, 17, 10, 6, "metal3"); b.rect(12, 17, 10, 1, "metal5"); b.rect(12, 21, 3, 3, "metal4")
    return {"axe": (1, [c.blit(b.outline())])}


def light_shaft():
    """Sun between the crowns."""
    frames = []
    for f in range(12):
        c = Canvas(120, 150)
        for x0, w, ph in ((38, 13, 0.0), (62, 22, 0.35), (92, 9, 0.7)):
            strength = 24 + 15 * math.sin(TAU * (f / 12 + ph))
            for y in range(150):
                fade = min(1, y / 30) * min(1, (150 - y) / 50)
                for i in range(w):
                    side = min(1, min(i, w - 1 - i) / 3 + 0.3)
                    x = int(x0 + i - y * 0.26)
                    if 0 <= x < 120:
                        c.px(x, y, "fff6c2", int(strength * fade * side))
        rnd = random.Random(1)
        for i in range(12):
            k = (f / 12 + rnd.random()) % 1
            c.px(rnd.randrange(24, 90) + 4 * math.sin(k * 6), 130 - 90 * k, "fff6c2", int(170 * math.sin(math.pi * k)))
        frames.append(c)
    return {"shine": (4, frames)}


def mine_mouth():
    c = Canvas(92, 78)
    b = Canvas(92, 78)
    b.ellipse(46, 40, 30, 32, "ink"); b.rect(17, 38, 59, 38, "ink")
    c.blit(b)
    for i, col in enumerate(("1b1322", "241a2c", "30243a")):
        c.ellipse(46, 48 + i * 2, 25 - i * 5, 26 - i * 5, col); c.rect(21 + i * 5, 48, 50 - i * 10, 28, col)
    b = Canvas(92, 78)
    for x in (10, 73):
        for i in range(9):
            for y in range(16, 76):
                b.px(x + i, y, "wood4" if i < 2 else "wood1" if i > 6 or (y * 2 + i * 7) % 31 == 0 else "wood3" if i < 5 else "wood2")
    for x in range(4, 88):
        for i in range(10):
            b.px(x, 8 + i, "wood5" if i == 0 else "wood1" if i > 7 or (x * 3 + i * 5) % 37 == 0 else "wood3" if i < 5 else "wood2")
    for x, s in ((20, 1), (71, -1)):
        for i in range(13):
            b.rect(x + s * i, 31 - i, 3, 3, "wood3")
    c.blit(b.outline())
    b = Canvas(92, 78)
    b.rect(43, 18, 6, 3, "iron3"); b.rect(42, 21, 8, 9, "gold2"); b.rect(43, 22, 6, 7, "fire3"); b.rect(42, 30, 8, 2, "iron2")
    c.blit(b.outline())
    for x in (12, 14, 77, 79):
        c.px(x, 13, "metal4")
    return {"mouth": (1, [c])}


def minecart():
    out = []
    for load in (True, False):
        c = Canvas(48, 40)
        _shadow(c, 24, 35, 19, 3)
        if load:
            for x, y, r, vein in ((14, 13, 6, 1), (24, 10, 7, 2), (34, 13, 6, 3)):
                _stone(c, x, y + r, r * 2, r * 2, _veined(vein + 30), vein, 7)
        b = Canvas(48, 40)
        for y in range(14, 31):
            k = (y - 14) / 16
            half = 20 - 4 * k
            for x in range(int(-half), int(half) + 1):
                b.px(24 + x, y, "iron4" if y == 14 else "iron3" if x < -half * 0.6 else "iron1" if x > half * 0.6 else "iron2")
        for x in (12, 24, 36):
            b.rect(x, 17, 1, 11, "iron1"); b.px(x, 17, "metal3"); b.px(x, 27, "metal3")
        c.blit(b.outline())
        if not load:
            c.rect(7, 15, 34, 1, "iron0")
        for x in (14, 34):
            b = Canvas(48, 40)
            b.ellipse(x, 33, 4, 4, "metal1"); b.ellipse(x, 33, 2, 2, "metal3")
            c.blit(b.outline())
        out.append(c)
    return {"cart": (1, out)}


def crane():
    """Lifts whatever is too heavy for the cart."""
    frames = []
    for f in range(8):
        s = 2.2 * math.sin(TAU * f / 8)
        c = Canvas(96, 112)
        _shadow(c, 34, 105, 26, 5)
        b = Canvas(96, 112)
        for x0, x1 in ((14, 32), (54, 36)):
            for d in range(4):
                b.line(x0 + d, 105, x1 + d, 48, "wood4" if d == 0 else "wood2" if d == 3 else "wood3")
        for y in range(18, 106):
            for i in range(6):
                b.px(32 + i, y, "wood4" if i < 2 else "wood1" if i == 5 or (y * 3 + i) % 29 == 0 else "wood3")
        for d in range(4):
            b.line(32, 40 + d, 84, 12 + d, "wood5" if d == 0 else "wood3" if d < 3 else "wood1")
        b.rect(20, 86, 30, 4, "wood3"); b.rect(20, 86, 30, 1, "wood5")
        b.ellipse(35, 72, 7, 7, "iron2"); b.ellipse(35, 72, 4, 4, "wood4")
        c.blit(b.outline())
        c.line(35, 20, 83, 13, "cream1"); c.line(37, 66, 37, 22, "cream2"); c.line(83, 15, 83 + s, 62, "cream2")
        _stone(c, round(83 + s), 80, 19, 16, _veined(41), 6, 8)
        c.line(round(74 + s), 71, round(83 + s), 62, "cream2"); c.line(round(92 + s), 71, round(83 + s), 62, "cream2")
        frames.append(c)
    return {"lift": (6, frames)}


def spring_steam():
    frames = []
    rnd = random.Random(5)
    puffs = [(rnd.uniform(22, 118), rnd.uniform(48, 74), rnd.random(), rnd.uniform(7, 14)) for _ in range(20)]
    for f in range(14):
        c = Canvas(140, 84)
        cloud = Canvas(140, 84)
        for x, y, ph, r in puffs:
            k = (f / 14 + ph) % 1
            rr = r * (0.5 + 0.7 * k)
            cx, cy = x + 5 * math.sin(k * 5 + ph * 9), y - 36 * k
            for py in range(int(cy - rr), int(cy + rr) + 1):
                for px in range(int(cx - rr), int(cx + rr) + 1):
                    d = math.hypot(px - cx, (py - cy) * 1.25) / rr
                    if d < 1 and 0 <= px < 140 and 0 <= py < 84:
                        old = cloud.a[py, px, 3]
                        level = (1 - d) * math.sin(math.pi * k) * 235
                        step = 26 * int(level / 26 + ((px + py) % 2) * 0.5)
                        cloud.px(px, py, "f2f6f4", max(int(old), min(175, step)))
        frames.append(c.blit(cloud))
    return {"steam": (7, frames)}


def spring_veil():
    """Water in front of whoever sits in it."""
    frames = []
    for f in range(6):
        c = Canvas(52, 16)
        for y in range(16):
            for x in range(52):
                d = math.hypot((x - 26) / 25, (y - 5) / 9)
                if d < 1 and y > 2:
                    c.px(x, y, "8fd9cf" if (y + round(math.sin(x * 0.4 + f))) % 5 == 0 else "57b7b4", 205 if d < 0.8 else 130)
        for i in range(2):
            r = ((f / 6 + i / 2) % 1) * 20
            for a in range(0, 360, 8):
                x, y = 26 + (5 + r) * math.cos(math.radians(a)), 5 + (2 + r * 0.42) * math.sin(math.radians(a))
                if y > 3:
                    c.px(x, y, "d6f3ea", int(200 * (1 - r / 20)))
        frames.append(c)
    return {"ripple": (6, frames)}


def shrine():
    """A tiny roof for somebody small and important."""
    c = Canvas(48, 52)
    _shadow(c, 24, 47, 18, 4)
    b = Canvas(48, 52)
    b.rect(9, 40, 30, 8, "stone2"); b.rect(9, 40, 30, 2, "stone4"); b.rect(13, 20, 22, 20, "wood2"); b.rect(16, 23, 16, 17, "ink")
    for i in range(12):
        b.rect(4 + i, 20 - i, 40 - 2 * i, 1, "teal3" if i % 4 == 3 else "teal2")
    b.rect(3, 20, 42, 2, "wood4")
    c.blit(b.outline())
    b = Canvas(48, 52)
    b.ellipse(24, 33, 5, 5, "stone4"); b.ellipse(24, 26, 4, 3.6, "stone5"); b.px(22, 26, "ink"); b.px(26, 26, "ink")
    c.blit(b.outline())
    c.rect(20, 30, 8, 2, "red2"); c.rect(17, 38, 3, 2, "gold2"); c.rect(28, 38, 4, 2, "bloom3")
    return {"shrine": (1, [c])}


def easel():
    """Wren was here, and will be back for it."""
    c = Canvas(48, 56)
    _shadow(c, 24, 51, 15, 3)
    b = Canvas(48, 56)
    b.line(24, 6, 12, 51, "wood3"); b.line(25, 6, 13, 51, "wood2"); b.line(24, 6, 36, 51, "wood3"); b.line(25, 6, 37, 51, "wood2"); b.rect(10, 34, 28, 3, "wood4")
    b.rect(11, 11, 26, 23, "cream4"); b.rect(12, 12, 24, 9, "water4"); b.rect(12, 21, 24, 12, "leaf3")
    b.ellipse(29, 16, 2.4, 2.4, "gold3"); b.ellipse(18, 22, 5, 3, "leaf4"); b.rect(22, 24, 4, 9, "water3"); b.rect(28, 20, 5, 5, "red2")
    c.blit(b.outline())
    b = Canvas(48, 56)
    b.rect(38, 46, 7, 6, "teal3"); b.rect(38, 46, 7, 1, "teal4"); b.line(40, 45, 39, 39, "wood4"); b.line(43, 45, 44, 38, "wood4")
    return {"easel": (1, [c.blit(b.outline())])}


def hammock():
    def frame(t):
        s = round(1.4 * math.sin(t))
        c = Canvas(96, 60)
        _shadow(c, 48, 55, 26, 3)
        b = Canvas(96, 60)
        for x in (6, 86):
            b.rect(x, 12, 4, 44, "wood3"); b.rect(x, 12, 1, 44, "wood5")
        c.blit(b.outline())
        c.line(9, 20, 20, 28, "cream1"); c.line(86, 20, 76, 28, "cream1")
        b = Canvas(96, 60)
        for x in range(20, 77):
            k = (x - 48) / 28
            y = 42 - 14 * k * k + s * (1 - k * k)
            for j in range(8 if abs(k) < 0.85 else 5):
                b.px(x, y + j - 4, ("teal3", "cream4", "red3")[(x // 4) % 3] if j else "cream4")
        c.blit(b.outline())
        return c
    return _sway(frame)


def birdhouse():
    c = Canvas(24, 56)
    _shadow(c, 12, 52, 6, 2)
    b = Canvas(24, 56)
    b.rect(11, 24, 3, 29, "wood2"); b.rect(11, 24, 1, 29, "wood4"); b.rect(5, 11, 15, 14, "teal3"); b.rect(5, 11, 4, 14, "teal4"); b.rect(17, 11, 3, 14, "teal2")
    for i in range(8):
        b.rect(2 + i, 11 - i, 21 - 2 * i, 1, "red2" if i % 3 else "red3")
    b.ellipse(12, 17, 2.6, 2.6, "ink"); b.rect(11, 21, 3, 1, "wood5")
    return {"house": (1, [c.blit(b.outline())])}


def angler():
    """A rod that fishes by itself, a bucket and a hat."""
    frames = []
    for f in range(6):
        c = Canvas(64, 44)
        b = Canvas(64, 44)
        b.rect(8, 30, 11, 10, "metal2"); b.rect(8, 30, 3, 10, "metal4"); b.ellipse(13.5, 30, 5.5, 2, "water3")
        b.ellipse(29, 38, 8, 3, "gold2"); b.ellipse(29, 35, 4.4, 3, "gold3"); b.rect(25, 36, 9, 1, "red2")
        b.line(20, 40, 52, 10, "wood3"); b.line(20, 41, 52, 11, "wood2")
        c.blit(b.outline())
        d = round(math.sin(TAU * f / 6))
        c.line(52, 10, 59, 34 + d, "cream3"); c.rect(58, 34 + d, 3, 2, "red2"); c.px(59, 33 + d, "fffaea")
        frames.append(c)
    return {"bob": (5, frames)}


WILD = {
    "cedar": cedar, "timber": timber, "iron_rock": iron_rock, "sky_rock": sky_rock,
    "ironbark": lambda: timber("ironleaf", "ironbark", ("bark1", "bark3", "bark4"), False), "moonwood": lambda: timber("moonleaf", "moonbark", ("sky3", "sky4", "sky5"), False),
    "notches": notches, "hand_tools": hand_tools, "soft_spot": soft_spot, "willow": willow, "moor_pine": moor_pine, "poplar": _spire("birch", 10, 11), "cypress": _spire("pine", 8.5, 14, 112), "fruit_tree": fruit_tree,
    "flare": flare, "fish": fish, "splash_ring": splash_ring,
    "hollow_oak": hollow_oak, "snag": snag, "arch": arch, "swing": swing, "boulder": boulder, "slab": slab, "copper_rock": copper_rock, "ore_rock": ore_rock, "crystal": crystal, "cairn": cairn,
    "fern": fern, "heather": heather, "clover": clover, "giant_log": giant_log, "trunk_bridge": trunk_bridge, "cart": cart, "stone_lantern": stone_lantern, "fairy_ring": fairy_ring, "picnic": picnic,
    "beehives": beehives, "campfire": campfire, "tent": tent, "sawbuck": sawbuck, "axe_stump": axe_stump, "light_shaft": light_shaft, "mine_mouth": mine_mouth, "minecart": minecart, "crane": crane,
    "spring_steam": spring_steam, "spring_veil": spring_veil, "shrine": shrine, "easel": easel, "hammock": hammock, "birdhouse": birdhouse, "angler": angler,
}
