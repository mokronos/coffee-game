"""The coffee bench: its back bar, the tools and jars standing on it, the close-ups of every step, and the painter's recipe pages.

Scenes are 640 x 360 with the origin of all coordinates at the middle 480 x 270 pixels."""
import math
import random

from gadgets import BRASS, COPPER, DARKWOOD, IRON, TIMBER, _blend, _bricks, _pick, _poly, _timber, _tube, _turned
from px import Canvas, steam

TAU = 2 * math.pi
STEEL = ("metal0", "metal1", "metal2", "metal3", "metal4", "metal5")
TIN = ("iron1", "metal1", "metal2", "metal3", "metal4", "metal5")
RED = ("red0", "red1", "red2", "red2", "red3", "red4")
CREAM = ("cream0", "cream1", "cream2", "cream3", "cream4", "cream4")
TEAL = ("teal0", "teal1", "teal2", "teal2", "teal3", "teal4")
TILE = ("13222e", "152c38", "173a45", "1b4a53", "1f5a60", "27706f", "2f8580", "479d8d", "6fb596")
PLASTER = ("3f2229", "57333a", "744a48", "94634f", "b38361", "cfa376", "e3bd8b", "f0d3a2", "fae6bd")
POLISH = ((-.84, .5), (-.5, .99), (-.12, .75), (.22, .55), (.58, .35), (.86, .1), (9, .42))


class Scene(Canvas):
    """640 x 360, drawn in the coordinates of the 480 x 270 that is always visible."""
    X, Y = 80, 45

    def __init__(self):
        super().__init__(640, 360)

    def px(self, x, y, c, alpha=255):
        super().px(int(round(x)) + self.X, int(round(y)) + self.Y, c, alpha)

    def blit(self, o, x=0, y=0):
        return super().blit(o, x + self.X, y + self.Y)


def _on(c, x, y, w, h, draw, ink="ink"):
    l = Canvas(w, h)
    draw(l)
    c.blit(l.outline(ink) if ink else l, x, y)


def _tint(c, x, y, w, h, draw, alpha):
    """Lay a see-through shape over the picture."""
    l = Canvas(w, h)
    draw(l)
    l.a[l.a[:, :, 3] > 0, 3] = alpha
    c.blit(l, x, y)


def _drop(c, x, y, rx, ry, alpha=100):
    w, h = int(rx) + 2, int(ry) + 2
    _tint(c, round(x) - w, round(y) - h, 2 * w + 1, 2 * h + 1, lambda l: l.ellipse(w, h, rx, ry, "1a1020"), alpha)


def _lathe(c, cx, top, rows, cols, prof=POLISH):
    """Polished turned metal: hard reflections instead of a soft gradient."""
    for j, half in enumerate(rows):
        for x in range(math.ceil(cx - half), math.floor(cx + half) + 1):
            nx = (x - cx) / max(half, .5)
            c.px(x, top + j, _pick(cols, next(v for lim, v in prof if nx <= lim)))


def _round(cols, gain=1.0):
    return lambda nx, ny: _pick(cols, .56 - gain * (.3 * nx + .36 * ny))


def _box(c, x, y, w, h, cols):
    """Flat board: face, lit top and left, dark bottom and right."""
    c.rect(x, y, w, h, cols[1]); c.rect(x, y, w, 1, cols[2]); c.rect(x, y, 1, h, cols[2]); c.rect(x, y + h - 1, w, 1, cols[0]); c.rect(x + w - 1, y, 1, h, cols[0])


def _tool(w, h, draw, frames=1, fps=5, over=None, shade=None):
    """Tags idle and lit. draw(canvas, frame) fills outlined layers, over(canvas, frame) adds light and steam afterwards."""
    idle, lit = [], []
    for f in range(frames):
        b = Canvas(w, h)
        draw(b, f)
        for out, edge in ((idle, False), (lit, True)):
            c = Canvas(w, h)
            cx, rx = shade or (w / 2, w / 2 - 3)
            c.ellipse(cx, h - 3, rx, 2.4, "1a1020"); c.a[c.a[:, :, 3] > 0, 3] = 95
            t = b.copy()
            if edge:
                t.outline("cream4")
            c.blit(t)
            if over:
                over(c, f)
            out.append(c)
    return {"idle": (fps, idle), "lit": (fps, lit)}


# --- back bar -----------------------------------------------------------------

LAMPS = (178, 424)


def _lamplight(x, y):
    return max(max(0, 1 - math.hypot((x - l) * .8, y - 34) / 190) for l in LAMPS)


