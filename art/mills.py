"""Close-ups of the river mill and of the roaster. Whatever moves by its own rules is painted by the game: water, fruit, beans, fire and drum.

Scenes are 640 x 360 with the origin of all coordinates at the middle 480 x 270 pixels."""
import math
import random

from bench import BRASS9, COPPER9, RED9, STEEL9, Scene, _dial, _drop, _gauge, _on, _plaster, _round, _screw, _spun, _tiles, _tint
from gadgets import BRASS, DARKWOOD, IRON, _bricks, _pick, _poly, _timber, _tube
from px import Canvas

TAU = 2 * math.pi
ROCK = ("241f33", "2f2b42", "39354a", "474459", "565269", "68657b", "7b778c", "918da0", "a8a5b4", "c6c4c8")
IRON9 = ("1f1c2b", "2a2738", "332f42", "403c52", "4c485e", "5d5971", "6d6a80", "827f94", "9693a6", "c4c2ce")
FOREST = ("12302f", "1a413a", "245543", "33704a", "4b8c4e", "76ab55", "a9ca66", "dbe38a", "f6f2bb")

WHEEL, RIM, SOLE = (164, 130), 58, 37
DRUM = (312, 128)
GATE = 108
RING = (398, 74, 36)


def _beam(c, x, y, w, h, t, vertical, seed=1):
    c.rect(x - 1, y - 1, w + 2, h + 2, "ink")
    _timber(c, x, y, w, h, (lambda a, b: t(a, b)) if callable(t) else (lambda a, b: t), vertical, seed)


