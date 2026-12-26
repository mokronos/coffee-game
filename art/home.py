"""Inside the cottage: the room, a water bed for the player and one for a friend, the door that opens by itself, the magic mirror, and the night over the valley.

The room lies south of the valley on the same map, so far away that nobody sees one from the other.
"""
import math
import random

import numpy as np

from furniture import _monstera
from px import RAMPS, Canvas, rgb
from town import GLOW, TAU, _beam, _planks

# the floor on the map: left, top, right, bottom
FLOOR = (1104, 2864, 1456, 2984)
WALL, SIDE, EDGE = 54, 10, 8
# the way out, in the middle of the front wall
DOOR = (1266, 1294)
PICTURE = (860, 440)
MIDDLE = (1280, 2904)
BED = (92, 104)
# what stands where: sheet, x, y, tag, its foot (left, top, right, bottom)
FURNITURE = [
    ("water_bed", 1156, 2972, "still", (-42, -82, 42, 0)),
    ("water_bed", 1404, 2972, "still", (-42, -82, 42, 0)),
    ("night_stand", 1213, 2886, "glow", (-9, -8, 9, 0)),
    ("night_stand", 1347, 2886, "glow", (-9, -8, 9, 0)),
    ("stove", 1264, 2882, "fire", (-18, -14, 18, 0)),
    ("magic_mirror", 1307, 2882, "gleam", (-13, -7, 13, 0)),
    ("tea_table", 1324, 2972, None, (-17, -14, 17, 0)),
    ("house_plant", 1218, 2974, None, (-7, -6, 7, 0)),
]
BEDS = [(x, y) for sheet, x, y, *_ in FURNITURE if sheet == "water_bed"]
RUG = (1280, 2934)
WINDOWS = [(x, 2852) for x, _ in BEDS]
# what can be used there: kind, where it is, where to stand
SPOTS = [("WaterBed", 0, (1156, 2972), (1208, 2944)), ("WaterBed", 1, (1404, 2972), (1352, 2944)), ("Mirror", 0, (1307, 2882), (1307, 2892)), ("Way", 0, (1280, 2992), (1280, 2978))]
LAMPS = [(1213, 2860, 70, 26), (1347, 2860, 70, 26), (1264, 2872, 64, 14), (1280, 2890, 230, 60)]


def _shade(colour, k):
    return "".join(f"{max(0, min(255, int(v * k))):02x}" for v in rgb(colour))


