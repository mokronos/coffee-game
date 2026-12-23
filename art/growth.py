"""What grows on the skill trees, and the parts of belts that are not painted by the game."""
import math

from px import Canvas, INK, ramp
from ui import BEANS

TAU = 2 * math.pi
SIZE = 27
MID = 13


def _calyx(c, r, tones):
    """Two small leaves under whatever hangs on the twig."""
    for side in (-1, 1):
        for i in range(5):
            c.px(MID + side * (r - 1 + i * 0.8), MID + r * 0.6 + 1 - i * 0.7, tones[1])
            c.px(MID + side * (r - 1 + i * 0.8), MID + r * 0.6 - i * 0.7, tones[0])


def _ring(c, r, color, alpha, dashes=0, turn=0.0):
    steps = int(r * 9)
    for i in range(steps):
        a = i / steps
        if not dashes or ((a + turn) * dashes) % 1 < 0.5:
            c.px(MID + math.cos(a * TAU) * r, MID + math.sin(a * TAU) * r, color, alpha)


def _bud(dim, open_=None):
    c = Canvas(SIZE, SIZE)
    if dim:
        _calyx(c, 3, ("2b5660", "1f404c"))
        c.ellipse(MID, MID, 3.4, 4.2, lambda x, y: "7fa3a6" if x + y < -0.6 else "4f7781" if x + y < 0.5 else "38596a")
    else:
        _calyx(c, 4, ("leaf4", "leaf2"))
        c.ellipse(MID, MID, 4.2, 5.2, lambda x, y: "leaf5" if x + y < -0.5 else "leaf4" if x + y < 0.4 else "leaf3")
        c.line(MID, MID - 3, MID, MID + 3, "leaf3")
    c.outline("0c1020")
    if open_ is not None:
        _ring(c, 9 + math.sin(open_ * TAU) * 0.8, "d3e27a", 150, 8, open_ / 8)
    return c


def _cherry(t):
    c = Canvas(SIZE, SIZE)
    _calyx(c, 5, ("leaf4", "leaf2"))
    c.ellipse(MID, MID, 6.2, 6.2, lambda x, y: "red4" if x + y < -0.95 else "red3" if x + y < -0.35 else "red2" if x + y < 0.6 else "red1")
    c.rect(MID - 1, MID + 4, 3, 1, "red0")
    glint = 0.5 + 0.5 * math.sin(t * TAU)
    c.rect(MID - 3, MID - 4, 2, 2, "ffffff" if glint > 0.6 else "fbd0d6")
    c.outline("2a0c18")
    return c


def _flower(c, open_, tones, turn=0.0):
    """A coffee blossom: slender white petals around a tuft of threads."""
    long = 9.5 * open_
    for k in range(6):
        a = TAU * k / 6 + turn - TAU / 4
        for i in range(int(long * 2) + 1):
            r = i / 2
            wide = 2.3 * math.sin(math.pi * min(1, (r + 1.5) / (long + 2.5))) ** 0.7
            for w in range(-6, 7):
                s = w / 2
                if abs(s) <= wide:
                    tone = tones[0] if s * math.cos(a) - 0.4 * math.sin(a) < 0.5 else tones[1]
                    c.px(MID + math.cos(a) * r - math.sin(a) * s, MID + math.sin(a) * r + math.cos(a) * s, tone)
        c.px(MID + math.cos(a) * (long - 1), MID + math.sin(a) * (long - 1), tones[2])
    for k in range(5):
        a = TAU * k / 5 + 0.4 - turn
        c.px(MID + math.cos(a) * 3, MID + math.sin(a) * 3, tones[3])
    c.ellipse(MID, MID, 1.6, 1.6, tones[3])


def _blossom(state, t=0.0):
    c = Canvas(SIZE, SIZE)
    if state == "shut":
        _calyx(c, 4, ("2b5660", "1f404c"))
        c.ellipse(MID, MID - 1, 4.6, 7, lambda x, y: "b9c4de" if x + y < -0.5 else "8f9cc0" if x + y < 0.4 else "66719c")
        c.line(MID, MID - 6, MID + 1, MID + 4, "66719c")
        c.outline("0c1020")
    elif state == "open":
        _calyx(c, 5, ("leaf4", "leaf2"))
        _flower(c, 0.62, ("fffaea", "d9e3cf", "a5c95a", "gold2"), 0.2)
        c.outline("0c1020")
        _ring(c, 11.4 + math.sin(t * TAU) * 0.8, "fffaea", 160, 10, t / 10)
    else:
        _flower(c, 1.0, ("ffffff", "e8e0ee", "fbd0d6", "gold2" if t < 0.5 else "gold3"), 0.06 * math.sin(t * TAU))
        c.outline("3a2f4a")
    return c


