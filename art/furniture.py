"""Everything the player can build. One sheet per piece, one frame (or tag) per colour."""
import math
import random

from nature import _canopy, _shadow
from px import Canvas, ramp
from town import GLOW, TAU

COLORS = ("red", "teal", "blue", "gold")
SHADES = {"red": ("red1", "red2", "red3", "red4"), "teal": ("teal1", "teal2", "teal3", "teal4"), "blue": ("blue0", "blue1", "blue2", "9fc0e0"), "gold": ("gold0", "gold1", "gold2", "gold3")}


def chair():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        b = Canvas(20, 28)
        for x in (4, 14):
            b.rect(x, 14, 2, 12, "wood2")
        b.rect(3, 13, 14, 5, base); b.rect(3, 13, 14, 1, shine); b.rect(3, 17, 14, 1, dark)
        b.rect(3, 2, 2, 12, "wood3"); b.rect(15, 2, 2, 12, "wood3"); b.rect(3, 3, 14, 3, "wood4"); b.rect(3, 8, 14, 2, "wood3")
        out.append(Canvas(20, 28).blit(b.outline()))
    return {"chair": (1, out)}


def stool():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(20, 24)
        _shadow(c, 10, 21, 7, 2)
        b = Canvas(20, 24)
        for x in (5, 13):
            b.rect(x, 11, 2, 11, "wood2")
        b.rect(6, 17, 8, 1, "wood3"); b.ellipse(9.5, 10, 6.5, 3.4, dark); b.ellipse(9.5, 8.6, 6.5, 3.4, base); b.ellipse(8.5, 8, 3.6, 1.6, light)
        out.append(c.blit(b.outline()))
    return {"stool": (1, out)}


def bench():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(50, 32)
        _shadow(c, 25, 28, 22, 3)
        b = Canvas(50, 32)
        for x in (5, 41):
            b.rect(x, 16, 4, 13, "iron2"); b.rect(x, 16, 1, 13, "iron4"); b.rect(x, 4, 3, 12, "iron2")
        for y in (4, 9):
            b.rect(3, y, 44, 4, base); b.rect(3, y, 44, 1, shine); b.rect(3, y + 3, 44, 1, dark)
        b.rect(3, 15, 44, 5, light); b.rect(3, 15, 44, 1, shine); b.rect(3, 19, 44, 1, dark)
        out.append(c.blit(b.outline()))
    return {"bench": (1, out)}


def square_table():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(48, 40)
        _shadow(c, 24, 36, 19, 3)
        b = Canvas(48, 40)
        for x in (6, 38):
            b.rect(x, 22, 4, 14, "wood2"); b.rect(x, 22, 1, 14, "wood4")
        b.rect(3, 10, 42, 14, "cream4"); b.rect(3, 22, 42, 5, "cream2")
        for x in range(3, 45):
            for y in range(10, 27):
                a, d = (x - 3) // 5 % 2, (y - 10) // 4 % 2
                if a or d:
                    b.px(x, y, (base if a and d else light) if y < 23 else (dark if a and d else base))
        for i in range(0, 42, 4):
            b.rect(3 + i, 27, 2, 1, "cream3")
        c.blit(b.outline())
        v = Canvas(48, 40)
        v.rect(22, 7, 5, 6, "cream3"); v.rect(22, 7, 1, 6, "ffffff"); v.rect(26, 7, 1, 6, "cream1")
        c.blit(v.outline())
        c.rect(23, 2, 1, 5, "fffaea"); c.px(23, 1, "fire2"); c.px(23, 0, "fire1")
        out.append(c)
    return {"table": (1, out)}


def round_table():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(40, 36)
        _shadow(c, 20, 32, 12, 3)
        b = Canvas(40, 36)
        b.rect(18, 16, 5, 14, "wood2"); b.rect(18, 16, 1, 14, "wood3"); b.ellipse(20, 31, 9, 2.6, "wood1")
        b.ellipse(20, 14.5, 17, 7.4, "wood1")
        b.ellipse(20, 12, 17, 7.4, lambda nx, ny: "wood5" if nx * nx + ny * ny > 0.86 and ny < 0 else "wood4" if math.sin(ny * 9 + math.sin(nx * 4)) > 0.4 else "wood3")
        c.blit(b.outline())
        v = Canvas(40, 36)
        v.rect(19, 5, 4, 5, base); v.rect(19, 5, 1, 5, shine)
        c.blit(v.outline())
        for x, y, col in ((18, 1, "bloom4"), (22, 0, "gold2"), (24, 3, "fffaea")):
            c.rect(x, y, 2, 2, col); c.px(x + 1, y + 2, "leaf2")
        out.append(c)
    return {"table": (1, out)}