def wash_scene():
    c = Scene()
    sun = lambda x, y: max(0, 1 - math.hypot((x - 262) * .75, (y - 40) * .9) / 260)
    _plaster(c, -80, -45, 560, 190, lambda x, y: .12 + .5 * sun(x, y))
    # window to the forest, with the river behind
    c.rect(222, 6, 60, 66, "ink"); c.rect(224, 8, 56, 62, "wood2"); c.rect(227, 11, 50, 56, "ink")
    rnd = random.Random(6)
    for y in range(12, 66):
        for x in range(228, 276):
            hill = 34 + 5 * math.sin(x * .16) + 3 * math.sin(x * .43)
            near = 47 + 4 * math.sin(x * .21 + 2) + 2 * math.sin(x * .7)
            t = .98 if y < hill - 10 else .8 if y < hill else .5 if y < near else .3
            c.px(x, y, _pick(FOREST, t + rnd.uniform(-.05, .05)) if y < 58 else ("93d3d6" if (x + y * 3) % 9 < 3 else "5cb0c4"))
    c.rect(251, 11, 3, 56, "wood3"); c.rect(251, 11, 1, 56, "wood4"); c.rect(227, 36, 50, 3, "wood3"); c.rect(227, 36, 50, 1, "wood4")
    c.rect(218, 70, 68, 5, "ink"); c.rect(219, 71, 66, 3, "wood3"); c.rect(219, 71, 66, 1, "wood5")
    _tint(c, 180, 76, 130, 112, lambda l: _poly(l, [(48, 0), (100, 0), (60, 112), (-20, 112)], "ffe58a"), 22)
    # timber frame of the house
    light = lambda x, y: .2 + .5 * sun(x, y)
    for x in (-62, 352, 470):
        _beam(c, x, -45, 13, 240, light, True, x + 99)
    _beam(c, -80, -45, 640, 12, light, False, 5)
    # posts that carry the axle and the flume
    _drop(c, WHEEL[0] + 8, WHEEL[1] + 12, 66, 64, 80)
    for x, k in ((66, .5), (24, .4), (-34, .34)):
        _beam(c, x, 74, 11, 122, k, True, x + 40)
    _beam(c, WHEEL[0] - 7, WHEEL[1] - 6, 14, 100, .42, True, 8)
    # flume: far wall, bed, near edge
    _beam(c, -80, 28, 232, 38, lambda x, y: .22 + .12 * sun(x, y), False, 21)
    for x in range(-70, 150, 34):
        c.rect(x, 28, 1, 38, "wood0"); _screw(c, x + 5, 33, STEEL9)
    _beam(c, -80, 67, 230, 7, lambda x, y: .5 + .24 * sun(x, y), False, 22)
    c.rect(148, 62, 4, 13, "ink"); c.rect(148, 63, 3, 11, "7c879c"); c.rect(148, 63, 1, 11, "b0bccb")
    for x in (GATE - 11, GATE + 6):
        _beam(c, x, -4, 5, 72, .62, True, x)
    # channel: far wall, the stones it lies on, the ledge at the left
    stone = lambda x, y: .3 + .28 * sun(x, y * .55) + (.05 if y < 240 else 0)
    c.rect(52, 178, 41, 90, "ink"); _tiles(c, -80, 179, 92, 315, stone, ROCK, 24, 14, 3)
    c.rect(-80, 177, 172, 2, "ink"); c.rect(-80, 178, 172, 2, "stone4")
    _beam(c, 93, 188, 346, 40, lambda x, y: .2 + .14 * sun(x, y * .6), False, 31)
    for x in range(120, 438, 46):
        c.rect(x, 188, 2, 40, "wood0"); _screw(c, x + 6, 194, STEEL9)
    _tiles(c, 93, 229, 446, 315, stone, ROCK, 24, 14, 4)
    c.rect(93, 227, 353, 2, "ink"); c.rect(93, 229, 353, 2, "stone4")
    _tiles(c, 446, 180, 560, 315, lambda x, y: stone(x, y) - .14, ROCK, 24, 14, 9)
    c.rect(446, 247, 114, 2, "ink"); c.rect(446, 249, 114, 2, "stone3")
    rnd = random.Random(3)
    for x in range(-80, 560, 2):  # moss on the wet stones
        top = 179 if x < 92 else 230 if x < 446 else 250
        for j in range(int(max(0, 3.4 * math.sin(x * .07) + rnd.uniform(-1, 2.4)))):
            c.rect(x, top + j, 2, 1, "leaf3" if j == 0 else "leaf2" if j < 2 else "leaf1")
    # pulper: frame, housing with the breast plate, hopper with a glass front, chute
    _drop(c, DRUM[0] + 6, DRUM[1] + 8, 46, 38, 90)
    for x, k in ((278, .66), (336, .46)):
        _beam(c, x, 92, 9, 100, k, True, x)
    _beam(c, 268, 186, 90, 6, .6, False, 44)
    _on(c, DRUM[0] - 34, DRUM[1] - 34, 69, 69, lambda l: (l.ellipse(34, 34, 31, 31, lambda nx, ny: _pick(RED9, .5 - .3 * nx - .32 * ny)), l.ellipse(34, 34, 28, 28, "ink")))
    def chute(l):
        _poly(l, [(2, 2), (26, 2), (32, 22), (14, 22)], lambda x, y: _pick(COPPER9, .85 - (x - 2) / 40))
    _on(c, DRUM[0] + 12, DRUM[1] + 16, 36, 26, chute)
    def hopper(l):
        for y in range(2, 48):
            half = 37 if y < 30 else 37 - (y - 30) * 1.5
            for x in range(math.ceil(40 - half), math.floor(40 + half) + 1):
                edge = abs(x - 40) > half - 4 or y < 5
                l.px(x, y, _pick(COPPER9, .74 - .5 * (x - 40) / 40) if edge else "2a1420" if y < 16 else "341a24")
    _on(c, DRUM[0] - 40, 52, 81, 50, hopper)
    # governor: bracket, pillar, brass ring with the good speed in green
    x, y, r = RING
    _beam(c, x - 26, 130, 52, 7, .6, False, 71)
    _beam(c, x - 5, 138, 10, 49, .44, True, 72)
    _on(c, x - 14, 104, 29, 30, lambda l: _spun(l, 14, 2, [4, 3, 3, 3, 4, 5, 4, 3, 3, 3, 3, 3, 4, 5, 7, 9, 10, 10, 6, 6, 10, 12, 12, 12], BRASS9))
    for a in range(0, 3600, 4):
        deg = a / 10
        for q in range(-3, 4):
            u, v = x + (r + q) * math.sin(math.radians(deg)), y - (r + q) * math.cos(math.radians(deg))
            down = abs(180 - deg)  # degrees from hanging straight down
            green = abs(down - 55) < 8.5
            tone = .6 - .3 * math.sin(math.radians(deg)) + .3 * math.cos(math.radians(deg))
            c.px(u, v, "ink" if abs(q) == 3 else (("leaf4" if q > 0 else "leaf3") if green else _pick(BRASS9, tone - .1 * (q < 0))))
    for down in (20, 90, 125):
        for s in (-1, 1):
            c.px(*[round(v) for v in (x + s * r * math.sin(math.radians(down)), y + r * math.cos(math.radians(down)))], "gold0")
    _on(c, x - 8, y - r - 13, 17, 14, lambda l: _spun(l, 8, 2, [1.4, 2.6, 3.4, 3.4, 2.6, 1.6, 2, 4, 5, 5], BRASS9))
    # a lantern and a sieve on the wall
    _on(c, 440, 58, 22, 40, lambda l: (_tube(l, [(11, 2), (11, 10)], 1, BRASS), _spun(l, 11, 10, [3, 6, 8], BRASS9), l.rect(4, 13, 15, 17, "f58a25"), l.rect(6, 15, 11, 13, "ffd34d"), l.rect(9, 18, 5, 9, "fff6c2"), l.rect(4, 13, 1, 17, "gold0"), l.rect(18, 13, 1, 17, "gold0"), _spun(l, 11, 30, [8, 9, 7], BRASS9)))
    return {"scene": (1, [c])}


