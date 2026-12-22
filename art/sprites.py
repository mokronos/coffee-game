"""The hero sprites. Each function returns {animation name: (fps, [Canvas, ...])}."""
import math
import random

from px import Canvas, ramp, steam

TAU = 2 * math.pi

# --- barista ---------------------------------------------------------------

K = {
    "k": "ink", "h": "hair0", "H": "hair1", "J": "hair2", "L": "hair3",
    "d": "skin1", "s": "skin2", "S": "skin3", "D": "skin0",
    "e": "ink", "w": "fffaea", "p": "e58f7a", "m": "b5594c",
    "u": "teal1", "t": "teal2", "T": "teal3", "a": "cream3", "A": "cream2", "B": "cream1",
    "n": "blue0", "N": "blue1", "o": "wood0", "O": "wood1", "r": "red2", "R": "red3", "q": "red1",
}

HEAD_DOWN = [
    ".....kkkk.....",
    "....kHJJHk....",
    "..kkkHHHHkkk..",
    ".kHHJJJHHHHHk.",
    "kHHJLLJJHHHHHk",
    "kHJLJJHHHHHHhk",
    "krRRRRRrrrrrqk",
    "kHHJHHHHJHHHhk",
    "kHJSSHHSSSHHhk",
    "kHsSSSSSSSSshk",
    "khSeSSSSSSeShk",
    ".ksepSSSSpesk.",
    ".kdssSmmSssdk.",
    "..kddssssddk..",
    "...kkkkkkkk...",
]
HEAD_BLINK = HEAD_DOWN[:10] + [
    "khSSSSSSSSSShk",
    ".ksepSSSSpesk.",
] + HEAD_DOWN[12:]
HEAD_UP = [
    ".....kkkk.....",
    "....kHJJHk....",
    "..kkhHJJHhkk..",
    ".kHHhHHHHhHHk.",
    "kHHJJhhhhHHHHk",
    "kHJLJJHHHHHHhk",
    "krRRRRRrrrrrqk",
    "kHHJHHqqHHHHhk",
    "kHJHHHrqHHHHhk",
    "kHHHHHHHHHHhhk",
    "khHHJHHHHHHhhk",
    ".khHHHHHHHhhk.",
    ".kkhhHHHhhhkk.",
    "..kkhhhhhhkk..",
    "...kkddddkk...",
]
HEAD_SIDE = [
    "..kkk.........",
    ".kHJHkkkkkk...",
    ".kHHHHJJJHHk..",
    ".kkHJLLJHHHHk.",
    ".kHJLJHHHHHHHk",
    ".kHJJHHHHHHHHk",
    ".kqrrrRRRRRrrk",
    ".khHHHHHJHHJHk",
    ".khHHHHHHSSSSk",
    ".khhHHHdSSSSSk",
    ".khhHHsSSSSeSk",
    "..khhHdSSSpeSk",
    "...khhdsSSSSk.",
    "....kkdddsskk.",
    ".....kkkkkk...",
]
TORSO_DOWN = [
    ".kttAttAttk.",
    "kTttAaaAttuk",
    "kTtaaaaaauuk",
    ".ktaaaaaauk.",
    ".kaaaaaaaAk.",
    ".kaaBBBBaAk.",
    ".kaaaaaaAAk.",
    "..kkkkkkkk..",
]
TORSO_UP = [
    ".ktttttttuk.",
    "kTtAttttAuuk",
    "kTttAttAtuuk",
    ".ktttAAttuk.",
    ".kaaAaaAaAk.",
    ".kaaAaaAaAk.",
    ".kaattttAAk.",
    "..kkkkkkkk..",
]
TORSO_SIDE = [
    "..ktttttk.",
    "..kttttAak",
    "..kuttaaak",
    "..kutaaaak",
    "..kAAaaaak",
    "..kuaaBaak",
    "..kuaaaaAk",
    "...kkkkkk.",
]
LEG = ["knNk", "knNk", "kOok", "kOok", ".kk."]
LEG_SIDE = ["knNk.", "knNk.", "kOOok", "kooook"[:5], ".kkk."]
ARM = [".kk.", "kTtk", "kTuk", "kttk", "ksSk", ".kk."]


