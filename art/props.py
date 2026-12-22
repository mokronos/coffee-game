"""Pour-scene props, plus quick placeholder backgrounds (room, table) that still need a real art pass."""
import math
import random

from px import Canvas, ramp

STAR = [
    "......#......",
    ".....###.....",
    ".....###.....",
    "....#####....",
    "#############",
    ".###########.",
    "..#########..",
    "...#######...",
    "...#######...",
    "..#########..",
    "..####.####..",
    ".###.....###.",
    ".#.........#.",
]


def stars():
    frames = []
    for lit, mid, dark in (("e3ab68", "c4804a", "96573a"), ("ffffff", "b0bccb", "7c879c"),
                           ("ffe58a", "efb845", "c07f2e"), ("e6fbff", "8fd8ea", "4f9cc4")):
        c = Canvas(17, 17)
        for j, row in enumerate(STAR):
            for i, ch in enumerate(row):
                if ch == "#":
                    c.px(i + 2, j + 2, lit if i + j < 11 else mid if i + j < 17 else dark)
        frames.append(c.outline())
    return {"stars": (1, frames)}


def pitcher():
    c = Canvas(44, 60)
    h = Canvas(44, 60)
    h.rect(19, 2, 7, 14, "metal2"); h.rect(19, 2, 2, 14, "metal4"); h.rect(24, 2, 2, 14, "metal1")
    c.blit(h.outline())
    b = Canvas(44, 60)
    for i in range(16):
        half = 9 - i * 0.55
        for x in range(int(22 - half), int(22 + half) + 1):
            b.px(x, 42 + i, "metal4" if x < 21 else "metal3" if x < 25 else "metal2")
    b.ellipse(22, 30, 17, 16, lambda nx, ny: ramp("metal", 0.58 - 0.3 * nx - 0.28 * ny))
    c.blit(b.outline())
    c.ellipse(22, 30, 13.5, 12.5, "metal1")
    c.ellipse(22, 30.6, 12.5, 11.5, lambda nx, ny: "cream2" if ny < -0.78 else "cream4" if nx + ny < 0.7 else "cream3")
    for i in range(13):
        half = 4 - i * 0.22
        for x in range(int(22 - half), int(22 + half) + 1):
            c.px(x, 42 + i, "cream4" if x < 23 else "cream3")
    for x, y in ((16, 26), (18, 24), (27, 34), (25, 37)):
        c.px(x, y, "cream3")
    return {"pitcher": (1, [c])}


def cup_top():
    c = Canvas(184, 184)
    m = 91.5
    s = Canvas(184, 184)
    s.ellipse(m + 3, m + 5, 86, 86, "4a2a2c")
    c.blit(s)
    s = Canvas(184, 184)
    s.ellipse(m, m, 86, 86, lambda nx, ny: (
        "cream2" if math.hypot(nx, ny) > 0.95 and nx + ny > 0 else
        "cream4" if math.hypot(nx, ny) > 0.95 or nx + ny < -0.75 else "cream3"))
    s.ellipse(m + 3, m + 5, 74, 74, "cream2")
    c.blit(s.outline())
    h = Canvas(184, 184)
    h.rect(int(m) + 64, int(m) - 7, 26, 16, "teal2")
    h.rect(int(m) + 64, int(m) - 7, 26, 4, "teal3")
    h.rect(int(m) + 64, int(m) + 6, 26, 3, "teal1")
    c.blit(h.outline())
    b = Canvas(184, 184)
    b.ellipse(m, m, 71, 71, lambda nx, ny: ramp("teal", 0.55 - 0.36 * (nx + ny) / 1.4))
    c.blit(b.outline())
    c.ellipse(m, m, 68, 68, lambda nx, ny: "cream4" if nx + ny < 0.35 else "cream3")
    c.ellipse(m, m, 64.6, 64.6, "cream1")
    return {"cup_top": (1, [c])}


def table_top():
    c = Canvas(480, 270)
    rnd = random.Random(3)
    for p in range(9):
        y0, tone = p * 30, rnd.choice((2, 2, 3))
        seed = rnd.random() * 9
        for y in range(y0, y0 + 30):
            for x in range(480):
                g = math.sin(y * 0.9 + 1.7 * math.sin(x * 0.012 + seed) + seed * 3)
                c.px(x, y, f"wood{tone - 1 if g > 0.93 else tone}")
        c.rect(0, y0, 480, 1, f"wood{tone + 1}")
        c.rect(0, y0 + 29, 480, 1, "wood0")
        seam = rnd.randrange(40, 440)
        c.rect(seam, y0, 1, 30, "wood0")
        for x in (seam - 4, seam + 4):
            c.rect(x, y0 + 14, 2, 2, "wood0")
    return {"table_top": (1, [c])}


def room():
    c = Canvas(480, 270)
    for y in range(0, 90):
        for x in range(480):
            c.px(x, y, "cream2" if (x // 8) % 4 == 0 else "ead9b4")
    c.rect(0, 62, 480, 28, "teal1")
    for x in range(0, 480, 20):
        c.rect(x + 2, 66, 16, 19, "teal2"); c.rect(x + 2, 66, 16, 1, "teal3")
    c.rect(0, 61, 480, 2, "wood3"); c.rect(0, 87, 480, 3, "wood0")
    rnd = random.Random(5)
    for row in range(12):
        y = 90 + row * 15
        shift = rnd.randrange(60)
        for x in range(-shift, 480, 60):
            tone = rnd.choice(("b5764a", "bd7d4e", "ad7046"))
            c.rect(max(0, x), y, 60, 15, tone)
            c.rect(x, y, 1, 15, "wood1")
        c.rect(0, y + 14, 480, 1, "wood1")
    # window
    c.rect(300, 12, 60, 42, "wood1"); c.rect(303, 15, 54, 36, "9fd3e6")
    c.rect(303, 38, 54, 13, "green3"); c.rect(329, 15, 2, 36, "wood1"); c.rect(303, 32, 54, 2, "wood1")
    # counter
    c.rect(68, 78, 200, 14, "wood4"); c.rect(68, 78, 200, 2, "wood5")
    c.rect(68, 92, 200, 26, "wood2"); c.rect(68, 92, 200, 2, "wood0"); c.rect(68, 116, 200, 2, "wood0")
    for x in range(72, 264, 32):
        c.rect(x, 97, 28, 16, "wood1"); c.rect(x + 1, 98, 26, 14, "wood3")
    # rug
    c.rect(300, 160, 130, 76, "red1"); c.rect(304, 164, 122, 68, "red2"); c.rect(309, 169, 112, 58, "cream2")
    c.rect(311, 171, 108, 54, "red2")
    # planter
    c.rect(24, 196, 110, 40, "wood1"); c.rect(27, 199, 104, 34, "wood0")
    return {"room": (1, [c])}


PROPS = {"stars": stars, "pitcher": pitcher, "cup_top": cup_top, "table_top": table_top, "room": room}