def wash_wheel():
    """One sixth of a turn, clockwise. Buckets lean as in the rules of the mill."""
    n, step, frames = 16, TAU / 8, []
    count = 16
    for f in range(count):
        a0 = step * f / count
        c = Canvas(2 * RIM + 14, 2 * RIM + 14)
        m = RIM + 7
        l = Canvas(c.w, c.h)
        for y in range(c.h):
            for x in range(c.w):
                d, a = math.hypot(x - m, y - m), math.atan2(y - m, x - m)
                lit = .46 - .2 * math.cos(a) - .24 * math.sin(a)
                if SOLE - 8 <= d <= SOLE - .5:
                    seam = ((a - a0) / (TAU / 16)) % 1 < .05
                    l.px(x, y, _pick(DARKWOOD, lit + (.12 if d > SOLE - 2 else 0) - (.3 if seam else 0)))
                elif d < SOLE - 8 or RIM - 1.5 < d < RIM + 1.5:
                    continue
        for i in range(8):
            a = a0 + i * TAU / 8
            _tube(l, [(m + 8 * math.cos(a), m + 8 * math.sin(a)), (m + 30 * math.cos(a), m + 30 * math.sin(a))], 2.4, ("wood1", "wood2", "wood3", "wood4"))
        for i in range(n):
            a = a0 + i * TAU / n
            _tube(l, [(m + (SOLE - 1) * math.cos(a), m + (SOLE - 1) * math.sin(a)), (m + RIM * math.cos(a - .2), m + RIM * math.sin(a - .2))], 1.5, ("wood2", "wood3", "wood4", "wood5"))
        l.outline()
        l.ellipse(m, m, 10, 10, "ink"); l.ellipse(m, m, 9, 9, _round(IRON9[2:]))
        for i in range(8):
            a = a0 + (i + .5) * TAU / 8
            l.rect(round(m + 6.4 * math.cos(a)) - 1, round(m + 6.4 * math.sin(a)) - 1, 2, 2, "iron4")
        # the boards behind the buckets
        back = Canvas(c.w, c.h)
        for y in range(c.h):
            for x in range(c.w):
                d, a = math.hypot(x - m, y - m), math.atan2(y - m, x - m)
                if SOLE - 1 < d < RIM + 3:
                    seam = ((a - a0) / (TAU / 24)) % 1 < .04
                    back.px(x, y, _pick(DARKWOOD, .3 - .08 * math.cos(a) - .1 * math.sin(a) + (.2 if d > RIM + 1 else 0) - (.12 if seam else 0)))
        c.blit(back.outline()); c.blit(l)
        frames.append(c)
    return {"turn": (12, frames)}