def parasol():
    tags = {}
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        frames = []
        for f in range(6):
            c = Canvas(76, 84)
            s = math.sin(TAU * f / 6)
            b = Canvas(76, 84)
            b.rect(37, 28, 3, 50, "wood3"); b.rect(37, 28, 1, 50, "wood5"); b.rect(32, 77, 13, 4, "stone2"); b.rect(32, 77, 13, 1, "stone4")
            c.blit(b.outline())
            t = Canvas(76, 84)
            for x in range(4, 73):
                nx = (x - 38) / 34
                top = 6 + 20 * nx * nx
                seg = int((nx + 1) * 3.999)
                scallop = 2.6 * abs(math.sin((nx + 1) * 4 * math.pi)) + 0.8 * s * math.sin(nx * 5 + f)
                for y in range(int(top), int(30 + scallop)):
                    t.px(x, y, ("cream4" if y < 24 else "cream2") if seg % 2 else (light if y < 24 else base))
            t.rect(37, 3, 3, 4, "gold2")
            c.blit(t.outline())
            frames.append(c)
        tags[color] = (6, frames)
    return tags


def rug():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        trim = "gold2" if color != "gold" else "cream4"
        c = Canvas(104, 48)
        for y in range(48):
            for x in range(4, 100):
                edge = min(x - 4, 99 - x, y, 47 - y)
                col = dark if edge < 1 else trim if edge in (2, 3) else base
                k = abs((x - 4) % 24 - 11.5) + abs((y - 24) * 0.9)
                if edge > 6 and 8 <= k < 10:
                    col = "wood5"
                elif edge > 6 and k < 3:
                    col = light
                elif edge in (6, 7):
                    col = dark
                c.px(x, y, col)
            if y % 2:
                c.rect(1, y, 3, 1, "cream3"); c.rect(100, y, 3, 1, "cream3")
        out.append(c)
    return {"rug": (1, out)}


def planter():
    tags = {}
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        blossom = {"red": ("red3", "red4"), "teal": ("fffaea", "cream3"), "blue": ("9d8fe0", "b9b4ea"), "gold": ("gold2", "gold3")}[color]
        frames = []
        for f in range(6):
            c = Canvas(40, 36)
            _shadow(c, 20, 32, 17, 3)
            b = Canvas(40, 36)
            b.rect(4, 19, 32, 12, "wood3"); b.rect(4, 19, 32, 2, "wood5"); b.rect(4, 29, 32, 2, "wood1"); b.rect(4, 24, 32, 1, "wood2")
            c.blit(b.outline())
            s = math.sin(TAU * f / 6)
            g = Canvas(40, 36)
            _canopy(g, [(10 + round(s), 15, 6), (20 + round(s * 0.6), 12, 7), (30 + round(s), 15, 6)], "leaf", 4)
            c.blit(g)
            for i, (x, y) in enumerate(((7, 13), (12, 10), (17, 13), (20, 7), (24, 11), (28, 14), (32, 11), (14, 17), (25, 17))):
                d = round(s if i % 2 else s * 0.6)
                c.rect(x + d, y, 3, 2, blossom[0]); c.rect(x + d, y, 2, 1, blossom[1]); c.px(x + d + 1, y + 2, "leaf1")
            frames.append(c)
        tags[color] = (6, frames)
    return tags


def hedge():
    tags = {}
    for color, bits in (("red", "red3"), ("teal", None), ("blue", "9d8fe0"), ("gold", "gold3")):
        frames = []
        for f in range(4):
            c = Canvas(40, 34)
            _shadow(c, 20, 30, 18, 3)
            s = round(math.sin(TAU * f / 4) * 0.6)
            _canopy(c, [(8 + s, 21, 8), (20, 21, 9), (32 + s, 21, 8), (13 + s, 13, 8), (27 + s, 13, 8)], "leaf", 7)
            if bits:
                rnd = random.Random(2)
                for _ in range(11):
                    x, y = 5 + rnd.randrange(30), 7 + rnd.randrange(18)
                    c.rect(x + s, y, 2, 2, bits); c.px(x + s, y, "fffaea")
            frames.append(c)
        tags[color] = (3, frames)
    return tags