def _barista(view, step=0, bob=0, blink=False):
    """step: -1 / 0 / +1, which leg leads."""
    c = Canvas(24, 32)
    # soft contact shadow stays on the ground while the body bobs
    c.ellipse(11.5, 29.5, 7.6, 2, "4a3040")
    c.a[c.a[:, :, 3] > 0, 3] = 90
    y = bob
    if view in ("down", "up"):
        for side, x in ((1, 7), (-1, 12)):
            lift = 2 if step == side else 0
            c.ascii(x, 25 - lift, LEG, K, flip=side < 0)
        swing = step
        c.ascii(4, 18 + y - swing, ARM, K)
        c.ascii(16, 18 + y + swing, ARM, K, flip=True)
        c.ascii(6, 18 + y, TORSO_DOWN if view == "down" else TORSO_UP, K)
        head = {"down": HEAD_BLINK if blink else HEAD_DOWN, "up": HEAD_UP}[view]
        c.ascii(5, 4 + y, head, K)
    else:
        c.ascii(9 - 2 * step, 25 - (1 if step == 1 else 0), LEG_SIDE, K)
        c.ascii(9 + 2 * step, 25 - (1 if step == -1 else 0), LEG_SIDE, K)
        c.ascii(6, 18 + y, TORSO_SIDE, K)
        c.ascii(9 - 2 * step, 19 + y, ARM, K)
        c.ascii(4, 4 + y, HEAD_SIDE, K)
    return c


def barista():
    cycle = [(1, 0), (0, -1), (-1, 0), (0, -1)]
    side = [_barista("side", s, b) for s, b in cycle]
    idle = [_barista("down", 0, b) for b in (0, 0, 0, 1, 1, 1)] * 2
    idle[7] = _barista("down", 0, 0, blink=True)
    return {
        "idle": (5, idle),
        "walk_down": (7, [_barista("down", s, b) for s, b in cycle]),
        "walk_up": (7, [_barista("up", s, b) for s, b in cycle]),
        "walk_right": (7, side),
        "walk_left": (7, [f.flip() for f in side]),
    }


# --- espresso machine ------------------------------------------------------

def _small_cup(c, x, y, fill=None):
    c.rect(x, y, 6, 3, "cream3")
    c.rect(x, y, 1, 3, "cream4")
    c.rect(x + 4, y, 2, 3, "cream2")
    c.rect(x + 1, y + 3, 4, 1, "cream2")
    c.px(x + 6, y + 1, "cream2")
    c.rect(x, y, 6, 1, "cream4")
    if fill:
        c.rect(x + 1, y, 4, 1, fill)