def wash_drum():
    frames = []
    for f in range(6):
        c = Canvas(55, 55)
        c.ellipse(27, 27, 25, 25, _round(COPPER9, .9))
        for ring, count, shift in ((22.5, 20, 0), (17, 16, .5), (11, 10, 0)):
            for i in range(count):
                a = TAU * (i + shift) / count + TAU / 20 * f / 6 * (20 / count)
                x, y = 27 + ring * math.cos(a), 27 + ring * math.sin(a)
                c.rect(round(x) - 1, round(y) - 1, 2, 2, "amber0"); c.px(x - 1, y - 1, "amber5")
        c.ellipse(27, 27, 6, 6, "ink"); c.ellipse(27, 27, 5, 5, _round(IRON9[2:]))
        frames.append(c)
    return {"turn": (12, frames)}


def wash_belt():
    """From the wheel's axle to the drum, moving to the left above and to the right below."""
    frames = []
    (x0, y0), (x1, y1) = (16, 18), (16 + DRUM[0] - WHEEL[0], 16)
    for f in range(6):
        c = Canvas(182, 38)
        l = Canvas(182, 38)
        for x in range(x0, x1 + 1):
            k = (x - x0) / (x1 - x0)
            for side, move in ((-1, 1), (1, -1)):
                y = y0 + (y1 - y0) * k + side * (9 + 4 * k) + 1.4 * math.sin(k * math.pi)
                stitch = (x - move * f * 2) % 12 < 2
                l.rect(x, round(y) - 1, 1, 3, "8a4532" if not stitch else "ecd0a8"); l.px(x, round(y) - 1, "b96a3e" if not stitch else "fbeccb")
        l.outline()
        c.blit(l)
        for x, y, r in ((x0, y0, 9), (x1, y1, 13)):
            w = Canvas(182, 38)
            w.ellipse(x, y, r, r, _round(BRASS9))
            w.ellipse(x, y, r - 3, r - 3, "gold0")
            for i in range(4):
                a = TAU * (i / 4 + f / 24)
                w.line(x, y, x + (r - 3) * math.cos(a), y + (r - 3) * math.sin(a), "gold2")
            w.ellipse(x, y, 2.4, 2.4, "gold3")
            c.blit(w.outline())
        frames.append(c)
    return {"run": (12, frames)}


def wash_gate():
    """The board of the sluice with its rack; its lower edge is the lower edge of the picture."""
    c = Canvas(13, 92)
    def board(l):
        for y in range(1, 91):
            for x in range(3, 10):
                l.px(x, y, _pick(DARKWOOD, .84 - .07 * (x - 3)) if y > 40 else ("iron3" if x in (5, 6) else "iron4" if x == 7 and y % 4 < 2 else "iron2" if x == 7 else "iron0") if 5 <= x <= 7 else "iron1")
        for y in (52, 70, 86):
            l.rect(3, y, 7, 3, "iron2"); l.rect(3, y, 7, 1, "iron4")
        l.rect(2, 1, 9, 5, "red2"); l.rect(2, 1, 9, 1, "red4")
    _on(c, 0, 0, 13, 92, board)
    return {"gate": (1, [c])}