def _lantern(state, t=0.0):
    c = Canvas(SIZE, SIZE)
    swing = math.sin(t * TAU) * (1.2 if state == "lit" else 0.0)

    def x(y):
        return MID + round(swing * (y - 2) / 20)
    paper = {"off": ("4a4668", "5f5a80", "7a7599", "38355a"), "open": ("a06a4a", "c48a58", "e3ab68", "7a4b45"), "lit": ("f58a25", "ffc64a", "fff6c2", "cc6b2f")}[state]
    frame = ("2b2a45", "4a4668") if state == "off" else ("6b3a2e", "c4804a")
    c.line(MID, 0, x(5), 5, frame[1])
    for y in range(5, 22):
        half = 4 if y in (5, 21) else 5 if y in (6, 20) else 7
        for i in range(-half, half + 1):
            tone = frame[0]
            if 7 <= y <= 19:
                near = math.hypot(i / 6, (y - 14) / 7)
                flick = 0.08 * math.sin(t * TAU * 2) if state == "lit" else 0
                tone = paper[2] if near < 0.38 + flick else paper[1] if near < 0.78 + flick else paper[0]
                if i in (-3, 3):
                    tone = paper[3]
                if abs(i) == 7:
                    tone = frame[0]
                if y in (10, 16):
                    tone = paper[3] if abs(i) < 7 else frame[0]
            elif y in (6, 20):
                tone = frame[1]
            c.px(x(y) + i, y, tone)
    for i in range(3):
        c.px(x(23), 22 + i, "red2" if state != "off" else "5c4a68")
    c.outline("0c1020")
    if state == "open":
        for k in range(10):
            a = TAU * k / 10 + t * TAU / 10
            c.px(MID + math.cos(a) * 12.4, MID + math.sin(a) * 12.4, "ffe58a", 190)
    return c


def growth():
    loop = lambda n, draw: [draw(i / n) for i in range(n)]
    return {
        "bud_shut": (1, [_bud(True)]), "bud_open": (6, loop(6, lambda t: _bud(False, t))), "bud_full": (3, loop(6, _cherry)),
        "blossom_shut": (1, [_blossom("shut")]), "blossom_open": (6, loop(6, lambda t: _blossom("open", t))), "blossom_full": (4, loop(6, lambda t: _blossom("full", t))),
        "lantern_shut": (1, [_lantern("off")]), "lantern_open": (6, loop(6, lambda t: _lantern("open", t))), "lantern_full": (7, loop(12, lambda t: _lantern("lit", t))),
    }


def halo():
    out = []
    for color, reach in (("ffc86b", 30), ("fffaea", 21), ("f7a98a", 14)):
        c = Canvas(64, 64)
        for y in range(64):
            for x in range(64):
                r = math.hypot(x - 31.5, y - 31.5) / reach
                if r < 1:
                    step = math.floor((1 - r) ** 1.6 * 6 + ((x * 2 + y * 3) % 5) / 5) / 6
                    c.px(x, y, color, int(105 * step))
        out.append(c)
    return {"lantern": (1, out[:1]), "blossom": (1, out[1:2]), "bud": (1, out[2:])}


def aim():
    """Marks the chosen node."""
    out = []
    for k in range(6):
        c = Canvas(39, 39)
        r = 14.5 + 1.2 * math.sin(TAU * k / 6)
        for q in range(4):
            a = TAU * (q + 0.5) / 4
            for i in range(-9, 10):
                b = a + i / 9 * 0.36
                for w, tone in ((1, "ink"), (0, "ffe58a"), (-1, "fffaea")):
                    c.px(19 + math.cos(b) * (r + w), 19 + math.sin(b) * (r + w), tone)
            c.px(19 + math.cos(a) * (r + 3), 19 + math.sin(a) * (r + 3), "gold2")
        out.append(c)
    return {"pulse": (8, out)}


def firefly():
    out = []
    for level in (0, 1, 2, 3, 2, 1, 0, 0):
        c = Canvas(9, 9)
        if level:
            for y in range(9):
                for x in range(9):
                    r = math.hypot(x - 4, y - 4)
                    if r < level + 1.2:
                        c.px(x, y, "d3e27a", int(110 * (1 - r / (level + 1.5))))
            c.px(4, 4, "fff6c2" if level > 1 else "d3e27a")
        else:
            c.px(4, 4, "6b7a4a", 150)
        out.append(c)
    return {"glow": (6, out)}


MARKS = [  # earth, water, fire, hearth, hands, wind
    ["....#....", "....#....", "..#.#.#..", "...###...", "....#....", "#########", "..#.#.#..", ".#..#..#.", "....#...."],
    ["....#....", "...#.#...", "..#...#..", ".#.....#.", ".#..#..#.", "..#...#..", "...###...", "#.#...#.#", ".#.###.#."],
    ["....#....", "...##....", "..#.##...", "..#..##..", ".#..#..#.", ".#.###.#.", ".#.#.#.#.", "..#...#..", "...###..."],
    ["....#....", "...#.#...", "..#...#..", ".#.....#.", "#.......#", ".#.###.#.", ".#.#.#.#.", ".#.#.#.#.", ".#######."],
    ["..#.#.#..", "..#.#.#..", "..#.#.#..", "..#.#.#.#", "..#####.#", "..#...##.", "..#...#..", "...#.#...", "...###..."],
    ["..###....", ".#...#...", ".....#...", "#####..#.", "......#.#", "########.", ".........", "#####....", ".....#..."],
]