def _espresso(f, n):
    t = f / n
    c = Canvas(60, 52)
    b = Canvas(60, 52)
    # feet
    for x in (7, 43):
        b.rect(x, 46, 5, 3, "iron1")
        b.rect(x, 46, 5, 1, "iron3")
    # back body in teal enamel
    b.rect(5, 14, 45, 32, "teal2")
    b.rect(5, 14, 2, 32, "teal3")
    b.rect(47, 14, 3, 32, "teal1")
    # top deck (3/4 view)
    b.rect(6, 9, 43, 5, "metal3")
    b.rect(7, 9, 41, 1, "metal5")
    b.rect(6, 13, 43, 1, "metal2")
    for x in range(10, 47, 4):
        b.rect(x, 11, 2, 1, "metal2")
    # front head panel
    b.rect(5, 14, 45, 11, "teal2")
    b.rect(5, 14, 45, 1, "teal4")
    b.rect(5, 15, 45, 1, "teal3")
    b.rect(5, 23, 45, 2, "teal1")
    b.rect(5, 25, 45, 1, "gold2")
    b.rect(5, 25, 12, 1, "gold3")
    b.rect(38, 25, 12, 1, "gold1")
    # recessed work area
    b.rect(8, 26, 39, 14, "iron1")
    b.rect(8, 26, 39, 2, "iron0")
    b.rect(10, 29, 35, 11, "iron2")
    b.rect(12, 30, 5, 9, "iron3")
    b.rect(18, 30, 1, 9, "iron3")
    # drip tray
    b.rect(4, 40, 47, 3, "metal3")
    b.rect(4, 40, 47, 1, "metal5")
    for x in range(6, 50, 3):
        b.rect(x, 41, 2, 1, "metal1")
    b.rect(4, 43, 47, 3, "metal2")
    b.rect(4, 45, 47, 1, "metal1")
    b.outline()
    c.blit(b)
    c.rect(4, 39, 47, 1, "ink")
    # pressure gauge
    c.ellipse(27.5, 19, 4.6, 4.6, "ink")
    c.ellipse(27.5, 19, 3.8, 3.8, "gold2")
    c.ellipse(27.5, 19, 3, 3, "cream4")
    ang = math.radians(-150 + 118 + 9 * math.sin(TAU * t * 2))
    c.line(27.5, 19, 27.5 + 2.4 * math.cos(ang), 19 + 2.4 * math.sin(ang), "red2")
    c.px(27.5, 19, "ink")
    # buttons and lamp
    for x in (10, 14):
        c.rect(x, 18, 2, 2, "cream3")
        c.rect(x, 20, 2, 1, "teal0")
    c.rect(42, 18, 3, 2, "fire2" if f % n < n * 0.75 else "fire1")
    c.rect(42, 20, 3, 1, "teal0")
    # two groups with wooden portafilters
    for i, gx in enumerate((15, 33)):
        c.rect(gx - 1, 26, 9, 2, "metal3")
        c.rect(gx - 1, 26, 9, 1, "metal5")
        c.rect(gx + 6, 27, 2, 1, "metal1")
        c.rect(gx, 28, 7, 2, "metal2")
        c.rect(gx, 28, 2, 2, "metal4")
        c.rect(gx + 6, 28, 1, 2, "metal1")
        c.rect(gx, 30, 7, 1, "ink")
        c.rect(gx + 2, 28, 3, 4, "wood2")
        c.rect(gx + 2, 28, 1, 4, "wood4")
        c.rect(gx + 4, 28, 1, 4, "wood1")
        c.rect(gx + 2, 32, 3, 1, "ink")
        for y in range(31, 36):
            for sx in (gx + 1, gx + 5):
                c.px(sx, y, "coffee4" if (y - f + i) % 4 == 0 else "coffee3")
        c.rect(gx - 1, 35, 9, 5, "ink")
        _small_cup(c, gx, 36, "coffee4" if (f + i) % 3 == 0 else "coffee3")
    # steam wand, right
    c.line(49, 24, 52, 28, "metal3")
    c.line(50, 24, 53, 28, "metal1")
    c.line(52, 28, 52, 37, "metal4")
    c.line(53, 28, 53, 37, "metal1")
    c.rect(52, 37, 2, 2, "ink")
    # cups warming on top
    for x, y in ((10, 5), (18, 5), (14, 1), (38, 5)):
        cup = Canvas(60, 52)
        _small_cup(cup, x, y)
        c.blit(cup.outline())
    steam(c, 56, 40, 14, t, 0.3)
    return c


def espresso_machine():
    return {"brew": (9, [_espresso(f, 12) for f in range(12)])}


# --- coffee plant ----------------------------------------------------------

def _leaf(c, x, y, ang, length, width, light=0):
    """Glossy pointed leaf: lit half, shaded half, pale midrib, dark rim."""
    l = Canvas(c.w, c.h)
    ca, sa = math.cos(ang), math.sin(ang)
    for j in range(c.h):
        for i in range(c.w):
            u = ((i - x) * ca + (j - y) * sa) / length
            v = -(i - x) * sa + (j - y) * ca
            if not 0 <= u <= 1:
                continue
            half = width * math.sin(math.pi * u ** 0.8) ** 0.8
            if abs(v) > half:
                continue
            upper = v * (1 if ca >= 0 else -1) < 0
            s = (3 if upper else 2) + light
            if abs(v) < 0.5 and 0.1 < u < 0.85:
                s = 4 + min(light, 0)
            elif upper and 0.3 < u < 0.6 and abs(v) > half * 0.45:
                s += 1
            l.px(i, j, f"green{max(0, min(5, s))}")
    l.outline("green0")
    c.blit(l)


def _cherry(c, x, y, ripe):
    base = {"red": ("red1", "red2", "red4"), "green": ("green2", "green3", "green5"),
            "gold": ("gold0", "gold2", "gold3")}[ripe]
    fruit = Canvas(c.w, c.h)
    fruit.rect(x, y - 1, 2, 4, base[1])
    fruit.rect(x - 1, y, 4, 2, base[1])
    fruit.rect(x, y + 2, 2, 1, base[0])
    fruit.rect(x + 2, y, 1, 2, base[0])
    fruit.px(x, y, base[2])
    c.blit(fruit.outline())