def lamp():
    tags = {}
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        frames = []
        for f in range(6):
            c = Canvas(34, 62)
            _shadow(c, 17, 58, 7, 2)
            b = Canvas(34, 62)
            b.rect(16, 14, 3, 44, "iron2"); b.rect(16, 14, 1, 44, "iron4"); b.rect(13, 56, 9, 3, "iron1"); b.rect(9, 12, 17, 2, "iron2")
            c.blit(b.outline())
            swing = round(math.sin(TAU * f / 6))
            for x in (10, 25):
                p = Canvas(34, 62)
                p.rect(x - 1 + 0, 14, 1, 3, "iron2")
                p.ellipse(x - 0.5 + swing * 0.5, 22, 4.4, 5, lambda nx, ny: shine if nx + ny < -0.3 else light if nx < 0.4 else base)
                p.rect(x - 2, 17, 4, 1, dark); p.rect(x - 2, 27, 4, 1, dark)
                c.blit(p.outline())
                c.rect(x - 1 + swing // 2, 21, 2, 3, GLOW[0])
            frames.append(c)
        tags[color] = (4, frames)
    return tags


def bookshelf():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(52, 64)
        _shadow(c, 26, 60, 23, 3)
        b = Canvas(52, 64)
        b.rect(4, 6, 44, 54, "wood1")
        for x in (3, 46):
            b.rect(x, 4, 3, 56, "wood3"); b.rect(x, 4, 1, 56, "wood5")
        for y in (4, 21, 38, 56):
            b.rect(3, y, 46, 3, "wood4"); b.rect(3, y, 46, 1, "wood5"); b.rect(3, y + 2, 46, 1, "wood2")
        c.blit(b.outline())
        rnd = random.Random(5)
        for y in (21, 38, 56):
            x = 7
            while x < 42:
                w, h = rnd.randrange(3, 6), rnd.randrange(8, 13)
                tone = rnd.choice((base, light, dark, "cream2", "wood3", base))
                c.rect(x, y - h, w, h, tone); c.rect(x, y - h, 1, h, "wood0"); c.rect(x + 1, y - h + 2, w - 1, 1, "gold2" if rnd.random() < 0.5 else "cream3")
                x += w
        c.rect(34, 49, 8, 7, "wood1"); c.rect(35, 52, 6, 4, base); c.rect(36, 46, 1, 6, "leaf2"); c.rect(38, 45, 1, 7, "leaf3"); c.rect(37, 44, 3, 2, "leaf4"); c.rect(34, 47, 3, 1, "leaf4")
        out.append(c)
    return {"shelf": (1, out)}


def bird_bath():
    frames = []
    for f in range(8):
        c = Canvas(40, 44)
        _shadow(c, 20, 40, 10, 3)
        b = Canvas(40, 44)
        b.rect(17, 20, 7, 18, "stone3"); b.rect(17, 20, 2, 18, "stone5"); b.rect(22, 20, 2, 18, "stone2"); b.rect(13, 37, 15, 3, "stone4")
        b.ellipse(20, 18, 15, 5, "stone2"); b.ellipse(20, 15.5, 15, 5, "stone4"); b.ellipse(20, 15.5, 12, 3.6, "water2")
        c.blit(b.outline())
        c.rect(12 + f % 4, 15, 6, 1, "water4"); c.rect(23 - f % 3, 17, 4, 1, "water3")
        from nature import BIRD
        c.ascii(17, 5 + (1 if f in (3, 4) else 0), [r.ljust(12, ".") for r in BIRD["stand" if f not in (3, 4) else "peck"]], {"k": "ink", "b": "red3", "d": "red2", "c": "cream3", "e": "ink", "o": "gold2"})
        frames.append(c)
    return {"splash": (5, frames)}


def phonograph():
    tags = {}
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        frames = []
        for f in range(8):
            c = Canvas(40, 60)
            _shadow(c, 18, 56, 13, 3)
            b = Canvas(40, 60)
            for x in (8, 25):
                b.rect(x, 42, 3, 14, "wood2")
            b.rect(6, 30, 24, 13, "wood3"); b.rect(6, 30, 24, 2, "wood5"); b.rect(6, 41, 24, 2, "wood1"); b.rect(14, 35, 8, 3, "gold2")
            b.ellipse(17, 29, 11, 3, "iron1"); b.ellipse(17, 29, 3, 1, base)
            c.blit(b.outline())
            c.px(17 + 8 * math.cos(TAU * f / 8), 29 + 2 * math.sin(TAU * f / 8), "iron4")
            h = Canvas(40, 60)
            pump = 0.5 * math.sin(TAU * f / 4)
            h.line(26, 29, 28, 20, "gold1"); h.line(27, 29, 29, 20, "gold2")
            h.ellipse(24, 14, 9 + pump, 8 + pump, lambda nx, ny: dark if nx * nx + ny * ny < 0.16 else base if nx * nx + ny * ny < 0.6 else light if nx + ny > -0.4 else shine)
            c.blit(h.outline())
            for i in range(2):
                k = (f / 8 + i / 2) % 1
                x, y, a = 12 - 8 * k + 2 * math.sin(k * 9), 14 - 13 * k, int(255 * (1 - k))
                c.px(x, y, "ink", a); c.px(x, y - 1, "ink", a); c.px(x, y - 2, "ink", a); c.px(x + 1, y - 2, "ink", a); c.px(x - 1, y, "ink", a)
            frames.append(c)
        tags[color] = (8, frames)
    return tags


def barrel_table():
    out = []
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        c = Canvas(32, 38)
        _shadow(c, 16, 34, 11, 3)
        b = Canvas(32, 38)
        for y in range(12, 34):
            half = 8.4 + 1.8 * math.sin((y - 12) / 21 * math.pi)
            for x in range(int(16 - half), int(16 + half) + 1):
                b.px(x, y, ramp("wood", 0.7 - 0.3 * (x - 16) / 9 - (0.16 if (x - 4) % 5 == 0 else 0)))
        for y in (17, 28):
            b.rect(6, y, 21, 2, "metal1"); b.rect(8, y, 4, 1, "metal3")
        b.ellipse(16, 12, 12, 4.4, dark); b.ellipse(16, 10.6, 12, 4.4, base); b.ellipse(14, 10, 7, 2.2, light)
        c.blit(b.outline())
        out.append(c)
    return {"table": (1, out)}


def _monstera(c, x, y, ang, size, tone):
    """Broad heart-shaped leaf with deep splits; blue-green, unlike the coffee bushes."""
    l = Canvas(c.w, c.h)
    ca, sa = math.cos(ang), math.sin(ang)
    for j in range(c.h):
        for i in range(c.w):
            u = ((i - x) * ca + (j - y) * sa) / size
            v = (-(i - x) * sa + (j - y) * ca) / size
            if not -0.18 <= u <= 1:
                continue
            half = 0.60 * math.sqrt(max(0, 1 - ((u - 0.30) / 0.72) ** 2)) * (1 if u < 0.4 else 1 - 0.35 * (u - 0.4))
            if abs(v) > half or (u < 0 and abs(v) < 0.10):
                continue
            rib = (u - abs(v) * 0.55) % 0.29
            if abs(v) > half * 0.42 and rib < 0.1 and 0 < u < 0.9:
                continue  # split between the lobes
            top = v * (1 if ca >= 0 else -1) < 0
            s = tone + (1 if top else 0) + (1 if abs(v) < 0.05 and u > 0 else 0) + (1 if top and rib > 0.2 else 0)
            l.px(i, j, f"pine{max(1, min(5, s))}")
    c.blit(l.outline("pine0"))


def potted_plant():
    """Monstera in a glazed pot. Purely for looks: nothing on it to pick."""
    leaves = [  # tip of the stalk, direction, size, tone; back to front
        (15, 18, -140, 13, 2), (29, 17, -40, 13, 2), (22, 17, -92, 15, 3), (14, 28, 165, 12, 2), (30, 27, 17, 12, 2), (23, 32, -80, 11, 3),
    ]
    tags = {}
    for color in COLORS:
        dark, base, light, shine = SHADES[color]
        frames = []
        for f in range(6):
            c = Canvas(44, 56)
            _shadow(c, 22, 52, 12, 3)
            for i, (x, y, ang, size, tone) in enumerate(leaves):
                s = math.sin(TAU * f / 6 + i * 0.7) * (1 - y / 60)
                x, y = x + s * 1.3, y + abs(s) * 0.5
                stalk = Canvas(44, 56)
                for d in range(2):
                    stalk.line(22 + d, 39, (22 + x) / 2 + d, (y + 30) / 2, "pine3" if d == 0 else "pine2"); stalk.line((22 + x) / 2 + d, (y + 30) / 2, x + d, y, "pine3" if d == 0 else "pine2")
                c.blit(stalk.outline("pine0"))
                _monstera(c, x, y, math.radians(ang + s * 5), size, tone)
            b = Canvas(44, 56)
            for y in range(38, 53):
                half = 9.5 - (y - 38) * 0.17 if y > 41 else 10.6
                for x in range(math.ceil(21.5 - half), math.floor(21.5 + half) + 1):
                    nx = (x - 21.5) / half
                    b.px(x, y, shine if nx < -0.72 and y < 42 else light if nx < -0.45 else base if nx < 0.45 else dark)
            b.rect(12, 42, 20, 1, dark)
            for x in range(13, 31):  # raw clay foot below a wavy glaze line
                for y in range(49 + (x * 5 % 7 > 3), 53):
                    if b.a[y, x, 3]:
                        b.px(x, y, "dirt3" if x < 17 else "dirt2" if x < 26 else "dirt1")
            c.blit(b.outline())
            c.rect(15, 44, 2, 4, shine); c.px(18, 44, shine)
            frames.append(c)
        tags[color] = (5, frames)
    return tags


FURNITURE = {
    "chair": chair, "stool": stool, "bench": bench, "table": round_table, "square_table": square_table, "barrel_table": barrel_table, "parasol": parasol, "rug": rug, "planter": planter,
    "hedge": hedge, "lamp": lamp, "bookshelf": bookshelf, "bird_bath": bird_bath, "phonograph": phonograph, "potted_plant": potted_plant,
}