def room():
    w, h = PICTURE
    left, top = MIDDLE[0] - w // 2, MIDDLE[1] - h // 2
    c = Canvas(w, h)
    c.rect(0, 0, w, h, "17111c")
    x0, y0, x1, y1 = FLOOR[0] - left, FLOOR[1] - top, FLOOR[2] - left, FLOOR[3] - top
    rnd = random.Random(4)
    # walls around, seen from above
    c.rect(x0 - SIDE, y0 - WALL - 6, x1 - x0 + 2 * SIDE, y1 - y0 + WALL + EDGE + 6, "wood1")
    c.rect(x0 - SIDE, y0 - WALL - 6, x1 - x0 + 2 * SIDE, 1, "wood3"); c.rect(x0 - SIDE, y0 - WALL - 6, 1, y1 - y0 + WALL + EDGE + 6, "wood3")
    # floor boards
    for row, y in enumerate(range(y0, y1, 10)):
        x = x0 - rnd.randrange(60)
        while x < x1:
            long, tone = rnd.randrange(44, 84), rnd.choice(("bb7a49", "c78652", "c17f4d", "b57345"))
            a, b = max(x, x0), min(x + long, x1)
            if a < b:
                c.rect(a, y, b - a, 10, tone); c.rect(a, y, b - a, 1, _shade(tone, 1.12)); c.rect(a, y + 9, b - a, 1, _shade(tone, 0.72)); c.rect(a, y, 1, 10, _shade(tone, 0.72))
                for _ in range(2):
                    g = rnd.randrange(a, max(a + 1, b - 12)); c.rect(g, y + rnd.randrange(3, 8), min(rnd.randrange(5, 14), b - g), 1, _shade(tone, 0.9))
            x += long
    # wallpaper with little sprigs above a wainscot
    paper, pale = "7fa79a", "94baa9"
    c.rect(x0, y0 - WALL, x1 - x0, WALL, paper)
    for i, x in enumerate(range(x0, x1, 16)):
        c.rect(x, y0 - WALL, 8, WALL, "87b0a2")
        for y in range(y0 - WALL + 6 + (i % 2) * 7, y0 - 18, 14):
            c.px(x + 4, y, "f2d9b0"); c.px(x + 3, y + 1, pale); c.px(x + 5, y + 1, pale); c.px(x + 4, y + 2, "5d8a7c"); c.px(x + 4, y + 3, "5d8a7c")
    c.rect(x0, y0 - WALL, x1 - x0, 3, "5c8175"); c.rect(x0, y0 - WALL + 3, x1 - x0, 1, "6c9487")
    c.rect(x0, y0 - 18, x1 - x0, 18, "wood3")
    for x in range(x0, x1, 12):
        c.rect(x, y0 - 16, 1, 14, "wood2"); c.rect(x + 1, y0 - 16, 1, 14, "wood4")
    c.rect(x0, y0 - 19, x1 - x0, 3, "wood4"); c.rect(x0, y0 - 19, x1 - x0, 1, "wood5"); c.rect(x0, y0 - 16, x1 - x0, 1, "wood1"); c.rect(x0, y0 - 2, x1 - x0, 2, "wood1")
    for x in (x0, x1 - 6):
        _beam(c, x, y0 - WALL, 6, WALL)
    _beam(c, x0, y0 - WALL, x1 - x0, 4)
    # the shade of the walls on the floor
    for j in range(7):
        c.a[y0 + j, x0:x1, :3] = (c.a[y0 + j, x0:x1, :3] * (0.7 + 0.04 * j)).astype(np.uint8)
    for i in range(5):
        c.a[y0:y1, x0 + i, :3] = (c.a[y0:y1, x0 + i, :3] * (0.76 + 0.05 * i)).astype(np.uint8)
    # a shelf with books, and pictures of people from the valley
    _shelf(c, x0 + 90, y0 - 42)
    _shelf(c, x1 - 128, y0 - 42)
    for x, y, w_, h_, sky, land in ((x0 + 11, y0 - 45, 13, 12, "f7c65c", "3f7f62"), (x1 - 25, y0 - 46, 14, 17, "93d3d6", "a04a72")):
        c.rect(x - 1, y - 1, w_ + 2, h_ + 2, "ink"); c.rect(x, y, w_, h_, "wood4"); c.rect(x + 2, y + 2, w_ - 4, h_ - 4, sky)
        for i in range(w_ - 4):
            up = round(2 + 1.6 * math.sin(i * 0.8 + x)); c.rect(x + 2 + i, y + h_ - 2 - up, 1, up, land)
    # front wall with the way out, where the light of the day falls in
    a, b = DOOR[0] - left, DOOR[1] - left
    c.rect(x0 - SIDE, y1, x1 - x0 + 2 * SIDE, EDGE, "wood1"); c.rect(x0 - SIDE, y1, x1 - x0 + 2 * SIDE, 1, "wood3"); c.rect(x0 - SIDE, y1 + EDGE - 1, x1 - x0 + 2 * SIDE, 1, "wood0")
    c.rect(a, y1, b - a, EDGE + 6, "d9b98a"); c.rect(a, y1 + EDGE, b - a, 6, "8f7a5c"); c.rect(a - 3, y1, 3, EDGE, "wood4"); c.rect(b, y1, 3, EDGE, "wood4")
    c.rect(a - 1, y1 - 11, b - a + 2, 10, "8a4a26"); c.rect(a, y1 - 10, b - a, 8, "c07f2e")
    for x in range(a + 2, b - 1, 4):
        c.rect(x, y1 - 8, 2, 4, "efb845")
    return {"home_room": (1, [c])}


def _shelf(c, x, y):
    rnd = random.Random(9)
    c.rect(x - 1, y + 13, 40, 5, "ink"); c.rect(x, y + 14, 38, 3, "wood4"); c.rect(x, y + 14, 38, 1, "wood5")
    at = x + 2
    while at < x + 26:
        w, h = rnd.randrange(3, 5), rnd.randrange(8, 13)
        tone = rnd.choice(("red2", "teal2", "gold2", "blue1", "cream2", "bloom1"))
        c.rect(at, y + 14 - h, w, h, tone); c.rect(at, y + 14 - h, 1, h, _shade(tone, 0.6)); c.rect(at + 1, y + 16 - h, w - 1, 1, "cream3")
        at += w
    c.rect(x + 29, y + 7, 6, 7, "cream3"); c.rect(x + 29, y + 7, 1, 7, "cream4"); c.rect(x + 34, y + 7, 1, 7, "cream1"); c.rect(x + 31, y + 9, 2, 2, "red2")