def _flower(c, x, y):
    for dx, dy in ((0, -1), (-1, 0), (1, 0), (0, 1)):
        c.px(x + dx, y + dy, "fffaea")
    c.px(x, y, "gold2")
    c.px(x + 1, y + 1, "cream2")


def _soil(c, cx, y, r):
    c.ellipse(cx, y, r, 3, "wood0")
    c.ellipse(cx, y - 0.6, r - 1, 2.2, "wood1")
    for dx, dy in ((-4, 0), (3, -1), (0, 1), (6, 0), (-7, -1)):
        if abs(dx) < r - 2:
            c.px(cx + dx, y + dy, "wood2")


def _plant(stage, sway=0.0, fruit="red"):
    c = Canvas(44, 48)
    cx, base = 22, 43
    _soil(c, cx, base, 6 + min(stage, 3) * 1.6)
    if stage == 0:
        c.ellipse(cx, base - 2, 2, 1.6, "coffee3")
        c.px(cx, base - 2, "coffee1")
        c.px(cx - 1, base - 3, "coffee4")
        return c
    if stage == 1:
        c.line(cx, base - 1, cx + sway * 0.5, base - 7, "green3")
        _leaf(c, cx, base - 7, math.radians(-155), 6, 2)
        _leaf(c, cx, base - 7, math.radians(-25), 6, 2)
        return c
    height, tiers = {2: (17, 3), 3: (27, 4), 4: (32, 5)}[stage]
    bend = lambda k: sway * k * k * 2.4
    for i in range(height):
        k = i / height
        x = cx + bend(k)
        c.px(x - 1, base - 1 - i, "wood0")
        c.px(x, base - 1 - i, "wood3")
        c.px(x + 1, base - 1 - i, "wood1")
        if i < height * 0.5:
            c.px(x + 2, base - 1 - i, "wood0")
    size = {2: 0.72, 3: 0.92, 4: 1.0}[stage]
    shape = {2: [(.45, 11, 12), (.85, 11, -22)],
             3: [(.36, 14, 26), (.62, 16, 2), (.88, 12, -26)],
             4: [(.34, 15, 30), (.55, 18, 8), (.76, 16, -10), (.93, 12, -30)]}[stage]
    for back in (True, False):
        for k, reach, droop in shape:
            x, y = cx + bend(k), base - 1 - height * k
            for side in (-1, 1):
                a = math.radians((droop - 30 if back else droop + 4 * side) + side * sway * 5)
                ang = a if side > 0 else math.pi - a
                if back:
                    _leaf(c, x, y - 1, ang, reach * size * 0.85, 3.1 * size, -1)
                else:
                    _leaf(c, x + side, y, ang, reach * size, 3.7 * size, 1 if k > 0.7 else 0)
    tip = cx + bend(1)
    _leaf(c, tip, base - height, math.radians(-128 + sway * 6), 8 * size, 2.6, 1)
    _leaf(c, tip, base - height, math.radians(-48 + sway * 6), 8 * size, 2.6, 1)
    if stage == 3:
        for dx, k in ((-3, .5), (3, .42), (-2, .74), (4, .68), (0, .58)):
            _flower(c, cx + dx + bend(k), base - 1 - height * k)
    if stage == 4:
        spots = [(-7, .38), (-3, .33), (2, .34), (6, .37), (-8, .59), (-4, .55), (3, .56), (7, .60), (-4, .78), (1, .75), (5, .79)]
        for i, (dx, k) in enumerate(spots):
            col = "gold" if i in (4, 9) else "green" if i == 10 else fruit
            _cherry(c, int(round(cx + dx + bend(k))), int(round(base - 1 - height * k)), col)
    return c


def coffee_plant():
    n = 8
    return {
        "grow": (1.5, [_plant(s) for s in range(5)]),
        "sway": (7, [_plant(4, math.sin(TAU * f / n)) for f in range(n)]),
    }


# --- drum roaster ----------------------------------------------------------

def _bean(c, x, y, i):
    x, y = int(round(x)), int(round(y))
    c.rect(x, y, 3, 2, ("coffee3", "coffee4", "b8702a")[i % 3])
    c.px(x, y, "eab27a")
    c.px(x + 2, y + 1, "coffee2")
    c.px(x + 1, y + 1 if i % 2 else y, "coffee1")


