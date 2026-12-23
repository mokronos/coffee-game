"""The forge, the store chest and the backpack: how they stand in the valley, and what they look like from close up."""
import math
import random

from bench import STEEL, Scene
from gadgets import COPPER, IRON, TAU, TIMBER, _bricks, _pick, _poly, _timber, _tube
from nature import _shadow
from px import Canvas, ramp
from wild import hand_tools

LEATHER = ("3f2229", "5e2f2a", "7d4430", "9c5c38", "bd7b47", "dba063")
METALS = {"copper": ("amber1", "amber2", "amber3", "amber5"), "iron": ("metal1", "metal2", "metal3", "metal5"), "star": ("sky1", "sky2", "sky3", "sky5")}
CLOTH = {"none": ("6f7f4a", "8a9a58", "a5b26a"), "copper": ("8f4a36", "b5634c", "cf8664"), "iron": ("2f5a63", "3f7a80", "68a39e"), "star": ("3a3f7a", "555ca6", "8f96d6")}


def forge():
    """A stone hearth with a chimney, and the anvil in front of it."""
    out = {}
    for tag, n in (("cold", 1), ("fire", 6)):
        frames = []
        for f in range(n):
            c = Canvas(96, 92)
            _shadow(c, 42, 86, 40, 5)
            b = Canvas(96, 92)
            rnd = random.Random(3)
            for y in range(4, 86):
                half = 9 if y < 38 else 9 + (y - 38) * 1.5 if y < 52 else 32
                for x in range(int(36 - half), int(36 + half) + 1):
                    row = y // 6
                    joint = y % 6 == 5 or (x + row % 2 * 6) % 12 == 0
                    tone = random.Random(row * 53 + (x + row % 2 * 6) // 12).uniform(-0.1, 0.1)
                    b.px(x, y, "stone1" if joint else ramp("stone", 0.62 + tone - (x - 36) / 90))
            b.rect(25, 2, 23, 4, "stone4"); b.rect(25, 2, 23, 1, "stone5")
            c.blit(b.outline())
            for y in range(50, 74):
                half = min(21, 9 + (y - 50) * 2)
                c.rect(int(36 - half), y, int(2 * half), 1, "ink")
            c.rect(12, 74, 48, 4, "stone4"); c.rect(12, 77, 48, 1, "stone2")
            for i in range(11):
                hot = tag == "fire"
                c.rect(17 + i * 4, 71 + (i * 5) % 2, 4, 3, ("fire1" if (i + f) % 3 else "fire2") if hot else "iron1")
            if tag == "fire":
                for i in range(9):
                    h = 6 + 5 * math.sin(TAU * f / n + i * 2.1) + (4 if 2 < i < 6 else 0)
                    c.rect(20 + i * 4, int(71 - h), 3, int(h), "fire0"); c.rect(20 + i * 4, int(71 - h * 0.6), 3, int(h * 0.6), "fire1"); c.rect(21 + i * 4, int(71 - h * 0.3), 1, int(h * 0.3), "fire3")
            a = Canvas(96, 92)
            a.rect(68, 74, 14, 13, "wood2"); a.rect(68, 74, 14, 2, "wood4"); a.rect(68, 79, 14, 1, "iron2"); a.rect(70, 76, 1, 11, "wood3")
            a.rect(70, 68, 10, 6, "iron2"); a.rect(64, 63, 24, 5, "iron3"); a.rect(64, 63, 24, 1, "metal4"); a.rect(60, 64, 4, 2, "iron3"); a.rect(70, 68, 2, 6, "iron3")
            c.blit(a.outline())
            frames.append(c)
        out[tag] = (9, frames)
    return out


def store_chest():
    c = Canvas(40, 36)
    _shadow(c, 20, 32, 17, 3)
    b = Canvas(40, 36)
    _timber(b, 5, 17, 30, 14, lambda x, y: 0.62, False, 2)
    for y in range(8, 17):
        k = math.sqrt(1 - ((16 - y) / 9.5) ** 2) if y < 16 else 1
        b.rect(5, y, 30, 1, _pick(TIMBER, 0.95 - 0.07 * (y - 8)) if k else "ink")
    for x in (8, 29):
        b.rect(x, 8, 3, 23, "gold1"); b.rect(x, 8, 1, 23, "gold2")
    b.rect(5, 16, 30, 1, "ink"); b.rect(18, 14, 5, 6, "gold2"); b.rect(18, 14, 5, 1, "gold3"); b.rect(20, 16, 1, 3, "ink")
    return {"chest": (1, [c.blit(b.outline())])}


def forge_scene():
    c = Scene()
    glow = lambda x, y: max(0, 1 - math.hypot((x - 240) * .75, y - 100) / 230)
    _bricks(c, -80, -45, 560, 210, lambda x, y: .1 + .5 * glow(x, y))
    # hood and hearth
    hood = lambda x, y: ramp("stone", max(0.05, .1 + .55 * glow(x, y) + .04 * ((x // 17 + y // 13) % 2)))
    l = Scene(); _poly(l, [(160, -46), (320, -46), (404, 46), (404, 60), (76, 60), (76, 46)], lambda x, y: "stone0" if (y + 45) % 13 == 0 or (x + ((y + 45) // 13 % 2) * 14) % 28 == 0 else hood(x, y)); c.blit(l.outline(), -Scene.X, -Scene.Y)
    c.rect(76, 54, 329, 6, "iron3"); c.rect(76, 54, 329, 1, "metal3"); c.rect(76, 60, 329, 1, "ink")
    c.rect(88, 61, 304, 64, "1a1020")
    for y in range(61, 125):
        for x in range(88, 392):
            t = glow(x, y) - .45 + .1 * ((x * 7 + y * 3) % 5 == 0)
            if t > 0.12:
                c.px(x, y, _pick(("1a1020", "2a1520", "3d1a22", "54222a"), t * 1.6))
    l = Scene(); l.rect(64, 122, 352, 34, "stone2")
    for y in range(122, 156):
        for x in range(64, 416):
            l.px(x, y, "stone5" if y < 124 else "stone1" if (y - 122) % 16 == 15 or (x + ((y - 122) // 16 % 2) * 20) % 40 == 0 else hood(x, y + 40))
    c.blit(l.outline(), -Scene.X, -Scene.Y)
    rnd = random.Random(2)
    for i in range(90):
        x = 100 + rnd.random() * 280
        r = rnd.uniform(3, 6)
        c.ellipse(x, 122 - rnd.random() * 7, r, r * .7, lambda nx, ny: "iron3" if nx + ny < -.6 else "iron1" if nx + ny < .5 else "iron0")
    # floor
    for y in range(204, 316):
        for x in range(-80, 560):
            joint = (y - 204) % 28 == 27 or (x + 80 + ((y - 204) // 28 % 2) * 40) % 80 == 0
            c.px(x, y, "iron0" if joint else _pick(("iron0", "iron1", "iron2", "stone1", "stone2"), .2 + .5 * glow(x, y - 40)))
    c.rect(-80, 203, 640, 1, "ink")
    # tools on the wall and the trough
    for x, h, pal in ((20, 60, STEEL), (36, 52, STEEL), (446, 66, STEEL), (464, 54, IRON)):
        l = Scene(); _tube(l, [(x, 36), (x, 36 + h)], 1.8, pal); _tube(l, [(x, 36 + h), (x - 6, 46 + h)], 1.6, pal); _tube(l, [(x, 36 + h), (x + 6, 46 + h)], 1.6, pal); c.blit(l.outline(), -Scene.X, -Scene.Y)
    _timber(c, 4, 26, 52, 6, lambda x, y: .5, False, 3); _timber(c, 430, 26, 52, 6, lambda x, y: .5, False, 4)
    l = Scene(); _timber(l, 424, 196, 84, 40, lambda x, y: .5, False, 8); l.rect(424, 206, 84, 3, "iron3"); l.rect(424, 226, 84, 3, "iron3"); l.ellipse(466, 197, 41, 6, "water0"); l.ellipse(466, 197, 37, 4, "water1"); l.rect(446, 196, 22, 1, "water3"); c.blit(l.outline(), -Scene.X, -Scene.Y)
    return {"scene": (1, [c])}


def forge_anvil():
    """In front of the hearth. The bar lies on its face."""
    c = Canvas(340, 84)
    b = Canvas(340, 84)
    _timber(b, 118, 44, 104, 40, lambda x, y: .45, False, 6); b.rect(118, 52, 104, 4, "iron3"); b.rect(118, 52, 104, 1, "metal2")
    _poly(b, [(126, 44), (142, 26), (142, 20), (198, 20), (198, 26), (214, 44)], lambda x, y: "iron3" if x < 156 else "iron2" if x < 186 else "iron1")
    _poly(b, [(6, 4), (334, 4), (334, 18), (300, 22), (44, 22), (6, 9)], lambda x, y: "iron4" if y < 9 else "iron3" if y < 16 else "iron2")
    b.rect(6, 2, 328, 2, "metal4"); b.rect(6, 4, 328, 1, "metal2"); b.rect(290, 2, 7, 2, "ink")
    c.blit(b.outline())
    return {"anvil": (1, [c])}


def forge_flames():
    """One tag for every fire: wood, ironbark and moonwood."""
    out = {}
    for tag, cols, tall in (("wood", ("fire0", "fire1", "fire2", "fire3"), 22), ("ironbark", ("fire0", "fire1", "fire3", "fffaea"), 34), ("moonwood", ("5573b8", "8fb0e4", "d8ecff", "ffffff"), 46)):
        frames = []
        for f in range(8):
            c = Canvas(290, 60)
            for i in range(48):
                x = 4 + i * 5.9
                near = 1 - 0.55 * (2 * i / 47 - 1) ** 2
                h = tall * near * (0.55 + 0.25 * math.sin(TAU * f / 8 + i * 2.3) + 0.2 * math.sin(TAU * 2 * f / 8 + i * 1.1))
                for k, col in enumerate(cols):
                    tip = h * (1 - 0.25 * k)
                    for y in range(int(tip)):
                        w = (4.6 - k) * (1 - (y / tip) ** 1.6)
                        sway = 1.8 * math.sin(TAU * f / 8 + y * 0.22 + i)
                        c.rect(int(round(x + sway - w / 2)), 59 - y, max(1, int(round(w))), 1, col)
            frames.append(c)
        out[tag] = (12, frames)
    return out


def forge_hammer():
    c = Canvas(48, 76)
    b = Canvas(48, 76)
    _tube(b, [(24, 4), (24, 58)], 2.6, TIMBER)
    b.rect(12, 54, 25, 20, "iron3"); b.rect(12, 54, 25, 2, "metal4"); b.rect(12, 56, 3, 18, "iron4"); b.rect(33, 56, 4, 18, "iron2"); b.rect(12, 71, 25, 3, "metal3")
    return {"hammer": (1, [c.blit(b.outline())])}


def gear_icons():
    out = {}
    tools = hand_tools()["tools"][1]
    for t, (metal, (dark, side, face, edge)) in enumerate(METALS.items()):
        lit = lambda nx, ny: edge if nx + ny < -.9 else face if nx + ny < .1 else side if nx + ny < .8 else dark
        for k, name in enumerate(("axe", "pick")):
            out[f"{name}_{metal}"] = Canvas(32, 32).blit(tools[2 * (t + 1) + k], 4, 3)
        c = Canvas(32, 32)
        for x, y, r in ((12, 18, 9), (22, 13, 6.5)):
            b = Canvas(32, 32); b.ellipse(x, y, r, r, lit)
            for i in range(8):
                a = TAU * i / 8
                b.line(x + r * .35 * math.cos(a), y + r * .35 * math.sin(a), x + r * .9 * math.cos(a + .5), y + r * .9 * math.sin(a + .5), dark)
            b.ellipse(x, y, r * .28, r * .28, "ink"); c.blit(b.outline())
        out[f"burrs_{metal}"] = c
        c = Canvas(32, 32)
        for x in range(4, 26):
            for y in range(7, 26):
                c.px(x, y, lit(-.4, (y - 16) / 9))
        c.ellipse(26, 16, 3.6, 9.4, side); c.ellipse(26, 16, 2.4, 7.6, "ink"); c.ellipse(4, 16, 3, 9.4, face); c.rect(10, 7, 1, 19, dark); c.rect(18, 7, 1, 19, dark)
        out[f"drum_{metal}"] = c.outline()
        c = Canvas(32, 32)
        c.rect(8, 10, 16, 18, face); c.rect(8, 10, 3, 18, edge); c.rect(20, 10, 4, 18, side); c.ellipse(15.5, 10, 7.8, 5, lit); c.rect(14, 2, 4, 5, "gold2"); c.rect(8, 15, 16, 1, dark); c.rect(8, 23, 16, 1, dark); c.ellipse(16, 19, 2.6, 2.6, "cream4"); c.px(16, 18, "red2")
        out[f"boiler_{metal}"] = c.outline()
        c = Canvas(32, 32)
        for x in (7, 23):
            _tube(c, [(x, 29), (x, 4)], 1.2, (side, face, edge))
        for y in (8, 17, 26):
            _tube(c, [(7, y), (23, y)], 1, (dark, side, face))
        _tube(c, [(7, 26), (3, 29)], 1, (side, face)); _tube(c, [(23, 26), (28, 29)], 1, (side, face))
        out[f"frame_{metal}"] = c.outline()
    return {name: (1, [c]) for name, c in out.items()}


def pack_scene():
    """The grass at your feet, with the edge of the wood behind."""
    c = Scene()
    for y in range(-45, 150):
        for x in range(-80, 560):
            t = .5 + .3 * (y + 45) / 195 + .06 * math.sin(x * .05 + y * .03) + .05 * math.sin(x * .13)
            c.px(x, y, _pick(("1d3b34", "24483a", "2b5a3c", "346a3e", "437a3f"), t - .25))
    rnd = random.Random(8)
    for i in range(26):
        x, w = -80 + i * 26 + rnd.uniform(-9, 9), rnd.uniform(5, 13)
        c.rect(int(x), -45, int(w), 150 + rnd.randrange(12), "1d3b34"); c.rect(int(x), -45, 2, 150, "24483a")
    for i in range(420):
        x, y, r = rnd.uniform(-80, 560), rnd.gauss(112, 18), rnd.uniform(4, 10)
        c.ellipse(x, y, r, r * .7, lambda nx, ny, d=rnd.random(): "437a3f" if nx + ny < -.7 and d > .4 else "2b5a3c" if nx + ny < .3 else "1d3b34")
    for y in range(140, 316):
        for x in range(-80, 560):
            t = .62 - .1 * abs(x - 240) / 320 + .09 * math.sin(x * .021 + y * .06) + .05 * math.sin(x * .11 - y * .2) - .25 * max(0, (y - 236) / 80)
            c.px(x, y, _pick(("23543f", "3a7a45", "4e8f48", "69a34c", "86b752", "a5c95a"), t + (.06 if (x * 7 + y * 13) % 11 == 0 else 0)))
    for _ in range(900):
        x, y = rnd.randrange(-80, 560), rnd.randrange(142, 312)
        h = 2 + (y - 140) // 22
        c.line(x, y, x + rnd.choice((-1, 0, 1)), y - h, "a5c95a" if rnd.random() < .5 else "3a7a45")
    for _ in range(46):
        x, y = rnd.randrange(-80, 560), rnd.choice((rnd.randrange(150, 200), rnd.randrange(246, 300)))
        col = rnd.choice(("fffaea", "ffe58a", "f0a3bb")); c.rect(x - 1, y, 3, 1, col); c.rect(x, y - 1, 1, 3, col); c.px(x, y, "gold2")
    return {"scene": (1, [c])}


ROOMS = {"none": (84, 54), "copper": (108, 64), "iron": (132, 76), "star": (158, 88)}


def _pack(kind):
    """The pack from the side without its front, folded open: first what is behind the things, then what is in front of them."""
    w, h = ROOMS[kind]
    cloth = CLOTH[kind]
    W, H = 260, 130
    x0, x1, floor = W // 2 - w // 2, W // 2 + w // 2, H - 8
    back, front = Canvas(W, H), Canvas(W, H)
    _shadow(back, W // 2, floor + 5, w / 2 + 34, 4, 90)
    b = Canvas(W, H)
    # the lid hangs open to the left, the shoulder straps lie on the right
    rim = floor - h
    for y in range(rim, floor - 8):
        k = (y - rim) / (floor - 8 - rim)
        reach = 30 * math.sin(min(1, k * 1.6 + .15) * math.pi / 2) * (1 if k < .86 else 1 - (k - .86) * 2.2)
        for x in range(int(x0 - 2 - reach), x0):
            b.px(x, y, cloth[2] if x < x0 - reach + 3 else cloth[0] if (x + y) % 9 == 0 or k > .93 else cloth[1])
    b.rect(x0 - 24, rim + h // 2, 11, 4, LEATHER[3]); b.rect(x0 - 24, rim + h // 2, 11, 1, LEATHER[5]); b.rect(x0 - 28, rim + h // 2 - 1, 5, 6, "gold2"); b.rect(x0 - 26, rim + h // 2 + 1, 2, 2, "ink")
    for out, low in ((32, 0), (20, 6)):
        arc = [(x1 + 1 + out * math.sin(math.pi * i / 12), rim + 6 + low + (h - 10 - low) * (1 - math.cos(math.pi * i / 12)) / 2) for i in range(13)]
        _tube(b, arc, 2.4, LEATHER[1:])
        b.rect(int(arc[8][0]) - 2, int(arc[8][1]) - 2, 5, 5, "gold2"); b.rect(int(arc[8][0]), int(arc[8][1]), 1, 1, "ink")
    back.blit(b.outline())
    b = Canvas(W, H)
    for y in range(floor - h, floor + 1):
        for x in range(x0, x1):
            deep = min(x - x0, x1 - 1 - x, floor - y, 9) / 9
            b.px(x, y, _pick(("2a1b26", "3b2730", "4a3236", "5a3e3c"), .15 + .6 * deep + (.12 if (x // 3 + y // 3) % 2 else 0)))
    back.blit(b)
    if kind != "none":  # the forged frame
        dark, side, face, edge = METALS[kind]
        for x in (x0 + w // 4, x1 - w // 4):
            back.rect(x - 1, floor - h - 7, 3, h + 7, side); back.rect(x - 1, floor - h - 7, 1, h + 7, face)
        for y in (floor - h - 5, floor - h // 2):
            back.rect(x0 + 2, y, w - 4, 2, side); back.rect(x0 + 2, y, w - 4, 1, edge)
    f = Canvas(W, H)
    for x in (x0 - 4, x1):
        f.rect(x, floor - h, 4, h + 4, cloth[2] if x < x1 else cloth[1]); f.rect(x, floor - h, 4, 3, LEATHER[4])
        for y in range(floor - h + 6, floor, 5):
            f.rect(x + 1, y, 2, 2, cloth[0])
    f.rect(x0 - 4, floor, w + 8, 4, LEATHER[3]); f.rect(x0 - 4, floor, w + 8, 1, LEATHER[5])
    for x in range(x0, x1, 6):
        f.rect(x, floor + 2, 3, 1, LEATHER[1])
    front.blit(f.outline())
    return back, front


def pack_back():
    return {kind: (1, [_pack(kind)[0]]) for kind in ROOMS}


def pack_front():
    return {kind: (1, [_pack(kind)[1]]) for kind in ROOMS}


def pack_things():
    """Everything that can be packed, drawn as large as it is for the simulation."""
    out = {}

    def thing(name, draw):
        c = Canvas(40, 24)
        draw(c)
        out[name] = (1, [c.outline()])

    def log(long, thick, bark, ring, pale):
        def draw(c):
            x0, x1, y0, y1 = 20 - long + 1, 20 + long - 1, 12 - thick + 1, 12 + thick - 1
            for y in range(y0, y1):
                for x in range(x0, x1):
                    k = (y - y0) / (y1 - y0 - 1)
                    corner = (x in (x0, x1 - 1)) and (y in (y0, y1 - 1))
                    if not corner:
                        c.px(x, y, ramp(bark, max(.18, .8 - .6 * k - (.18 if (x * 3 + y * 7) % 11 == 0 or (x + y * 5) % 13 < 2 else 0))))
            c.ellipse(x1 - 3, 11.5, 2.6, thick - 1.6, ring); c.ellipse(x1 - 3, 11.5, 1.4, max(1, thick - 3.2), pale)
        return draw
    thing("wood", log(15, 5, "bark", "wood4", "wood5")); thing("ironbark", log(16, 6, "ironbark", "bark3", "bark4")); thing("moonwood", log(17, 5, "moonbark", "sky4", "sky5"))

    def lump(long, thick, pal, spots=(), seed=1):
        def draw(c):
            rnd = random.Random(seed)
            pts = [(19.5 + (long - .6) * rnd.uniform(.86, 1) * math.cos(a), 11.5 + (thick - .6) * rnd.uniform(.86, 1) * math.sin(a)) for a in (TAU * i / 9 for i in range(9))]
            _poly(c, pts, lambda x, y: ramp(pal, max(.12, min(.95, .55 - .26 * (x - 19.5) / long - .34 * (y - 11.5) / thick))))
            for x, y, col in spots:
                c.rect(x, y, 2, 2, col)
        return draw
    thing("stone", lump(8, 6.5, "stone", ((22, 13, "stone2"), (15, 9, "stone5")), 3))
    thing("copper", lump(7, 6, "stone", ((16, 9, "amber4"), (20, 11, "amber3"), (17, 13, "amber2"), (22, 8, "amber5")), 5))
    thing("iron", lump(7, 6, "iron", ((16, 9, "metal4"), (21, 12, "ore3"), (17, 13, "ore2"), (21, 8, "metal5")), 6))
    thing("skystone", lump(7.5, 7.5, "sky", ((16, 8, "sky5"), (21, 11, "sky4"), (17, 14, "sky5"), (22, 7, "sky3")), 7))
    thing("clay", lump(7.5, 6, "dirt", ((17, 9, "dirt5"),), 8)); thing("kaolin", lump(7.5, 6, "cream", ((17, 9, "cream4"),), 9))
    thing("crystal", lambda c: _poly(c, [(19.5, 5), (22.6, 9), (22, 18), (17, 18), (16.4, 9)], lambda x, y: "gem4" if x < 18 else "gem3" if x < 20 else "gem2" if x < 22 else "gem1"))
    thing("flower", lambda c: (c.rect(19, 11, 2, 7, "leaf3"), c.rect(17, 14, 2, 1, "leaf4"), c.ellipse(19.5, 8, 2.8, 2.8, "bloom3"), c.rect(18, 6, 2, 2, "bloom5"), c.rect(19, 8, 2, 1, "gold2")))
    thing("berry", lambda c: (c.ellipse(19.5, 12, 3, 3, "red2"), c.rect(18, 10, 1, 2, "red4"), c.rect(19, 8, 2, 1, "leaf2")))
    thing("glowcap", lambda c: (c.rect(18, 12, 4, 4, "cream3"), c.ellipse(19.5, 10.5, 4.2, 3.4, "teal3"), c.rect(17, 9, 2, 1, "teal4"), c.rect(21, 11, 1, 1, "fff6c2"), c.rect(16, 12, 8, 1, "teal2")))
    return out


def pack_hand():
    """A hand from above: open, then closed."""
    frames = []
    for closed in (False, True):
        c = Canvas(24, 28)
        skin, light, dark = "f0c39a", "ffe0bd", "c98d68"
        c.rect(8, 0, 9, 9, "a5b26a"); c.rect(8, 0, 2, 9, "c0cb84"); c.rect(8, 8, 9, 2, "6f7f4a")
        c.rect(7, 10, 11, 8, skin); c.rect(7, 10, 11, 2, light); c.rect(16, 11, 2, 7, dark)
        for i, length in enumerate((5, 7, 7, 5)):
            tall = 3 if closed else length
            c.rect(7 + 3 * i, 18, 2, tall, light if i < 2 else skin); c.rect(7 + 3 * i, 17 + tall, 2, 1, dark)
        c.rect(4 if not closed else 5, 12, 3, 6 if not closed else 5, skin)
        frames.append(c.outline())
    return {"hand": (1, frames)}


SMITHY = {
    "pack_hand": pack_hand,
    "forge": forge, "store_chest": store_chest, "forge_scene": forge_scene, "forge_anvil": forge_anvil, "forge_flames": forge_flames, "forge_hammer": forge_hammer, "gear_icons": gear_icons,
    "pack_scene": pack_scene, "pack_back": pack_back, "pack_front": pack_front, "pack_things": pack_things,
}