def window():
    """The light in it follows the hour: night, dawn, day, dusk."""
    out = []
    skies = {"night": ("1d2250", "2c3570", "18302f"), "dawn": ("f0a48a", "fbd59a", "3f6a58"), "day": ("7fc4dc", "c5ebee", "69a34c"), "dusk": ("8a5a94", "f0936a", "2f5a50")}
    for name, (high, low, hill) in skies.items():
        c = Canvas(50, 40)
        c.rect(6, 3, 38, 32, "wood1"); c.rect(7, 4, 36, 30, "wood4"); c.rect(9, 6, 32, 25, high)
        for j in range(12):
            for i in range(32):
                if (i * 7 + j * 5) % 12 < j + 1:
                    c.px(9 + i, 14 + j, low)
        for i in range(32):
            up = round(6 + 3 * math.sin(i * 0.23 + 1)); c.rect(9 + i, 31 - up, 1, up, hill)
        if name == "night":
            for x, y in ((13, 9), (22, 13), (36, 11), (30, 8), (17, 18)):
                c.px(x, y, "fffaea")
        c.rect(24, 6, 2, 25, "wood4"); c.rect(9, 17, 32, 2, "wood4"); c.rect(24, 6, 1, 25, "wood5"); c.rect(5, 33, 40, 3, "wood5"); c.rect(5, 35, 40, 1, "wood2")
        for x, way in ((2, 1), (48, -1)):
            for j in range(29):
                wide = 9 - (j > 16) * 2 - (j > 13) * 1
                for i in range(wide):
                    c.px(x + way * i - (way < 0), 3 + j, "red3" if i % 3 == 0 else "red2" if i % 3 == 1 else "8f2a35")
            c.rect(min(x, x + way * 7), 19, 7, 1, "gold2")
        c.rect(0, 1, 50, 2, "wood2"); c.rect(0, 1, 50, 1, "wood4")
        out.append((name, c.outline()))
    return {name: (1, [c]) for name, c in out}


# --- the water bed ---------------------------------------------------------

def _rounded(x, y, w, h, r):
    dx, dy = max(r - x, x - (w - 1 - r), 0), max(r - y, y - (h - 1 - r), 0)
    return dx * dx + dy * dy <= r * r + 0.8


def _water(c, t, dent, swell):
    """The mattress: water in a skin, with a goldfish. dent is how deep somebody presses into the middle."""
    x0, y0, w, h = 8, 22, 76, 62
    tones = ["2f86a5", "3f9fba", "57b7cb", "78cddb", "a5e4e8"]
    for j in range(h):
        for i in range(w):
            if not _rounded(i, j, w, h, 11):
                continue
            nx, ny = i / w - 0.5, j / h - 0.5
            far = math.hypot(nx * 1.15, ny)
            wave = 0.5 + 0.16 * math.sin(TAU * (nx * 1.7 + ny * 0.9 - t)) + 0.13 * math.sin(TAU * (ny * 2.1 - nx * 0.8 + t)) + swell * 0.34 * math.sin(TAU * (far * 3.1 - t * 2)) * (1.1 - far)
            wave -= 0.75 * dent * math.exp(-(far / 0.2) ** 2) - 0.32 * dent * math.exp(-((far - 0.34) / 0.1) ** 2)
            wave += 0.22 * (0.5 - j / h) - 0.4 * (min(i, w - 1 - i, j, h - 1 - j) < 2)
            c.px(x0 + i, y0 + j, tones[max(0, min(4, int(wave * 5)))])
            if 0.505 < wave < 0.53 and min(i, w - 1 - i, j, h - 1 - j) > 3:
                c.px(x0 + i, y0 + j, "d9f6f2")
    a = TAU * t
    fx, fy = 46 + 19 * math.cos(a), 63 + 8 * math.sin(a)
    way = 1 if math.sin(a) < 0 else -1
    if dent < 0.5:
        c.rect(round(fx) - 2, round(fy) - 1, 5, 3, "f58a25"); c.px(fx + 2 * way, fy - 1, "ffd34d"); c.px(fx + 2 * way, fy, "ink")
        c.px(fx - 3 * way, fy - 1, "ffd34d"); c.px(fx - 3 * way, fy + 1, "ffd34d"); c.px(fx - 4 * way, fy - 2, "f58a25"); c.px(fx - 4 * way, fy + 2, "f58a25")