def _roaster(f, n):
    t = f / n
    c = Canvas(64, 64)
    b = Canvas(64, 64)
    # chimney
    b.rect(43, 6, 6, 18, "iron2"); b.rect(44, 6, 1, 18, "iron4"); b.rect(47, 6, 2, 18, "iron1")
    b.rect(41, 4, 10, 3, "iron3"); b.rect(41, 4, 10, 1, "iron4")
    # hopper: brass funnel
    for i in range(9):
        w = 20 - i
        x = 12 + i // 2
        b.rect(x, 9 + i, w, 1, "gold1")
        b.rect(x + 1, 9 + i, 4, 1, "gold2")
        b.rect(x + 2, 9 + i, 1, 1, "gold3")
        b.rect(x + w - 4, 9 + i, 4, 1, "gold0")
    b.rect(18, 18, 8, 4, "gold0"); b.rect(19, 18, 2, 4, "gold2")
    b.ellipse(21.5, 9, 9.5, 2.2, "gold2")
    b.ellipse(21.5, 9, 8, 1.4, "green1")
    for x in range(15, 29, 2):
        b.px(x, 8 + (x // 2) % 2, "green4"); b.px(x + 1, 9, "green3")
    # firebox and legs
    b.rect(12, 44, 36, 12, "iron1"); b.rect(12, 44, 36, 1, "iron3"); b.rect(12, 44, 2, 12, "iron2")
    for x in (13, 42):
        b.rect(x, 56, 5, 4, "iron1"); b.rect(x, 56, 2, 4, "iron3")
    # drum body
    def shade(nx, ny):
        d = 0.62 - 0.36 * nx - 0.52 * ny
        return ramp("red", d * 0.92)
    b.ellipse(33, 33, 17, 14.5, lambda nx, ny: ramp("red", 0.34 - 0.3 * ny - 0.2 * nx))
    b.rect(28, 19, 6, 29, "red1")
    b.ellipse(28, 33, 17, 14.5, shade)
    b.outline()
    c.blit(b)
    # front plate and window
    c.ellipse(28, 33, 13, 11.4, "ink")
    c.ellipse(28, 33, 12.2, 10.6, lambda nx, ny: ramp("gold", 0.55 - 0.4 * nx - 0.45 * ny))
    c.ellipse(28, 33, 9.6, 8.4, "ink")
    glow = 0.5 + 0.5 * math.sin(TAU * t * 2)
    c.ellipse(28, 33, 8.8, 7.6, lambda nx, ny: "3a1512" if ny < 0.2 else ("5a1f14" if glow < 0.5 else "6b2616"))
    # resting pile, then beans carried up the right wall and tossed back left
    for i, (bx, by) in enumerate([(23, 38), (26, 39), (29, 39), (32, 38), (24, 36), (27, 37), (30, 37), (33, 36), (21, 36)]):
        _bean(c, bx + (f + i) % 2, by, i)
    for i in range(7):
        ph = (t + i / 7) % 1
        if ph < 0.5:
            a = math.pi * (0.35 - 0.62 * ph / 0.5)
            x, y = math.cos(a) * 0.78, math.sin(a) * 0.78
        else:
            k = (ph - 0.5) / 0.5
            x = 0.52 - 1.15 * k
            y = -0.58 - 0.55 * k + 1.5 * k * k
        _bean(c, 28 + x * 8.2, 33 + y * 7, i)
    # glass glint
    for i in range(4):
        c.px(22 + i, 31 - i, "f7a98a"); c.px(23 + i, 31 - i, "e5735a") if i < 3 else None
    # bolts
    for a in range(0, 360, 60):
        c.px(28 + 11 * math.cos(math.radians(a + 30)), 33 + 9.6 * math.sin(math.radians(a + 30)), "gold3")
    # fire door
    c.rect(18, 47, 20, 8, "ink")
    c.rect(19, 48, 18, 6, "4a1420")
    for i in range(18):
        h = 2.6 + 1.6 * math.sin(i * 1.3 + TAU * t) + 1.4 * math.sin(i * 0.7 - TAU * t * 2)
        for j in range(int(max(1, min(6, h + 1)))):
            c.px(19 + i, 53 - j, "fire3" if j == 0 else "fire2" if j < h * 0.5 else "fire1" if j < h * 0.85 else "fire0")
    for x in (23, 28, 33):
        c.rect(x, 48, 1, 6, "iron1")
    # side dial and handle
    c.ellipse(45, 32, 2.6, 2.6, "ink"); c.ellipse(45, 32, 1.8, 1.8, "cream4"); c.px(45, 31, "red2"); c.px(45, 32, "red2")
    # chimney smoke
    out = Canvas(64, 76)
    out.blit(c, 0, 12)
    steam(out, 45, 15, 15, t, 0.2, "d8cfd6", width=3)
    return out


def roaster():
    return {"roast": (10, [_roaster(f, 12) for f in range(12)])}


# --- latte -----------------------------------------------------------------

HEART = [
    "..www...www..",
    ".wwwwwCwwwww.",
    "wwwwwwCwwwwwC",
    "wwCCwwwwwCCwC",
    ".wwwCCCCCwwC.",
    "..CwwwwwwwC..",
    "....CwwwC....",
    "......w......",
]


def _latte(f, n):
    t = f / n
    c = Canvas(48, 48)
    # saucer
    s = Canvas(48, 48)
    s.ellipse(22, 37, 20, 7.6, "cream2")
    s.ellipse(22, 36, 20, 7.2, lambda nx, ny: "cream4" if ny < -0.1 and nx < 0.2 else "cream3")
    s.ellipse(22, 36.4, 14, 4.6, "cream2")
    s.outline()
    c.blit(s)
    # handle
    h = Canvas(48, 48)
    h.ellipse(37, 25.5, 6, 5.6, "teal2")
    h.ellipse(36.5, 24.5, 5, 4.4, "teal3")
    h.ellipse(36.6, 25.4, 3.2, 3, "ink")
    h.outline()
    hole = Canvas(48, 48)
    hole.ellipse(36.6, 25.4, 2.4, 2.2, "ink")
    h.a[hole.a[:, :, 3] > 0] = 0
    c.blit(h)
    # bowl
    b = Canvas(48, 48)
    for y in range(20, 40):
        k = (y - 20) / 19
        half = 16.5 * math.sqrt(max(0, 1 - k ** 2.4 * 0.82))
        for x in range(int(round(22 - half)), int(round(22 + half)) + 1):
            nx = (x - 22) / 16.5
            v = 0.66 - 0.42 * nx - 0.34 * k
            if -0.72 < nx < -0.52 and k < 0.6:
                v = 0.95
            b.px(x, y, ramp("teal", v))
    b.rect(16, 39, 13, 2, "teal1")
    b.rect(16, 39, 4, 1, "teal2")
    b.ellipse(22, 20, 17, 8.4, "cream4")
    b.outline()
    c.blit(b)
    c.ellipse(22, 20.3, 17, 8.2, lambda nx, ny: "cream2" if ny > 0.5 and nx > -0.3 else "cream4" if nx < 0.3 else "cream3")
    c.ellipse(22, 20.6, 14.8, 6.8, "coffee1")
    c.ellipse(22, 21, 14.4, 6.4, lambda nx, ny: "coffee3" if nx * nx + ny * ny > 0.72 else "coffee4" if nx + ny < -0.25 else "bb7a40")
    c.ascii(16, 17, HEART, {"w": "fffaea", "C": "ecd0a8"})
    steam(c, 14, 17, 13, t, 0.1)
    steam(c, 22, 14, 14, t, 0.55)
    steam(c, 30, 17, 13, t, 0.85)
    return c


def latte():
    return {"steam": (10, [_latte(f, 16) for f in range(16)])}


# --- cafe corner -----------------------------------------------------------

CAT = [
    "..kk......kk............",
    ".kGgk....kGgk...........",
    ".kGpgkkkkgpGk...........",
    ".kGGgWWggGGGkkkkkkk.....",
    "kGGGGWWGGGGGgGGgGGGkk...",
    "kGGGGWWGGGGGGgGGgGGGGk..",
    "kGkkGWWGkkGGGgGGgGGGGGk.",
    "kWGGWppWGGWGGGGGGGGGGGk.",
    ".kWWWWWWWWGGGGGGGGGGGGgk",
    ".kkWWWWWWkGGGGGGGGGGGggk",
    "...kkkkkkWWGGGGGGGGGggk.",
    ".....kWWWWkkkkkkkkkkkk..",
    "......kkkk..............",
]
CK = {"k": "ink", "G": "e08c44", "g": "b8602f", "W": "fff3dc", "p": "e58f7a"}


def _cafe(f, n):
    t = f / n
    c = Canvas(72, 56)
    # stool with cushion
    s = Canvas(72, 56)
    for x in (43, 60):
        s.rect(x, 38, 3, 13, "wood2"); s.rect(x, 38, 1, 13, "wood3")
    s.rect(43, 44, 20, 2, "wood1")
    s.ellipse(53, 36, 14, 4.6, "red1")
    s.ellipse(53, 34.4, 14, 4.4, lambda nx, ny: "red3" if ny < -0.2 and nx < 0.3 else "red2")
    s.outline()
    c.blit(s)
    # cat: body rises one pixel as it breathes, tail tip flicks
    up = 1 if math.sin(TAU * t) > 0.2 else 0
    rows = list(CAT)
    if up:
        rows = rows[:4] + [rows[4][:12] + "kkkkkkkkk"[:0] + rows[4][12:]] + rows[5:]
    c.ascii(41, 23 - up, rows, CK)
    if up:
        c.rect(48, 34, 4, 1, "fff3dc")
        c.rect(52, 34, 11, 1, "ink")
    tail = round(1.4 * math.sin(TAU * t * 2)) if 0.3 < t < 0.8 else 0
    pts = [(63, 34), (65, 36), (66, 39), (66, 42), (65 + tail, 45)]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        for d in (-1, 2):
            c.line(x0 + d, y0, x1 + d, y1, "ink")
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        c.line(x0, y0, x1, y1, "e08c44"); c.line(x0 + 1, y0, x1 + 1, y1, "b8602f")
    c.rect(65 + tail, 44, 2, 2, "fff3dc"); c.rect(65 + tail, 46, 2, 1, "ink")
    # round table
    b = Canvas(72, 56)
    b.rect(18, 34, 5, 14, "wood2"); b.rect(18, 34, 1, 14, "wood3"); b.rect(22, 34, 1, 14, "wood1")
    b.ellipse(20, 49, 10, 3, "wood1"); b.ellipse(20, 48.2, 9.4, 2.2, "wood2")
    b.ellipse(20, 31, 18, 7.4, "wood1")
    def top(nx, ny):
        if nx * nx + ny * ny > 0.86:
            return "wood4" if ny < 0.3 else "wood3"
        g = math.sin(ny * 9 + math.sin(nx * 4) * 0.8)
        return "wood4" if g > 0.55 else "wood3"
    b.ellipse(20, 28.6, 18, 7.4, top)
    b.outline()
    c.blit(b)
    # vase with flowers that nod
    nod = math.sin(TAU * t)
    v = Canvas(72, 56)
    v.ellipse(14, 24.5, 3.4, 3.8, lambda nx, ny: ramp("blue", 0.62 - 0.5 * nx))
    v.rect(13, 19, 3, 3, "blue1"); v.rect(13, 19, 1, 3, "blue2")
    v.outline()
    for x, y, col in ((9, 10, "red3"), (15, 7, "gold2"), (20, 11, "fffaea")):
        hx = x + round(nod * 0.8)
        v.line(14, 18, hx, y, "green2")
        dark = {"red3": "red1", "gold2": "gold1", "fffaea": "cream2"}[col]
        v.rect(hx - 1, y - 2, 3, 5, col); v.rect(hx - 2, y - 1, 5, 3, col)
        v.rect(hx, y + 2, 2, 1, dark); v.px(hx + 2, y + 1, dark); v.px(hx + 1, y + 1, dark)
        v.px(hx, y, "wood2" if col != "gold2" else "wood0")
    v.px(11, 15, "green3"); v.px(10, 14, "green3"); v.px(17, 15, "green3"); v.px(18, 14, "green4")
    c.blit(v)
    # little cup on the table
    cup = Canvas(72, 56)
    cup.ellipse(27.5, 30, 6, 2, "cream3")
    cup.outline()
    c.blit(cup)
    cup = Canvas(72, 56)
    _small_cup(cup, 25, 26, "coffee2")
    c.blit(cup.outline())
    c.rect(25, 26, 6, 1, "cream4"); c.rect(26, 26, 4, 1, "coffee2")
    steam(c, 27, 24, 11, t, 0.4)
    return c


def cafe_corner():
    return {"idle": (8, [_cafe(f, 16) for f in range(16)])}


HEROES = {
    "barista": barista,
    "espresso_machine": espresso_machine,
    "coffee_plant": coffee_plant,
    "roaster": roaster,
    "latte": latte,
    "cafe_corner": cafe_corner,
}