def wash_board():
    """The grating at the end of the channel; the game cuts it off at the channel bed."""
    c = Canvas(13, 60)
    def board(l):
        l.rect(3, 2, 7, 56, "wood2"); l.rect(3, 2, 2, 56, "wood4")
        for y in range(9, 56, 5):
            l.rect(4, y, 5, 2, "wood0")
        l.rect(2, 1, 9, 5, "gold1"); l.rect(2, 1, 9, 1, "gold3")
    _on(c, 0, 0, 13, 60, board)
    return {"board": (1, [c])}


def roast_scene():
    c = Scene()
    fire = lambda x, y: max(0, 1 - math.hypot((x - 240) * .7, y - 236) / 240)
    lamp = lambda x, y: max(0, 1 - math.hypot((x - 60) * .8, y - 10) / 260)
    _bricks(c, -80, -45, 560, 315, lambda x, y: .12 + .34 * lamp(x, y) + .3 * fire(x, y))
    _tint(c, -80, 226, 640, 89, lambda l: l.rect(0, 0, 640, 89, "1a1020"), 90)
    # floor slabs
    c.rect(-80, 250, 640, 1, "ink")
    for x in range(-80, 560):
        for y in range(251, 315):
            c.px(x, y, _pick(("241f33", "332c3c", "453a44", "5c4a4a", "7a5f52"), .2 + .5 * fire(x, y) - (.2 if (x + y * 2) % 70 < 2 or y == 283 else 0)))
    # chimney, hopper
    _on(c, 292, -47, 30, 80, lambda l: _spun(l, 14, 2, [11] * 74, IRON9))
    for y in (-20, 6):
        c.rect(294, y, 25, 3, "iron4"); c.rect(294, y + 3, 25, 1, "ink")
    _on(c, 186, -40, 92, 60, lambda l: (_spun(l, 45, 2, [43] * 4 + [43 - (k / 40) ** .8 * 30 for k in range(41)] + [13] * 10, COPPER9), _spun(l, 45, 6, [44, 44], BRASS9)))
    # casing: red enamel with a brass collar round the open drum
    x, y = 240, 108
    _drop(c, x + 8, y + 40, 116, 100, 110)
    def casing(l):
        for v in range(2, 236):
            half = 98 if v > 98 else math.sqrt(max(0, 98 ** 2 - (98 - v) ** 2)) * .9 + 9.8 if v > 3 else 40
            for u in range(math.ceil(110 - half), math.floor(110 + half) + 1):
                nx = (u - 110) / 98
                t = .62 - .34 * nx - .1 * (v / 236) + (.16 if half - abs(u - 110) < 3 and u < 110 else 0)
                l.px(u, v, _pick(RED9, t + ((u + v) % 2) * .015))
    _on(c, 130, 8, 221, 244, casing)
    c.ellipse(x, y, 92, 92, "ink"); c.ellipse(x, y, 91, 91, lambda nx, ny: _pick(BRASS9, .52 - .32 * nx - .36 * ny)); c.ellipse(x, y, 87, 87, lambda nx, ny: _pick(BRASS9, .34 + .3 * nx + .34 * ny)); c.ellipse(x, y, 84.5, 84.5, "ink")
    for i in range(12):
        _screw(c, *(round(v) for v in _dial(x, y, 89, i * 30 + 15)))
    # fire box
    c.rect(150, 200, 180, 53, "ink"); c.rect(152, 201, 176, 51, "iron1"); c.rect(152, 201, 176, 1, "iron4")
    c.rect(160, 203, 160, 49, "ink")
    for v in range(204, 252):
        for u in range(162, 318):
            c.px(u, v, _pick(("1a0c10", "2a120f", "4a1a18", "7a2418"), .1 + .75 * (v - 204) / 48 * max(0, 1 - ((u - 240) / 84) ** 4)))
    c.ellipse(x, y, 84.5, 84.5, "ink")
    for u, n in ((176, 60), (214, 70), (262, 62)):
        _on(c, u - 6, 236, n + 12, 16, lambda l: (_tube(l, [(5, 9), (n, 7)], 4, ("22151d", "3f2229", "6b3a2e", "96573a")), l.ellipse(n, 7, 3, 4, "wood3"), l.ellipse(n, 7, 1.6, 2.2, "wood2")))
    for u in (140, 330):
        c.rect(u - 1, 249, 12, 8, "ink"); c.rect(u, 250, 10, 6, "iron2"); c.rect(u, 250, 10, 1, "iron4")
    # jar shelf, a sample of every roast is put in by the game
    _tint(c, 2, 92, 122, 9, lambda l: l.rect(0, 0, 122, 9, "1a1020"), 100)
    _beam(c, 2, 84, 120, 7, .72, False, 5)
    for u in (12, 104):
        _on(c, u - 4, 90, 18, 18, lambda l: _poly(l, [(4, 1), (12, 1), (4, 15)], "wood2"))
    # thermometer on a pipe out of the casing
    _on(c, 326, 56, 60, 22, lambda l: _tube(l, [(2, 12), (56, 12)], 3.4, ("amber0", "amber1", "amber2", "amber3", "amber5")))
    _gauge(c, 400, 68, 27, 300, 100, 25, (185, 222))
    # chute and cooling tray
    _on(c, 284, 172, 76, 46, lambda l: _tube(l, [(4, 14), (66, 37)], 2.6, STEEL9[2:]))
    _drop(c, 404, 247, 76, 6, 120)
    for u in (356, 440):
        c.rect(u - 1, 228, 9, 26, "ink"); c.rect(u, 228, 7, 25, "iron2"); c.rect(u, 228, 2, 25, "iron4")
    c.rect(334, 193, 136, 36, "ink"); c.rect(336, 195, 132, 30, "2e3140")
    for u in range(340, 464):
        for v in range(196, 224):
            c.px(u, v, _pick(("2e3140", "3e4357", "4d5469", "656f84"), .3 + .5 * (1 - (u - 340) / 124) - (.3 if u % 5 == 0 and v % 4 < 2 else 0)))
    _on(c, 330, 222, 145, 14, lambda l: _spun(l, 72, 2, [70, 70, 70, 69, 68, 66, 63, 60], STEEL9))
    # crank frame
    _on(c, 78, 118, 60, 134, lambda l: (_tube(l, [(26, 40), (8, 130)], 3, IRON), _tube(l, [(26, 40), (46, 130)], 3, IRON)))
    _on(c, 98, 150, 60, 16, lambda l: _tube(l, [(6, 8), (56, 8)], 2.6, IRON))
    return {"scene": (1, [c])}