def _pillow(c, x, y, w, h, sink=0):
    p = Canvas(*BED)
    for j in range(h):
        for i in range(w):
            if _rounded(i, j, w, h, 5):
                shade = "fffaea" if j < h * 0.42 and i < w * 0.75 else "fbeccb" if j < h * 0.75 else "ecd0a8"
                p.px(x + i, y + j + sink, shade)
    p.rect(x + 5, y + h // 2 + sink, 3, 1, "ecd0a8"); p.rect(x + w - 9, y + h // 2 - 1 + sink, 4, 1, "ecd0a8")
    c.blit(p.outline())


def _frame(c, front=True):
    """Rounded wood with a heart in the headboard."""
    w, h = BED
    b = Canvas(w, h)
    for j in range(34):
        half = 42 - max(0, 9 - j) ** 2 * 0.16
        b.rect(round(46 - half), 2 + j, round(2 * half), 1, "wood4" if j < 2 else "wood3")
    for x in range(12, 82, 11):
        b.rect(x, 6, 1, 26, "wood2"); b.rect(x + 1, 6, 1, 26, "wood4")
    for dx, dy in ((-3, 0), (3, 0)):
        b.ellipse(45.5 + dx, 10 + dy, 3, 3, "red3")
    for j in range(6):
        b.rect(40 + j, 11 + j, 12 - 2 * j, 1, "red3")
    b.px(41, 9, "f7a98a"); b.px(42, 8, "f7a98a")
    b.rect(3, 18, 86, 80, "wood3"); b.rect(3, 18, 2, 80, "wood5"); b.rect(87, 18, 2, 80, "wood1")
    b.rect(3, 86, 86, 14, "wood3"); b.rect(3, 86, 86, 2, "wood5"); b.rect(3, 98, 86, 2, "wood1")
    for x in (22, 46, 70):
        b.ellipse(x - 0.5, 92.5, 5, 3, "wood2"); b.ellipse(x - 0.5, 92, 3.6, 2, "gold2")
    c.blit(b.outline())
    for x in (6, 80):
        c.rect(x, 100, 6, 3, "ink")


def _bed(t, dent=0.0, swell=0.0):
    c = Canvas(*BED)
    _frame(c)
    c.rect(7, 21, 78, 64, "1f4a6e")
    _water(c, t, dent, swell)
    _pillow(c, 26, 20, 40, 15, round(2 * dent))
    # the blanket, folded at the foot
    b = Canvas(*BED)
    for j in range(11):
        for i in range(76):
            if _rounded(i, j, 76, 11, 3):
                b.px(8 + i, 73 + j + round(math.sin(i * 0.2 + TAU * t) * swell), _patch(i, j + 40) if j > 2 else "fffaea")
    c.blit(b.outline())
    return c


def _patch(i, j):
    """Patchwork in warm colours."""
    square = ["e5735a", "f7c65c", "fbeccb", "d2749a", "5eb59a"][((i // 11) * 2 + (j // 9) * 3) % 5]
    return _shade(square, 0.82 if i % 11 == 0 or j % 9 == 0 else 1.08 if i % 11 == 1 or j % 9 == 1 else 1)


def bed():
    n = 10
    press = [(1.0, 0.4), (0.7, 0.9), (0.35, 1.0), (0.1, 0.9)]
    return {"still": (6, [_bed(f / n, 0, 0.12) for f in range(n)]), "press": (14, [_bed(f / 4, d, s) for f, (d, s) in enumerate(press)]),
            "wave": (12, [_bed(f / n, 0.12, 0.8) for f in range(n)]), "sunk": (6, [_bed(f / n, 0.4, 0.25) for f in range(n)])}


def cover():
    """The blanket pulled up, with somebody breathing below it."""
    frames = []
    for f in range(12):
        t = f / 12
        breath = 0.5 + 0.5 * math.sin(TAU * t)
        c = Canvas(*BED)
        for i in range(78):
            body = math.exp(-((i - 38.5) / 13) ** 2)
            rim = 47 - round(body * (1.5 + 1.4 * breath)) + round(1.2 * math.sin(i * 0.17 + TAU * t))
            for y in range(rim, 85):
                j = y - rim
                if y > 80 and (i < y - 80 or i > 77 - (y - 80)):
                    continue
                fold = 1 - 0.22 * (0.3 < math.sin(i * 0.19 + y * 0.05) < 0.55)
                bulge = body * math.exp(-((y - 62) / 20) ** 2) * (0.6 + 0.4 * breath)
                light = fold * (1 + 0.16 * bulge * (1 if i < 40 else -1.4))
                c.px(7 + i, y, _shade("fffaea" if j < 4 else _patch(i, y + round(2 * bulge)), light if j != 4 else 0.8))
        frames.append(c.outline())
    return {"asleep": (6, frames)}


# --- furniture -------------------------------------------------------------

def _shadow(c, cx, cy, rx, ry):
    s = Canvas(c.w, c.h)
    s.ellipse(cx, cy, rx, ry, "2b1a24"); s.a[s.a[..., 3] > 0, 3] = 70
    c.blit(s)


def night_stand():
    frames = []
    for f in range(6):
        c = Canvas(26, 44)
        _shadow(c, 13, 41, 11, 2)
        b = Canvas(26, 44)
        b.rect(4, 24, 18, 4, "wood4"); b.rect(4, 24, 18, 1, "wood5"); b.rect(5, 28, 16, 13, "wood3"); b.rect(7, 30, 12, 7, "wood2"); b.rect(8, 31, 10, 5, "wood3"); b.rect(12, 33, 2, 1, "gold2")
        c.blit(b.outline())
        p = Canvas(26, 44)
        p.rect(11, 19, 4, 5, "teal2"); p.rect(11, 19, 1, 5, "teal4")
        for j in range(9):
            half = 4 + j * 0.45
            p.rect(round(13 - half), 10 + j, round(2 * half), 1, GLOW[0] if j < 5 + (f % 3 == 0) else GLOW[1])
        c.blit(p.outline())
        c.rect(18, 21, 4, 3, "red2"); c.rect(18, 21, 4, 1, "cream3")
        frames.append(c)
    return {"glow": (4, frames)}


def stove():
    frames = []
    for f in range(8):
        t = f / 8
        c = Canvas(44, 86)
        _shadow(c, 22, 82, 19, 3)
        b = Canvas(44, 86)
        b.rect(19, 0, 6, 46, "iron2"); b.rect(19, 0, 1, 46, "iron4"); b.rect(24, 0, 1, 46, "iron0"); b.rect(18, 20, 8, 2, "iron3"); b.rect(18, 40, 8, 2, "iron3")
        b.rect(6, 44, 32, 6, "iron3"); b.rect(6, 44, 32, 1, "iron4"); b.rect(7, 50, 30, 28, "iron2"); b.rect(7, 50, 2, 28, "iron3"); b.rect(35, 50, 2, 28, "iron1")
        for x in (8, 32):
            b.rect(x, 78, 4, 4, "iron1")
        c.blit(b.outline())
        c.rect(12, 55, 20, 16, "ink"); c.rect(13, 56, 18, 14, "5c1a2b")
        for i in range(18):
            tall = 5 + 3 * math.sin(i * 0.9 + TAU * t) + 2.5 * math.sin(i * 1.7 - 2 * TAU * t)
            for j in range(max(1, int(tall))):
                c.px(13 + i, 69 - j, "fire3" if j < tall * 0.3 else "fire2" if j < tall * 0.55 else "fire1" if j < tall * 0.8 else "fire0")
        c.rect(12, 62, 20, 1, "iron1"); c.rect(21, 55, 2, 16, "iron1"); c.rect(33, 61, 2, 4, "gold2")
        k = Canvas(44, 86)
        k.ellipse(14, 40, 6, 4.4, "teal2"); k.rect(9, 38, 3, 2, "teal4"); k.rect(12, 34, 4, 2, "teal3"); k.rect(20, 37, 2, 2, "teal2"); k.rect(21, 35, 2, 2, "teal2"); k.rect(10, 32, 8, 1, "iron3")
        c.blit(k.outline())
        for i in range(9):
            c.px(23 + math.sin(i * 0.6 - TAU * t) * 1.4, 33 - i, "fffaea", 190 - 18 * i)
        frames.append(c)
    return {"fire": (9, frames)}


def mirror():
    """A tall oval glass in a golden frame. The inside swirls."""
    frames, tones = [], ["3b3a78", "4d59a0", "6b86c4", "93b8de", "c6e4ee"]
    for f in range(12):
        t = f / 12
        c = Canvas(40, 62)
        _shadow(c, 20, 58, 15, 2)
        b = Canvas(40, 62)
        b.rect(9, 52, 4, 6, "gold1"); b.rect(27, 52, 4, 6, "gold1"); b.rect(8, 57, 6, 2, "gold2"); b.rect(26, 57, 6, 2, "gold2")
        b.ellipse(19.5, 30, 14, 25, lambda nx, ny: "gold3" if nx + ny < -0.6 else "gold2" if nx + ny < 0.5 else "gold1")
        for x, y in ((19, 3), (15, 5), (23, 5)):
            b.ellipse(x + 0.5, y, 2.4, 2.4, "gold2"); b.px(x, y - 1, "gold3")
        c.blit(b.outline())
        c.rect(18, 3, 3, 3, "bloom2"); c.px(18, 3, "bloom4")

        def glass(nx, ny):
            swirl = math.sin(3 * math.atan2(ny, nx) + 5 * math.hypot(nx, ny) - TAU * t)
            v = 0.5 - 0.35 * (nx + ny) * 0.8 + 0.18 * swirl + (0.3 if abs(nx + ny * 0.5 + 0.3) < 0.09 else 0)
            return tones[max(0, min(4, int(v * 5)))]
        c.ellipse(19.5, 30, 11, 21.5, "gold0"); c.ellipse(19.5, 30, 10, 20.5, glass)
        for i, (x, y) in enumerate(((13, 16), (26, 40), (24, 20), (15, 42))):
            k = (t + i / 4) % 1
            if k < 0.35:
                r = 1 if 0.08 < k < 0.27 else 0
                c.rect(x - r, y, 2 * r + 1, 1, "ffffff"); c.rect(x, y - r, 1, 2 * r + 1, "ffffff")
        frames.append(c)
    return {"gleam": (7, frames)}


def mirror_frame():
    """The same mirror from close up, with an empty glass."""
    c = Canvas(150, 190)
    b = Canvas(150, 190)
    lit = lambda nx, ny: "gold3" if nx + ny < -0.75 else "gold2" if nx + ny < 0.35 else "gold1"
    for i in range(24):
        a = TAU * i / 24
        b.ellipse(74.5 + 65 * math.cos(a), 98 + 83 * math.sin(a), 6.5, 6.5, lambda nx, ny, a=a: lit(nx * 0.6 + math.cos(a) * 0.7, ny * 0.6 + math.sin(a) * 0.7))
    b.ellipse(74.5, 98, 67, 85, lit)
    b.ellipse(74.5, 13, 12, 9, "gold2"); b.ellipse(73, 11.5, 9, 6, "gold3")
    c.blit(b.outline())
    c.ellipse(74.5, 98, 62, 80, "gold0"); c.ellipse(74.5, 98, 60, 78, lambda nx, ny: "gold2" if nx + ny > 0.8 else "gold1")
    tones = ["b9cfe2", "a6c0da", "93b0d0", "839fc4", "7690b8"]

    def glass(nx, ny):
        if abs(nx + ny * 0.7 + 0.72) < 0.07 or abs(nx + ny * 0.7 + 0.5) < 0.025:
            return "dcebf2"
        return tones[max(0, min(4, int((ny * 0.5 + 0.5 + nx * 0.12) * 5)))]
    c.ellipse(74.5, 98, 57, 75, glass)
    for y in range(140, 174):  # the floor
        half = 57 * math.sqrt(max(0, 1 - ((y - 98) / 75) ** 2)) - 0.5
        c.rect(round(74.5 - half), y, round(2 * half) + 1, 1, "wood3" if y % 9 == 5 else "wood4")
        for x in range(round(74.5 - half) + 1, round(74.5 + half)):
            if y == 140:
                c.px(x, y, "wood2")
    c.ellipse(74.5, 10.5, 4.6, 4.6, "bloom1"); c.ellipse(74.5, 10.5, 3.6, 3.6, "bloom2"); c.rect(72, 8, 2, 2, "bloom4")
    return {"frame": (1, [c])}


def tea_table():
    c = Canvas(44, 34)
    _shadow(c, 22, 31, 18, 3)
    b = Canvas(44, 34)
    b.rect(19, 18, 6, 12, "wood2"); b.rect(13, 28, 18, 3, "wood1")
    b.ellipse(21.5, 16, 18, 8, "wood2"); b.ellipse(21.5, 14, 18, 8, "wood4"); b.ellipse(20, 13, 14, 5.6, "wood5")
    c.blit(b.outline())
    k = Canvas(44, 34)
    k.rect(24, 7, 7, 6, "red2"); k.rect(24, 7, 7, 1, "coffee3"); k.rect(24, 8, 1, 5, "red3"); k.rect(31, 9, 2, 2, "red2")
    c.blit(k.outline())
    k = Canvas(44, 34)
    k.rect(9, 11, 11, 4, "blue1"); k.rect(9, 11, 11, 1, "cream3"); k.rect(10, 8, 9, 3, "gold1"); k.rect(10, 8, 9, 1, "cream3")
    c.blit(k.outline())
    return {"set": (1, [c])}


def house_plant():
    c = Canvas(32, 50)
    _shadow(c, 16, 46, 9, 2)
    for x, y, ang, size, tone in ((9, 16, -140, 10, 2), (23, 15, -40, 10, 2), (16, 12, -92, 12, 3), (8, 25, 165, 9, 2), (24, 24, 17, 9, 3)):
        c.line(16, 36, x, y, "pine2"); _monstera(c, x, y, math.radians(ang), size, tone)
    b = Canvas(32, 50)
    for y in range(34, 47):
        half = 7.6 - (y - 34) * 0.18
        b.rect(round(16 - half), y, round(2 * half), 1, "gold1" if y < 37 else "cream2")
    b.rect(10, 38, 2, 7, "cream4")
    c.blit(b.outline())
    return {"green": (1, [c])}


def rug():
    c = Canvas(108, 64)
    rings = ("c2443f", "fbeccb", "e5735a", "f7c65c", "8f2a35", "fbeccb", "c2443f")
    for y in range(64):
        for x in range(108):
            d = math.hypot((x - 53.5) / 53, (y - 31.5) / 31)
            if d < 1:
                c.px(x, y, _shade(rings[int(d * 7)], 0.9 + 0.12 * ((x + y) % 2)))
            elif d < 1.05 and x % 3 == 0:
                c.px(x, y, "fbeccb")
    return {"round": (1, [c])}


def door():
    """The front door of the cottage, from shut to open. It turns inwards, and behind it the room is warm."""
    frames = []
    for k in (0, 0.3, 0.6, 0.85, 1):
        c = Canvas(24, 44)
        c.rect(0, 0, 24, 44, "ink"); c.rect(1, 1, 22, 42, "4a2114")
        for j in range(42):
            for i in range(22):
                if math.hypot((i - 11) / 11, (j - 30) / 26) < 1:
                    c.px(1 + i, 1 + j, "a5602e" if math.hypot((i - 11) / 7, (j - 32) / 18) < 1 else "74391d")
        c.rect(1, 36, 22, 7, "c78652"); c.rect(1, 36, 22, 1, "87502f")
        w = max(3, round(22 * math.cos(k * math.pi / 2)))
        for i in range(w):
            u = i / w * 22
            for j in range(42):
                tone = "teal1" if u % 6 < 1 else "teal3" if j == 0 else "teal2"
                if 5 <= u < 17 and 5 <= j < 15:
                    tone = GLOW[1] if not 10 <= u < 11 else "teal1"
                if 18 <= u < 20 and 22 <= j < 25:
                    tone = "gold3"
                c.px(1 + i, 1 + j, _shade(tone, 1 - 0.4 * k))
        if w < 22:
            c.rect(1 + w, 1, 1, 42, "ink")
        frames.append(c)
    return {"open": (1, frames)}


# --- the night over the valley ---------------------------------------------

SKY = (640, 270)


def _noise(w, scale, seed):
    r = np.random.default_rng(seed).random(w // scale + 3)
    x = np.arange(w) / scale
    i = x.astype(int)
    f = x - i
    f = f * f * (3 - 2 * f)
    return r[i] * (1 - f) + r[i + 1] * f


def _gradient(tones, bottom):
    """Bands of colour that run into each other in a dither."""
    w, h = SKY
    c = Canvas(w, h)
    bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16
    ys, xs = np.mgrid[0:h, 0:w]
    v = np.clip(ys / bottom, 0, 0.999) * (len(tones) - 1)
    k = np.clip(v.astype(int) + (v % 1 > bayer[ys % 4, xs % 4]), 0, len(tones) - 1)
    c.a[..., :3] = np.array([rgb(t) for t in tones], np.uint8)[k]; c.a[..., 3] = 255
    return c


def sky():
    night = _gradient(["0f1233", "161b45", "1f2759", "2c3670", "3e4a86"], 200)
    rnd = random.Random(12)
    for _ in range(230):
        x, y = rnd.randrange(640), int(rnd.random() ** 1.4 * 170)
        night.px(x, y, rnd.choice(("fffaea", "b9c6ea", "8d9bd0")))
        if rnd.random() < 0.07:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                night.px(x + dx, y + dy, "6f7db8")
    dawn = _gradient(["6fa8d6", "a3c6dc", "f3d9b4", "fbc087", "f59a72", "ea7f74"], 200)
    for cx, cy, long in ((90, 60, 60), (250, 38, 44), (430, 70, 74), (560, 44, 50), (330, 96, 54)):
        for i in range(-long, long):
            tall = 5 * math.sqrt(max(0, 1 - (i / long) ** 2)) * (0.6 + 0.4 * math.sin(i * 0.21 + cx))
            for j in range(max(0, round(tall))):
                dawn.px(cx + i, cy - j, "fff0d2" if j > tall - 2 else "f7c0a2")
    return {"night": (1, [night]), "dawn": (1, [dawn])}


def hills():
    """The valley from its edge: mountains, forest, the river, the cafe with its lights and the cottage."""
    def view(far, mid, wood, near, water, wall, roof, pane, dark):
        w, h = SKY
        c = Canvas(w, h)

        def ridge(top, height, scale, seed, tones):
            line = top + height * (_noise(w, scale, seed) * 0.7 + _noise(w, max(2, scale // 4), seed + 1) * 0.3 - 0.5)
            for x in range(w):
                y = int(line[x])
                c.rect(x, y, 1, h - y, tones[1]); c.rect(x, y, 1, 3, tones[0])
            return line
        ridge(150, 74, 80, 3, far); ridge(172, 46, 50, 8, mid)
        line = ridge(190, 22, 60, 14, wood)
        rnd = random.Random(3)
        for x in range(0, w, 5):
            tall, y = rnd.randrange(8, 17), int(line[x]) + 4
            for j in range(tall):
                half = j * 0.32
                c.rect(round(x - half), y - tall + j, max(1, round(2 * half)), 1, wood[1] if j % 4 else wood[0])
        line = ridge(222, 18, 120, 22, near)
        for y in range(205, h):
            k = (y - 205) / (h - 205)
            x = 330 + 70 * math.sin(k * 3.4) + 40 * k
            wide = 3 + 26 * k
            if y > line[int(x)] - 2:
                c.rect(round(x - wide), y, round(2 * wide), 1, water[(y // 3) % 2])
        for x, s, lit in ((196, 1.5, 3), (452, 1.0, 2)):
            y, ww, hh = int(line[x]) + 12, round(30 * s), round(15 * s)
            b = Canvas(w, h)
            b.rect(x, y - hh, ww, hh, wall); b.rect(x + ww - 3, y - hh, 3, hh, dark)
            for j in range(round(11 * s)):
                b.rect(round(x - 4 + j * 0.8), y - hh - j, round(ww + 8 - 1.6 * j), 1, roof[j % 4 == 0])
            c.blit(b.outline())
            for i in range(lit):
                c.rect(x + 4 + round(i * 9 * s), y - hh + 4, round(5 * s), round(5 * s), pane)
        for x in list(range(20, 180, 26)) + list(range(500, 640, 23)):
            y, r = int(line[x]) + 8 + x % 5, 6 + x % 4
            c.rect(x - 1, y - 4, 2, 5, dark); c.ellipse(x, y - 4 - r, r, r, lambda nx, ny: wood[0] if nx + ny < -0.3 else wood[1])
        return c
    night = view(("35407a", "2b3569"), ("263059", "1f284d"), ("1c2a44", "16213a"), ("22403f", "182f35"), ("3a4f8c", "4c66a4"), "4a4668", ("4f3350", "3c2744"), "ffd34d", "2b2540")
    dawn = view(("c08fa0", "a5788f"), ("8a7d92", "75728a"), ("5d8478", "476f68"), ("8fb35e", "6c9a50"), ("f2bf9c", "8fc3cc"), "fbeccb", ("c2443f", "8f2a35"), "ffe58a", "7a5a50")
    return {"night": (1, [night]), "dawn": (1, [dawn])}


def lights():
    """Moon and sun."""
    moon = Canvas(56, 56)
    for r, a in ((27, 26), (22, 42), (17, 60)):
        s = Canvas(56, 56); s.ellipse(27.5, 27.5, r, r, "c6d4ff"); s.a[s.a[..., 3] > 0, 3] = a; moon.blit(s)
    moon.ellipse(27.5, 27.5, 13, 13, lambda nx, ny: "fffaea" if nx + ny < 0.5 else "dcd9ec")
    for x, y, r in ((23, 24, 2.5), (32, 30, 3.2), (26, 34, 1.8), (32, 21, 1.6)):
        moon.ellipse(x, y, r, r, "d3cfe6")
    sun = Canvas(56, 56)
    for r, a in ((27, 40), (23, 60), (19, 90)):
        s = Canvas(56, 56); s.ellipse(27.5, 27.5, r, r, "ffe58a"); s.a[s.a[..., 3] > 0, 3] = a; sun.blit(s)
    sun.ellipse(27.5, 27.5, 15, 15, lambda nx, ny: "fff6c2" if math.hypot(nx, ny) < 0.7 else "ffd34d")
    return {"moon": (1, [moon]), "sun": (1, [sun])}


HOME = {"home_room": room, "home_window": window, "water_bed": bed, "bed_cover": cover, "night_stand": night_stand, "stove": stove, "magic_mirror": mirror, "mirror_frame": mirror_frame, "tea_table": tea_table,
        "house_plant": house_plant, "round_rug": rug, "cottage_door": door, "night_sky": sky, "night_hills": hills, "sky_lights": lights}


def rows(cell, wide, high):
    """What of the room can be walked on, for everything south of the valley."""
    x0, y0, x1, y1 = FLOOR
    tall = (y1 + 40) // cell - high // cell
    grid = np.full((tall, wide // cell), "#")

    def put(box, letter):
        a, b, c, d = (round(v / cell) for v in box)
        grid[b - high // cell:d - high // cell, a:c] = letter
    put((x0, y0 + 4, x1, y1), "_"); put((DOOR[0], y1, DOOR[1], y1 + 20), "_")
    for _, x, y, _, (a, b, c, d) in FURNITURE:
        put((x + a, y + b, x + c, y + d), "#")
    return ["".join(row) for row in grid]
