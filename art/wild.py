"""The wilder parts of the valley: old trees, stones of every kind, undergrowth, and small scenes along the paths."""
import math
import random

from nature import TAU, _canopy, _shadow, bent
from px import RAMPS, Canvas, ramp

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


# back, side, face, edge, and three tones of the handle
TOOLS = {
    "old": ("stone1", "stone2", "stone3", "stone5", ("wood2", "wood3", "wood4")), "copper": ("amber1", "amber2", "amber3", "amber5", ("wood2", "wood3", "wood4")),
    "iron": ("metal1", "metal2", "metal3", "metal5", ("ironbark2", "ironbark3", "ironbark4")), "star": ("sky1", "sky2", "sky3", "sky5", ("moonbark2", "moonbark3", "moonbark4")),
}


def hand_tool(kind, back, side, face, edge, handle, rim=True):
    """An axe or a pickaxe, standing on the end of the handle. handle: its tones from dark to light."""
    tool = Canvas(24, 26)
    if kind == "axe":
        tool.rect(11, 5, 2, 20, handle[1]); tool.rect(11, 5, 1, 20, handle[2]); tool.rect(11, 22, 2, 3, handle[0])
        for x, y0, y1 in ((9, 5, 9), (10, 5, 9), (13, 5, 9), (14, 5, 9), (15, 5, 10), (16, 4, 11), (17, 3, 12), (18, 3, 12), (19, 4, 11)):
            tool.rect(x, y0, 1, y1 - y0, side if x > 14 else back); tool.rect(x, y0, 1, max(1, (y1 - y0) // 2), face)
        tool.rect(11, 4, 2, 6, back); tool.rect(18, 3, 1, 9, edge); tool.rect(19, 4, 1, 7, edge)
    else:
        tool.rect(11, 4, 2, 21, handle[1]); tool.rect(11, 4, 1, 21, handle[2]); tool.rect(11, 22, 2, 3, handle[0])
        for x in range(2, 22):
            y = 3 + round(((x - 11.5) / 9.5) ** 2 * 5)
            tool.rect(x, y, 1, 3 if 6 < x < 17 else 2, face); tool.px(x, y, edge)
        tool.rect(10, 2, 4, 5, side); tool.rect(10, 2, 4, 1, edge)
    return tool.outline() if rim else tool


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
    "notches": notches, "soft_spot": soft_spot,
    "flare": flare, "fish": fish, "splash_ring": splash_ring,
    "clover": clover, "trunk_bridge": trunk_bridge, "cart": cart, "stone_lantern": stone_lantern, "fairy_ring": fairy_ring, "picnic": picnic,
    "beehives": beehives, "campfire": campfire, "tent": tent, "sawbuck": sawbuck, "light_shaft": light_shaft, "mine_mouth": mine_mouth, "minecart": minecart, "crane": crane,
    "spring_steam": spring_steam, "spring_veil": spring_veil, "shrine": shrine, "easel": easel, "hammock": hammock, "birdhouse": birdhouse, "angler": angler,
}
