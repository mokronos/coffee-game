"""Buildings, work stations and furniture."""
import math
import random

from nature import _shadow
from px import Canvas, ramp, steam

TAU = 2 * math.pi
GLOW = ("fff6c2", "ffe58a", "efb845")


def _shingles(c, x0, y0, w, h, pal, inset=lambda k: 0, seed=1):
    rnd = random.Random(seed)
    for row in range(0, h, 7):
        shift = 5 if (row // 7) % 2 else 0
        left, right = x0 + inset(row / h), x0 + w - inset(row / h)
        for x in range(x0 - 10 - shift, x0 + w + 10, 10):
            tone = rnd.choice((2, 2, 3, 3, 1)) - (1 if row > h * 0.72 else 0)
            for j in range(7):
                for i in range(10):
                    px, py = x + i, y0 + row + j
                    if not left <= px < right or row + j >= h:
                        continue
                    n = tone + (1 if j == 0 and i > 0 else -1 if j >= 5 or i == 0 else 0)
                    if j == 6 and i in (0, 9):
                        n = 0
                    c.px(px, py, f"{pal}{max(0, min(4, n))}")


def _planks(c, x, y, w, h, base=3, step=8, vertical=True, seed=2):
    rnd = random.Random(seed)
    c.rect(x, y, w, h, f"wood{base}")
    for i in range(0, w if vertical else h, step):
        t = base + rnd.choice((0, 0, -1))
        if vertical:
            c.rect(x + i, y, min(step, w - i), h, f"wood{t}"); c.rect(x + i, y, 1, h, f"wood{base - 2}")
            for _ in range(2):
                gy = y + rnd.randrange(max(1, h - 5)); c.rect(x + i + rnd.randrange(2, max(3, min(step, w - i) - 1)), gy, 1, min(5, y + h - gy), f"wood{base - 1}")
        else:
            c.rect(x, y + i, w, min(step, h - i), f"wood{t}"); c.rect(x, y + i, w, 1, f"wood{min(5, base + 1)}"); c.rect(x, y + min(h, i + step) - 1, w, 1, f"wood{base - 2}")


def _beam(c, x, y, w, h):
    c.rect(x, y, w, h, "wood2")
    if w >= h:
        c.rect(x, y, w, 1, "wood4"); c.rect(x, y + h - 1, w, 1, "wood0")
    else:
        c.rect(x, y, 1, h, "wood4"); c.rect(x + w - 1, y, 1, h, "wood0")


def _window(c, x, y, w, h, f=0, box=False):
    c.rect(x - 2, y - 2, w + 4, h + 4, "wood0"); c.rect(x - 1, y - 1, w + 2, h + 2, "wood4")
    for j in range(h):
        for i in range(w):
            c.px(x + i, y + j, GLOW[0] if i + j < w * 0.55 else GLOW[1] if i + j < w * 1.25 else GLOW[2])
    c.rect(x + w // 2, y, 1, h, "wood2"); c.rect(x, y + h // 2, w, 1, "wood2")
    if box:
        c.rect(x - 3, y + h + 2, w + 6, 5, "wood1"); c.rect(x - 3, y + h + 2, w + 6, 1, "wood3")
        for i in range(0, w + 5, 3):
            d = 1 if (i // 3 + f) % 4 == 0 else 0
            c.rect(x - 2 + i, y + h - d, 2, 3, "leaf3"); c.rect(x - 2 + i, y + h - 2 - d, 2, 2, ("red3", "gold2", "bloom4")[i // 3 % 3])


def _jar(c, x, y, col, h=8):
    c.rect(x, y - h, 6, h, "water4"); c.rect(x + 1, y - h + 3, 5, h - 3, col); c.rect(x, y - h, 1, h, "ffffff"); c.rect(x, y - h - 1, 6, 2, "wood1")


def cafe_wall():
    frames = []
    for f in range(4):
        c = Canvas(344, 168)
        b = Canvas(344, 168)
        # plaster and timber frame
        b.rect(10, 70, 324, 96, "cream2")
        for i in range(60):
            rnd = random.Random(i); b.rect(12 + rnd.randrange(318), 72 + rnd.randrange(60), 4, 1, "cream3" if i % 2 else "dcbc92")
        b.rect(10, 138, 324, 28, "teal1")
        for x in range(12, 332, 16):
            b.rect(x + 1, 141, 14, 22, "teal2"); b.rect(x + 1, 141, 14, 1, "teal3"); b.rect(x + 1, 162, 14, 1, "teal0")
        _beam(b, 10, 134, 324, 5)
        for x in (10, 86, 164, 252, 326):
            _beam(b, x, 70, 8, 96)
        # roof
        _shingles(b, 0, 4, 344, 66, "teal", lambda k: round(14 * (1 - k)), 3)
        _beam(b, 12, 0, 320, 6)
        c.blit(b.outline())
        _beam(c, 1, 67, 342, 6)
        for j, a in ((73, 110), (74, 90), (75, 70), (76, 50), (77, 30)):
            for x in range(11, 333):
                c.px(x, j, "wood0") if a > 100 else None
        # windows
        _window(c, 28, 86, 46, 34, f, True)
        _window(c, 270, 86, 46, 34, f, True)
        # shelves with jars, cups and sacks
        for y in (98, 122):
            c.rect(98, y, 62, 3, "wood3"); c.rect(98, y, 62, 1, "wood5"); c.rect(98, y + 3, 62, 1, "wood0")
        for i, col in enumerate(("coffee3", "green3", "coffee2", "gold1", "coffee4", "red2")):
            _jar(c, 101 + i * 10, 98, col, 9 if i % 2 else 11)
        for i in range(6):
            c.rect(101 + i * 10, 116, 7, 5, "cream4" if i % 3 else "teal3"); c.rect(106 + i * 10, 116, 2, 5, "cream2" if i % 3 else "teal2"); c.px(108 + i * 10, 118, "cream2"); c.rect(101 + i * 10, 121, 7, 1, "wood1")
        # chalkboard
        c.rect(180, 80, 60, 44, "wood1"); c.rect(182, 82, 56, 40, "2c3b38"); c.rect(180, 80, 60, 1, "wood4")
        for i, (x, w) in enumerate(((188, 26), (188, 34), (188, 22), (188, 30))):
            c.rect(x, 96 + i * 6, w, 1, "cream3"); c.rect(x + 38, 96 + i * 6, 6, 1, "gold2")
        for x, y in ((204, 85), (205, 85), (209, 85), (210, 85), (203, 86), (207, 87), (211, 86), (203, 87), (211, 87), (204, 88), (210, 88), (205, 89), (209, 89), (206, 90), (208, 90), (207, 91)):
            c.px(x, y, "bloom4")
        # ivy
        for i in range(70):
            rnd = random.Random(i + 40)
            x = rnd.choice((rnd.randrange(4, 26), rnd.randrange(316, 340))); y = 70 + int(rnd.random() ** 1.6 * 66)
            d = 1 if (i + f) % 9 == 0 else 0
            c.rect(x + d, y, 3, 2, "leaf3" if i % 3 else "leaf4"); c.px(x + d, y + 2, "leaf1")
        frames.append(c)
    return {"idle": (3, frames)}


def _garland(c, x0, x1, y, droop, f, lights=True):
    for x in range(x0, x1 + 1):
        k = (x - x0) / (x1 - x0)
        c.px(x, y + droop * 4 * k * (1 - k), "wood0")
    n = max(2, (x1 - x0) // 14)
    for i in range(1, n):
        k = i / n
        x, yy = x0 + (x1 - x0) * k, y + droop * 4 * k * (1 - k) + 1
        lit = (i * 7 + f) % 5 != 0
        c.rect(int(x), int(yy), 1, 1, "wood0")
        c.rect(int(x) - 1, int(yy) + 1, 3, 3, GLOW[1] if lit else GLOW[2]); c.px(int(x), int(yy) + 1, GLOW[0])
        if lit:
            for dx, dy in ((-2, 2), (2, 2), (0, 4)):
                c.px(int(x) + dx, int(yy) + dy, "ffe58a", 110)


def cafe_front():
    frames = []
    for f in range(5):
        c = Canvas(344, 158)
        for x in (6, 330):
            p = Canvas(344, 158)
            _beam(p, x, 8, 8, 148); p.rect(x - 2, 150, 12, 6, "stone2"); p.rect(x - 2, 150, 12, 1, "stone4"); p.rect(x - 2, 6, 12, 4, "wood3")
            c.blit(p.outline())
            for i in range(40):
                rnd = random.Random(i + x)
                c.rect(x - 2 + rnd.randrange(10), 14 + rnd.randrange(130), 3, 2, "leaf3" if i % 3 else "leaf4")
        _garland(c, 14, 172, 12, 13, f); _garland(c, 172, 330, 12, 13, f + 2)
        frames.append(c)
    return {"twinkle": (4, frames)}


def counter():
    c = Canvas(188, 62)
    b = Canvas(188, 62)
    b.rect(4, 20, 180, 12, "wood4"); b.rect(4, 20, 180, 2, "wood5"); b.rect(4, 31, 180, 1, "wood2")
    b.rect(6, 32, 176, 26, "wood2")
    for x in range(8, 180, 29):
        b.rect(x, 35, 26, 20, "wood1"); b.rect(x + 1, 36, 24, 18, "teal2"); b.rect(x + 1, 36, 24, 1, "teal3"); b.rect(x + 5, 40, 16, 10, "teal1"); b.rect(x + 6, 41, 14, 8, "teal2")
        b.rect(x + 12, 43, 3, 3, "gold2"); b.px(x + 12, 43, "gold3")
    c.blit(b.outline())
    # pastry case
    g = Canvas(188, 62)
    g.rect(132, 4, 44, 20, "water3"); g.rect(133, 5, 42, 17, "water4"); g.rect(132, 13, 44, 1, "wood3"); g.rect(132, 22, 44, 2, "wood1")
    c.blit(g.outline())
    for x, y, col, hi in ((136, 8, "wood3", "wood5"), (146, 8, "wood3", "wood5"), (156, 8, "bloom3", "bloom5"), (166, 8, "bloom3", "bloom5"), (137, 17, "coffee2", "coffee4"), (148, 17, "gold1", "gold3"), (160, 17, "wood3", "wood5")):
        c.rect(x, y, 7, 4, col); c.rect(x + 1, y - 1, 5, 1, hi); c.rect(x + 1, y, 3, 1, hi)
    for i in range(10):
        c.px(134 + i, 19 - i, "ffffff"); c.px(135 + i, 19 - i, "d6f3ea")
    # brass till
    t = Canvas(188, 62)
    t.rect(98, 14, 20, 10, "gold1"); t.rect(98, 14, 20, 1, "gold3"); t.rect(100, 6, 16, 8, "gold2"); t.rect(100, 6, 16, 1, "gold3"); t.rect(103, 8, 10, 4, "2c3b38")
    c.blit(t.outline())
    for i in range(4):
        c.rect(100 + i * 4, 17, 2, 2, "cream3")
    # tip jar and flower
    j = Canvas(188, 62); j.rect(122, 14, 6, 8, "water4"); j.rect(122, 18, 6, 4, "gold2"); c.blit(j.outline())
    return {"counter": (1, [c])}


def cottage():
    frames = []
    for f in range(8):
        c = Canvas(136, 150)
        _shadow(c, 68, 142, 62, 6)
        b = Canvas(136, 150)
        b.rect(92, 18, 12, 34, "stone2")
        for j in range(18, 50, 5):
            b.rect(92, j, 12, 1, "stone1"); b.rect(96 + (j % 2) * 4, j, 1, 5, "stone1")
        b.rect(90, 15, 16, 4, "stone3"); b.rect(90, 15, 16, 1, "stone5")
        b.rect(14, 78, 108, 62, "cream3")
        b.rect(14, 128, 108, 12, "stone2")
        for i in range(0, 108, 9):
            b.rect(14 + i, 128 + (i // 9 % 2) * 5, 8, 5, "stone3"); b.rect(14 + i, 128 + (i // 9 % 2) * 5, 8, 1, "stone4")
        for x in (14, 50, 80, 116):
            _beam(b, x, 78, 6, 52)
        _beam(b, 14, 100, 108, 4) if False else None
        _shingles(b, 4, 34, 128, 48, "red", lambda k: round(16 * (1 - k)), 8)
        _beam(b, 18, 30, 100, 5)
        c.blit(b.outline())
        c.rect(14, 82, 108, 2, "wood0"); c.rect(14, 84, 108, 2, "cream1")
        # door
        d = Canvas(136, 150)
        d.rect(57, 98, 22, 42, "teal2")
        for i in range(4):
            d.rect(57 + i * 6, 98, 1, 42, "teal1")
        d.rect(57, 98, 22, 1, "teal3"); d.rect(62, 103, 12, 10, GLOW[1]); d.rect(67, 103, 1, 10, "teal1"); d.rect(75, 120, 2, 3, "gold3")
        c.blit(d.outline())
        c.rect(53, 140, 30, 4, "stone4"); c.rect(53, 143, 30, 2, "stone1")
        _window(c, 26, 98, 18, 16, f // 2, True); _window(c, 92, 98, 18, 16, f // 2, True)
        steam(c, 97, 14, 15, f / 8, 0.1, "d8cfd6", width=3)
        frames.append(c)
    return {"idle": (6, frames)}


def roast_shed():
    c = Canvas(132, 128)
    b = Canvas(132, 128)
    b.rect(8, 50, 116, 74, "red1")
    rnd = random.Random(4)
    for row in range(12):
        for x in range(-6 if row % 2 else 0, 116, 12):
            for i in range(11):
                if 0 <= x + i < 116:
                    t = rnd.choice(("9c4a3c", "a85543", "8f4238")) if i == 0 else t if x + i > 0 else "9c4a3c"
                    b.rect(8 + x + i, 50 + row * 6, 1, 5, t)
    _beam(b, 8, 50, 7, 74); _beam(b, 117, 50, 7, 74)
    _shingles(b, 0, 6, 132, 44, "slate", lambda k: round(9 * (1 - k)), 5)
    _beam(b, 8, 2, 116, 5)
    c.blit(b.outline())
    c.rect(1, 48, 130, 4, "wood2"); c.rect(1, 48, 130, 1, "wood4"); c.rect(9, 52, 114, 3, "5c2a24")
    c.rect(20, 74, 36, 3, "wood3"); c.rect(20, 77, 36, 1, "wood0")
    for i, col in enumerate(("green3", "coffee4", "coffee2", "coffee1")):
        _jar(c, 22 + i * 9, 74, col, 9)
    # scoops and a clock
    c.ellipse(98, 68, 7, 7, "ink"); c.ellipse(98, 68, 6, 6, "cream4"); c.line(98, 68, 98, 64, "ink"); c.line(98, 68, 101, 69, "ink")
    return {"shed": (1, [c])}


def sack():
    c = Canvas(26, 28)
    _shadow(c, 13, 25, 10, 2.5)
    b = Canvas(26, 28)
    b.ellipse(13, 17, 9, 9, lambda nx, ny: ramp("dirt", 0.72 - 0.35 * nx - 0.3 * ny)); b.rect(8, 6, 10, 4, "dirt4"); b.ellipse(13, 7, 6, 2.6, "coffee2")
    c.blit(b.outline())
    for i, (x, y) in enumerate(((10, 6), (13, 7), (16, 6), (12, 5), (15, 8))):
        c.px(x, y, "coffee4")
    c.ellipse(13, 18, 3, 3.4, "coffee3"); c.line(13, 15, 13, 21, "dirt4")
    return {"sack": (1, [c])}


def crate():
    """Empty, then apples, pears, cabbage, clay, ore, firewood and charcoal."""
    out = []
    for fill in (None, ("red2", "red4", "red1"), ("gold2", "gold3", "gold0"), ("leaf3", "leaf5", "leaf1"), ("dirt2", "dirt4", "dirt0"), ("stone3", "amber3", "stone1"), ("wood3", "wood5", "wood1"), ("coal2", "coal4", "coal0")):
        c = Canvas(28, 26)
        _shadow(c, 14, 23, 13, 2.5)
        b = Canvas(28, 26)
        b.rect(3, 9, 22, 14, "wood3")
        for y in (9, 14, 19):
            b.rect(3, y, 22, 4, "wood3"); b.rect(3, y, 22, 1, "wood4"); b.rect(3, y + 4, 22, 1, "wood1")
        b.rect(3, 9, 3, 14, "wood2"); b.rect(22, 9, 3, 14, "wood2")
        c.blit(b.outline())
        c.rect(4, 6, 20, 4, "wood0")
        if fill:
            rnd = random.Random(3)
            for i in range(14):
                x, y = 5 + (i * 5) % 17, 4 + (i * 3) % 5
                c.rect(x, y, 3, 3, fill[0]); c.px(x, y, fill[1]); c.px(x + 2, y + 2, fill[2])
        else:
            c.rect(5, 7, 18, 3, "wood1"); c.rect(5, 7, 18, 1, "ink"); c.rect(9, 9, 5, 1, "gold2"); c.rect(16, 8, 3, 1, "gold1")
        out.append(c)
    return {"crates": (1, out)}


def barrel():
    c = Canvas(24, 30)
    _shadow(c, 12, 27, 10, 2.5)
    b = Canvas(24, 30)
    for y in range(5, 27):
        half = 8 + 1.8 * math.sin((y - 5) / 21 * math.pi)
        for x in range(int(12 - half), int(12 + half) + 1):
            b.px(x, y, ramp("wood", 0.72 - 0.3 * (x - 12) / 9 - (0.16 if (x - 4) % 5 == 0 else 0)))
    for y in (9, 21):
        b.rect(3, y, 19, 2, "metal1"); b.rect(5, y, 4, 1, "metal3")
    shut = b.copy()
    b.ellipse(12, 6, 8.5, 2.8, "wood4"); b.ellipse(12, 6, 7, 2, "water2"); b.rect(8, 5, 5, 1, "water4")
    # a lid with a cloth below it and a stone on top
    shut.rect(3, 6, 19, 3, "cream2"); shut.rect(3, 8, 19, 1, "cream1"); shut.ellipse(12, 5, 9, 2.8, "wood4"); shut.ellipse(12, 5, 7.5, 1.8, "wood3"); shut.ellipse(12, 3, 3.5, 2.2, "stone3"); shut.rect(10, 2, 3, 1, "stone5")
    return {"barrel": (1, [c.copy().blit(b.outline()), c.copy().blit(shut.outline())])}


def fence():
    c = Canvas(34, 24)
    b = Canvas(34, 24)
    for y in (8, 15):
        b.rect(0, y, 34, 3, "wood3"); b.rect(0, y, 34, 1, "wood5"); b.rect(0, y + 2, 34, 1, "wood1")
    for x in (3, 25):
        b.rect(x, 3, 5, 19, "wood3"); b.rect(x, 3, 1, 19, "wood5"); b.rect(x + 4, 3, 1, 19, "wood1"); b.rect(x + 1, 2, 3, 1, "wood4")
    b.outline(); b.a[8:18, 0] = b.a[8:18, 1]
    return {"fence": (1, [c.blit(b)])}


def lantern():
    frames = []
    for f in range(6):
        c = Canvas(30, 56)
        _shadow(c, 15, 53, 6, 2)
        b = Canvas(30, 56)
        b.rect(14, 18, 3, 35, "iron2"); b.rect(14, 18, 1, 35, "iron4"); b.rect(12, 50, 7, 4, "iron1"); b.rect(10, 16, 11, 2, "iron2")
        b.rect(11, 5, 9, 11, GLOW[1]); b.rect(9, 3, 13, 2, "iron2"); b.rect(13, 1, 5, 2, "iron3")
        c.blit(b.outline())
        s = math.sin(TAU * f / 6)
        c.rect(14, 8 - (1 if s > 0 else 0), 3, 7, GLOW[0]); c.rect(15, 6 - (1 if s > 0.5 else 0), 1, 3, "ffffff")
        c.rect(11, 5, 1, 11, "iron3"); c.rect(19, 5, 1, 11, "iron1")
        for dx, dy in ((8, 9), (22, 9), (8, 12), (22, 12)):
            c.px(dx, dy, "ffe58a", 120 if s > 0 else 70)
        frames.append(c)
    return {"glow": (6, frames)}


ICONS = {
    "field": (["..k..", ".krk.", "krrrk", ".krk."], {"k": "leaf1", "r": "red2"}), "river": (["..w..", ".www.", "wwwww", ".www."], {"w": "water2"}),
    "roast": (["..f..", ".fff.", "fyyf.", ".ff.."], {"f": "fire0", "y": "fire2"}), "market": ([".ggg.", "gGggg", "gGggg", ".ggg."], {"g": "gold1", "G": "gold3"}),
    "forest": (["..l..", ".lll.", "lllll", "..t.."], {"l": "leaf2", "t": "wood1"}),
    "home": (["..r..", ".rrr.", "rrrrr", ".wdw."], {"r": "red2", "w": "cream3", "d": "teal1"}), "clay": ([".ccc.", "..c..", ".cCc.", ".ccc."], {"c": "dirt1", "C": "cream3"}),
    "wood": (["mmm..", "mmmh.", "..h..", ".h..."], {"m": "metal1", "h": "wood1"}), "cafe": (["cccc.", "cCccc", "cCcc.", ".cc.."], {"c": "cream4", "C": "teal2"}),
    "timber": (["..l..", ".lll.", ".lll.", "lltll"], {"l": "pine2", "t": "wood1"}), "copper": (["..c..", ".cCc.", "cCccg", ".ccg."], {"c": "amber2", "C": "amber4", "g": "teal2"}),
    "moor": (["h.h.h", "hhhhh", ".ghg.", "..g.."], {"h": "bloom2", "g": "leaf1"}),
}


def sign():
    out = {}
    for name, (rows, key) in ICONS.items():
        c = Canvas(32, 36)
        _shadow(c, 16, 33, 7, 2)
        b = Canvas(32, 36)
        b.rect(14, 14, 4, 20, "wood2"); b.rect(14, 14, 1, 20, "wood4")
        b.rect(3, 4, 26, 13, "wood4"); b.rect(3, 4, 26, 1, "wood5"); b.rect(3, 10, 26, 1, "wood3"); b.rect(3, 16, 26, 1, "wood2")
        c.blit(b.outline())
        big = Canvas(32, 36)
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch != ".":
                    big.rect(11 + i * 2, 6 + j * 2, 2, 2, key[ch])
        for x, y in ((5, 6), (26, 6), (5, 14), (26, 14)):
            c.px(x, y, "wood1")
        out[name] = (1, [c.blit(big)])
    return out


def stall():
    frames = []
    for f in range(6):
        c = Canvas(136, 108)
        _shadow(c, 68, 102, 60, 5)
        b = Canvas(136, 108)
        for x in (10, 120):
            b.rect(x, 30, 5, 72, "wood2"); b.rect(x, 30, 1, 72, "wood4")
        b.rect(8, 72, 120, 9, "wood4"); b.rect(8, 72, 120, 1, "wood5"); b.rect(8, 80, 120, 1, "wood1")
        _planks(b, 10, 81, 116, 21, 3, 10)
        c.blit(b.outline())
        a = Canvas(136, 108)
        for x in range(2, 134):
            seg = (x - 2) // 12
            wave = 1.2 * math.sin(TAU * f / 6 + x * 0.12)
            bottom = 34 + 4.5 * abs(math.sin((x - 2) / 12 * math.pi)) + wave
            for y in range(4 + max(0, 6 - (x - 2)) + max(0, x - 127), int(bottom)):
                lit = 0 if y < 13 else 1 if y < 28 else 2
                a.px(x, y, ("cream4", "cream3", "cream2")[lit] if seg % 2 else ("red3", "red2", "red1")[lit])
        c.blit(a.outline())
        # goods
        for x, fill in ((14, ("leaf3", "leaf5")), (38, ("red2", "red4")), (62, ("coffee3", "coffee4"))):
            c.rect(x - 1, 62, 22, 12, "ink"); c.rect(x, 66, 20, 7, "wood3"); c.rect(x, 69, 20, 1, "wood1")
            for i in range(12):
                gx, gy = x + (i * 7) % 18, 63 + (i * 2) % 4
                c.rect(gx, gy, 2, 2, fill[0]); c.px(gx, gy, fill[1])
        for x in (88, 98, 108):
            m = Canvas(136, 108); m.rect(x, 61, 7, 12, "metal4"); m.rect(x + 1, 58, 5, 3, "metal3"); m.rect(x + 5, 61, 2, 12, "metal2"); m.rect(x, 61, 1, 12, "ffffff"); c.blit(m.outline())
        frames.append(c)
    return {"flutter": (6, frames)}


def water_mill():
    frames = []
    for f in range(8):
        c = Canvas(120, 100)
        _shadow(c, 38, 92, 36, 5)
        b = Canvas(120, 100)
        b.rect(6, 84, 66, 8, "wood3")
        for x in range(6, 72, 11):
            b.rect(x, 84, 1, 8, "wood1")
        b.rect(6, 84, 66, 1, "wood5")
        # pulper: iron body, copper drum, hopper full of cherries, chute
        b.rect(20, 52, 30, 32, "iron2"); b.rect(20, 52, 2, 32, "iron4"); b.rect(46, 52, 4, 32, "iron1")
        for i in range(14):
            b.rect(14 + i // 2, 36 + i, 42 - i, 1, "gold1"); b.rect(15 + i // 2, 36 + i, 5, 1, "gold3"); b.rect(50 - i // 2, 36 + i, 4, 1, "gold0")
        b.ellipse(35, 36, 20, 3.6, "gold2")
        b.rect(6, 70, 15, 4, "wood4"); b.rect(4, 74, 15, 3, "wood3")
        c.blit(b.outline())
        c.ellipse(35, 36, 17, 2.6, "red0")
        for i in range(16):
            x, y = 21 + (i * 11) % 27, 34 + (i * 5) % 4 - (1 if (i + f) % 8 == 0 else 0)
            c.rect(x, y, 3, 2, "red2"); c.px(x, y, "red4")
        c.ellipse(35, 66, 9, 9, "ink"); c.ellipse(35, 66, 8, 8, lambda nx, ny: ramp("amber", 0.6 - 0.35 * nx - 0.3 * ny))
        for i in range(4):
            a = TAU * (f / 8 / 4 + i / 4)
            c.line(35, 66, 35 + 7 * math.cos(a), 66 + 7 * math.sin(a), "amber0")
        c.ellipse(35, 66, 2, 2, "gold3")
        c.rect(44, 65, 30, 3, "iron3"); c.rect(44, 65, 30, 1, "iron4")
        # wheel
        w = Canvas(120, 100)
        cx, cy, r = 88, 60, 28
        for i in range(12):
            a = TAU * (i / 12 + f / 8 / 12)
            w.line(cx, cy, cx + r * math.cos(a), cy + r * math.sin(a), "wood2")
            px_, py_ = cx + r * math.cos(a), cy + r * math.sin(a)
            tx, ty = -math.sin(a), math.cos(a)
            for k in range(-4, 5):
                w.px(px_ + math.cos(a) * k * 0.7, py_ + math.sin(a) * k * 0.7, "wood4"); w.px(px_ + math.cos(a) * k * 0.7 + tx, py_ + math.sin(a) * k * 0.7 + ty, "wood3")
        for rad, col in ((r - 5, "wood3"), (r - 6, "wood1"), (r, "wood4"), (r + 1, "wood2")):
            for d in range(0, 360, 1):
                w.px(cx + rad * math.cos(math.radians(d)), cy + rad * math.sin(math.radians(d)), col)
        w.ellipse(cx, cy, 5, 5, "iron2"); w.ellipse(cx - 1, cy - 1, 2.4, 2.4, "iron4")
        c.blit(w.outline())
        for i in range(12):
            k = (f / 8 + i / 12) % 1
            c.rect(int(74 + i * 2.6 + 4 * k), int(86 - 13 * math.sin(math.pi * k)), 2, 2, "water5" if i % 2 else "water4")
        c.rect(66, 88, 48, 2, "water5"); c.rect(70 + f % 3, 91, 36, 1, "water4")
        frames.append(c)
    return {"turn": (10, frames)}


def drying_bed():
    out = []
    rnd = random.Random(11)
    beans = [(6 + rnd.randrange(66), 12 + rnd.randrange(14), rnd.randrange(3)) for _ in range(170)]
    for fill in (None, ("gold2", "gold3", "amber2"), ("dirt4", "cream3", "dirt2"), ("green4", "dbe38a", "green3")):
        c = Canvas(80, 46)
        _shadow(c, 40, 41, 36, 4)
        b = Canvas(80, 46)
        for x in (6, 38, 70):
            b.rect(x, 26, 4, 16, "wood2"); b.rect(x, 26, 1, 16, "wood4")
        b.rect(2, 9, 76, 21, "wood3"); b.rect(2, 9, 76, 1, "wood5"); b.rect(2, 27, 76, 3, "wood1")
        b.rect(5, 12, 70, 14, "cream2")
        for y in range(12, 26):
            for x in range(5, 75):
                if (x + y) % 4 == 0:
                    b.px(x, y, "cream1")
        c.blit(b.outline())
        if fill:
            for x, y, t in beans:
                c.rect(x, y, 3, 2, fill[0]); c.px(x + (t % 2), y, fill[1]); c.px(x + 2, y + 1, fill[2])
        c.rect(5, 11, 70, 1, "wood1")
        out.append(c)
    return {"beds": (1, out)}


def plot():
    out = []
    for pal in (("dirt0", "dirt1", "wood0"), ("wood0", "wood1", "2a1a22")):
        c = Canvas(54, 34)
        for y in range(34):
            for x in range(54):
                nx, ny = abs(x - 26.5) / 27, abs(y - 16.5) / 17
                if nx ** 5 + ny ** 5 > 1 - 0.12 * random.Random(x * 31 + y * 7).random():
                    continue
                row = (y + round(math.sin(x * 0.25))) % 8
                c.px(x, y, pal[1] if row in (1, 2, 3) else pal[2] if row == 6 else pal[0])
        out.append(c)
    return {"plots": (1, out)}


def back_bar():
    c = Canvas(116, 26)
    b = Canvas(116, 26)
    b.rect(2, 2, 112, 7, "wood4"); b.rect(2, 2, 112, 1, "wood5"); b.rect(3, 9, 110, 15, "wood1")
    for x in range(5, 110, 27):
        b.rect(x, 11, 24, 11, "teal2"); b.rect(x, 11, 24, 1, "teal3"); b.rect(x + 11, 13, 3, 2, "gold3")
    return {"bar": (1, [c.blit(b.outline())])}


def grinder():
    def frame(shake, fall):
        c = Canvas(26, 44)
        b = Canvas(26, 44)
        b.rect(6, 37, 15, 5, "iron2"); b.rect(6, 37, 15, 1, "iron4"); b.rect(8, 18, 11, 20, "red2"); b.rect(8, 18, 2, 20, "red3"); b.rect(17, 18, 2, 20, "red1")
        for i in range(12):
            b.rect(4 + shake + i // 3, 5 + i, 18 - 2 * (i // 3), 1, "water4")
        b.rect(5 + shake, 3, 16, 2, "iron3")
        c.blit(b.outline())
        for i in range(26):
            c.rect(6 + shake + (i * 5) % 14, 8 + (i * 3) % 6, 2, 1, "coffee2" if i % 3 else "coffee3")
        c.rect(5 + shake, 5, 1, 7, "ffffff"); c.rect(11, 22, 5, 5, "cream4"); c.px(13, 24, "red2")
        c.rect(10, 29, 7, 3, "iron3"); c.rect(10, 34, 7, 3, "metal3"); c.rect(3, 34, 7, 2, "wood3")
        if fall:
            c.rect(13, 32, 1, 2, "coffee3")
        return c
    return {"idle": (1, [frame(0, False)]), "grind": (14, [frame(0, True), frame(1, True), frame(0, False), frame(-1, True)])}


def well():
    frames = []
    for f in range(4):
        c = Canvas(48, 60)
        _shadow(c, 24, 55, 20, 4)
        b = Canvas(48, 60)
        b.rect(7, 16, 4, 30, "wood2"); b.rect(37, 16, 4, 30, "wood2"); b.rect(7, 16, 1, 30, "wood4"); b.rect(37, 16, 1, 30, "wood4")
        b.ellipse(24, 46, 18, 9, "stone2")
        for i in range(9):
            for j in range(3):
                b.rect(7 + i * 4 + (j % 2) * 2, 44 + j * 4, 3, 3, ("stone3", "stone2", "stone4")[(i + j) % 3])
        b.ellipse(24, 41, 18, 6, "stone4"); b.ellipse(24, 41, 14, 4, "water1"); b.ellipse(24, 42, 11, 2.4, "water2")
        for i in range(12):
            b.rect(4 + (11 - i), 4 + i, 18 + 2 * i, 1, "red3" if i % 4 else "red1")
        b.rect(9, 24, 30, 3, "wood3"); b.rect(20, 23, 8, 5, "dirt4")
        c.blit(b.outline())
        c.rect(23, 28, 1, 7, "dirt4"); c.rect(20, 34, 7, 5, "ink"); c.rect(21, 34, 5, 4, "wood4"); c.rect(17 + f * 3, 42, 4, 1, "water4")
        frames.append(c)
    return {"still": (4, frames)}


def chalkboard():
    out = []
    for open_ in (False, True):
        c = Canvas(30, 38)
        _shadow(c, 15, 35, 11, 2)
        b = Canvas(30, 38)
        b.rect(4, 6, 22, 24, "wood3"); b.rect(4, 6, 22, 1, "wood5"); b.rect(5, 30, 3, 6, "wood2"); b.rect(22, 30, 3, 6, "wood2"); b.rect(6, 8, 18, 20, "2c3b38")
        c.blit(b.outline())
        if open_:
            for x, y, w in ((12, 12, 7), (12, 13, 7), (13, 14, 5)):
                c.rect(x, y, w, 1, "cream4")
            c.rect(19, 12, 1, 2, "cream4"); c.px(13, 10, "cream2"); c.px(16, 10, "cream2"); c.rect(9, 19, 12, 2, "leaf4"); c.rect(9, 23, 8, 1, "gold2")
        else:
            for i in range(5):
                c.px(16 - (0, 2, 3, 2, 0)[i], 11 + i, "gold3"); c.px(15 - (0, 2, 3, 2, 0)[i], 11 + i, "gold3")
            c.rect(9, 20, 12, 2, "red3"); c.rect(11, 24, 8, 1, "cream1")
        out.append(c)
    return {"boards": (1, out)}


def notice_board():
    c = Canvas(56, 60)
    _shadow(c, 28, 56, 22, 3)
    b = Canvas(56, 60)
    for x in (6, 46):
        b.rect(x, 14, 4, 43, "wood2"); b.rect(x, 14, 1, 43, "wood4")
    _shingles(b, 1, 2, 54, 12, "red", lambda k: round(5 * (1 - k)), 2)
    b.rect(5, 16, 46, 26, "wood3"); b.rect(5, 16, 46, 1, "wood5"); b.rect(5, 41, 46, 1, "wood1"); b.rect(7, 18, 42, 22, "dirt3")
    c.blit(b.outline())
    for x, y, w, h, pin in ((9, 20, 12, 15, "red3"), (23, 22, 10, 12, "gold2"), (35, 19, 12, 17, "blue2")):
        c.rect(x + 1, y + 1, w, h, "wood1"); c.rect(x, y, w, h, "cream4"); c.rect(x, y + h - 1, w, 1, "cream2"); c.rect(x + w // 2, y, 2, 2, pin)
        for j in range(4, h - 3, 3):
            c.rect(x + 2, y + j, w - 4 - j % 2 * 2, 1, "cream1")
    return {"board": (1, [c])}


TOWN = {
    "notice_board": notice_board,
    "back_bar": back_bar, "grinder": grinder, "well": well, "chalkboard": chalkboard,
    "cafe_wall": cafe_wall, "cafe_front": cafe_front, "counter": counter, "cottage": cottage, "roast_shed": roast_shed, "sack": sack,
    "crate": crate, "barrel": barrel, "fence": fence, "lantern": lantern, "sign": sign, "stall": stall, "water_mill": water_mill, "drying_bed": drying_bed, "plot": plot,
}