def _tiles(c, x0, y0, x1, y1, light, cols=TILE, w=20, h=12, seed=2):
    rnd = random.Random(seed)
    for row, y in enumerate(range(y0, y1, h)):
        for x in range(x0 - w + (row % 2) * (w // 2), x1, w):
            t = light(x + w / 2, y + h / 2) + rnd.uniform(-.035, .035)
            for j in range(min(h, y1 - y)):
                for i in range(w):
                    if x0 <= x + i < x1:
                        d = -.17 if j == h - 1 or i == w - 1 else .1 if j == 0 or i == 0 else -.05 if j == h - 2 else 0
                        c.px(x + i, y + j, _pick(cols, max(0, t + d)))
            if t > .42 and x0 < x + 2 and x + 6 < x1 and y + 3 < y1:
                c.rect(x + 2, y + 2, 4, 1, _pick(cols, t + .2)); c.px(x + 2, y + 3, _pick(cols, t + .2))


def _plaster(c, x0, y0, x1, y1, light, seed=5):
    for y in range(y0, y1):
        for x in range(x0, x1):
            t = light(x, y)
            c.px(x, y, _pick(PLASTER, t + (.008 if (x + y) % 2 else -.008)))
    rnd = random.Random(seed)
    for _ in range((x1 - x0) * (y1 - y0) // 420):
        x, y = rnd.randrange(x0, x1 - 6), rnd.randrange(y0, y1)
        c.rect(x, y, rnd.randrange(2, 6), 1, _pick(PLASTER, light(x, y) + rnd.choice((-.1, .1))))


def _lamp(c, x, y, cord):
    """Enamel pendant with its bulb showing under the rim."""
    c.rect(x, y - cord, 1, cord, "ink")
    def shade(l):
        l.rect(18, 1, 5, 4, "gold1"); l.rect(18, 1, 2, 4, "gold3")
        _lathe(l, 20, 5, [3, 4, 5, 7, 10, 13, 15, 16.4, 17.4, 18], TEAL, ((-.7, .75), (-.4, .95), (.1, .6), (.6, .35), (9, .1)))
        l.rect(2, 15, 37, 1, "gold2"); l.rect(2, 15, 14, 1, "gold3")
    _on(c, x - 20, y, 41, 18, shade)
    c.ellipse(x, y + 17, 5, 3.6, lambda nx, ny: "ffffff" if ny < .2 else "fff6c2"); c.rect(x - 16, y + 16, 33, 1, "fff6c2")


def _dusk(c, x0, y0, w, h):
    """Window with the valley at dusk."""
    sky = ("3e4265", "5a4f78", "8a5f86", "bd7480", "e59472", "f7bb6c", "fdd98a")
    c.rect(x0 - 5, y0 - 5, w + 10, h + 10, "ink")
    _timber(c, x0 - 4, y0 - 4, w + 8, h + 8, lambda x, y: .72, False, 3)
    c.rect(x0 - 1, y0 - 1, w + 2, h + 2, "ink")
    for y in range(h):
        for x in range(w):
            c.px(x0 + x, y0 + y, _pick(sky, y / h * 1.02 + ((x + y) % 2) * .05))
    for x in range(w):
        for k, (col, a, b, p) in enumerate((("6a4a70", .36, 5, .05), ("2b4a4c", .24, 4, .11), ("1d3b34", .13, 3, .31))):
            top = int(h * (1 - a) - b * math.sin(x * p + k * 2) - (k == 2) * abs(math.sin(x * .9)) * 2)
            for y in range(top, h):
                c.px(x0 + x, y0 + y, col)
    for x, y in ((.16, .16), (.34, .3), (.62, .12), (.84, .26)):
        c.px(x0 + w * x, y0 + h * y, "fff6c2")
    for x in (.24, .72):
        c.rect(int(x0 + w * x), int(y0 + h * .82), 2, 2, "ffd34d")
    for k in (1, 2):
        x = x0 + w * k // 3
        c.rect(x - 1, y0 - 1, 3, h + 2, "ink"); c.rect(x, y0, 1, h, "wood3")


def _hook(c, x, y):
    c.rect(x, y, 2, 3, "gold2"); c.px(x, y, "gold3"); c.px(x + 2, y + 3, "gold1")


def coffee_bench():
    c = Scene()
    _plaster(c, -80, -45, 560, 86, lambda x, y: .12 + .6 * _lamplight(x, y) - .05 * (y < -20))
    _tiles(c, -80, 97, 560, 184, lambda x, y: .13 + .52 * _lamplight(x, y))
    warm = lambda x, y: .22 + .6 * _lamplight(x, y)
    _timber(c, -80, -45, 640, 15, lambda x, y: .3 + .1 * _lamplight(x, y), False, 5)
    _timber(c, -80, 86, 640, 10, lambda x, y: warm(x, y) - .1, False, 4)
    for x in (-62, 520):
        _timber(c, x, -30, 14, 214, lambda x, y: .32 + .25 * _lamplight(x, y), True, x)
    _dusk(c, 254, -4, 96, 48)
    for x in LAMPS:
        _lamp(c, x, 6, 36)
    # shelf with iron brackets
    for x in (150, 294, 438):
        _on(c, x - 4, 91, 10, 18, lambda l: (l.rect(1, 1, 3, 15, "iron3"), l.rect(1, 1, 1, 15, "iron4"), [l.rect(4, 1 + k, max(1, 6 - k), 1, "iron2") for k in range(6)]))
    _tint(c, 128, 93, 333, 8, lambda l: l.rect(3, 0, 330, 8, "1a1020"), 105)
    _timber(c, 128, 84, 333, 8, lambda x, y: warm(x, y) + .1, False, 7)
    c.rect(128, 84, 333, 1, "wood4")
    # cork board
    _tint(c, 13, 18, 106, 142, lambda l: l.rect(0, 0, 103, 138, "1a1020"), 110)
    _timber(c, 10, 14, 102, 136, lambda x, y: .68, False, 9)
    c.rect(14, 18, 94, 128, "ink")
    rnd = random.Random(3)
    for y in range(19, 145):
        for x in range(15, 107):
            r = rnd.random()
            c.px(x, y, "a8703f" if r < .1 else "d3a169" if r > .93 else "b98253" if y < 21 or x < 17 else "c08a55")
    for x, y in ((12, 16), (109, 16), (12, 147), (109, 147)):
        c.rect(x, y, 1, 1, "gold3")
    # worktop: three boards seen at a flat angle, a rounded lip, then the front
    edges, rnd = (184, 191, 200, 214), random.Random(6)
    top = lambda x, y: .52 + .3 * max(max(0, 1 - math.hypot((x - l) * .7, (y - 196) * 2) / 150) for l in LAMPS)
    c.rect(-80, 184, 640, 1, "ink")
    for a, b in zip(edges, edges[1:]):
        joints = {rnd.randrange(-60, 540) for _ in range(3)}
        for y in range(a + (a == 184), b):
            for x in range(-80, 560):
                c.px(x, y, _pick(DARKWOOD, top(x // 5 * 5, y) - (.16 if y == b - 1 else 0) - (.2 if x in joints else 0) - (.12 if y < 188 else 0)))
        for _ in range(26):
            x, y, n = rnd.randrange(-80, 540), rnd.randrange(a + 1, b - 1), rnd.randrange(12, 50)
            for i in range(min(n, 560 - x)):
                c.px(x + i, y, _pick(DARKWOOD, top(x + i, y) - .08))
    c.rect(-80, 213, 640, 1, "wood5"); c.rect(-80, 214, 640, 5, "wood3"); c.rect(-80, 214, 640, 1, "wood4"); c.rect(-80, 218, 640, 1, "wood1"); c.rect(-80, 219, 640, 1, "ink")
    front = lambda x, y: .3 + .16 * max(max(0, 1 - abs(x - l) / 150) for l in LAMPS) - .0016 * (y - 220)
    for y in range(220, 315):
        for x in range(-80, 560):
            c.px(x, y, _pick(DARKWOOD, front(x, y) - (.14 if y < 225 else 0)))
    for i, x in enumerate(range(-76, 560, 80)):
        for y, h in ((229, 30), (266, 60)):
            c.rect(x, y, 72, h, "ink")
            _timber(c, x + 1, y + 1, 70, h - 2, lambda x, y: front(x, y) + .09, False, i * 7 + y)
            c.rect(x + 6, y + 6, 60, 1, _pick(DARKWOOD, .1)); c.rect(x + 6, y + 6, 1, h - 12, _pick(DARKWOOD, .1)); c.rect(x + 6, y + h - 7, 60, 1, _pick(DARKWOOD, front(x + 36, y) + .2)); c.rect(x + 65, y + 6, 1, h - 12, _pick(DARKWOOD, front(x + 36, y) + .2))
        _on(c, x + 26, 239, 20, 9, lambda l: (l.ellipse(9.5, 2, 8, 4.6, lambda nx, ny: _pick(BRASS, .5 - .4 * nx - .3 * ny)), l.rect(1, 1, 17, 1, "gold3")))
    return {"scene": (1, [c])}


# --- tools on the bench ---------------------------------------------------------

def _glass(c, x, y, w, h, r=2, alpha=70, neck=0):
    """Empty glass vessel standing upright: pale walls, a thick floor, a sharp highlight."""
    m = lambda j: neck if j < 3 and neck else 0
    for j in range(h):
        k = max(0, r - (h - 1 - j))
        a, b = x + k + m(j), x + w - 1 - k - m(j)
        for i in range(a, b + 1):
            c.px(i, y + j, "water5" if i == a or j >= h - 2 else "water4" if i == b else "water4", 255 if i in (a, b) or j >= h - 2 else alpha)
    c.rect(x + neck, y, w - 2 * neck, 1, "ffffff")
    c.rect(x + 2, y + 4 if h > 8 else y + 2, 1, max(2, h // 2 - 2), "ffffff")


def tool_grinder():
    def draw(c, f):
        def back(l):
            _box(l, 9, 57, 5, 23, ("wood1", "wood3", "wood5")); _box(l, 36, 57, 5, 23, ("wood1", "wood2", "wood3"))
        _on(c, 0, 0, 50, 84, back)
        c.rect(15, 59, 20, 19, "wood0"); c.rect(15, 59, 20, 3, "ink")
        _on(c, 0, 0, 50, 84, lambda l: (_box(l, 5, 78, 40, 4, ("wood1", "wood3", "wood5"))))
        _on(c, 16, 60, 19, 19, lambda l: _glass(l, 1, 2, 17, 16, 2, 60, 2))
        c.rect(22, 58, 7, 3, "iron3"); c.rect(22, 58, 2, 3, "iron4")
        for x, y in ((19, 75), (22, 74), (25, 73), (28, 74), (31, 75)):
            c.rect(x, y, 2, 77 - y, "coffee2"); c.px(x, y, "coffee3")
        def box(l):
            _box(l, 7, 37, 36, 20, ("wood2", "wood3", "wood5"))
            for x, y, n in ((9, 40, 9), (10, 45, 5), (9, 53, 8), (35, 41, 6), (36, 47, 5), (33, 54, 8)):
                l.rect(x, y, n, 1, "wood2")
            l.rect(5, 34, 40, 4, "wood4"); l.rect(5, 34, 40, 1, "wood5"); l.rect(5, 37, 40, 1, "wood2")
        _on(c, 0, 0, 50, 84, box)
        _on(c, 0, 0, 50, 84, lambda l: l.ellipse(25, 47, 7.5, 7.5, _round(BRASS)))
        c.ellipse(25, 47, 5.6, 5.6, "cream4")
        for i in range(9):
            a = math.radians(-210 + i * 30)
            c.px(25 + 4.6 * math.cos(a), 47 + 4.6 * math.sin(a), "coffee1")
        c.line(25, 47, 27, 44, "red2"); c.rect(24, 46, 2, 2, "ink")
        def dome(l):
            _lathe(l, 25, 20, [6, 9, 11, 12.4, 13.4, 14, 14, 13.6, 13, 12, 11, 10, 9.4, 9], COPPER)
            l.rect(10, 27, 31, 2, "gold2"); l.rect(12, 27, 8, 1, "gold3"); l.rect(10, 28, 31, 1, "gold1")
        _on(c, 0, 0, 50, 84, dome)
        _on(c, 0, 0, 50, 84, lambda l: (l.rect(23, 12, 5, 8, "gold2"), l.rect(23, 12, 1, 8, "gold3"), l.rect(27, 12, 1, 8, "gold0")))
        _on(c, 0, 0, 50, 84, lambda l: _tube(l, [(24, 12), (36, 11), (43, 12)], 1.4, STEEL[1:]))
        _on(c, 0, 0, 50, 84, lambda l: (_lathe(l, 43, 2, [1.6, 2.6, 3, 3, 2.6, 2, 1.6], ("wood1", "wood2", "wood3", "wood4", "wood5")), l.rect(42, 9, 3, 2, "gold2")))
    return _tool(50, 84, draw)


def tool_machine():
    def draw(c, f):
        def body(l):
            _box(l, 17, 34, 56, 44, ("red1", "red2", "red3")); l.rect(19, 36, 1, 38, "red4")
        _on(c, 0, 0, 92, 88, body)
        c.rect(24, 52, 40, 25, "ink"); c.rect(25, 53, 38, 24, "iron1"); c.rect(25, 53, 38, 4, "iron0"); c.rect(27, 58, 5, 18, "iron2")
        # copper boiler lying across the top under a brass gallery
        def boiler(l):
            for y in range(17):
                t = (.45, .7, .99, .99, .8, .8, .62, .62, .62, .46, .46, .46, .3, .3, .16, .16, .3)[y]
                k = (3, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3)[y]
                l.rect(14 + k, 18 + y, 62 - 2 * k, 1, _pick(COPPER, t))
            for x in (18, 70):
                for y in range(17):
                    l.rect(x, 18 + y, 2, 1, "gold3" if y < 5 else "gold2" if y < 11 else "gold1")
        _on(c, 0, 0, 92, 88, boiler)
        c.rect(24, 21, 9, 1, "fff6c2"); c.rect(56, 21, 6, 1, "fff6c2")
        for x in (20, 71):
            _on(c, 0, 0, 92, 88, lambda l: (l.rect(x, 11, 2, 7, "gold2"), l.rect(x, 11, 1, 7, "gold3"), l.ellipse(x + .5, 10, 1.5, 1.5, "gold3")))
        # drip tray
        def tray(l):
            _box(l, 10, 75, 70, 8, ("metal1", "metal3", "metal5")); l.rect(10, 80, 70, 2, "metal2"); l.rect(14, 83, 9, 3, "iron2"); l.rect(67, 83, 9, 3, "iron2")
        _on(c, 0, 0, 92, 88, tray)
        for x in range(14, 77, 4):
            c.rect(x, 77, 2, 1, "metal0")
        # group with its spring cylinder, lever and filter holder
        _on(c, 0, 0, 92, 88, lambda l: _tube(l, [(45, 15), (58, 8.4)], 1.4, STEEL[1:]))
        _on(c, 0, 0, 92, 88, lambda l: (_tube(l, [(58, 8.4), (67, 4.4)], 2.1, ("wood0", "wood1", "wood2", "wood3")), _tube(l, [(57, 9), (58, 8.4)], 1.8, BRASS)))
        _on(c, 0, 0, 92, 88, lambda l: (_lathe(l, 44, 13, [3, 4.4, 5, 5] + [5.4] * 22, STEEL), l.rect(38, 24, 13, 2, "gold2"), l.rect(39, 24, 4, 2, "gold3"), l.rect(48, 24, 3, 2, "gold0")))
        _on(c, 0, 0, 92, 88, lambda l: _lathe(l, 44, 38, [7, 9, 9.6, 9.6, 9.6, 9, 9, 8], STEEL))
        _on(c, 0, 0, 92, 88, lambda l: (_lathe(l, 44, 47, [8, 8, 8, 7, 6], STEEL), _lathe(l, 44, 52, [2, 2, 3], STEEL)))
        _on(c, 0, 0, 92, 88, lambda l: (_tube(l, [(40, 50), (31, 54)], 2, ("wood0", "wood1", "wood2", "wood3")), _tube(l, [(41, 49.6), (39, 50.4)], 2, BRASS)))
        # cup
        _on(c, 0, 0, 92, 88, lambda l: (_turned(l, 44, 73, [6, 6, 6, 6, 5.6, 5, 4, 3], CREAM), l.rect(50, 68, 3, 3, "cream2")))
        c.rect(51, 69, 1, 1, "ink"); c.rect(39, 66, 11, 1, "coffee1")
        # gauge, tap wheel and steam wand
        _on(c, 0, 0, 92, 88, lambda l: l.ellipse(63, 43, 6.4, 6.4, _round(BRASS)))
        c.ellipse(63, 43, 4.6, 4.6, "cream4")
        for i in range(7):
            a = math.radians(-210 + i * 40)
            c.px(63 + 3.8 * math.cos(a), 43 + 3.8 * math.sin(a), "leaf3" if i == 5 else "cream0")
        a = math.radians(-32 + (0, 5, 9, 4)[f])
        c.line(63, 43, 63 + 3.4 * math.cos(a), 43 + 3.4 * math.sin(a), "red2"); c.px(63, 43, "ink")
        _on(c, 0, 0, 92, 88, lambda l: _tube(l, [(74, 42), (81, 42), (84, 46), (85, 66)], 1.5, STEEL[1:]))
        _on(c, 0, 0, 92, 88, lambda l: (l.rect(84, 65, 3, 4, "metal4"), l.rect(86, 65, 1, 4, "metal2")))
        _on(c, 0, 0, 92, 88, lambda l: (l.ellipse(77, 41, 3.8, 3.8, _round(("wood0", "wood1", "wood2", "wood3"))), l.rect(76, 40, 2, 2, "gold3")))
        _on(c, 0, 0, 92, 88, lambda l: (l.ellipse(26, 43, 4.4, 4.4, _round(("wood0", "wood1", "wood2", "wood3"))), l.rect(25, 42, 2, 2, "gold3")))
    return _tool(92, 88, draw, 4, 5, lambda c, f: steam(c, 86, 78, 8, f / 4, width=1), (45, 41))


def tool_milk():
    def draw(c, f):
        _on(c, 0, 0, 30, 34, lambda l: _tube(l, [(19, 8), (24.6, 7), (26, 11), (25.4, 19), (21, 24)], 1.3, STEEL[1:]))
        def jug(l):
            _lathe(l, 13, 6, _blend([7, 6.6, 6.8, 8.6, 9.6, 9.8, 9.6, 9.2], 25), STEEL)
            _poly(l, [(8, 11), (3, 3), (9, 5), (20, 5), (20, 8)], lambda x, y: "metal5" if x + y < 13 else "metal4")
            l.rect(4, 29, 19, 2, "metal2"); l.rect(6, 29, 6, 1, "metal4")
        _on(c, 0, 0, 30, 34, jug)
        c.rect(8, 6, 11, 1, "metal0"); c.rect(9, 7, 9, 1, "metal1")
        c.rect(7, 16, 1, 8, "ffffff"); c.rect(13, 20, 3, 1, "metal2"); c.rect(13, 22, 3, 1, "metal2")
    return _tool(30, 34, draw, shade=(13, 11))


def tool_pot():
    def draw(c, f):
        def stand(l):
            for x, d in ((11, -3), (47, 3)):
                _tube(l, [(x, 36), (x + d, 46)], 1.5, IRON[1:])
            _lathe(l, 29, 31, [22, 21.6, 21, 20.4, 19.6, 18.6, 17.4, 16, 14, 11, 7], IRON)
        _on(c, 0, 0, 64, 50, stand)
        for i, x in enumerate((14, 20, 26, 32, 38, 44)):
            h = 4 if 1 < i < 5 else 3
            c.rect(x - 1, 33, 4, h, "ink"); c.rect(x, 33, 2, h, ("fire0", "fire1", "fire2", "fire1")[(f + i * 3) % 4]); c.px(x, 33 + h - 1, "fire0")
        def pan(l):
            _lathe(l, 29, 24, [26, 26, 25.6, 25, 24, 23], COPPER); l.ellipse(29, 23.5, 26, 5.6, _round(COPPER))
        _on(c, 0, 0, 64, 50, pan)
        c.ellipse(29, 23.8, 24, 4.4, "dirt0"); c.ellipse(29, 24.2, 23, 3.8, lambda nx, ny: "dirt5" if nx < -.3 else "dirt4" if nx < .45 else "dirt3")
        for x, y in ((9, 24), (13, 26), (46, 23), (49, 25), (42, 26), (18, 27)):
            c.px(x, y, "dirt2"); c.px(x + 1, y, "dirt5")
        _drop(c, 30, 24, 11, 2.4, 110)
        _on(c, 0, 0, 64, 50, lambda l: (_tube(l, [(35, 11), (46, 7), (60, 2.4)], 1.3, ("wood0", "wood2", "wood3", "wood4")), _tube(l, [(34, 11), (40, 9)], 1.4, BRASS)))
        _on(c, 0, 0, 64, 50, lambda l: (_lathe(l, 27, 7, _blend([7.4, 5.6, 6.2, 8.4, 9.4, 9.4], 18), COPPER), l.ellipse(27, 7, 7.4, 2, "amber5")))
        c.ellipse(27, 7.2, 5.6, 1.1, "coffee0"); c.rect(20, 18, 15, 1, "amber1")
        for x in range(20, 35, 3):
            c.px(x, 19, "amber4")
        for x in range(17, 37):
            c.px(x, 25 - (x % 5 == 0), "dirt4" if x < 30 else "dirt3")
    return _tool(64, 50, draw, 4, 4, shade=(29, 24))


def tool_filter():
    def draw(c, f):
        _on(c, 0, 0, 54, 80, lambda l: (_box(l, 3, 8, 4, 66, ("wood1", "wood3", "wood5")), l.rect(2, 6, 6, 3, "wood4"), l.rect(2, 6, 6, 1, "wood5")))
        _on(c, 0, 0, 54, 80, lambda l: _box(l, 2, 73, 31, 5, ("wood1", "wood3", "wood5")))
        # cloth sock, stained by many mornings
        def sock(l):
            for j in range(26):
                half = 9.5 * (1 - (j / 26) ** 1.7) + 1
                for x in range(math.ceil(18 - half), math.floor(18 + half) + 1):
                    nx = (x - 18) / half
                    t = .72 - .45 * nx - (.2 if (x + j // 5) % 5 == 0 else 0)
                    l.px(x, 18 + j, _pick(("cream0", "cream1", "cream2", "cream3", "cream4") if j < 11 + (x * 5) % 4 else ("coffee2", "coffee3", "coffee4", "cream1", "cream2"), t))
        _on(c, 0, 0, 54, 80, sock)
        _on(c, 0, 0, 54, 80, lambda l: (_box(l, 5, 14, 23, 4, ("wood1", "wood3", "wood5")), l.rect(9, 14, 19, 1, "gold3"), l.rect(8, 17, 21, 2, "gold1"), l.rect(8, 17, 8, 1, "gold3")))
        # glass server
        _on(c, 8, 48, 21, 26, lambda l: _glass(l, 1, 2, 17, 23, 3, 60, 3))
        c.rect(10, 65, 15, 6, "coffee1"); c.rect(10, 65, 15, 1, "coffee3"); c.rect(10, 66, 2, 4, "coffee2"); c.rect(11, 71, 13, 1, "coffee0")
        c.rect(11, 53, 1, 9, "ffffff")
        # kettle
        _on(c, 0, 0, 54, 80, lambda l: _tube(l, [(38, 71), (34, 70), (33, 64), (33, 58), (32, 54), (29, 53)], .8, COPPER[1:]))
        _on(c, 0, 0, 54, 80, lambda l: _tube(l, [(41, 57), (42, 49), (48, 48), (50.4, 53), (49.6, 63)], 1, ("wood0", "wood2", "wood4")))
        _on(c, 0, 0, 54, 80, lambda l: (_lathe(l, 43.5, 58, _blend([4.6, 5.2, 6.2, 7, 7.5, 7.5], 20), COPPER), l.rect(39, 58, 11, 1, "gold3"), l.rect(39, 59, 11, 1, "gold1")))
        _on(c, 0, 0, 54, 80, lambda l: (l.rect(43, 54, 3, 2, "gold2"), l.rect(40, 56, 9, 1, "gold2"), l.rect(40, 56, 4, 1, "gold3"), l.px(43, 54, "gold3")))
    return _tool(54, 80, draw, shade=(27, 25))


def _pull_jug(c, x, y, h, cols):
    """Tin jug with a rolled rim, a pouring lip on the left and a strap handle."""
    _on(c, x - 4, y - 3, 32, h + 6, lambda l: _tube(l, [(19, 8), (26, 9), (27, 14), (25, h - 6), (19, h - 4)], 1.3, cols))
    def body(l):
        _lathe(l, 13, 4, _blend([8, 7.6, 7.8, 8.2, 8.6], h), cols)
        _poly(l, [(5, 4), (2, 2), (8, 3), (21, 3), (21, 6), (5, 8)], lambda i, j: cols[-1] if i < 12 else cols[-2])
        for j in (h // 3 + 3, h - 4):
            l.rect(5, j, 17, 1, cols[1]); l.rect(6, j + 1, 6, 1, cols[-1])
    _on(c, x - 4, y - 3, 32, h + 6, body)
    c.rect(x + 2, y + 1, 14, 1, "ink"); c.rect(x + 3, y + 2, 12, 1, "iron1")


def tool_jugs():
    return _tool(46, 44, lambda c, f: (_pull_jug(c, 18, 4, 31, TIN[:5]), _pull_jug(c, 3, 13, 27, TIN)), shade=(20, 19))


def tool_cup():
    def draw(c, f):
        _on(c, 0, 0, 34, 30, lambda l: (l.ellipse(16, 25, 14, 2.8, _round(CREAM, .7)), l.rect(9, 27, 14, 1, "cream1")))
        c.rect(7, 25, 18, 1, "cream1")
        _on(c, 0, 0, 34, 30, lambda l: _tube(l, [(24, 10.5), (28.4, 10), (29.4, 13), (27, 17), (22, 18.6)], 1.1, TEAL[1:5]))
        def cup(l):
            _turned(l, 15.5, 24, _blend([9.5, 9.5, 9.4, 9, 7.6, 5, 4.6], 18), TEAL)
            l.ellipse(15.5, 7, 9.5, 2.6, "cream4")
        _on(c, 0, 0, 34, 30, cup)
        c.ellipse(15.5, 7.4, 7.6, 1.7, lambda nx, ny: "cream0" if ny < 0 else "cream1" if nx > 0 else "cream2")
        c.rect(8, 12, 1, 6, "teal4"); c.rect(9, 18, 1, 2, "teal4")
    return _tool(34, 30, draw, shade=(16, 15))


def tool_sink():
    def draw(c, f):
        def bowl(l):
            _turned(l, 14.5, 23, _blend([12.8, 12.6, 12, 10.6, 8, 6.4], 15), ("7c879c", "a4b0c4", "cdd6e0", "eef2f4", "ffffff"))
            l.ellipse(14.5, 9, 13, 3.8, "blue1"); l.rect(8, 22, 13, 1, "blue1")
        _on(c, 0, 0, 30, 26, bowl)
        c.ellipse(14.5, 9, 11.6, 2.9, "blue2"); c.ellipse(14.5, 9.4, 11, 2.3, lambda nx, ny: "metal2" if ny < -.2 or nx < -.75 else "metal3" if nx < .4 else "metal4")
        c.rect(4, 14, 1, 4, "ffffff"); c.rect(9, 18, 2, 2, "blue1"); c.px(11, 19, "metal2")
        def cloth(l):
            _poly(l, [(18, 7), (24, 6), (25, 17), (22, 19), (19, 18)], lambda x, y: "red2" if y in (9, 10, 14, 15) else "cream4" if x < 22 else "cream2")
        _on(c, 0, 0, 30, 26, cloth)
    return _tool(30, 26, draw, shade=(14.5, 11))


# --- jars on the shelf ----------------------------------------------------------------

def _jar(c, fill, lid):
    """Round shouldered glass jar, 20 x 20, filled by fill(canvas) inside x 5..20, y 10..26."""
    b = Canvas(26, 30)
    _lathe(b, 12.5, 7, [6.5, 7.5, 9, 9.5] + [9.5] * 15 + [9.5, 8.5], ("water3", "water4", "93d3d6", "water5"), ((-.86, .9), (.86, .4), (9, .3)))
    c.blit(b.outline())
    f = Canvas(26, 30)
    fill(f)
    for y in range(30):
        for x in range(26):
            if not (5 <= x <= 20 and 9 <= y <= 26) or (y == 26 and x in (5, 20)):
                f.a[y, x] = 0
    c.blit(f)
    c.rect(5, 12, 1, 9, "ffffff"); c.rect(6, 11, 1, 2, "ffffff"); c.rect(5, 22, 1, 2, "water5"); c.rect(20, 13, 1, 12, "water3")
    _on(c, 0, 0, 26, 30, lid)


def _cork(l):
    l.rect(6, 4, 14, 4, "dirt3"); l.rect(6, 4, 14, 1, "dirt5"); l.rect(6, 7, 14, 1, "dirt1"); l.px(10, 6, "dirt1"); l.px(15, 5, "dirt1")


def _tied(a, b, d):
    """Cloth cap tied with string."""
    def lid(l):
        _poly(l, [(5, 5), (8, 3), (18, 3), (21, 5), (20, 8), (22, 11), (4, 11), (6, 8)], lambda x, y: (d if x > 17 else a if (x + y) % 4 < 2 else b))
        l.rect(6, 8, 14, 1, "gold1"); l.rect(12, 8, 2, 3, "gold1")
    return lid


def _pile(l, col, top, step, dot):
    rnd = random.Random(len(col[0]) + top)
    for y in range(24, top - 1, -step):
        for x in range(4 + (y // step) % 2 * (step // 2), 21, step):
            dot(l, x, y, rnd.randrange(3))


def _jars():
    out = {}

    def jar(name, draw, glow=None):
        b = Canvas(26, 30)
        draw(b)
        for tag in (name, name + "_lit"):
            c = Canvas(26, 30)
            c.ellipse(12.5, 27.5, 11, 1.6, "1a1020"); c.a[c.a[:, :, 3] > 0, 3] = 95
            if glow:
                glow(c)
            t = b.copy()
            if tag != name:
                t.outline("cream4")
            out[tag] = (1, [c.blit(t)])

    def sugar(l):
        def cube(l, x, y, r):
            y += r % 2; l.rect(x, y - 3, 5, 5, "cream4"); l.rect(x + 4, y - 3, 1, 5, "cream1"); l.rect(x, y + 1, 5, 1, "cream1"); l.rect(x + 3, y - 2, 1, 3, "cream3"); l.rect(x, y - 3, 4, 1, "ffffff")
        l.rect(4, 15, 18, 13, "cream1"); _pile(l, ("s",), 14, 5, cube)
    jar("sugar", lambda c: _jar(c, sugar, _cork))

    def cinnamon(c):
        for x, top, lean in ((8, 4, -1), (17, 3, 1), (12, 2, 0), (15, 5, 1), (10, 5, -1)):
            _on(c, 0, 0, 26, 30, lambda l: (_tube(l, [(x + lean, top + 1), (x, 14)], 1.5, ("coffee2", "coffee3", "coffee4", "wood4")), l.px(x + lean, top, "coffee1")))
        def sticks(l):
            for i, x in enumerate(range(5, 21, 4)):
                l.rect(x, 9, 4, 18, "coffee3"); l.rect(x, 9, 1, 18, "coffee4"); l.rect(x + 3, 9, 1, 18, "coffee1"); l.px(x + 1, 13 + i % 3 * 4, "coffee2")
            l.rect(4, 16, 18, 2, "cream3"); l.rect(4, 18, 18, 1, "cream1"); l.rect(12, 15, 3, 4, "cream4")
        _jar(c, sticks, lambda l: (l.rect(5, 7, 16, 1, "water5"), l.rect(5, 7, 5, 1, "ffffff")))
    jar("cinnamon", cinnamon)

    def tin(c):
        _on(c, 0, 0, 26, 30, lambda l: (l.ellipse(18, 5, 5.4, 3.6, _round(STEEL[1:])), l.ellipse(18, 5, 3, 1.6, "metal3")))
        def can(l):
            _lathe(l, 12, 9, [8.5] * 19, STEEL)
            for x in range(4, 21):
                l.rect(x, 12, 1, 13, "blue2" if x < 9 else "blue1" if x < 17 else "blue0")
            l.ellipse(12, 9, 8.5, 2.4, "metal4")
        _on(c, 0, 0, 26, 30, can)
        c.ellipse(12, 9.4, 6.8, 1.4, "cream3"); c.rect(8, 9, 5, 1, "cream4")
        c.ellipse(11.5, 18.5, 5.4, 4.6, "cream4"); c.rect(9, 17, 6, 3, "cream2")
        c.rect(9, 16, 2, 2, "ink"); c.rect(13, 16, 2, 2, "ink"); c.rect(10, 18, 4, 3, "bloom3"); c.px(10, 19, "bloom1"); c.px(13, 19, "bloom1"); c.rect(7, 15, 2, 2, "coffee2"); c.rect(15, 15, 2, 2, "coffee2")
        c.rect(5, 10, 2, 5, "cream4"); c.px(5, 15, "cream4"); c.px(6, 14, "cream2")
    jar("sweet_milk", tin)

    def ice(c):
        _on(c, 0, 0, 26, 30, lambda l: _tube(l, [(4, 12), (5, 6), (12, 3), (20, 6), (21, 12)], .8, STEEL[1:]))
        for x, y in ((6, 7), (12, 5), (16, 8), (10, 9)):
            _on(c, x, y, 8, 8, lambda l: (l.rect(1, 1, 6, 6, "water4"), l.rect(1, 1, 6, 1, "ffffff"), l.rect(1, 1, 2, 5, "water5"), l.rect(6, 2, 1, 5, "water3")), "water2")
        def pail(l):
            _lathe(l, 12.5, 13, _blend([10, 9.6, 9, 8.4], 15), ("water2", "water3", "water4", "water5", "ffffff"), ((-.8, .5), (-.4, .95), (.1, .7), (.55, .5), (9, .25)))
            l.rect(3, 13, 20, 2, "metal3"); l.rect(3, 13, 8, 1, "metal5"); l.rect(4, 23, 18, 1, "metal2")
        _on(c, 0, 0, 26, 30, pail)
        for x, y in ((6, 17), (9, 20), (14, 18), (17, 21), (12, 25), (19, 17)):
            c.rect(x - 1, y, 3, 1, "ffffff"); c.rect(x, y - 1, 1, 3, "ffffff")
    jar("ice", ice)

    def balls(cols):
        def dot(l, x, y, r):
            x += r % 2; l.rect(x + 1, y - 2, 3, 5, cols[1]); l.rect(x, y - 1, 5, 3, cols[1]); l.rect(x + 3, y + 1, 2, 1, cols[3]); l.rect(x + 1, y + 2, 3, 1, cols[3]); l.rect(x + 1, y - 1, 1, 1, cols[2])
        return lambda l: (l.rect(4, 14, 18, 14, cols[0]), _pile(l, cols, 13, 5, dot))
    jar("berry", lambda c: _jar(c, balls(("35182a", "bloom1", "bloom4", "bloom0")), _tied("leaf4", "leaf3", "leaf2")))

    def blossoms(l):
        l.rect(4, 13, 18, 15, "bloom1")
        for x, y in ((7, 24), (13, 25), (19, 23), (10, 19), (16, 19), (6, 16), (20, 17), (12, 14)):
            for dx, dy in ((-2, 0), (2, 0), (0, -2), (0, 2)):
                l.rect(x + dx - 1, y + dy - 1, 2, 2, "bloom4" if dx + dy < 0 else "bloom3")
            l.rect(x - 1, y - 1, 2, 2, "gold3")
    jar("flower", lambda c: _jar(c, blossoms, _tied("cream4", "bloom4", "bloom2")))

    def caps(l):
        l.rect(4, 9, 18, 19, "teal0")
        l.ascii(5, 11, [
            ".....WWW........",
            "...WWwwWJJ......",
            "..WwwWWWJJJ.....",
            ".WWwWWWJJwJj....",
            ".WWWWWJJJJJj....",
            ".tjjCcxxjjjt.WW.",
            "..t.CcCx.t.WWwWJ",
            "....CcCx...WWWJJ",
            "....CcCx..tjcCjj",
            ".WJ.CcCx....cC..",
            "WWJJCcCx....cC..",
            "jcCjCcCx....cC..",
            ".cC.CcCx..d.cC.d",
            "dcCdCcCxdddLcCdd",
            "LddddLddddLddddL",
            "DdDddDddDdDddDdD",
        ], {"W": "water5", "w": "ffffff", "J": "water4", "j": "water3", "t": "teal1", "C": "cream3", "c": "cream4", "x": "cream1", "d": "leaf2", "D": "leaf1", "L": "leaf4"})

    def halo(c):
        g = Canvas(26, 30); g.ellipse(12.5, 17, 12.6, 12.6, "water4"); g.a[g.a[:, :, 3] > 0, 3] = 45; c.blit(g)
    jar("glowcap", lambda c: _jar(c, caps, _cork), halo)

    def kettle(c):
        _on(c, 0, 0, 26, 30, lambda l: _tube(l, [(5, 13), (6, 5), (12, 2.4), (17, 5), (18, 13)], 1, ("wood1", "wood3", "wood4")))
        _on(c, 0, 0, 26, 30, lambda l: _poly(l, [(17, 17), (20, 11), (23.6, 11), (23, 14), (19, 24)], lambda x, y: "water3" if x + y < 36 else "water1"))
        blue = ("water0", "water1", "water2", "water3", "water4", "water5")
        _on(c, 0, 0, 26, 30, lambda l: (_lathe(l, 11.5, 12, _blend([5.6, 7.6, 9.2, 9.6, 9.4, 8], 16), blue), l.rect(3, 26, 17, 1, "water0")))
        _on(c, 0, 0, 26, 30, lambda l: (l.rect(7, 11, 10, 2, "water3"), l.rect(7, 11, 4, 1, "water5"), l.rect(11, 8, 2, 3, "gold2")))
        c.rect(5, 17, 1, 5, "ffffff"); c.rect(8, 20, 5, 1, "ffffff"); c.rect(10, 18, 1, 5, "ffffff")
    jar("water", kettle)
    return out


# --- close-ups: shared pieces --------------------------------------------------------------

COPPER9 = ("4a2024", "5c2a24", "7a3527", "94452a", "b0582d", "cc6b2f", "dc8236", "ea9a3e", "f7c65c", "fde79a")
STEEL9 = ("2e3140", "3e4357", "4d5469", "656f84", "7c879c", "96a2b4", "b0bccb", "c8d3dd", "dfe8ee", "ffffff")
BRASS9 = ("6e3a22", "8a4a26", "a5642a", "c07f2e", "d89c38", "efb845", "f7cf68", "ffe58a", "fff3bd")
RED9 = ("3d1420", "5c1a2b", "76222f", "8f2a35", "a9363a", "c2443f", "d45a4b", "e5735a", "f7a98a")
SHEEN = ((-1, .4), (-.86, .5), (-.66, .99), (-.5, .92), (-.3, .72), (.1, .56), (.45, .36), (.76, .12), (.88, .2), (1, .42))


def _sheen(nx):
    for (a, s), (b, t) in zip(SHEEN, SHEEN[1:]):
        if nx <= b:
            return s + (t - s) * (nx - a) / (b - a)
    return SHEEN[-1][1]


def _spun(c, cx, top, rows, cols, dim=0.0):
    """Large polished turned metal; rows are half widths from top to bottom."""
    for j, half in enumerate(rows):
        for x in range(math.ceil(cx - half), math.floor(cx + half) + 1):
            c.px(x, top + j, _pick(cols, max(0, _sheen((x - cx) / max(half, .5)) - dim)))


def _dial(cx, cy, r, deg):
    """Point on a clock face, degrees clockwise from the top."""
    a = math.radians(deg)
    return cx + r * math.sin(a), cy - r * math.cos(a)


def _worktop(c, y0, light, seed=8, first=9, grow=1.32):
    """Table seen at a flat angle: boards get wider towards the viewer."""
    rnd = random.Random(seed)
    edges, step = [y0], first
    while edges[-1] < 315:
        edges.append(min(315, round(edges[-1] + step))); step *= grow
    c.rect(-80, y0 - 1, 640, 1, "ink")
    for a, b in zip(edges, edges[1:]):
        joints, tone = {rnd.randrange(-70, 550) for _ in range(2)}, rnd.uniform(-.03, .03)
        for y in range(a, b):
            for x in range(-80, 560):
                c.px(x, y, _pick(DARKWOOD, light(x // 5 * 5, y) + tone + (.1 if y == a else 0) - (.26 if y == b - 1 else 0) - (.2 if x in joints else 0)))
        for _ in range(3 + (b - a) // 2):
            x, y, n = rnd.randrange(-80, 540), rnd.randrange(a + 1, max(a + 2, b - 2)), rnd.randrange(20, 80)
            for i in range(min(n, 560 - x)):
                c.px(x + i, y + round(math.sin(i * .1 + x)) * (b - a > 14), _pick(DARKWOOD, light(x + i, y) + tone - .09))


def _beaker(c, x, y, w, h, ticks, wall=3, floor=5, haze=125):
    """Glass seen in section. The inner area is x..x+w, y..y+h, its brim open; ticks are heights above the floor."""
    _drop(c, x + w / 2 + 4, y + h + floor + 1, w / 2 + 14, 4, 110)
    _tint(c, x, y, w, h, lambda l: l.rect(0, 0, w, h, "d6f3ea"), haze)
    _tint(c, x, y, w, h, lambda l: l.rect(w - max(6, w // 7), 0, max(6, w // 7), h, "5cb0c4"), 40)
    def shell(l):
        l.rect(2, 3, wall, h + floor - 1, "water5"); l.rect(2, 3, 1, h + floor - 1, "water4"); l.rect(2 + wall + w, 3, wall, h + floor - 1, "water4"); l.rect(1 + 2 * wall + w, 3, 1, h + floor - 1, "water3")
        l.rect(3, 3 + h, w + 2 * wall - 2, floor, "water4"); l.rect(3, 3 + h, w + 2 * wall - 2, 1, "ffffff"); l.rect(5, 1 + h + floor, w + 2 * wall - 6, 1, "water3"); l.rect(8, 5 + h, w // 3, 1, "ffffff")
        for k in (1, wall + w + 1):
            l.rect(k, 1, wall + 2, 3, "water5"); l.rect(k, 1, wall + 2, 1, "ffffff")
    l = Canvas(w + 2 * wall + 4, h + floor + 5)
    shell(l)
    hole = l.copy().outline()
    hole.a[1:3 + h, 2 + wall:2 + wall + w] = 0
    c.blit(hole, x - wall - 2, y - 3)
    c.rect(x + 3, y + 5, 2, h // 3, "ffffff"); c.rect(x + 3, y + 8 + h // 3, 2, 3, "ffffff"); c.rect(x + 6, y + 5, 1, h // 5, "water5")
    for i, t in enumerate(ticks):
        n = max(5, w // 6) + (i == len(ticks) - 1) * 3
        c.rect(x + w - n, y + h - t, n, 1, "2a6a8f"); c.rect(x + w - n, y + h - t + 1, n, 1, "ffffff")


def _gauge(c, cx, cy, r, top, major, minor, green, rim=BRASS9):
    """Round instrument from 0 at -135 to top at +135 degrees; the game adds the needle."""
    at = lambda v: -135 + 270 * v / top
    _drop(c, cx + 3, cy + 5, r + 6, r + 6, 95)
    s = int(r) + 9
    _on(c, cx - s, cy - s, 2 * s + 1, 2 * s + 1, lambda l: (l.ellipse(s, s, r + 6.5, r + 6.5, lambda nx, ny: _pick(rim, .55 - .34 * nx - .36 * ny)), l.ellipse(s, s, r + 2.6, r + 2.6, lambda nx, ny: _pick(rim, .4 + .3 * nx + .34 * ny))))
    c.ellipse(cx, cy, r + 1, r + 1, "ink")
    c.ellipse(cx, cy, r, r, lambda nx, ny: "cream2" if ny + nx * .6 < -.98 else "cream3" if nx + ny > .72 or ny + nx * .6 < -.84 else "cream4")
    for y in range(-int(r), int(r) + 1):
        for x in range(-int(r), int(r) + 1):
            q = math.hypot(x, y) / r
            if .72 < q < .97 and at(green[0]) <= math.degrees(math.atan2(x, -y)) <= at(green[1]):
                c.px(cx + x, cy + y, "leaf3" if q > .86 else "leaf4" if q > .77 else "leaf2")
    for i in range(int(top / minor) + 1):
        v, big = i * minor, abs(i * minor / major - round(i * minor / major)) < .01
        for q in range(max(3, round(r * (.26 if big else .14)))):
            c.px(*_dial(cx, cy, r - 2 - q, at(v)), "ink" if big else "wood1")
    c.ellipse(cx, cy, 3.4, 3.4, "gold1"); c.ellipse(cx - .4, cy - .4, 2, 2, "gold3")


def _screw(c, x, y, cols=BRASS9):
    c.ellipse(x, y, 2.6, 2.6, "ink"); c.rect(x - 1, y - 1, 3, 3, cols[5]); c.px(x - 1, y - 1, cols[-1]); c.px(x + 1, y + 1, cols[2]); c.line(x - 1, y + 1, x + 1, y - 1, cols[1])


def _enamel(c, x, y, w, h, light, cols=RED9):
    """Stove-enamelled panel with a soft reflection running along the top."""
    for j in range(h):
        for i in range(w):
            c.px(x + i, y + j, _pick(cols, light(x + i, y + j) + ((i + j) % 2) * .012))


# --- grinding ----------------------------------------------------------------------------

GRIND = {"dial": (300, 112), "crank": (300, 36), "jar": (262, 172, 76, 70), "chute": (300, 164)}


def grind_scene():
    c = Scene()
    glow = lambda x, y: max(0, 1 - math.hypot((x - 150) * .8, y + 20) / 330)
    _tiles(c, -80, -45, 560, 196, lambda x, y: .1 + .46 * glow(x, y), w=32, h=19)
    c.rect(-80, 14, 640, 1, "ink"); _timber(c, -80, 15, 640, 5, lambda x, y: .3 + .4 * glow(x, y), False, 4); c.rect(-80, 20, 640, 1, "ink")
    _tint(c, -80, 21, 640, 5, lambda l: l.rect(0, 0, 640, 5, "1a1020"), 90)
    light = lambda x, y: .36 + .3 * max(0, 1 - math.hypot(x - 120, (y - 240) * 1.6) / 300) + .16 * max(0, 1 - math.hypot(x - 420, (y - 250) * 1.6) / 150)
    _worktop(c, 196, light)
    # sack of beans with a scoop
    _drop(c, 428, 252, 48, 8)
    def sack(l):
        for y in range(18, 82):
            k = (y - 18) / 64
            half = 31 + 9 * math.sin(k * 2.7) - 3 * k ** 6
            for x in range(math.ceil(46 - half), math.floor(46 + half) + 1):
                nx = (x - 46) / half
                fold = .1 * math.sin(nx * 9 + k * 3) * (1 - k)
                l.px(x, y, _pick(("7a4b35", "9c6643", "b98253", "cf9d68", "e0b782", "efcf9f"), .62 - .42 * nx - .15 * k + fold - (.1 if (x % 3 == 0) != (y % 3 == 0) else 0)))
        l.ellipse(46, 17, 34, 9, _round(("9c6643", "b98253", "cf9d68", "e0b782", "efcf9f"))); l.ellipse(46, 16, 29, 6.4, "coffee0")
    _on(c, 382, 172, 96, 84, sack)
    rnd = random.Random(4)
    for _ in range(80):
        a, q = rnd.uniform(0, TAU), math.sqrt(rnd.random())
        x, y = 428 + 26 * q * math.cos(a), 187 + 4.6 * q * math.sin(a) - 3 * (1 - q)
        c.ellipse(x, y, 3, 2, "coffee0"); c.ellipse(x, y, 2.4, 1.6, rnd.choice(("coffee2", "coffee1", "coffee2", "coffee3"))); c.px(x - 1, y - 1, "coffee4")
    for x, y in ((372, 263), (386, 266), (468, 262), (394, 259), (205, 262), (214, 256)):
        c.ellipse(x, y, 3.6, 2.8, "ink"); c.ellipse(x, y, 2.8, 2, "coffee2"); c.line(x - 2, y + 1, x + 2, y - 1, "coffee0"); c.px(x - 1, y - 1, "coffee4")
    def scoop(l):
        _tube(l, [(30, 14), (44, 3)], 2, TIMBER); _poly(l, [(8, 14), (30, 12), (32, 20), (24, 26), (10, 25)], lambda x, y: _pick(STEEL9, .95 - (x + y * 1.4 - 20) / 50))
    _on(c, 424, 162, 50, 30, scoop)
    # the grinder: stand, box, hopper
    _drop(c, 304, 259, 92, 7, 120)
    wood = lambda k: (lambda x, y: k - .0016 * (x - 230))
    for x, k in ((228, .74), (356, .56)):
        c.rect(x - 1, 158, 18, 90, "ink"); _timber(c, x, 158, 16, 90, wood(k), True, x)
    c.rect(212, 246, 176, 13, "ink"); _timber(c, 213, 247, 174, 11, wood(.78), False, 3)
    for x in (222, 378):
        _screw(c, x, 252)
    # brass chute
    _on(c, 284, 154, 33, 14, lambda l: _spun(l, 16, 2, [14, 14, 13, 11, 9, 8, 8, 8, 8], BRASS9))
    c.rect(293, 164, 15, 1, "ink")
    _beaker(c, *GRIND["jar"], (12, 24, 36, 48, 60), wall=4, floor=4, haze=165)
    c.rect(219, 65, 162, 96, "ink"); _timber(c, 222, 74, 156, 84, wood(.7), False, 11)
    for y in range(80, 154, 14):  # dovetails
        for x, w in ((222, 7), (371, 7)):
            c.rect(x, y, w, 7, _pick(DARKWOOD, .84 if x < 300 else .5)); c.rect(x, y, w, 1, _pick(DARKWOOD, .95 if x < 300 else .6)); c.rect(x, y + 7, w, 1, "wood1"); c.rect(x + (w if x < 300 else -1), y, 1, 7, "wood1")
    c.rect(215, 65, 170, 10, "ink"); _timber(c, 216, 66, 168, 8, wood(.86), False, 12)
    c.rect(222, 75, 156, 2, "wood1"); c.rect(219, 158, 162, 1, "wood0")
    # coarseness plate
    cx, cy = GRIND["dial"]
    _drop(c, cx + 2, cy + 4, 43, 42, 110)
    _on(c, cx - 45, cy - 45, 91, 91, lambda l: (l.ellipse(45, 45, 42, 42, lambda nx, ny: _pick(BRASS9, .56 - .32 * nx - .36 * ny)), l.ellipse(45, 45, 39, 39, "gold0")))
    c.ellipse(cx, cy, 38, 38, lambda nx, ny: "cream3" if nx + ny > .6 or ny + nx * .6 < -.95 else "cream4")
    for i in range(9):
        deg = -120 + 30 * i
        for q in (34, 35, 36, 37):
            for d in (-.8, .8):
                x, y = _dial(cx, cy, q, deg); c.px(x + d * math.cos(math.radians(deg)) * .6, y + d * math.sin(math.radians(deg)) * .6, "ink")
        x, y = _dial(cx, cy, 27.5, deg)
        rnd = random.Random(i)
        if i < 2:
            for _ in range(16 - 3 * i):
                a, q = rnd.uniform(0, TAU), rnd.uniform(0, 4)
                c.px(x + q * math.cos(a), y + q * .8 * math.sin(a), "coffee3")
        else:
            size = (0, 0, 1, 2, 2, 3, 3, 4, 5)[i]
            spots = {2: 9, 3: 5, 4: 6, 5: 4, 6: 3, 7: 3, 8: 2}[i]
            for k in range(spots):
                a = TAU * k / spots + i
                q = (0, 3.8, 3.8)[k % 3] if i == 2 else 0 if i in (3, 4) and k == 0 else 3.8
                u, v = round(x + q * math.cos(a) - size / 2), round(y + q * .85 * math.sin(a) - size / 2)
                c.rect(u, v, size, size, "coffee2")
                if size > 2:
                    c.rect(u, v, size - 1, 1, "coffee4"); c.rect(u + size - 1, v + 1, 1, size - 1, "coffee1"); c.px(u, v + size - 1, "cream4"); c.px(u + size - 1, v, "cream4")
                elif size == 2:
                    c.px(u, v, "coffee3")
    c.ellipse(cx, cy, 5, 5, "gold0"); c.ellipse(cx, cy, 4, 4, "gold2")
    for x in (238, 362):
        for y in (84, 148):
            _screw(c, x, y)
    # copper hopper with a sliding lid
    def hopper(l):
        _spun(l, 64, 5, [16 + 42 * math.sin(min(1, k / 13) * math.pi / 2) for k in range(14)] + [58] * 2, COPPER9)
        _spun(l, 64, 24, [58 - 14 * (k / 9) ** 1.6 for k in range(10)], COPPER9, .08)
        for y, d in ((20, 0), (21, .12), (22, .2), (23, .4)):
            _spun(l, 64, y, [61], BRASS9, d)
    _on(c, 236, 33, 129, 36, hopper)
    c.rect(326, 42, 1, 14, "amber0"); c.rect(327, 42, 1, 14, "amber4"); c.line(264, 47, 272, 42, "ffffff")
    _on(c, 290, 29, 21, 14, lambda l: _spun(l, 10, 2, [4, 4, 4, 4, 4, 7, 8, 8], BRASS9))
    return {"scene": (1, [c])}


def grind_crank():
    """Turning about (75, 48), seen slightly from above."""
    frames = []
    for f in range(8):
        a = TAU * f / 8
        c = Canvas(150, 60)
        ex, ey = 75 + 60 * math.cos(a), 46 + 9 * math.sin(a)
        k, y = round(ex), round(ey)
        _on(c, 0, 0, 150, 60, lambda l: _tube(l, [(75, 46), (75 + 22 * math.cos(a), 43 + 3 * math.sin(a)), (ex, ey)], 2.4, STEEL9[2:]))
        def hub():
            _on(c, 0, 0, 150, 60, lambda l: (_spun(l, 75, 41, [4, 5.4, 6, 6, 6, 6, 6, 5], BRASS9), l.ellipse(75, 41, 3, 1.6, "gold3")))
        def knob():
            _on(c, 0, 0, 150, 60, lambda l: (l.rect(k - 2, y - 7, 5, 6, "gold2"), l.rect(k - 2, y - 7, 2, 6, "gold3"), _spun(l, k, y - 24, _blend([3, 6.4, 7.4, 6.6, 4.6, 4, 4.6], 18), ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "ae6c41", "c4804a", "d39657", "f6d596"))))
        for part in ((knob, hub) if math.sin(a) < 0 else (hub, knob)):
            part()
        frames.append(c)
    return {"turn": (12, frames)}


def grind_pointer():
    c = Canvas(65, 65)
    def hand(l):
        _poly(l, [(32.5, 9), (36.6, 32), (35, 46), (30, 46), (28.4, 32)], lambda x, y: "red3" if x < 32.5 else "red1"); l.rect(32, 9, 1, 24, "red2")
        l.ellipse(32, 32, 6, 6, _round(BRASS9[2:]))
    _on(c, 0, 0, 65, 65, hand)
    c.ellipse(32, 32, 2.6, 2.6, "gold0"); c.rect(31, 31, 2, 2, "gold3")
    return {"pointer": (1, [c])}


# --- pulling the lever ----------------------------------------------------------------------

LEVER = {"pivot": (226, 58), "gauge": (374, 66, 30), "glass": (209, 178, 34, 62), "spout": (226, 156)}


def lever_scene():
    c = Scene()
    glow = lambda x, y: max(0, 1 - math.hypot((x - 40) * .8, y + 10) / 260)
    _tiles(c, -80, -45, 560, 236, lambda x, y: .1 + .48 * glow(x, y), w=32, h=19)
    # machine body: enamel above, a steel splash plate behind the glass
    face = lambda x, y: .5 + .12 * max(0, 1 - abs(y - 22) / 26) - .0006 * (x - 150) - .0012 * max(0, y - 40)
    _tint(c, 130, -45, 20, 281, lambda l: l.rect(6, 0, 14, 281, "1a1020"), 110)
    c.rect(150, -45, 410, 281, "ink"); _enamel(c, 154, -45, 406, 172, face)
    c.rect(151, -45, 3, 281, "metal4"); c.rect(153, -45, 1, 281, "metal1")
    for y, col in ((8, "red3"), (9, "red4"), (10, "red3")):
        c.rect(160, y, 400, 1, col)
    c.rect(154, 124, 406, 6, "ink"); c.rect(154, 125, 406, 4, "metal3"); c.rect(154, 125, 406, 1, "metal5"); c.rect(154, 128, 406, 1, "metal1")
    for y in range(130, 236):
        for x in range(154, 560):
            t = .74 - .0005 * (x - 154) - .0011 * (y - 130) - (.2 if y < 134 else .1 if y < 140 else 0) + (.05 if y % 4 == 0 and (x // 9 + y * 7) % 5 else 0)
            c.px(x, y, _pick(STEEL9, t))
    for x in (164, 468):
        for y in (140, 226):
            _screw(c, x, y, STEEL9)
    for x in (164, 312, 468):
        _screw(c, x, 118, STEEL9)
    _gauge(c, *LEVER["gauge"], 12, 2, 1, (8, 10))
    # hot water tap below the gauge
    _on(c, 404, 128, 50, 62, lambda l: _tube(l, [(22, 8), (22, 20), (22, 30), (16, 38), (12, 50)], 4, STEEL9))
    _on(c, 408, 126, 38, 22, lambda l: (_spun(l, 18, 3, [15, 16, 16, 16, 15, 12, 8, 8, 8, 8, 8, 8], ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "ae6c41", "c4804a"))))
    # drip tray
    _worktop(c, 237, lambda x, y: .46 + .16 * max(0, 1 - math.hypot(x - 40, (y - 250) * 2) / 160), 3)
    c.rect(126, 236, 434, 34, "ink")
    for y in range(237, 262):
        for x in range(128, 560):
            t = .78 if y < 240 else .5 - .012 * (y - 246) - .0007 * (x - 128)
            c.px(x, y, _pick(STEEL9, t + (.2 if y == 246 else 0)))
    for x in range(134, 556, 8):
        c.rect(x, 241, 5, 4, "ink"); c.rect(x, 244, 5, 1, "metal2")
    c.rect(128, 261, 432, 1, "metal1"); c.rect(140, 263, 26, 7, "iron1"); c.rect(140, 263, 26, 1, "iron3"); c.rect(420, 263, 26, 7, "iron1"); c.rect(420, 263, 26, 1, "iron3")
    # group: spring cylinder, fork, flange, filter holder
    x0 = 226
    _drop(c, 246, 60, 22, 74, 80)
    _on(c, x0 - 40, -16, 81, 130, lambda l: _spun(l, 40, 2, [12, 17, 20, 21.6, 22] + [22] * 84 + [23, 24, 25, 26], STEEL9))
    for y in (18, 78):
        _on(c, x0 - 40, y, 81, 9, lambda l: [_spun(l, 40, 2 + j, [23.4], BRASS9, d) for j, d in enumerate((0, .05, .12, .24, .4))])
    _on(c, x0 - 40, 84, 81, 34, lambda l: _spun(l, 40, 2, [28, 32, 34, 35, 35.6] + [36] * 14 + [35, 34, 33, 33, 33, 32, 31, 30], STEEL9))
    _on(c, x0 - 40, 100, 81, 7, lambda l: [_spun(l, 40, 2 + j, [36.6], STEEL9, d) for j, d in enumerate((.3, .5, .2))])
    # filter holder: ears, basket, twin spout, long handle to the right
    _on(c, x0 + 20, 112, 110, 34, lambda l: (_tube(l, [(6, 12), (30, 14)], 3.6, STEEL9[2:]), _tube(l, [(34, 14.4), (96, 21)], 6.4, ("22151d", "321d23", "3f2229", "553026", "6b3a2e", "82492f", "96573a", "c4804a")), _tube(l, [(30, 14), (34, 14.4)], 6, BRASS9), l.ellipse(97, 21, 3, 6, "wood1")))
    _on(c, x0 - 40, 112, 81, 28, lambda l: (_spun(l, 40, 2, [33, 34, 34, 34, 33] + [30] * 8 + [29, 27, 24, 20, 14], STEEL9), l.rect(4, 3, 7, 5, "metal3"), l.rect(4, 3, 7, 1, "metal5"), l.rect(70, 3, 7, 5, "metal1")))
    _on(c, x0 - 14, 128, 29, 30, lambda l: (_spun(l, 14, 2, [10, 9, 8, 7, 6, 5.4] + [5] * 16 + [6, 6, 5], STEEL9)))
    c.rect(x0 - 3, 156, 7, 1, "ink")
    # fork that carries the lever
    _on(c, x0 - 18, 44, 37, 30, lambda l: (l.ellipse(18, 14, 12.6, 12.6, _round(STEEL9)), l.ellipse(18, 14, 9, 9, "metal1")))
    _beaker(c, *LEVER["glass"], (12, 24, 36, 48, 60), wall=3, floor=6)
    # folded cloth on the tray
    def cloth(l):
        _poly(l, [(4, 9), (58, 4), (66, 12), (64, 22), (6, 24)], lambda x, y: "cream4" if y < 13 else "cream2" if (x - y) % 23 < 4 else "cream3")
        for k in (16, 22, 46, 52):
            _poly(l, [(k, 8), (k + 3, 8), (k + 5, 24), (k + 2, 24)], "teal2")
        l.rect(6, 16, 59, 1, "cream1")
    _on(c, 330, 218, 72, 28, cloth)
    return {"scene": (1, [c])}


LEVER_ANGLES = (35, 17, -1, -19, -37, -55)


def lever_handle():
    """Swings about (108, 66), pointing left; the angle is measured upwards from the horizontal."""
    frames = []
    for deg in LEVER_ANGLES:
        c, a = Canvas(120, 156), math.radians(deg)
        at = lambda r, s=0: (108 - r * math.cos(a) + s * math.sin(a), 66 - r * math.sin(a) - s * math.cos(a))
        _on(c, 0, 0, 120, 156, lambda l: _tube(l, [at(0), at(64)], 3.2, STEEL9[1:]))
        _on(c, 0, 0, 120, 156, lambda l: (_tube(l, [at(66), at(84), at(97)], 5, ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "ae6c41", "c4804a", "e3ab68")), l.ellipse(*at(95), 6.2, 6.2, _round(("3f2229", "6b3a2e", "82492f", "96573a", "c4804a", "e3ab68"))), _tube(l, [at(62), at(65)], 4.8, BRASS9)))
        _on(c, 0, 0, 120, 156, lambda l: l.ellipse(108, 66, 7.4, 7.4, _round(STEEL9)))
        c.ellipse(108, 66, 3.4, 3.4, "metal1"); c.ellipse(107.6, 65.6, 2.2, 2.2, "gold3")
        frames.append(c)
    return {"pull": (12, frames)}


def tamper():
    """Fist around a turned handle; the base is centred on the bottom edge."""
    c = Canvas(40, 60)
    _on(c, 0, 0, 40, 60, lambda l: (_spun(l, 19.5, 45, [5, 5, 6, 9, 14, 15.4, 16] + [16] * 4 + [15.4], STEEL9), l.rect(4, 50, 32, 1, "metal1")))
    _on(c, 0, 0, 40, 60, lambda l: _spun(l, 19.5, 30, _blend([7, 5, 4.4, 5.4, 6], 15), ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "c4804a", "e3ab68")))
    skin = ("8f4a40", "b96a52", "d98c66", "e8a57c", "f5bd92", "ffdcb8")
    def arm(l):
        _poly(l, [(23, 1), (38, 1), (38, 14), (30, 22), (22, 18)], lambda x, y: _pick(("173a45", "1f5a60", "2f8580", "5eb59a"), .9 - (x - 22) / 22))
        _poly(l, [(22, 11), (31, 18), (27, 24), (17, 18)], "cream3"); l.line(22, 12, 30, 19, "cream4")
    _on(c, 0, 0, 40, 60, arm)
    def fist(l):
        l.ellipse(19, 24, 12, 10, _round(skin))
        _tube(l, [(26, 26), (24, 35)], 2.8, skin[1:])
    _on(c, 0, 0, 40, 60, fist)
    for i, (x, y) in enumerate(((7, 25), (12, 28), (17.4, 29.4))):
        _on(c, 0, 0, 40, 60, lambda l: _tube(l, [(x + 1, y - 5), (x, y), (x + 1.6, y + 5)], 2.9, skin[1:]), "8f4a40")
        c.rect(round(x) - 1, y if isinstance(y, int) else round(y), 2, 1, "ffdcb8")
    return {"hand": (1, [c])}


# --- coffee in hot sand -------------------------------------------------------------------------

SAND = 176
SANDS = ("7a4b35", "9c6643", "b98253", "cf9d68", "e0b782", "efcf9f", "f9e2b8")


def _dune(x):
    """Height of the sand edge in front of the pot."""
    return SAND + 1.6 * math.sin(x * .045 + 1) + 1.1 * math.sin(x * .13)


def _sand_front(c, ox, oy):
    """Sand from its edge down to the copper wall of the tray, in the coordinates of the scene shifted by ox, oy."""
    rnd = random.Random(6)
    for x in range(44, 437):
        top = round(_dune(x))
        for y in range(top, 202):
            k = (y - top) / (202 - top)
            ripple = .12 * math.sin((y - top) * .9 + 1.6 * math.sin(x * .05) + x * .02)
            t = .8 - .2 * k + ripple - .0009 * (x - 44) + (.18 if y == top else 0) + rnd.uniform(-.05, .05)
            c.px(x - ox, y - oy, _pick(SANDS, t))
    for y in range(200, 224):
        inset = (y - 200) // 5
        for x in range(36 + inset, 445 - inset):
            nx = (x - 240) / (205 - inset)
            t = _sheen(nx) - (.1 if 206 < y < 212 else 0)
            if y < 205:
                t = _sheen(nx) + (.22, .1, 0, -.12, -.3)[y - 200]
            if y > 218:
                t -= .1 * (y - 218) / 2
            c.px(x - ox, y - oy, _pick(COPPER9, max(0, t)))
    for y, col in ((199, "ink"), (205, "amber0")):
        c.rect(36 - ox, y - oy, 409, 1, col)
    for x in range(48, 440, 14):
        a = 214 - oy
        c.px(x - ox, a - 2, "amber5"); c.px(x - 1 - ox, a, "amber1"); c.px(x + 1 - ox, a, "amber4"); c.px(x - ox, a + 2, "amber1"); c.px(x + 7 - ox, a, "amber4")
    c.rect(35 - ox, 199 - oy, 1, 6, "ink"); c.rect(445 - ox, 199 - oy, 1, 6, "ink"); c.rect(40 - ox, 224 - oy, 401, 1, "ink")


def stove_scene():
    c = Scene()
    fire = lambda x, y: max(0, 1 - math.hypot((x - 240) * .55, (y - 250) * 1.0) / 190)
    lamp = lambda x, y: math.exp(-(((x - 60) / 230) ** 2 + ((y - 10) / 170) ** 2))
    _plaster(c, -80, -45, 560, 170, lambda x, y: .1 + .3 * lamp(x, y) + .42 * math.exp(-(((x - 240) / 190) ** 2 + ((y - 185) / 95) ** 2)))
    # rail with ladles and a small brass tray
    c.rect(-80, 21, 640, 1, "ink"); c.rect(-80, 18, 640, 3, "gold1"); c.rect(-80, 18, 640, 1, "gold3"); c.rect(-80, 17, 640, 1, "ink")
    for x, n, r in ((38, 44, 8), (64, 36, 7), (408, 40, 8)):
        _on(c, x - 14, 14, 29, 74, lambda l: (_tube(l, [(14, 10), (16, 4), (12, 3)], 1.1, BRASS), _tube(l, [(14, 9), (14, 12 + n)], 1.5, COPPER), l.ellipse(14, 14 + n + r * .4, r, r * .8, _round(COPPER9)), l.ellipse(14, 12 + n, r, 2.6, "amber0")))
    _on(c, 424, 14, 45, 60, lambda l: (_tube(l, [(22, 12), (22, 3)], 1, BRASS), l.ellipse(22, 34, 19, 19, _round(BRASS9)), l.ellipse(22, 34, 15.4, 15.4, lambda nx, ny: _pick(BRASS9, .5 + .24 * nx + .26 * ny)), l.ellipse(22, 34, 14, 14, _round(BRASS9))))
    for i in range(16):
        x, y = _dial(446, 48, 10, i * 22.5); c.px(x, y, "gold0"); x, y = _dial(446, 48, 5, i * 45); c.px(x, y, "gold0")
    # brick stove with the fire in it
    _bricks(c, -80, 171, 560, 315, lambda x, y: .26 + .5 * fire(x, y))
    c.rect(-80, 164, 640, 7, "ink"); c.rect(-80, 165, 640, 6, "stone2"); c.rect(-80, 165, 640, 1, "stone4"); c.rect(-80, 170, 640, 1, "stone0")
    c.rect(56, 224, 368, 44, "ink")
    for y in range(226, 266):
        for x in range(58, 422):
            c.px(x, y, _pick(("2a120f", "4a1a18", "7a2418", "b5341c", "d9431f"), .1 + .7 * max(0, 1 - abs(y - 252) / 26) * max(0, 1 - ((x - 240) / 190) ** 4)))
    rnd = random.Random(9)
    for row, y in enumerate((246, 252, 259)):
        for x in range(68 + row * 4, 414, 13):
            r = rnd.uniform(5, 7.6); hot = rnd.random()
            u, v = x + rnd.uniform(-2, 2), y + rnd.uniform(-1.6, 1.6)
            c.ellipse(u, v, r + 1, r * .72 + 1, "2a120f")
            c.ellipse(u, v, r, r * .72, lambda nx, ny: _pick(("2b1a24", "4a1a18", "a62c1a", "d9431f", "f58a25", "ffd34d", "fff6c2"), .3 + .42 * hot + .34 * ny - .12 * nx * nx))
            if hot < .4:
                c.rect(round(u) - 2, round(v) - 3, 4, 1, "stone2")
    for i in range(17):
        x, h = 76 + i * 20 + rnd.randrange(8), rnd.randrange(5, 14)
        for j in range(h):
            w = 2.4 * (1 - j / h) ** .8
            for u in range(-3, 4):
                if abs(u) <= w:
                    c.px(x + u + math.sin(j * .5 + i) * .9 * j / h, 243 - j, "fff6c2" if abs(u) < w - 1.2 and j < h * .4 else "ffd34d" if abs(u) < w - .5 and j < h * .7 else "f58a25")
    for x in range(78, 420, 27):
        c.rect(x, 225, 4, 42, "ink"); c.rect(x + 1, 225, 2, 42, "iron2"); c.rect(x + 1, 225, 1, 42, "iron3")
    c.rect(56, 264, 368, 5, "ink"); c.rect(56, 265, 368, 3, "iron2"); c.rect(56, 265, 368, 1, "iron4")
    # the tray: far rim, sand rising to it, near wall
    _tint(c, 30, 166, 424, 64, lambda l: l.rect(0, 0, 424, 64, "1a1020"), 90)
    c.rect(47, 156, 387, 1, "ink"); c.rect(47, 157, 387, 9, "amber1")
    for x in range(47, 434):
        c.px(x, 157, _pick(COPPER9, _sheen((x - 240) / 194) + .2)); c.px(x, 158, _pick(COPPER9, _sheen((x - 240) / 194)))
    for y in range(163, 204):
        w = 194 + (y - 163) * .3
        for x in range(round(240 - w), round(240 + w)):
            c.px(x, y, _pick(SANDS, .56 + .1 * math.sin(y * 1.3 + 2 * math.sin(x * .03)) - .0007 * (x - 44) - (.2 if y < 165 else 0) + rnd.uniform(-.05, .05)))
    for side in (-1, 1):
        for k in range(44):
            for d in range(4):
                c.px(240 + side * (194 + k * .27 + d), 157 + k, _pick(COPPER9, .8 - .2 * d if side < 0 else .5 - .12 * d))
            c.px(240 + side * (198 + k * .27), 157 + k, "ink")
    _sand_front(c, 0, 0)
    # tins of sugar and cardamom on the ledge
    _on(c, 8, 132, 34, 40, lambda l: (_spun(l, 16, 6, [11] + [13] * 28, BRASS9), l.rect(3, 14, 27, 12, "red1"), l.rect(3, 14, 27, 1, "red3"), l.ellipse(16, 5.6, 10, 2.6, "gold3")))
    _on(c, 446, 138, 30, 34, lambda l: (_spun(l, 14, 6, [9] + [11] * 22, BRASS9, .1), l.rect(3, 13, 23, 9, "teal1"), l.rect(3, 13, 23, 1, "teal3"), l.ellipse(14, 5.6, 8, 2.2, "gold2")))
    return {"scene": (1, [c])}


POT = {"top": 6, "axis": 62, "rows": _blend([34, 31, 27, 26, 28, 35, 43, 48, 50, 50, 49, 46], 84)}


def pot_big():
    """Copper pot in section with a tinned inside; wall 4 px, brim at the top."""
    c = Canvas(204, 98)
    cx, top, rows = POT["axis"], POT["top"], POT["rows"]
    _on(c, 0, 0, 204, 98, lambda l: (_tube(l, [(cx + 27, 30), (120, 24), (198, 6)], 3.6, ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "ae6c41", "c4804a", "e3ab68")), _tube(l, [(cx + 26, 30), (110, 26), (122, 23.6)], 4.4, COPPER9)))
    for x, y in ((102, 26), (114, 24.6)):
        c.ellipse(x, y, 1.8, 1.8, "gold0"); c.px(x - .4, y - .6, "gold3")
    c.ellipse(195, 6.6, 1.2, 1.2, "ink")
    _on(c, 0, 0, 204, 98, lambda l: (_spun(l, cx, top, rows, COPPER9), l.rect(cx - 37, top - 2, 75, 3, "amber4"), l.rect(cx - 37, top - 2, 75, 1, "amber5"), l.rect(cx + 20, top - 1, 18, 2, "amber2")))
    for j, half in enumerate(rows[:-5]):
        inner = half - 4
        for x in range(math.ceil(cx - inner - 1), math.floor(cx + inner + 1) + 1):
            nx = (x - cx) / inner
            c.px(x, top + j, "ink" if abs(nx) > 1 else _pick(("4d5469", "656f84", "7c879c", "96a2b4", "b0bccb", "c8d3dd"), .5 + .34 * nx - .1 * math.cos(nx * 3) - (.2 if j < 5 else 0)))
    y = top + len(rows) - 5
    c.rect(math.ceil(cx - rows[-5] + 4), y, 2 * math.floor(rows[-5] - 4) + 1, 1, "ink")
    for j in range(22, 60, 1):
        c.px(cx + rows[j] - 8, top + j, "dfe8ee")
    for x in range(cx - 40, cx + 41, 8):
        c.px(x, top + 82, "amber5")
    return {"pot": (1, [c])}


SAND_FRONT = (32, 170)


def sand_front():
    c = Canvas(416, 58)
    _sand_front(c, *SAND_FRONT)
    return {"front": (1, [c])}


# --- cloth filter from above ------------------------------------------------------------------

def _tabletop(c, light, seed=3):
    rnd = random.Random(seed)
    for y0 in range(-45, 315, 40):
        tone, joints = rnd.uniform(-.05, .05), (rnd.randrange(-60, 540),)
        for y in range(y0, min(315, y0 + 40)):
            for x in range(-80, 560):
                c.px(x, y, _pick(DARKWOOD, light(x // 4 * 4, y // 4 * 4) + tone + (.1 if y == y0 else 0) - (.3 if y == y0 + 39 else .06 if y == y0 + 38 else 0) - (.24 if x in joints else 0)))
        for _ in range(26):
            x, y, n, w = rnd.randrange(-80, 540), rnd.randrange(y0 + 3, y0 + 36), rnd.randrange(24, 100), rnd.uniform(0, 6)
            for i in range(min(n, 560 - x)):
                c.px(x + i, min(314, y + round(1.3 * math.sin(i * .05 + w))), _pick(DARKWOOD, light(x + i, y) + tone - .09))
        for x in (joints[0] - 5, joints[0] + 5):
            c.rect(x, y0 + 19, 2, 2, "wood0") if y0 < 290 else None


SERVER = (36, 40, 48, 92)


def filter_scene():
    c = Scene()
    _tabletop(c, lambda x, y: .62 + .16 * max(0, 1 - math.hypot(x - 90, y - 20) / 260) - .1 * max(0, (x - 260) / 300) - .0005 * y)
    # stand: a board under the ring, its post at the far side
    _drop(c, 250, 146, 84, 84, 105)
    def arm(l):
        for y in range(4, 70):
            for x in range(6, 36):
                l.px(x, y, _pick(DARKWOOD, .84 - (x - 6) * .009 - (.1 if (x * 7 + y // 13) % 11 == 0 else 0) + (.12 if x == 6 or y == 4 else 0) - (.2 if x > 33 else 0)))
        l.ellipse(20.5, 20, 11, 11, _round(DARKWOOD[4:])); l.ellipse(20.5, 20, 7, 7, "wood2"); l.ellipse(20.5, 20, 4.6, 4.6, "wood3"); l.ellipse(20.5, 20, 2, 2, "wood1")
    _on(c, 220, 2, 42, 74, arm)
    # ring: wood outside, copper lip, cloth folded over it with stitches
    _on(c, 156, 51, 169, 169, lambda l: (l.ellipse(84, 84, 82, 82, lambda nx, ny: _pick(DARKWOOD[3:], .56 - .3 * nx - .32 * ny)), l.ellipse(84, 84, 77.6, 77.6, lambda nx, ny: _pick(DARKWOOD[3:], .5 - .12 * nx - .14 * ny))))
    rnd = random.Random(5)
    for _ in range(90):
        a, q = rnd.uniform(0, 360), rnd.uniform(77, 81)
        for d in range(rnd.randrange(4, 14)):
            x, y = _dial(240, 135, q, a + d * .7); c.px(x, y, "wood2" if a > 100 else "wood3")
    c.ellipse(240, 135, 76, 76, "ink"); c.ellipse(240, 135, 75, 75, lambda nx, ny: _pick(COPPER9, .55 - .34 * nx - .36 * ny))
    c.ellipse(240, 135, 72.4, 72.4, "amber0")
    c.ellipse(240, 135, 71.6, 71.6, lambda nx, ny: "cream4" if nx + ny < -.5 else "cream3" if nx + ny < .55 else "cream2")
    for i in range(60):
        x, y = _dial(240, 135, 68.6, i * 6); u, v = _dial(240, 135, 68.6, i * 6 + 2.6); c.line(x, y, u, v, "cream0" if i % 2 else "cream1")
    c.ellipse(240, 135, 65, 65, "cream0"); c.ellipse(240, 135, 64, 64, "cream2")
    # folded towel
    _tint(c, 12, 162, 128, 98, lambda l: _poly(l, [(12, 12), (112, 4), (122, 82), (20, 94)], "1a1020"), 105)
    def towel(l):
        def weave(x, y):
            u, v = (x + y * .12), (y - x * -.08)
            stripe = 10 < u % 200 < 15 or 19 < u % 200 < 21 or 96 < u % 200 < 101 or 90 < u % 200 < 92
            base = "teal2" if stripe and x < 60 else "teal1" if stripe else "cream4" if x + y < 90 else "cream3" if x + y < 150 else "cream2"
            return base if (x + y) % 5 or stripe else ("cream3" if x + y < 90 else "cream2" if x + y < 150 else "ecd0a8")
        _poly(l, [(4, 12), (102, 3), (112, 80), (12, 91)], weave)
        _poly(l, [(7, 48), (107, 39), (107, 42), (7, 51)], "cream1"); l.line(7, 47, 107, 38, "cream4")
        for i in range(0, 100, 3):
            l.rect(12 + i, round(91 - i * .11), 1, 3, "cream3")
    _on(c, 12, 158, 120, 98, towel)
    # sand timer lying in its frame
    _tint(c, 372, 176, 100, 56, lambda l: _poly(l, [(8, 14), (90, 4), (96, 44), (14, 54)], "1a1020"), 105)
    def timer(l):
        for y in (8, 42):
            _tube(l, [(8, y), (82, y)], 2.4, TIMBER)
        for x0, x1 in ((14, 45), (45, 76)):
            for x in range(x0, x1 + 1):
                k = (x - x0) / 31 if x0 == 14 else (x1 - x) / 31
                half = 3 + 11 * min(1, (1 - k) * 2.3) ** .6 * (1 if k > .06 else .75)
                for y in range(math.ceil(25 - half), math.floor(25 + half) + 1):
                    full = y > 25 - half * .1 if x0 == 14 else y > 25 + half * .45
                    edge = abs(y - 25) > half - 1.4
                    l.px(x, y, "water4" if edge else ("gold2" if y > 28 else "gold3") if full and k < .9 else "water5" if y < 21 else "b9dfe0")
        for x in (4, 78):
            for y in range(3, 48):
                l.rect(x, y, 8, 1, _pick(DARKWOOD[4:], .95 - y * .012)); l.px(x, y, "wood5")
        l.rect(20, 15, 12, 1, "ffffff"); l.rect(58, 15, 10, 1, "ffffff")
    _on(c, 374, 166, 90, 51, timer)
    # measuring spoon and a few beans
    _tint(c, 372, 34, 86, 60, lambda l: (_tube(l, [(24, 40), (76, 14)], 3, ("1a1020",)), l.ellipse(22, 42, 15, 13, "1a1020")), 100)
    _on(c, 368, 28, 90, 62, lambda l: (_tube(l, [(26, 38), (80, 11)], 2.6, COPPER9[2:]), l.ellipse(20, 40, 15, 13.6, _round(COPPER9)), l.ellipse(20, 40, 11.6, 10.4, "coffee0")))
    for _ in range(150):
        a, q = rnd.uniform(0, TAU), math.sqrt(rnd.random()) * 9.6
        c.px(388 + q * math.cos(a), 68 + q * .9 * math.sin(a), rnd.choice(("coffee2", "coffee3", "coffee2", "coffee1")))
    for x, y, a in ((420, 112, .4), (440, 128, 1.9), (406, 134, 2.6), (350, 246, .7), (170, 250, 2.4)):
        _drop(c, x + 2, y + 3, 6, 4.6, 90)
        l = Canvas(17, 17)
        for v in range(17):
            for u in range(17):
                p, q = (u - 8) * math.cos(a) + (v - 8) * math.sin(a), -(u - 8) * math.sin(a) + (v - 8) * math.cos(a)
                if (p / 6.2) ** 2 + (q / 4.4) ** 2 <= 1:
                    l.px(u, v, "coffee0" if abs(q - math.sin(p * .7) * .8) < .6 else "coffee4" if u + v < 12 else "coffee3" if u + v < 16 else "coffee2")
        c.blit(l.outline(), x - 8, y - 8)
    _beaker(c, *SERVER, (18, 37, 55, 74), wall=3, floor=5)
    return {"scene": (1, [c])}


def kettle_top():
    """Swan-neck kettle from above, its spout tip at the bottom centre like the pitcher."""
    c = Canvas(64, 132)
    _on(c, 0, 0, 64, 132, lambda l: (_tube(l, [(32, 58), (32, 96)], 3.5, COPPER9), _tube(l, [(32, 96), (32, 127)], 2.5, COPPER9), l.rect(28, 95, 9, 2, "gold1"), l.rect(28, 95, 4, 2, "gold3"), l.rect(29, 122, 7, 2, "gold1"), l.rect(29, 122, 3, 2, "gold3")))
    _on(c, 0, 0, 64, 132, lambda l: (_poly(l, [(23, 54), (42, 54), (36, 72), (28.6, 72)], lambda x, y: _pick(COPPER9, .85 - (x - 23) * .035))))
    _on(c, 0, 0, 64, 132, lambda l: (l.ellipse(32, 36, 26, 25.4, lambda nx, ny: _pick(COPPER9, .55 - .34 * nx - .38 * ny)), l.ellipse(32, 36, 19, 18.4, lambda nx, ny: _pick(COPPER9, .5 + .1 * nx + .12 * ny))))
    c.ellipse(32, 36, 17.6, 17, "ink"); c.ellipse(32, 36, 16.8, 16.2, lambda nx, ny: _pick(COPPER9, .6 - .3 * nx - .34 * ny))
    c.ellipse(32, 36, 11, 10.4, lambda nx, ny: _pick(COPPER9, .56 - .2 * nx - .26 * ny))
    _on(c, 0, 0, 64, 132, lambda l: (_tube(l, [(32, 5), (32, 30)], 3.8, ("3f2229", "553026", "6b3a2e", "82492f", "96573a", "c4804a", "e3ab68")), l.rect(28, 3, 9, 4, "gold2"), l.rect(28, 3, 4, 4, "gold3")))
    _on(c, 0, 0, 64, 132, lambda l: l.ellipse(32, 36, 5, 5, _round(("3f2229", "6b3a2e", "96573a", "c4804a", "f6d596"))))
    c.rect(14, 26, 2, 7, "ffffff"); c.rect(17, 21, 2, 3, "ffffff"); c.rect(31, 127, 3, 2, "ink")
    return {"kettle": (1, [c])}


# --- steaming milk ------------------------------------------------------------------------------

STEAM = {"tip": (240, 128), "wand": (226, 42), "gauge": (382, 92, 34)}


def _wand(c, x, y):
    _on(c, x, y, 29, 80, lambda l: _spun(l, 14, 2, [5.4, 5.4, 5.4, 4.4] + [4] * 72, STEEL9))
    _on(c, x, y + 18, 29, 26, lambda l: (_spun(l, 14, 2, [6, 7] + [7.4] * 16 + [7, 6], ("1f1c2b", "332f42", "4c485e", "6d6a80")), [l.rect(7, 5 + k * 4, 15, 1, "iron0") for k in range(4)]))
    _on(c, x, y + 72, 29, 18, lambda l: _spun(l, 14, 2, [5, 5.6, 6, 6, 6, 6, 6, 5.6, 5, 4, 3, 2], STEEL9))
    for d in (-3, 0, 3):
        c.rect(x + 14 + d, y + 83, 1, 2, "ink")


def steam_wand():
    """The wand of the scene once more, to be drawn over the jug."""
    c = Canvas(29, 90)
    _wand(c, 0, 0)
    return {"wand": (1, [c])}


def steam_scene():
    c = Scene()
    glow = lambda x, y: max(0, 1 - math.hypot((x - 70) * .8, y - 40) / 260)
    _tiles(c, -80, -45, 560, 224, lambda x, y: .1 + .5 * glow(x, y), w=32, h=19)
    light = lambda x, y: .42 + .28 * max(0, 1 - math.hypot(x - 110, (y - 250) * 1.6) / 280) + .06
    _worktop(c, 224, light, 12)
    _tint(c, -80, 36, 640, 12, lambda l: l.rect(0, 0, 640, 12, "1a1020"), 105)
    face = lambda x, y: .52 + .14 * max(0, 1 - abs(y - 2) / 12) - .0005 * (x + 80) - .004 * max(0, y - 8)
    _enamel(c, -80, -45, 640, 72, face)
    for y, col in ((14, "red3"), (15, "red4"), (16, "red3")):
        c.rect(-80, y, 640, 1, col)
    c.rect(-80, 26, 640, 11, "ink")
    for x in range(-80, 560):
        for y in range(27, 36):
            c.px(x, y, _pick(STEEL9, (.99, .85, .72, .66, .6, .5, .4, .26, .16)[y - 27] - .08 * math.sin(x * .02)))
    for x in range(-60, 560, 60):
        _screw(c, x, 31, STEEL9)
    # tap wheel, ball joint, wand with a perforated tip
    _on(c, 262, -2, 47, 34, lambda l: (_spun(l, 23, 4, [16, 20, 21, 21, 21, 21, 21, 20, 16], ("22151d", "3f2229", "553026", "6b3a2e", "82492f", "96573a", "c4804a")), [l.rect(5 + k * 5, 4, 1, 9, "wood0") for k in range(8)], _spun(l, 23, 13, [6] * 18, STEEL9)))
    _drop(c, 249, 74, 6, 46, 70)
    _on(c, 222, 22, 37, 26, lambda l: (_spun(l, 18, 2, [12, 13, 13, 13, 12], BRASS9), l.ellipse(18, 14, 9.6, 9.6, _round(STEEL9))))
    _wand(c, *STEAM["wand"])
    # thermometer hanging from the machine on a bracket
    _on(c, 366, 30, 33, 34, lambda l: (_box(l, 12, 2, 9, 28, (BRASS9[2], BRASS9[5], BRASS9[7]))))
    _screw(c, 382, 42)
    _gauge(c, *STEAM["gauge"], 100, 10, 5, (58, 66))
    _on(c, 376, 101, 13, 20, lambda l: (l.rect(5, 2, 3, 12, "water5"), l.rect(5, 7, 3, 7, "red2"), l.ellipse(6, 14.5, 3, 3, "red2"), l.rect(5, 7, 1, 7, "red4")))
    # cups waiting, a cloth and a milk bottle
    def bottle(l):
        _spun(l, 18, 4, [7, 7, 7, 6.4, 6, 6, 6, 6, 7, 9, 12, 14, 15] + [15] * 44 + [14], ("9fb0c8", "c6c4c8", "dfe8ee", "f4f1ea", "fffaea", "ffffff"))
        _spun(l, 18, 2, [8, 8.4, 8, 8], ("blue0", "blue1", "blue2", "9fc0e0")); l.rect(3, 34, 31, 14, "blue2"); l.rect(3, 34, 31, 1, "9fc0e0"); l.rect(27, 34, 7, 14, "blue1")
        l.ellipse(17, 41, 7, 5, "cream4"); l.rect(14, 39, 3, 2, "ink"); l.rect(20, 42, 3, 2, "ink"); l.rect(16, 43, 3, 2, "bloom3")
    _drop(c, 60, 246, 24, 5)
    _on(c, 36, 184, 37, 64, bottle)
    c.rect(43, 200, 2, 22, "ffffff")
    for x, y, pal in ((102, 246, CREAM), (134, 252, TEAL), (102, 230, TEAL)):
        if y > 240:
            _drop(c, x + 2, y, 18, 4)
        def cup(l):
            _tube(l, [(30, 9), (36, 8), (37, 13), (29, 18)], 1.5, pal[1:5]); _turned(l, 17, 22, _blend([13.6, 13.5, 13, 11.4, 8, 6.6], 17), pal); l.ellipse(17, 6, 13.6, 3, "cream4"); l.ellipse(17, 6.4, 11.4, 2, "cream1")
        _on(c, x - 17, y - 22, 42, 25, cup)
    return {"scene": (1, [c])}


MILK = (18, 14, 64, 72)


def milk_big():
    """Steel jug in section: lip on the left, handle on the right."""
    x, y, w, h = MILK
    c = Canvas(104, 94)
    _on(c, 0, 0, 104, 94, lambda l: _tube(l, [(84, 20), (96, 19), (100, 28), (98, 54), (90, 68), (84, 70)], 2.8, STEEL9[1:]))
    def body(l):
        _spun(l, x + w / 2 - .5, y - 4, [w / 2 + 4] * (h + 9) + [w / 2 + 3], STEEL9)
        _poly(l, [(x - 4, y + 12), (x - 14, y - 7), (x - 8, y - 8), (x + 8, y - 4), (x + 8, y + 12)], lambda i, j: _pick(STEEL9, .95 - (i - x + 14) * .012))
        l.rect(x - 4, y - 5, w + 8, 2, "metal4"); l.rect(x - 4, y - 5, w + 8, 1, "metal5")
    _on(c, 0, 0, 104, 94, body)
    c.rect(x - 1, y - 3, w + 2, h + 4, "ink")
    for j in range(-3, h):
        for i in range(w):
            c.px(x + i, y + j, _pick(("2e3140", "3e4357", "4d5469", "5b6379", "656f84"), .42 + .5 * (i / w - .5) + .14 * math.cos(i / w * 9) - (.2 if j < 2 else 0)))
    for i in range(3):
        c.line(x - 10 + i, y - 5, x - 3 + i, y + 7, STEEL9[8 - i * 2])
    c.rect(x + w - 6, y + 6, 2, h - 14, "metal2"); c.rect(x + 2, y + h + 2, w - 26, 1, "metal5")
    return {"jug": (1, [c])}


# --- pulled coffee on the terrace ------------------------------------------------------------------

def _lantern(c, x, y, r, col):
    pal = {"gold": ("c0622b", "ea9a3e", "f7c65c", "fff6c2"), "red": ("8f2a35", "d9573f", "f58a5a", "ffd9a0"), "teal": ("1f5a60", "2f8580", "8fd0a8", "f0f8c8")}[col]
    _tint(c, x - 3 * r, y - 3 * r, 6 * r + 1, 6 * r + 1, lambda l: l.ellipse(3 * r, 3 * r, 3 * r - 1, 3 * r - 1, pal[2]), 26)
    _tint(c, x - 2 * r, y - 2 * r, 4 * r + 1, 4 * r + 1, lambda l: l.ellipse(2 * r, 2 * r, 2 * r - 1, 2 * r - 1, pal[2]), 34)
    s = r + 4
    _on(c, x - s, y - s, 2 * s + 1, 2 * s + 1, lambda l: (l.ellipse(s, s, r, r * .86, lambda nx, ny: pal[3] if nx * nx + (ny - .1) ** 2 < .26 else pal[2] if nx * nx + ny * ny < .62 and nx < .6 else pal[1] if nx < .5 else pal[0]), l.rect(s - 2, s - int(r * .86) - 2, 5, 2, "wood2"), l.rect(s - 2, s + int(r * .86) + 1, 5, 2, "wood2")))
    for k in (-.55, .55):
        for j in range(-int(r * .7), int(r * .7) + 1):
            c.px(x + k * r * math.sqrt(max(0, 1 - (j / (r * .86)) ** 2)), y + j, pal[1])


def pull_scene():
    c = Scene()
    sky = ("26284e", "323262", "3e4078", "54487f", "75548a", "9c6088", "c57280", "e58d74", "f3ae72", "fbcf86")
    for y in range(-45, 176):
        for x in range(-80, 560):
            c.px(x, y, _pick(sky, (y + 45) / 212 + ((x + y) % 2) * .025))
    rnd = random.Random(14)
    for _ in range(46):
        x, y = rnd.randrange(-80, 560), rnd.randrange(-44, 66); c.px(x, y, "fff6c2" if y < 30 else "f0a3bb")
    c.ellipse(121, 58, 10, 10, "fff6c2"); c.ellipse(118, 55, 2, 2, "ffe58a"); c.ellipse(125, 61, 2.6, 2, "ffe58a")
    for x0, y0, w in ((36, 92, 60), (210, 76, 84), (380, 98, 70)):
        for k, col in ((0, "c57280"), (2, "e58d74")):
            c.ellipse(x0, y0 + k, w / 2, 3, col); c.ellipse(x0 + w * .2, y0 - 3 + k, w * .24, 3, col)
    for col, base, amp, p, q in (("6a4a78", 138, 13, .013, 0), ("4a4068", 150, 9, .021, 2), ("2f4256", 160, 7, .034, 4)):
        for x in range(-80, 560):
            c.rect(x, int(base - amp * math.sin(x * p + q) - amp * .4 * math.sin(x * p * 2.7)), 1, 60, col)
    for x in range(-80, 560):
        h = 10 + 5 * math.sin(x * .05) + 4 * abs(math.sin(x * .31)) + 2 * abs(math.sin(x * .83))
        c.rect(x, int(176 - h), 1, int(h) + 2, "1d3340")
    for x, y in ((112, 156), (118, 158), (292, 152), (300, 155), (360, 159)):
        c.rect(x, y, 2, 2, "ffd34d"); c.px(x, y + 2, "f58a25")
    # terrace floor, balustrade, tables
    floor = lambda x, y: .3 + .24 * max(math.exp(-(((x - l) / 80) ** 2 + ((y - 200) / 30) ** 2)) for l in (66, 240, 398))
    for y in range(176, 226):
        for x in range(-80, 560):
            row = next(k for k, e in enumerate((181, 187, 195, 205, 217, 230)) if y < e)
            line = y in (180, 186, 194, 204, 216) or (x + row * 53) % (70 + row * 14) == 0
            c.px(x, y, _pick(("3a2733", "57333a", "744a48", "94634f", "b38361", "cfa376"), floor(x, y) + ((x + y) % 2) * .02 - (.13 if line else 0)))
    for x in range(-80, 560, 11):
        c.rect(x, 158, 5, 20, "ink"); c.rect(x + 1, 158, 3, 20, "iron2"); c.rect(x + 1, 158, 1, 20, "stone2"); c.rect(x, 165, 5, 4, "ink"); c.rect(x + 1, 166, 3, 2, "stone2")
    c.rect(-80, 153, 640, 6, "ink"); c.rect(-80, 154, 640, 4, "stone2"); c.rect(-80, 154, 640, 1, "stone4"); c.rect(-80, 157, 640, 1, "stone1")
    for x, y, col in ((66, 208, "red"), (398, 210, "teal"), (240, 192, "gold")):
        s = 1 if x != 240 else .7
        _drop(c, x + 4, y + 2, 26 * s, 4 * s, 110)
        a, b = round(24 * s), round(26 * s)
        _on(c, x - 40, y - 48, 81, 52, lambda l: (l.rect(39, 48 - b, 3, b, "iron3"), l.rect(39, 48 - b, 1, b, "iron4"), l.rect(40 - a // 3, 47, 2 * (a // 3) + 1, 2, "iron3"), l.ellipse(40, 48 - b, a, 4.6 * s, "wood3"), l.ellipse(40, 47 - b, a, 4 * s, lambda nx, ny: "wood5" if nx < 0 else "wood4")))
        c.rect(x - 1, y - b - 8, 3, 6, "ffd34d"); c.rect(x, y - b - 7, 1, 3, "fff6c2"); c.rect(x - 2, y - b - 3, 5, 2, "gold1")
        _tint(c, x - 16, y - b - 20, 33, 26, lambda l: l.ellipse(16, 13, 15, 12, "ffd34d"), 36)
        for side in (-1, 1):
            q = round(x + side * 34 * s); h = round(17 * s)
            _on(c, q - 12, y - 32, 25, 38, lambda l: (l.rect(5, 32 - h, 2, h, "wood1"), l.rect(17, 32 - h, 2, h, "wood1"), l.rect(4, 32 - h, 16, 3, "wood3"), l.rect(4, 32 - h, 16, 1, "wood5"), l.rect(18 if side > 0 else 4, 32 - 2 * h, 2, h, "wood2"), l.rect(18 if side > 0 else 4, 32 - 2 * h, 1, h, "wood4")))
    # strings of lanterns
    for x0, x1, y0, sag, hang in ((-60, 236, 6, 20, ((-10, "red"), (38, "gold"), (92, "teal"), (150, "gold"), (200, "red"))), (236, 540, 6, 20, ((280, "teal"), (330, "gold"), (388, "red"), (438, "gold"), (492, "teal")))):
        wire = lambda x: y0 + sag * (1 - ((x - (x0 + x1) / 2) / ((x1 - x0) / 2)) ** 2)
        for x in range(x0, x1 + 1):
            c.px(x, wire(x), "ink")
        for x, col in hang:
            r = 9 if col == "gold" else 7
            y = round(wire(x)); c.rect(x, y, 1, 6, "ink"); _lantern(c, x, y + 6 + r, r, col)
    # frame of the open bar
    warm = lambda x, y: .42 + .2 * max(0, 1 - abs(y - 40) / 150)
    c.rect(-80, -45, 640, 53, "ink"); _timber(c, -80, -45, 640, 50, lambda x, y: .3 + .005 * (y + 20), False, 3)
    for i, x in enumerate(range(-80, 560, 20)):  # awning valance
        cols = ("red1", "red2", "red3") if i % 2 else ("cream1", "cream2", "cream3")
        for j in range(9):
            k = 0 if j < 6 else j - 5
            c.rect(x + k, 4 + j, 20 - 2 * k, 1, cols[1 if j < 4 else 0]); c.rect(x + k, 4 + j, 3, 1, cols[2 if j < 4 else 1])
        c.rect(x + 3, 13, 14, 1, "ink"); c.px(x + 2, 12, "ink"); c.px(x + 17, 12, "ink")
    c.rect(-80, 3, 640, 1, "ink")
    for x in (-34, 498):
        c.rect(x - 1, 4, 18, 222, "ink"); _timber(c, x, 4, 16, 222, warm, True, x)
    # counter: glazed tiles with a wooden edge
    c.rect(-80, 222, 640, 94, "ink"); _timber(c, -80, 223, 640, 8, lambda x, y: .74 - .0004 * abs(x - 240), False, 6); c.rect(-80, 223, 640, 1, "wood5")
    lit = lambda x, y: .5 + .22 * max(0, 1 - math.hypot((x - 240) * .6, y - 236) / 160) - .0022 * (y - 232)
    for row, y in enumerate(range(232, 315, 16)):
        for i, x in enumerate(range(-80, 560, 16)):
            odd = (i + row) % 2
            for v in range(16):
                for u in range(16):
                    if y + v < 315:
                        d = -.2 if u == 15 or v == 15 else .1 if u == 0 or v == 0 else 0
                        c.px(x + u, y + v, _pick(TILE if odd else CREAM, lit(x + 8, y + 8) + d + (0 if odd else .08)))
            m = (x + 7, y + 7)
            for a, b in ((-3, 0), (3, 0), (0, -3), (0, 3), (0, 0)):
                c.rect(m[0] + a, m[1] + b, 2, 2, ("cream2" if odd else "teal2") if a or b else "amber3")
    return {"scene": (1, [c])}


def jug_big():
    """Tin pulling jug, lip at the upper left, turned by the game about its centre."""
    c = Canvas(65, 65)
    _on(c, 0, 0, 65, 65, lambda l: _tube(l, [(44, 19), (54, 19), (57, 25), (55, 41), (44, 46)], 2.2, STEEL9[1:]))
    def body(l):
        _spun(l, 28.5, 13, _blend([16, 15.4, 15.4, 16, 17], 41), STEEL9)
        _poly(l, [(13, 22), (4, 9), (10, 10), (45, 11), (45, 15), (18, 22)], lambda x, y: _pick(STEEL9, .98 - max(0, x - 8) * .012))
    _on(c, 0, 0, 65, 65, body)
    c.rect(12, 12, 31, 1, "ink"); c.rect(15, 13, 27, 1, "iron1"); c.line(6, 10, 14, 21, "ffffff")
    for y in (26, 48):
        _tint(c, 0, y, 65, 3, lambda l: (l.rect(13, 0, 32, 1, "metal0"), l.rect(13, 1, 32, 1, "ffffff")), 110)
    return {"jug": (1, [c])}


# --- the painter's recipe pages ----------------------------------------------------------------

PAPER = ("c79a68", "dcb98a", "ecd0a8", "f3dfb8", "f9ebcd", "fff6e2")


def _smudge(c, x, y, n, a, col, alpha, seed):
    """Pencil rubbed with a finger."""
    rnd = random.Random(seed)
    l = Canvas(c.w, c.h)
    for _ in range(n):
        u, v, k = x + rnd.gauss(0, 5), y + rnd.gauss(0, 2.4), rnd.randrange(3, 9)
        l.line(u, v, u + k * math.cos(a), v + k * math.sin(a), col)
    l.a[l.a[:, :, 3] > 0, 3] = alpha
    c.blit(l)


def _splash(c, x, y, r, cols, seed):
    """Dried drop of water colour: pale inside, a dark tide line, a few splashes."""
    rnd = random.Random(seed)
    w = [rnd.uniform(.72, 1.2) for _ in range(9)]
    for v in range(-int(r * 1.3), int(r * 1.3) + 1):
        for u in range(-int(r * 1.3), int(r * 1.3) + 1):
            a = (math.atan2(v, u) / TAU % 1) * 9
            k = w[int(a) % 9] * (1 - a % 1) + w[(int(a) + 1) % 9] * (a % 1)
            q = math.hypot(u, v) / (r * k)
            if q <= 1:
                c.px(x + u, y + v, cols[0] if q > .86 else cols[1] if u + v > r * .3 else cols[2])
    for _ in range(4):
        a, q = rnd.uniform(0, TAU), rnd.uniform(1.4, 2)
        c.rect(round(x + r * q * math.cos(a)), round(y + r * q * math.sin(a)), 2, 2, cols[1])


BOOK = (18, 25, 116, 150)


def sketchbook():
    c = Canvas(150, 200)
    _tint(c, 0, 0, 150, 200, lambda l: l.rect(10, 16, 138, 182, "1a1020"), 105)
    def cover(l):
        l.rect(6, 9, 136, 183, "teal1"); l.rect(6, 9, 136, 1, "teal3"); l.rect(6, 9, 1, 183, "teal3"); l.rect(6, 190, 136, 2, "teal0"); l.rect(140, 9, 2, 183, "teal0")
    _on(c, 0, 0, 150, 200, cover)
    for k, col in ((2, PAPER[1]), (1, PAPER[2]), (0, PAPER[4])):
        c.rect(11 + k, 12 + k, 127, 173, "cream0"); c.rect(11 + k, 12 + k, 126, 172, col)
    c.rect(11, 12, 126, 1, PAPER[5]); c.rect(11, 12, 1, 172, PAPER[5])
    rnd = random.Random(7)
    for _ in range(130):
        x, y = rnd.randrange(13, 134), rnd.randrange(24, 182); c.rect(x, y, rnd.randrange(1, 4), 1, PAPER[3] if rnd.random() < .7 else PAPER[5])
    # wire binding along the top
    for x in range(17, 134, 9):
        c.rect(x, 16, 4, 4, "ink"); c.rect(x, 17, 3, 3, "3f2229")
        for y in range(5, 18):
            c.rect(x, y, 3, 1, "ink"); c.px(x + 1, y, "metal5" if y < 9 else "metal3" if y < 14 else "metal2")
        c.rect(x, 4, 3, 1, "ink")
    # traces of work, all in the margin
    l = Canvas(150, 200)
    _splash(l, 14, 184, 9, ("5b8f8a", "9cc4b4", "b9d8c6"), 4); _splash(l, 27, 182, 3, ("5b8f8a", "9cc4b4", "b9d8c6"), 2); _splash(l, 137, 40, 5, ("b5603f", "e0a077", "eebb94"), 9)
    for x, n, seed in ((62, 26, 3), (98, 20, 8)):
        _smudge(l, x, 182, n, -.25, "6d6a80", 120, seed)
    l.a[:12], l.a[185:], l.a[:, :11], l.a[:, 137:] = 0, 0, 0, 0
    c.blit(l)
    for i, col in enumerate(("c2443f", "efb845", "6ba046", "3d5a94")):
        c.rect(108 + i * 6, 22, 5, 3, col); c.px(108 + i * 6, 22, "fff6e2")
    _poly(c, [(125, 185), (138, 172), (138, 185)], "teal1"); _poly(c, [(125, 185), (137.4, 172), (126, 174)], PAPER[2]); c.line(125, 184, 137, 172, "cream0"); c.line(125, 184, 126, 174, PAPER[1])
    # pencil in the gutter
    _on(c, 0, 0, 150, 200, lambda l: (_tube(l, [(144, 60), (144, 128)], 2, ("gold1", "gold2", "gold3")), _tube(l, [(144, 57), (144, 60)], 2, ("red1", "red2", "red4")), l.rect(142, 62, 5, 3, "metal3"), _poly(l, [(141.6, 129), (146.6, 129), (144.6, 137), (143.6, 137)], "cream2"), l.rect(143, 135, 2, 2, "ink")))
    return {"page": (1, [c])}


CARD = (10, 16, 80, 104)


def recipe_card():
    frames = []
    for f in range(3):
        c, rnd = Canvas(100, 130), random.Random(20 + f)
        b = Canvas(100, 130)
        for y in range(3, 126):
            left = 3 if f < 2 else 3 + round(1.4 + 1.6 * math.sin(y * .5) * math.sin(y * .23) + rnd.random())
            right = 96 if f < 2 else 95 - round(1 + math.sin(y * .31) + rnd.random()) - max(0, 22 - (y - 3)) // (2 if y < 14 else 3)
            for x in range(left, right):
                if f == 2 and y > 121 + 2.4 * math.sin(x * .33) + rnd.random() * 1.4:
                    continue
                if f < 2 and (x in (3, 95)) and (y in (3, 125)):
                    continue
                t = (.78, .8, .74)[f] - (.0006, .0002, .0004)[f] * (x + y) - (.1 if f == 2 else 0) - (.12 if min(x - 3, 95 - x, y - 3, 125 - y) < 3 and f else 0)
                b.px(x, y, _pick(PAPER, t + ((x + y) % 2) * .015))
        m = b.a[:, :, 3] > 0
        for y in range(1, 129):
            for x in range(1, 99):
                if m[y, x] and not (m[y, x + 1] and m[y + 1, x]):
                    b.px(x, y, PAPER[1])
                elif m[y, x] and not (m[y, x - 1] and m[y - 1, x]):
                    b.px(x, y, PAPER[5])
        for _ in range(60):
            x, y = rnd.randrange(8, 88), rnd.randrange(8, 120); b.rect(x, y, rnd.randrange(1, 4), 1, PAPER[3 - (f == 2)])
        l = Canvas(100, 130)
        if f == 0:
            l.rect(7, 7, 85, 1, "c2443f"); l.rect(7, 121, 85, 1, "c2443f"); l.rect(7, 7, 1, 115, "c2443f"); l.rect(91, 7, 1, 115, "c2443f")
            for x, y in ((7, 7), (89, 7), (7, 119), (89, 119)):
                l.rect(x, y, 3, 3, "c2443f"); l.px(x + 1, y + 1, "efb845")
        elif f == 1:
            for y in range(130):
                for x in range(100):
                    q, a = math.hypot(x - 78, y - 106), math.atan2(y - 106, x - 78)
                    if 14.4 + .7 * math.sin(a * 3) < q < 16.8 + .8 * math.sin(a * 2 + 1) and not .4 < a < .8:
                        l.px(x, y, "b9814e")
                    elif q < 14.5:
                        l.px(x, y, "e2c08f") if (x + y) % 2 else None
                    if math.hypot(x - 12, (y - 10) * 1.2) < 11 + 2 * math.sin(a * 9):
                        l.px(x, y, "e8c896" if math.hypot(x - 12, (y - 10) * 1.2) < 9.4 + 2 * math.sin(a * 9) else "d9b07a")
            for x, y in ((56, 121), (60, 117), (24, 8), (89, 78), (92, 84)):
                l.rect(x, y, 2, 2, "b9814e")
        else:
            for x in range(100):
                l.px(x, 64 + round(math.sin(x * .1)), "d3ac7c"); l.px(x, 65 + round(math.sin(x * .1)), PAPER[5])
            for y in range(130):
                l.px(48 + (y // 40), y, "d3ac7c"); l.px(49 + (y // 40), y, PAPER[5])
            _poly(l, [(2, 104), (15, 126), (2, 126)], "dcb482")
        l.a[~m] = 0
        b.blit(l)
        _tint(c, 0, 0, 100, 130, lambda t: t.a.__setitem__(slice(None), 0) or t.a[3:, 2:].__setitem__(m[:-3, :-2], (26, 16, 32, 255)), 95)
        c.blit(b.outline("6b3a2e"))
        _tint(c, 45, 3, 12, 12, lambda t: t.ellipse(6, 7, 4, 3, "1a1020"), 90)
        _on(c, 43, 0, 13, 12, lambda t: (t.ellipse(6, 5, 4, 4, _round(("red0", "red1", "red2", "red3", "red4"))), t.rect(4, 3, 2, 1, "ffffff")))
        frames.append(c)
    return {"card": (1, frames)}


def paper_find():
    """A torn corner of paper in the grass that catches the light now and then."""
    frames = []
    for f in range(12):
        c = Canvas(16, 16)
        _drop(c, 8, 13, 6, 1.6, 90)
        _on(c, 0, 0, 16, 16, lambda l: (_poly(l, [(2.5, 6), (10, 2), (14, 12), (5, 14)], lambda x, y: "cream4" if x + y < 15 else "cream2"), l.line(5, 7, 9, 5, "a5714e"), l.line(6, 9, 10, 7, "a5714e")))
        for x, h, d in ((2, 5, -1), (4, 4, 0), (7, 3, 1), (9, 5, 0), (11, 3, -1), (13, 6, 1)):
            c.line(x, 14, x + d, 14 - h, "leaf2"); c.px(x + d, 14 - h, "leaf4"); c.px(x + 1, 14, "leaf1"); c.px(x + 1, 13, "leaf3")
        k = f - 7
        if 0 <= k < 4:
            r = (1, 3, 2, 1)[k]
            for d in range(-r, r + 1):
                c.px(9 + d, 4, "ffffff" if abs(d) < r else "gold3"); c.px(9, 4 + d, "ffffff" if abs(d) < r else "gold3")
        frames.append(c)
    return {"glint": (6, frames)}


def bench_icons():
    """32 x 32 pictures of what the workshop sells for the bench."""
    pot, cloth, jugs, page = (Canvas(32, 32) for _ in range(4))
    # copper pot in a pan of hot sand
    _on(pot, 0, 0, 32, 32, lambda l: (_tube(l, [(6, 25), (4, 29)], 1.2, IRON[1:]), _tube(l, [(25, 25), (27, 29)], 1.2, IRON[1:]), _lathe(l, 15.5, 23, [13, 12.6, 11.6, 10, 7], IRON)))
    for x in (7, 11, 15, 19, 23):
        pot.rect(x, 24, 2, 2, "fire1"); pot.px(x, 24, "fire2")
    _on(pot, 0, 0, 32, 32, lambda l: (_lathe(l, 15.5, 19, [14, 14, 13.4], COPPER), l.ellipse(15.5, 19, 14, 3, _round(COPPER))))
    pot.ellipse(15.5, 19, 12, 2, lambda nx, ny: "dirt5" if nx < 0 else "dirt4")
    _on(pot, 0, 0, 32, 32, lambda l: _tube(l, [(19, 8), (29, 3)], 1.1, ("wood0", "wood2", "wood3", "wood4")))
    _on(pot, 0, 0, 32, 32, lambda l: (_lathe(l, 14, 5, _blend([5.4, 4, 4.6, 6.4, 7, 7], 14), COPPER), l.rect(8, 5, 13, 1, "amber5")))
    pot.rect(10, 6, 9, 1, "coffee0")
    for x in range(6, 23):
        pot.px(x, 19 + (x % 4 == 0), "dirt4" if x < 16 else "dirt3")
    # cloth filter on its stand
    _on(cloth, 0, 0, 32, 32, lambda l: (_box(l, 3, 2, 3, 26, ("wood1", "wood3", "wood5")), _box(l, 2, 27, 27, 3, ("wood1", "wood3", "wood5"))))
    def sock(l):
        for j in range(13):
            half = 8.4 * (1 - (j / 13) ** 1.7) + .8
            for x in range(math.ceil(17 - half), math.floor(17 + half) + 1):
                l.px(x, 6 + j, _pick(("cream0", "cream1", "cream2", "cream3", "cream4") if j < 5 + (x * 5) % 3 else ("coffee2", "coffee3", "coffee4", "cream1", "cream2"), .72 - .45 * (x - 17) / half))
    _on(cloth, 0, 0, 32, 32, sock)
    _on(cloth, 0, 0, 32, 32, lambda l: (_box(l, 5, 4, 22, 3, ("wood1", "wood3", "wood5")), l.rect(8, 5, 19, 1, "gold2"), l.rect(8, 5, 7, 1, "gold3")))
    _on(cloth, 10, 17, 15, 11, lambda l: _glass(l, 1, 1, 13, 9, 2, 90))
    cloth.rect(13, 23, 9, 3, "coffee1"); cloth.rect(13, 23, 9, 1, "coffee3"); cloth.rect(17, 19, 1, 4, "coffee3")
    # one jug pouring into the other
    def jug(l, tilt, cx, cy):
        for y in range(32):
            for x in range(32):
                u, v = (x - cx) * math.cos(tilt) + (y - cy) * math.sin(tilt), -(x - cx) * math.sin(tilt) + (y - cy) * math.cos(tilt)
                h = math.hypot(u - 6, v)
                if abs(u) <= 5 and abs(v) <= 6:
                    l.px(x, y, "metal1" if abs(v - 3) < .6 else "ink" if v < -5 and abs(u) < 4 else _pick(STEEL, next(t for lim, t in POLISH if u / 5 <= lim)))
                elif u > 4 and 2.4 <= h <= 4.4:
                    l.px(x, y, "metal3" if v < 0 else "metal2")
    for i in range(16):
        k = i / 15
        x = 15 - 5 * math.sqrt(k)
        jugs.rect(round(x) - 1, 9 + i * 13 // 15, 4, 1, "ink")
    for i in range(16):
        x = 15 - 5 * math.sqrt(i / 15)
        jugs.rect(round(x), 9 + i * 13 // 15, 2, 1, "coffee4"); jugs.px(x, 9 + i * 13 // 15, "wood5")
    _on(jugs, 0, 0, 32, 32, lambda l: jug(l, -math.pi / 4, 22, 10)); _on(jugs, 0, 0, 32, 32, lambda l: jug(l, 0, 10, 24))
    jugs.rect(7, 18, 7, 1, "cream3"); jugs.rect(9, 17, 4, 1, "cream4")
    # a torn recipe page with a pencil drawing
    _on(page, 0, 0, 32, 32, lambda l: _poly(l, [(5, 3), (24, 1), (28, 6), (26.6, 15), (28, 28), (20, 27), (15, 30), (9, 27), (4, 29), (5.4, 16)], lambda x, y: "cream4" if x + y < 27 else "cream3" if x + y < 44 else "cream2"), "6b3a2e")
    _poly(page, [(23, 1), (28.6, 7), (23, 7)], "cream1"); page.line(23, 2, 23, 7, "6b3a2e"); page.line(23, 7, 28, 7, "6b3a2e")
    page.ascii(8, 9, ["....b.b.......", "...b.b........", "....b.b.......", "sssssssss.....", "sccccccsss....", "scCccccs.s....", "sccccccsss....", ".sccccs.......", "..ssss........", "..............", "sssssssss.....", "..............", "sssss.r.r.....", "......rrr.....", ".......r......"], {"s": "4a2a22", "b": "8a5a42", "c": "cf8f4f", "C": "f6d596", "r": "c2443f"})
    return {"pot": pot, "filter": cloth, "jugs": jugs, "page": page}


BENCH = {
    "coffee_bench": coffee_bench, "tool_grinder": tool_grinder, "tool_machine": tool_machine, "tool_milk": tool_milk, "tool_pot": tool_pot, "tool_filter": tool_filter,
    "tool_jugs": tool_jugs, "tool_cup": tool_cup, "tool_sink": tool_sink, "jars": _jars,
    "grind_scene": grind_scene, "grind_crank": grind_crank, "grind_pointer": grind_pointer, "lever_scene": lever_scene, "lever_handle": lever_handle, "tamper": tamper,
    "stove_scene": stove_scene, "pot_big": pot_big, "sand_front": sand_front, "filter_scene": filter_scene, "kettle_top": kettle_top, "steam_scene": steam_scene, "steam_wand": steam_wand, "milk_big": milk_big,
    "pull_scene": pull_scene, "jug_big": jug_big,
    "sketchbook": sketchbook, "recipe_card": recipe_card, "paper_find": paper_find,
}


def geometry():
    """Everything the game has to know to paint into the pictures."""
    clock = {"angle_unit": "degrees clockwise from the top", "angle_min": -135, "angle_max": 135}
    box = lambda x, y, w, h: {"x": x, "y": y, "w": w, "h": h}
    ticks = lambda b: {"heights_above_floor": [12, 24, 36, 48, 60], "y": [b[1] + b[3] - t for t in (12, 24, 36, 48, 60)]}
    sheet = lambda x, y, at: {"pivot": [x, y], "scene": list(at), "top_left_in_scene": [at[0] - x, at[1] - y]}
    top, axis, rows = POT["top"], POT["axis"], POT["rows"]
    inner = [math.floor(half - 4) for half in rows[:-5]]
    return {
        "coordinates": {"scenes": "middle 480 x 270 of a 640 x 360 sheet, add offset for sheet pixels", "offset": [Scene.X, Scene.Y], "sprites": "pixels of their own sheet, y down", "boxes": "first inner pixel x, y and size w, h"},
        "coffee_bench": {"tools_feet_y": 200, "tool_sheet_bottom_y": 202, "shelf": {"top_y": 84, "x": [128, 460], "jar_sheet_bottom_y": 85}, "cork_inner": box(15, 19, 92, 126)},
        "grind_scene": {"jar_inner": box(*GRIND["jar"]), "jar_ticks": ticks(GRIND["jar"]), "chute_tip": [300, 166], "bean_jars": {"feet_y": 232, "x": [10, 200]},
                        "dial": {"center": list(GRIND["dial"]), "radius": 38, "angle_unit": clock["angle_unit"], "notch_angles": [-120 + 30 * i for i in range(9)], "finest": -120, "coarsest": 120}},
        "grind_crank": sheet(75, 46, GRIND["crank"]) | {"frames": 8, "frame_angle": 45, "knob": "x = 75 + 60 cos a, y = 31 + 9 sin a, a = 45 * frame; frame 0 points right, frame 2 to the viewer"},
        "grind_pointer": sheet(32, 32, GRIND["dial"]) | {"length": 23},
        "lever_scene": {"glass_inner": box(*LEVER["glass"]), "glass_ticks": ticks(LEVER["glass"]), "spout_tip": [226, 157], "filter_holder_brim_y": 114, "filter_holder_x": [193, 259],
                        "manometer": {"center": list(LEVER["gauge"][:2]), "radius": LEVER["gauge"][2], "needle_length": 22, "max": 12, "unit": "bar", "green": [8, 10], "green_angles": [45, 90]} | clock},
        "lever_handle": sheet(108, 66, LEVER["pivot"]) | {"frames": 6, "angles_above_horizontal": list(LEVER_ANGLES), "points": "left", "grip_distance": 84},
        "tamper": {"size": [40, 60], "base_center": [19.5, 57], "base_half_width": 16, "center": [20, 30]},
        "stove_scene": {"sand_y": SAND, "sand_x": [48, 432], "coals": box(58, 226, 364, 38)},
        "sand_front": {"top_left_in_scene": list(SAND_FRONT), "size": [416, 58], "hides_down_to_y": 224},
        "pot_big": {"axis_x": axis, "brim_y": top, "inner_floor_y": top + len(inner) - 1, "outer_bottom_y": top + len(rows), "inner_half_width_from_brim_down": inner,
                    "top_left_in_scene": {"x": 240 - axis, "y_out_of_sand": 78, "y_deepest": 132}},
        "filter_scene": {"center": [240, 135], "inner_radius": 64, "glass_inner": box(*SERVER)},
        "kettle_top": {"size": [64, 132], "spout_tip": [32, 129]},
        "steam_scene": {"wand_tip": list(STEAM["tip"]), "counter_y": 224,
                        "thermometer": {"center": list(STEAM["gauge"][:2]), "radius": STEAM["gauge"][2], "needle_length": 26, "max": 100, "unit": "degrees C", "green": [58, 66], "green_angles": [21.6, 43.2]} | clock},
        "steam_wand": {"top_left_in_scene": list(STEAM["wand"]), "size": [29, 90], "tip": [14, 86], "draw": "above milk_big"},
        "milk_big": {"size": [104, 94], "inner": box(*MILK), "lip": [4, 7]},
        "pull_scene": {"free": box(20, 50, 440, 170), "counter_y": 223},
        "jug_big": {"size": [65, 65], "center": [32, 32], "lip": [4, 9], "brim_y": 12, "body": box(12, 13, 34, 41)},
        "sketchbook": {"inner": box(*BOOK)}, "recipe_card": {"inner": box(*CARD), "frames": ["neat", "coffee stained", "torn"], "pin": [49, 5]},
    }


if __name__ == "__main__":
    import json
    from pathlib import Path
    Path(__file__).with_name("bench_geometry.json").write_text(json.dumps(geometry(), indent=1) + "\n")