def roast_rim():
    """The near rim of the cooling tray, which hides the lowest beans."""
    c = Canvas(145, 14)
    _on(c, 0, 0, 145, 14, lambda l: _spun(l, 72, 2, [70, 70, 70, 69, 68, 66, 63, 60], STEEL9))
    return {"rim": (1, [c])}


def roast_crank():
    """Hand wheel, turning against the clock."""
    frames = []
    for f in range(8):
        c = Canvas(67, 67)
        l = Canvas(67, 67)
        l.ellipse(33, 33, 27, 27, _round(IRON9)); l.ellipse(33, 33, 22, 22, "ink")
        l.a[[y for y in range(67) for x in range(67) if math.hypot(x - 33, y - 33) < 21.5], [x for y in range(67) for x in range(67) if math.hypot(x - 33, y - 33) < 21.5]] = 0
        for i in range(4):
            a = -TAU * (i / 4 + f / 32)
            _tube(l, [(33, 33), (33 + 23 * math.cos(a), 33 + 23 * math.sin(a))], 1.8, IRON)
        l.ellipse(33, 33, 5, 5, _round(BRASS9))
        c.blit(l.outline())
        frames.append(c)
    return {"turn": (12, frames)}


def roast_knob():
    c = Canvas(15, 15)
    c.ellipse(7, 7, 6, 6, _round(("6b3a2e", "82492f", "96573a", "c4804a", "e3ab68", "f6d596")))
    return {"knob": (1, [c.outline()])}