def rune():
    """The six stones seen from the tree: a dark pebble with a sign that glows."""
    out = []
    for lit in (False, True):
        for rows in MARKS:
            c = Canvas(27, 27)
            c.ellipse(13, 13, 11.4, 10.8, lambda x, y: ("7b778c" if x + y < -0.9 else "565269" if x + y < 0.3 else "39354a") if lit else ("4b4d6c" if x + y < -0.9 else "35385a" if x + y < 0.3 else "272a48"))
            for j, row in enumerate(rows):
                for i, ch in enumerate(row):
                    if ch == "#":
                        c.px(9 + i, 9 + j, ("ffe58a" if j < 5 else "f7c65c") if lit else "8fb4d8")
            out.append(c.outline("0c1020"))
    return {"dark": (1, out[:6]), "lit": (1, out[6:])}


def leaflet():
    """Experience on the way to the next point, leaf by leaf."""
    out = []
    for dark, mid, light in (("1f404c", "2b565d", "3f7372"), ("leaf2", "leaf3", "leaf5")):
        c = Canvas(12, 12)
        for i in range(8):
            half = 3.6 * math.sin(math.pi * ((i + 0.6) / 8.4) ** 0.85)
            for w in range(-8, 9):
                s = w / 2
                if abs(s) <= half:
                    c.px(2 + i - s * 0.7, 9 - i - s * 0.7, mid if s < 0 else dark)
            c.px(2 + i, 9 - i, light)
        out.append(c.outline("0c1020"))
    return {"off": (1, out[:1]), "on": (1, out[1:])}


def emblem():
    """The great tree as an icon."""
    c = Canvas(16, 16)
    for k in range(6):
        a = TAU * k / 6 - TAU / 4
        c.line(7.5, 7.5, 7.5 + math.cos(a) * 5, 7.5 + math.sin(a) * 5, "wood4")
        c.ellipse(7.5 + math.cos(a) * 5.4, 7.5 + math.sin(a) * 5.4, 1.4, 1.4, "red2" if k % 2 else "leaf4")
    c.ellipse(7.5, 7.5, 2.4, 2.4, "gold2")
    c.px(7, 7, "gold3")
    return {"tree": (1, [c.outline()])}


def belt_crate():
    """A crate with beans in it, riding on a belt."""
    out = {}
    for form in ("cherry", "washed", "green"):
        pal = ("red1", "red2", "red4") if form == "cherry" else BEANS[form]
        c = Canvas(13, 13)
        for i, (x, y) in enumerate(((3, 4), (5, 3), (7, 2), (9, 4), (4, 5), (6, 4), (8, 4), (2, 5), (10, 5), (7, 5))):
            c.rect(x, y, 2, 2, pal[1 + (i % 2)]); c.px(x + 1, y + 1, pal[0])
        c.rect(1, 6, 11, 6, "wood3"); c.rect(1, 6, 11, 1, "wood5"); c.rect(1, 9, 11, 1, "wood1"); c.rect(1, 6, 1, 6, "wood4"); c.rect(11, 6, 1, 6, "wood2"); c.rect(3, 7, 1, 5, "wood2"); c.rect(9, 7, 1, 5, "wood2")
        out[form] = (1, [c.outline()])
    return out


def belt_end():
    """The box a belt comes out of, the one with the lever, and the roll in your hands."""
    def box(c, x, y):
        c.rect(x, y, 18, 6, "wood2"); c.rect(x + 1, y + 1, 16, 4, "2b1a24"); c.rect(x + 2, y + 2, 14, 2, "iron2")
        c.rect(x, y + 6, 18, 8, "wood3"); c.rect(x, y + 6, 18, 1, "wood5"); c.rect(x, y + 10, 18, 1, "wood1"); c.rect(x, y + 13, 18, 1, "wood1")
        for i in (x + 1, x + 15):
            c.rect(i, y + 7, 2, 6, "amber2"); c.px(i, y + 7, "amber4")

    out = {}
    for name, lean in (("end", None), ("on", 4), ("off", -4)):
        c = Canvas(30, 28)
        box(c, 2, 13)
        if lean is not None:
            c.rect(22, 18, 5, 9, "stone2"); c.rect(22, 18, 5, 1, "stone4")
            c.line(24, 18, 24 + lean, 7, "metal3"); c.line(25, 18, 25 + lean, 7, "metal1")
            c.ellipse(24.5 + lean if lean < 0 else 25, 5.5, 2.2, 2.2, "leaf4" if lean > 0 else "red2")
        out[name] = (1, [c.outline()])
    c = Canvas(30, 28)
    c.ellipse(15, 18, 9, 7, lambda x, y: "wood4" if y < -0.5 else "wood2")
    c.ellipse(15, 17, 6.5, 5, "amber2"); c.ellipse(15, 17, 4.6, 3.4, "wood3"); c.ellipse(15, 17, 2.4, 1.8, "amber4")
    out["roll"] = (1, [c.outline()])
    return out


GROWTH = {"growth": growth, "halo": halo, "aim": aim, "firefly": firefly, "rune": rune, "leaflet": leaflet, "emblem": emblem, "belt_crate": belt_crate, "belt_end": belt_end}