def roast_bellows():
    """Leather bellows from open to pressed flat; the nozzle points right."""
    frames = []
    for f in range(5):
        lift = 30 * (1 - f / 4) + 5
        c = Canvas(108, 62)
        def draw(l):
            hinge, back = (72, 50), 8
            for x in range(back, 73):
                k = (72 - x) / 64
                top = 50 - lift * k ** .8 - 2
                for y in range(round(top), 53):
                    fold = (y - top) / max(1, 52 - top)
                    l.px(x, y, _pick(("3a1c26", "5e2c2c", "8a4532", "b96a3e"), .5 + .4 * math.sin(fold * 14) - .2 * k))
            _tube(l, [(hinge[0], hinge[1]), (back - 2, 50 - lift - 3)], 2.6, ("wood1", "wood2", "wood3", "wood4", "wood5"))
            _tube(l, [(hinge[0], 54), (back - 4, 54)], 2.6, ("wood1", "wood2", "wood3", "wood4"))
            _tube(l, [(70, 52), (104, 47)], 3, BRASS)
        _on(c, 0, 0, 108, 62, draw)
        frames.append(c)
    return {"press": (10, frames)}


def roast_jar():
    """Glass with a cork, filled with one of the three roasts: light, medium, dark."""
    frames = []
    for name, cols in (("light", ("74391d", "a5602e", "b07038", "d39a5c")), ("medium", ("4a2114", "6b3a20", "804826", "a8683c")), ("dark", ("22100f", "38201a", "4e2a1e", "74442e"))):
        c = Canvas(34, 46)
        rnd = random.Random(7)
        def jar(l):
            _spun(l, 16, 2, [7, 8, 8, 8, 7, 7], ("9c6643", "b98253", "cf9d68", "e0b782", "efcf9f"))
            for y in range(8, 43):
                half = 9 if y < 10 else 13.4 if y > 12 else 11.5
                for x in range(math.ceil(16 - half), math.floor(16 + half) + 1):
                    l.px(x, y, "5cb0c4" if abs(x - 16) > half - 1 else "2f4a5c" if y < 18 else cols[0])
            for j, y in enumerate(range(41, 17, -3)):
                for x in range(5 + (j % 2) * 2, 28, 5):
                    u = x + rnd.uniform(-.8, .8)
                    l.ellipse(u, y, 2.6, 1.7, cols[rnd.choice((1, 2, 2))]); l.px(u - 1, y - 1, cols[3])
        _on(c, 0, 0, 34, 46, jar)
        c.rect(6, 15, 2, 14, "ffffff"); c.rect(6, 31, 2, 3, "d6f3ea"); c.rect(8, 15, 1, 6, "93d3d6")
        frames.append(c)
    return {"light": (1, frames[:1]), "medium": (1, frames[1:2]), "dark": (1, frames[2:])}


def roast_ribbon():
    """Hangs round the jar whose roast the variety likes best."""
    c = Canvas(34, 22)
    def draw(l):
        l.rect(3, 3, 27, 4, "red2"); l.rect(3, 3, 27, 1, "red4")
        _poly(l, [(15, 6), (9, 19), (14, 16), (17, 8)], "red2"); _poly(l, [(17, 6), (24, 19), (18, 16), (16, 8)], "red1")
        l.ellipse(16, 5, 4, 3.4, "gold2"); l.px(15, 4, "gold3")
    _on(c, 0, 0, 34, 22, draw)
    return {"ribbon": (1, [c])}


MILLS = {
    "wash_scene": wash_scene, "wash_wheel": wash_wheel, "wash_drum": wash_drum, "wash_belt": wash_belt, "wash_gate": wash_gate, "wash_board": wash_board,
    "roast_scene": roast_scene, "roast_rim": roast_rim, "roast_crank": roast_crank, "roast_knob": roast_knob, "roast_bellows": roast_bellows, "roast_jar": roast_jar, "roast_ribbon": roast_ribbon,
}
