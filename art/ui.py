"""Icons, frames, and the close-up of a coffee branch."""
import math
import random

from px import Canvas, ramp
from sprites import _leaf

TAU = 2 * math.pi


def panel():
    out = []
    for face, hi in (("5b3428", "6b3f30"), ("f3dfb8", "fbeccb")):
        c = Canvas(24, 24)
        c.rect(1, 0, 22, 24, "ink"); c.rect(0, 1, 24, 22, "ink")
        c.rect(1, 1, 22, 22, "wood3"); c.rect(1, 1, 22, 1, "wood5"); c.rect(1, 2, 1, 20, "wood4"); c.rect(1, 22, 22, 1, "wood1"); c.rect(22, 2, 1, 21, "wood2")
        c.rect(4, 4, 16, 16, "wood1"); c.rect(5, 5, 14, 14, face); c.rect(5, 5, 14, 1, _shade(face)); c.rect(5, 18, 14, 1, hi)
        for x, y in ((2, 2), (20, 2), (2, 20), (20, 20)):
            c.rect(x, y, 2, 2, "gold2"); c.px(x, y, "gold3")
        out.append(c)
    return {"frames": (1, out)}


def _shade(h):
    return "".join(f"{int(int(h[i:i + 2], 16) * 0.8):02x}" for i in (0, 2, 4))


def _bean(c, cx, cy, pal, r=4.5):
    c.ellipse(cx, cy, r, r * 0.76, lambda nx, ny: pal[2] if nx + ny < -0.5 else pal[1] if nx + ny < 0.6 else pal[0])
    for i in range(-3, 4):
        c.px(cx + i, cy + round(math.sin(i * 0.8)), pal[0])


BEANS = {"washed": ("c9a06a", "ecd0a8", "fffaea"), "green": ("5a7d3e", "93b05c", "c8dc8c"), "light": ("8a5228", "b9763d", "dca066"), "medium": ("4f2715", "7e4322", "a8672f"), "dark": ("20100e", "42221a", "6b3b28")}
VARIETY = {"valley": "leaf3", "cloud": "blue2", "ember": "fire0"}


def _heart(c, col, hi, x=0, y=0):
    for j, row in enumerate((".##.##.", "#######", "#######", ".#####.", "..###..", "...#...")):
        for i, ch in enumerate(row):
            if ch == "#":
                c.px(x + 4 + i, y + 5 + j, col)
    c.rect(x + 5, y + 6, 2, 1, hi)


def icons():
    out = {}

    def icon(name, draw):
        c = Canvas(16, 16)
        draw(c)
        out[name] = (1, [c.outline()])

    icon("coin", lambda c: (c.ellipse(7.5, 7.5, 5.5, 5.5, lambda nx, ny: "gold3" if nx + ny < -0.6 else "gold2" if nx + ny < 0.5 else "gold1"), c.rect(7, 5, 2, 6, "gold1"), c.rect(6, 5, 1, 6, "gold3")))
    icon("milk", lambda c: (c.rect(4, 6, 8, 8, "cream4"), c.rect(5, 3, 6, 3, "blue2"), c.rect(5, 2, 6, 1, "blue1"), c.rect(10, 6, 2, 8, "metal4"), c.rect(4, 9, 8, 3, "blue2")))
    for v, col in VARIETY.items():
        icon(f"seed_{v}", lambda c: (c.rect(3, 4, 10, 10, "dirt4"), c.rect(3, 4, 10, 2, "dirt2"), c.rect(11, 6, 2, 8, "dirt3"), c.rect(5, 8, 5, 4, col), c.px(7, 7, col)))
        icon(f"cherry_{v}", lambda c: (c.line(8, 2, 5, 8, "leaf1"), c.line(8, 2, 11, 7, "leaf1"), c.ellipse(5, 10, 3, 3, "red2"), c.ellipse(11, 9, 3, 3, "red2"), c.px(4, 9, "red4"), c.px(10, 8, "red4"), c.rect(8, 1, 4, 2, col)))
        for form, pal in BEANS.items():
            icon(f"{form}_{v}", lambda c: (_bean(c, 5, 6, pal), _bean(c, 10, 10, pal), c.rect(11, 2, 3, 3, col)))
    icon("heart", lambda c: _heart(c, "red2", "red4"))
    icon("heart_empty", lambda c: _heart(c, "wood1", "wood2"))
    icon("sun", lambda c: (c.ellipse(7.5, 7.5, 3.6, 3.6, "gold2"), c.rect(6, 5, 2, 2, "gold3"), [c.rect(round(7 + 6 * math.cos(TAU * i / 8)), round(7 + 6 * math.sin(TAU * i / 8)), 2, 2, "gold2") for i in range(8)]))
    icon("moon", lambda c: (c.ellipse(7.5, 7.5, 5.5, 5.5, "gold3"), c.ellipse(10.5, 6, 4.6, 4.6, "slate1")))
    puffs = lambda c, y, main, light: (c.ellipse(5, y + 1, 3.2, 2.8, main), c.ellipse(8.5, y - 1, 3.8, 3.8, main), c.ellipse(11.5, y + 1, 2.8, 2.6, main), c.rect(3, y + 1, 11, 3, main), c.rect(6, y - 4, 4, 1, light), c.rect(3, y - 1, 2, 1, light))
    icon("cloudy", lambda c: puffs(c, 8, "metal4", "ffffff"))
    icon("rainy", lambda c: (puffs(c, 6, "metal3", "metal4"), [c.rect(x, y, 1, 3, "water3") for x, y in ((4, 11), (8, 12), (12, 11))]))
    icon("stormy", lambda c: (puffs(c, 6, "slate2", "slate4"), c.line(9, 10, 6, 12, "gold3"), c.line(6, 12, 9, 12, "gold3"), c.line(9, 12, 6, 15, "gold2")))
    icon("windy", lambda c: (c.rect(1, 5, 9, 1, "metal4"), c.rect(10, 3, 1, 2, "metal4"), c.rect(8, 2, 2, 1, "metal4"), c.rect(3, 8, 11, 1, "ffffff"), c.rect(14, 6, 1, 2, "ffffff"), c.rect(1, 11, 8, 1, "metal4"), c.rect(9, 12, 1, 2, "metal4"), c.rect(7, 14, 2, 1, "metal4")))
    icon("foggy", lambda c: [c.rect(x, y, w, 2, col) for x, y, w, col in ((3, 3, 9, "metal4"), (1, 6, 12, "ffffff"), (4, 9, 10, "metal4"), (2, 12, 9, "metal3"))])
    icon("hot", lambda c: (c.ellipse(7.5, 7.5, 4.6, 4.6, "fire1"), c.ellipse(7, 7, 3, 3, "fire2"), [c.rect(round(7 + 6 * math.cos(TAU * i / 12)), round(7 + 6 * math.sin(TAU * i / 12)), 2, 2, "fire0") for i in range(12)]))
    icon("rainbow", lambda c: [c.ellipse(7.5, 12.5, r, r, col) for r, col in ((7, "red2"), (5.8, "gold2"), (4.6, "leaf4"), (3.4, "water3"))] and (c.rect(5, 11, 5, 3, "slate1"), c.rect(0, 13, 16, 3, "leaf2")))
    icon("fluffy", lambda c: ([c.line(7, 6, 7 + round(5 * math.cos(TAU * i / 10)), 6 + round(5 * math.sin(TAU * i / 10)), "cream3") for i in range(10)], [c.px(7 + 5 * math.cos(TAU * i / 10), 6 + 5 * math.sin(TAU * i / 10), "ffffff") for i in range(10)], c.line(7, 7, 8, 14, "leaf3"), c.rect(6, 5, 2, 2, "dirt3")))
    icon("compass", lambda c: (c.ellipse(7.5, 7.5, 6, 6, "gold1"), c.ellipse(7.5, 7.5, 4.6, 4.6, "cream3"), c.line(8, 7, 10, 4, "red2"), c.line(7, 7, 9, 4, "red2"), c.line(7, 8, 5, 11, "slate1"), c.line(8, 8, 6, 11, "slate1")))
    icon("hand", lambda c: (c.rect(4, 7, 8, 7, "skin2"), [c.rect(x, y, 2, 14 - y - 4, "skin2") for x, y in ((4, 4), (6, 2), (8, 2), (10, 4))], c.rect(2, 8, 2, 4, "skin2"), c.rect(4, 13, 8, 1, "skin1"), c.rect(5, 4, 1, 4, "skin3")))
    icon("apple", lambda c: (c.ellipse(7.5, 9, 5, 4.6, lambda nx, ny: "red4" if nx + ny < -0.8 else "red3" if nx + ny < 0.1 else "red2" if nx + ny < 0.8 else "red1"), c.rect(7, 2, 1, 4, "wood1"), c.rect(8, 3, 4, 2, "leaf3"), c.px(9, 3, "leaf4")))
    icon("honey", lambda c: (c.rect(4, 5, 8, 9, "gold2"), c.rect(4, 5, 2, 9, "gold3"), c.rect(10, 5, 2, 9, "gold1"), c.rect(3, 3, 10, 2, "cream3"), c.rect(3, 4, 10, 1, "cream1"), c.rect(5, 8, 6, 3, "cream4"), c.px(7, 9, "gold1"), c.px(8, 9, "gold1")))
    icon("bell", lambda c: (c.rect(6, 3, 4, 2, "gold3"), c.rect(5, 5, 6, 5, "gold2"), c.rect(5, 5, 2, 5, "gold3"), c.rect(10, 5, 1, 5, "gold1"), c.rect(3, 10, 10, 2, "gold2"), c.rect(3, 11, 10, 1, "gold1"), c.rect(7, 12, 2, 2, "wood1"), c.rect(7, 2, 2, 1, "gold1")))
    icon("brush", lambda c: (c.line(12, 2, 7, 8, "wood4"), c.line(13, 2, 8, 8, "wood3"), c.rect(5, 8, 3, 2, "metal4"), c.rect(3, 10, 4, 3, "teal3"), c.rect(2, 12, 3, 2, "teal4"), c.px(3, 10, "teal4")))
    icon("drop", lambda c: (c.ellipse(7.5, 9.5, 4, 4, "water3"), c.rect(7, 2, 2, 5, "water3"), c.rect(6, 4, 4, 4, "water3"), c.rect(6, 9, 1, 3, "water5")))

    def cup(c, w, h, top):
        x = 7 - w // 2
        c.rect(x, 13 - h, w, h, "cream4"); c.rect(x + w - 2, 13 - h, 2, h, "cream2"); c.rect(x + 1, 13 - h, w - 2, 2, top); c.rect(x + w, 14 - h, 2, h - 3, "cream2"); c.rect(x - 1, 13, w + 2, 1, "cream2")
    icon("espresso", lambda c: cup(c, 6, 6, "coffee2"))
    icon("latte", lambda c: (cup(c, 10, 8, "coffee4"), c.rect(6, 5, 3, 1, "cream4")))
    icon("copper", lambda c: (c.ellipse(7.5, 9, 6, 4.6, lambda nx, ny: "stone4" if nx + ny < -0.5 else "stone3" if nx + ny < 0.5 else "stone2"), c.rect(5, 7, 4, 2, "amber3"), c.rect(8, 9, 3, 2, "amber2"), c.rect(4, 10, 2, 2, "amber3"), c.px(6, 7, "amber5"), c.px(9, 9, "amber4")))
    icon("crystal", lambda c: [c.line(x + d, 13, x + d + lean * 0.5, 13 - h + abs(d), col) for x, h, lean in ((4, 7, -2), (8, 11, 0), (12, 6, 2)) for d, col in ((-1, "9d8fe0"), (0, "d9d2ff"), (1, "6d5fb8"))])
    icon("iron", lambda c: (c.ellipse(7.5, 9, 6, 4.6, lambda nx, ny: "iron4" if nx + ny < -0.5 else "iron3" if nx + ny < 0.5 else "iron2"), c.rect(5, 7, 3, 2, "metal4"), c.rect(9, 10, 3, 2, "a8583f"), c.rect(4, 11, 3, 1, "a8583f"), c.px(5, 7, "metal5")))
    icon("skystone", lambda c: (c.ellipse(7.5, 8.5, 5.4, 5.4, lambda nx, ny: "5573b8" if nx + ny < -0.6 else "36498a" if nx + ny < 0.5 else "232d5c"), [c.px(x, y, "d8ecff") for x, y in ((5, 6), (6, 5), (9, 8), (6, 11), (11, 10), (8, 4))]))
    for name, (dark, side, ring, pale) in {"ironbark": ("26202f", "3a3040", "9a5a3e", "bd7d53"), "moonwood": ("747aa0", "c9d0e2", "8fb0e4", "ffffff")}.items():
        def logs(c, dark=dark, side=side, ring=ring, pale=pale):
            for x, y in ((2, 3), (1, 9)):
                c.rect(x, y, 11, 5, side); c.rect(x, y + 4, 11, 1, dark); c.rect(x + 3, y + 1, 4, 1, dark); c.ellipse(x + 11, y + 2, 2.4, 2.4, ring); c.px(x + 11, y + 2, pale); c.px(x + 10, y + 1, pale)
        icon(name, logs)
    icon("charcoal", lambda c: (c.rect(2, 7, 9, 5, "2c2833"), c.rect(2, 7, 9, 1, "6d6a80"), c.rect(5, 8, 1, 4, "17131c"), c.rect(8, 3, 5, 5, "3a3542"), c.rect(8, 3, 5, 1, "8a86a0"), c.rect(11, 9, 3, 4, "2c2833"), c.rect(11, 9, 3, 1, "6d6a80"), c.px(4, 10, "f58a25")))
    icon("ash", lambda c: (c.ellipse(7.5, 11.5, 6, 3.4, "stone3"), c.ellipse(7, 9.5, 4, 3, "stone4"), c.ellipse(6.5, 8.5, 2, 1.6, "stone5"), c.rect(10, 12, 2, 1, "stone2"), c.rect(4, 12, 2, 1, "stone2"), c.px(9, 9, "stone2")))
    icon("compost", lambda c: (c.ellipse(7.5, 11, 6, 3.8, "wood1"), c.ellipse(7, 9, 4, 3, "wood2"), c.rect(5, 8, 2, 1, "red2"), c.rect(9, 10, 2, 1, "leaf4"), c.rect(4, 12, 2, 1, "leaf3"), c.px(8, 7, "coffee3"), c.rect(7, 3, 1, 4, "leaf3"), c.rect(8, 3, 3, 2, "leaf4"), c.rect(5, 4, 2, 1, "leaf4")))
    icon("brick", lambda c: (c.rect(2, 9, 12, 5, "brick2"), c.rect(2, 9, 12, 1, "brick3"), c.rect(7, 9, 1, 5, "brick1"), c.rect(4, 4, 8, 4, "brick2"), c.rect(4, 4, 8, 1, "brick3"), c.rect(11, 5, 1, 3, "brick1")))
    icon("pack", lambda c: (c.rect(3, 5, 10, 9, "wood3"), c.rect(3, 5, 10, 4, "wood4"), c.rect(3, 9, 10, 1, "wood2"), c.rect(5, 2, 2, 3, "wood2"), c.rect(9, 2, 2, 3, "wood2"), c.rect(6, 2, 4, 1, "wood2"), c.rect(5, 8, 2, 3, "gold2"), c.rect(9, 8, 2, 3, "gold2"), c.rect(5, 11, 6, 2, "wood2")))
    icon("still_water", lambda c: (c.rect(3, 4, 9, 9, "water5"), c.rect(3, 7, 9, 5, "amber4"), c.rect(3, 7, 9, 1, "amber5"), c.rect(4, 12, 7, 1, "amber3"), c.rect(4, 5, 1, 6, "fffaea"), c.rect(12, 6, 2, 4, "water4")))
    icon("black_honey", lambda c: (c.rect(5, 6, 6, 8, "coffee0"), c.rect(5, 6, 6, 2, "coffee3"), c.rect(5, 6, 1, 8, "coffee2"), c.rect(7, 1, 2, 5, "coffee2"), c.px(7, 2, "amber4"), c.rect(11, 8, 2, 4, "cream3"), c.rect(4, 13, 8, 1, "cream2")))
    icon("bag", lambda c: (c.rect(4, 5, 8, 9, "wood3"), c.rect(4, 3, 8, 2, "wood4"), c.rect(6, 8, 4, 3, "cream3")))
    icon("gear", lambda c: (c.ellipse(7.5, 7.5, 4.5, 4.5, "metal3"), [c.rect(round(6.5 + 5 * math.cos(TAU * i / 8)), round(6.5 + 5 * math.sin(TAU * i / 8)), 2, 2, "metal3") for i in range(8)], c.ellipse(7.5, 7.5, 1.8, 1.8, "iron1")))
    for i, col in enumerate(("cream1", "coffee4", "metal3", "gold2", "water4")):
        def star(c, col=col):
            pts = [(5.8 if k % 2 == 0 else 2.5, -math.pi / 2 + k * math.pi / 5) for k in range(10)]
            poly = [(7.5 + r * math.cos(a), 8 + r * math.sin(a)) for r, a in pts]
            for y in range(16):
                for x in range(16):
                    hit = False
                    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
                        if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                            hit = not hit
                    if hit:
                        c.px(x, y, col)
        icon(f"star{i}", star)
    for name, rows in PICTURES.items():
        c = Canvas(16, 16)
        c.ascii((16 - len(rows[0])) // 2, (16 - len(rows)) // 2, rows, INKS)
        out[name] = (1, [c.outline()])
    for name, rows in DRINKS.items():
        x, y = (16 - len(rows[0])) // 2, (16 - len(rows)) // 2
        icon(name, lambda c: c.ascii(x, y, [row.replace("~", ".") for row in rows], INKS | BREW))
        out[name][1][0].ascii(x, y, ["".join(ch if ch == "~" else "." for ch in row) for row in rows], {"~": "fffaea"})
    for v, col in VARIETY.items():
        icon(f"unripe_{v}", lambda c: (c.line(8, 2, 5, 8, "leaf1"), c.line(8, 2, 11, 7, "leaf1"), c.ellipse(5, 10, 3, 3, "leaf3"), c.ellipse(11, 9, 3, 3, "leaf3"), c.rect(3, 12, 5, 1, "leaf2"), c.rect(9, 11, 5, 1, "leaf2"), c.px(4, 9, "leaf5"), c.px(10, 8, "leaf5"), c.rect(8, 1, 4, 2, col)))
    for name, rows in SKETCHES.items():
        c = Canvas(16, 16)
        c.ascii((16 - len(rows[0])) // 2, (16 - len(rows)) // 2, rows, SEPIA)
        out[name] = (1, [c])
    return out


BREW = {"0": "coffee0", "6": "coffee1", "7": "coffee2", "8": "coffee3", "9": "coffee4", "h": "amber2", "H": "amber3", "@": "amber4", "&": "amber5", "S": "metal5", "#": "iron1", "%": "iron3", "$": "iron2", "!": "teal3", "+": "water2", "*": "fff6c2"}
SEPIA = {"s": "4a2a22", "b": "8a5a42", "w": "dcb98a", "W": "fff6e2", "c": "a5602e", "C": "cf8f4f", "r": "b5383a", "R": "e08a78", "g": "5f8a3c", "G": "a9c46a", "u": "4b86a3", "U": "a9d2dc", "o": "e0842e", "y": "f3c04e", "v": "8a4a72", "V": "c98aa8", "t": "3b8f8a", "T": "9ed4c6"}
DRINKS = {
    "cappuccino": [
        "...wwwwww.....",
        ".cww8wwwwwc...",
        "cwwwww8www8C..",
        "cCwwwwwwwwCC..",
        "UTTTTTTTTttTT.",
        "UTTTTTTTttt.T.",
        "UTTTTTTTttt.T.",
        ".UTTTTTTttTT..",
        "..UTTTTtt.....",
        "ccwwwwwwwwcCC.",
        "..CCCCCCCCC...",
    ],
    "cortado": [
        "WwwwwwwwwJ",
        "Wcccccc9CJ",
        "W99999999J",
        "W9c999998J",
        "W8c888888J",
        "W8c888887J",
        "W88888877J",
        "W77777776J",
        "W77777776J",
        ".W777776J.",
        ".WWWWJJJJ.",
    ],
    "ristretto": [
        "....h.......",
        "....7.......",
        "............",
        "....7.......",
        "ww7777wC....",
        "wc666677CC..",
        "wwwwwwCC.C..",
        "wwwwwcCCCC..",
        ".wwwwcC.....",
        "grrrrrrrrq..",
        ".gggooooo...",
    ],
    "americano": [
        "..~...~.....",
        ".~...~......",
        ".~...~......",
        "..~...~.....",
        "............",
        "77777777....",
        "B667777nbb..",
        "BBbbbbbn.b..",
        "BBbbbbbn.b..",
        "BBbwbbbn.b..",
        "BBbbbbbnbb..",
        "BBbbbbbn....",
        ".nnnnnn.....",
    ],
    "sand_coffee": [
        "....999.......",
        "..99@9999.....",
        ".9@999998.....",
        ".wccccccC.....",
        ".wwrwrwrCCC...",
        ".wrwrwrwC.C...",
        ".wwrwrwrCCC...",
        "..wwwwcC......",
        "..ggggoo......",
        "Z5ZZZ5ZYZYYy..",
        "ZZ5ZZZZYYyYyy.",
        ".YYYyYYyyyyy..",
    ],
    "hand_drip": [
        "..cccccccC..",
        "..cccc9cCC..",
        "...cc99CC...",
        "....99CC....",
        ".....87.....",
        "..WWW7WJJ...",
        "..W..7..J...",
        ".W...7...JJ.",
        ".W8888888J.J",
        ".W7777777J.J",
        ".W77777767JJ",
        ".W77777766J.",
        "..WWWJJJJ...",
    ],
    "iced_phin": [
        "...IiiI....",
        ".mMMMMmmii.",
        "..MSmmmi...",
        "...Mmmi....",
        "WJJJ7JJJJJ.",
        "W7SW77JJ7J.",
        "W6WW67JW6J.",
        "W66JSW666J.",
        "W66WWJ666J.",
        "W77777767J.",
        "WccccccCCJ.",
        ".wwwwwcCC..",
        ".wwwwwcCC..",
        ".WWWWJJJJ..",
    ],
    "pulled_coffee": [
        "..ww.www....",
        ".wwwwwwwwc..",
        "wwwwcwwwwcC.",
        "WcwwwwcwCJ..",
        "WccccccCCJJJ",
        "W9c99999CJ.J",
        "W9c999998J.J",
        "W9c999998J.J",
        "W99999988JJJ",
        "W99999988J..",
        "W99999888J..",
        ".WWWJJJJJ...",
    ],
    "cafe_de_olla": [
        ".......89...",
        "......89....",
        ".....89.....",
        "h7777897h...",
        "hh66677hhHh.",
        "HHHHHhhh..h.",
        "HwHwHwhw..h.",
        "@HwHwHwhh.h.",
        "@HHHHHhhhHh.",
        "@HHHHHhhh...",
        ".hhhhhhh....",
        "..hhhhh.....",
    ],
    "buna": [
        "........$$...",
        "........%#...",
        ".......%##...",
        "......%%$##..",
        "$$...%%$$$###",
        ".$$.%%$$$$##.",
        "..$$%%$$$$##.",
        "....%$$$$$##.",
        "77..$$$$$###.",
        "w677c.$####..",
        "wwwwC........",
        "wrwrC........",
        ".wcC.........",
    ],
    "qishr": [
        "WJJJJJJJJ...",
        "W......J....",
        "W@&@@@HJ.dD.",
        "W&&@@@HJd...",
        "W&@@@@HJd...",
        "W@&@@HHrrrr.",
        "W@@@@HrPrrrq",
        "W@@@HHrRrrrq",
        "W@@@HHrrrrrq",
        "W@@HHHHrrqq.",
        ".WHHHHJ.....",
        ".WWJJJJ.....",
    ],
    "shakerato": [
        "WwwwwwwwwwwJ",
        "WwcwwwcwwccJ",
        ".W999999CJ..",
        ".W9888888J..",
        "..W88887J...",
        "...W77J.....",
        "....WJ......",
        "....WJ......",
        "....WJ......",
        "....WJ......",
        "..WWWJJJ....",
        ".WWWWJJJJ...",
    ],
    "bombon": [
        "W.......J",
        "W.......J",
        "W7666666J",
        "W6W66660J",
        "W6W66660J",
        "W6666600J",
        "WwwwwwwcJ",
        "WwwwwwccJ",
        "WwwwwwccJ",
        ".WwwwwcJ.",
        "..WWWJJ..",
        ".WWWWJJJ.",
    ],
    "green_lantern": [
        "....gGg.....",
        "...g...o....",
        "..WwwwwLJ...",
        ".W......LJ..",
        ".WwwLLLLLJ..",
        ".Ww**GLLlJ..",
        ".W****LLlJ..",
        ".W****LLlJ..",
        ".WL**LLllJ..",
        ".WLLLLlllJ..",
        "..WLLlllJ...",
        "...ooooo....",
        "..gggoooO...",
    ],
    "forest_fog": [
        ".~~~....~~~.",
        "~...~~~~...~",
        "............",
        "..~~~....~~.",
        ".~...~~~~...",
        "............",
        ".JJWWWWWJJ..",
        "UWWWJJWWWTuu",
        "utTTTTTttu.u",
        "utT!T!Tttu.u",
        "ut!T!T!ttuuu",
        "uttTTTtttu..",
        "..uuuuuu....",
    ],
    "lantern_coffee": [
        "....*G......",
        "...G**g.....",
        "...g*Gg.....",
        "....gg......",
        ".666h@666...",
        "G7777777ogg.",
        "GGGgggggo.o.",
        "GGgg*gggo.o.",
        "GGg***ggogo.",
        "GGgg*gooo...",
        ".Ggggooo....",
        "OggggoooOO..",
        "..OOOOOO....",
    ],
    "house": [
        "wwwwwwwwwC..",
        "wCCCCCCCCC..",
        "wwwrrrwcCCCC",
        "wwrwwrrcC..C",
        "wwwwwrrcC..C",
        "wwwwrrwcC..C",
        "wwwwrwwcCCCC",
        "wwwwwwwcC...",
        ".wwwrwccC...",
        "..wwwccC....",
        "ccccccccCCC.",
    ],
}
_CRANK = ["..bb............", "..ss...sss......", "...sssss.s......", "......sssssss...", "......swwwwws...", ".......sssss....", "................"]
_POT = ["sbbbbbbbs.......", "sCCCCCCCsssssss.", ".sCCCCCs........", "sCCCCCCCs.......", "sCCCCCCCs.......", "sCCCCCCcs.......", ".sssssss........"]
SKETCHES = {  # wordless recipe drawings on paper: sepia lines with a light wash
    "do_grind_powder": _CRANK + ["................", ".......cc.......", "......cCcc......", "....ccCCcCcc....", "...cCcCCCcCCcc..", "..cCCcCCcCCcCcc.", ".cccccccccccccc."],
    "do_grind_fine": _CRANK + ["........s.......", "......s...s.....", ".......s.s......", ".....s.s.s.s....", "....s.s.s.s.s...", "...s.s.s.s.s.s..", "..s.s.s.s.s.s.s."],
    "do_grind_medium": _CRANK + ["......ss........", "......cs........", "...ss....ss.....", "...cs.ss.cs.ss..", "......cs....cs..", ".ss.ss..ss.ss.ss", ".cs.cs..cs.cs.cs"],
    "do_grind_coarse": _CRANK + ["......ssss......", "......sCcs......", "......sccs......", ".ssss.ssss.ssss.", ".sCcs.sCcs.sCcs.", ".sccs.sccs.sccs.", ".ssss.ssss.ssss."],
    "do_spoon": [
        "...cc...........",
        ".ccCCcc.........",
        "ccCCCCcc........",
        "sssssssssssssss.",
        "swwwwwwsbbbbbbs.",
        "swwwwwws.sssss..",
        ".sssssss........",
    ],
    "do_lever": [
        "bb..............",
        "bbbb........r...",
        "..bbss......r...",
        "....sss.....r...",
        "......sss...r...",
        "........sssrrrr.",
        ".......sssss.r..",
        ".......swwws....",
        ".......swwws....",
        ".....sssssssss..",
        ".....swwwwwwws..",
        "......sssssss...",
        "........s.......",
        "........c.......",
    ],
    "do_drop": [
        ".....s.....",
        "....sus....",
        "....sus....",
        "...sUuus...",
        "...sUuus...",
        "..sUUuuus..",
        ".sUUuuuuus.",
        ".sUWuuuuus.",
        ".sUWuuuuus.",
        ".sUUWuuuus.",
        "..suuuuus..",
        "...sssss...",
    ],
    "do_kettle": [
        "........ssss....",
        ".......s....s...",
        ".sss..sssssss...",
        "s..ss.swwwwws...",
        "u..s.swwwwwwws..",
        "u..s.swwwwwwws..",
        "...ssswwwwwwwws.",
        "u...sswwwwwwwws.",
        "u....swwwwwwwws.",
        ".....swwwwwwwws.",
        "u.....sssssssss.",
    ],
    "do_wave": [
        "....r...........",
        "...rrr..........",
        "..rrrrr.........",
        "....r...........",
        "..sssss.........",
        ".sWWwWWs........",
        "sWwWWWwWs.......",
    ] + _POT[1:],
    "do_flame": [
        "......s......",
        ".....sos.....",
        ".....soos....",
        "..s.soooos...",
        ".sossooooos..",
        ".soooooyooos.",
        "sooooyyyooos.",
        "sooyoyyyyoos.",
        "sooyyyWyyoos.",
        ".soyyWWWyos..",
        "..syyWWyys...",
        "...ssssss....",
    ],
    "do_boil": [
        "..u...u.........",
        ".u...u..........",
        "..u...u.........",
        ".u...u..........",
        "................",
        "..ss..ss........",
        ".sUUssUUs.......",
        "sUWUsUWUs.......",
    ] + _POT[2:],
    "do_no_boil": [
        "..u...u.......r.",
        ".u...u.......rr.",
        "..u...u.....rr..",
        "...........rr...",
        "..ss..ss..rr....",
        ".sUUssUUsrr.....",
        "sUWUsUWUrr......",
        "sCCCCCCrrssssss.",
        ".sCCCCrrs.......",
        "sCCCCrrCs.......",
        "sCCCrrCCs.......",
        "sCCrrCCcs.......",
        ".srrssss........",
        ".rr.............",
        "rr..............",
    ],
    "do_milk": [
        "...sssss...",
        "...suuus...",
        "...sssss...",
        "...sWWWs...",
        "..sWWWWWs..",
        ".sWWWWWWWs.",
        ".sWWWWWWWs.",
        ".suuuuuuus.",
        ".sUUUUUUUs.",
        ".suuuuuuus.",
        ".sWWWWWWWs.",
        ".sWWWWWwws.",
        ".sssssssss.",
    ],
    "do_foam": [
        "...ss..ss......",
        "..sWWssWWs.....",
        ".sWWsWWsWWs....",
        "ssWWWWWWWWsss..",
        ".sWsWWWWsWs..s.",
        "..sssssssss..s.",
        "..sUUUUUwws..s.",
        "..sUUUUUwws..s.",
        "..sUUUUUwwsss..",
        ".sUUUUUUUwws...",
        ".sUUUUUUUwws...",
        ".sssssssssss...",
    ],
    "do_sweet_milk": [
        "......sss......",
        ".....sWWWs.....",
        "..sssWWWsss....",
        ".sWWWWWWWWWs...",
        ".ssWWsssssss...",
        ".suWWuuuuuus...",
        ".suWWuuuuuus...",
        ".sWsWsssWsWs...",
        ".sWWWsWsWWWs...",
        ".sWWWWWWWWWs...",
        ".suuuuuuuuus...",
        ".suuuuuuuuus...",
        "..sssssssss....",
    ],
    "do_sugar": [
        "....sssss.....",
        "...sWWWWss....",
        "..sssssWws....",
        "..sWWWsWws....",
        "..sWWWsWws....",
        "..sWWWsws.....",
        ".ssssssssss...",
        "sWWWsssWWWss..",
        "ssssWsssssWs..",
        "sWWsWsWWWsWs..",
        "sWWsWsWWWsWs..",
        "sWWsssWWWss...",
        "ssss..ssss....",
    ],
    "do_cinnamon": [
        "..........ss..",
        ".........sCcs.",
        "..ss....sCccs.",
        ".sCcs..sCccs..",
        ".sCccssCccs...",
        "..sCccCccs....",
        "...sCCccs.....",
        "...sCccccs....",
        "..sCccsCccs...",
        ".sCccs.sCccs..",
        "sCccs...sCcbs.",
        "sbcs.....sbs..",
        ".ss.......s...",
    ],
    "do_ice": [
        "......sssssss.",
        ".....sWWWWWss.",
        ".....ssssssUs.",
        ".....sUUUUsUs.",
        ".....sUWUUsus.",
        ".sssssssUUsus.",
        "sWWWWWssUUss..",
        "sssssssusss...",
        "sUUUUUsus.....",
        "sUWUUUsus.....",
        "sUUUUUsus.....",
        "sUUUUUss......",
        "sssssss.......",
    ],
    "do_pull": [
        "........s.sss...",
        ".......sssWwss..",
        "......scsWwwws..",
        "......csswwwws..",
        ".....c..swwws...",
        ".....c...sss....",
        "....c...........",
        "....c...........",
        "...cc...........",
        "...cc...........",
        ".sscCss.........",
        ".sCCCCsss.......",
        ".sWwwws.s.......",
        ".sWwwws.s.......",
        ".sWwwwsss.......",
        ".ssssss.........",
    ],
    "do_berry": [
        "......sss....",
        "...s.sGGgs...",
        "..sgssGgs....",
        "...sssss.....",
        "..svvsvvs....",
        ".svVvsvVvs...",
        ".svvvsvvvs...",
        "..sssvsss....",
        "...svVvs.....",
        "...svvvs.....",
        "....sss......",
    ],
    "do_flower": [
        "....sss......",
        "...sVVVs.....",
        ".sssVVVsss...",
        "sVVVsssVVVs..",
        "sVVVsysVVVs..",
        "sVVVsssVVVs..",
        ".sssVVVsss...",
        "...sVVVs.....",
        "....sss..ss..",
        "....s...sGgs.",
        "....s.ssGgs..",
        "....sssss....",
        "....s........",
    ],
    "do_glowcap": [
        ".t...sss...t.",
        "...ssTTTss...",
        "..sTTWWTTTs..",
        ".sTWWTTTTTts.",
        ".sTTTTTWTTts.",
        ".sttttttttts.",
        "..ssswwwsss..",
        "t...swwws...t",
        "....swwws....",
        "....swwws....",
        ".t..swwws..t.",
        "....swwws....",
        "...sssssss...",
    ],
    "do_cherry": [
        "......ssss...",
        ".....sGggs...",
        "....sssss....",
        "...s...s.....",
        "..s.....s....",
        ".sss...sss...",
        "srrrs.srrrs..",
        "rRrrrsrRrrrs.",
        "srrrrsrrrrrs.",
        "srrrs.srrrs..",
        ".sss...sss...",
    ],
    "do_unripe": [
        "......ssss...",
        ".....sGggs...",
        "....sssss....",
        "...s...s.....",
        "..s.....s....",
        ".sss...sss...",
        "sgggs.sgggs..",
        "gGgggsgGgggs.",
        "sggggsgggggs.",
        "sgggs.sgggs..",
        ".sss...sss...",
    ],
    "do_moon": [
        "....ssss...s.",
        "...syyss..sys",
        "..syyys....s.",
        ".syyys.......",
        ".syyys.......",
        ".syyys...s...",
        ".syyys.......",
        ".syyyys...s..",
        "..syyyysssys.",
        "...syyyyyys..",
        "....ssssss...",
    ],
}
INKS = {
    "k": "ink", "w": "ffffff", "c": "cream3", "C": "cream2", "x": "cream1", "1": "wood1", "2": "wood2", "3": "wood3", "4": "wood4", "5": "wood5",
    "r": "red2", "R": "red3", "q": "red1", "P": "red4", "g": "gold2", "G": "gold3", "o": "gold1", "O": "gold0", "b": "blue1", "B": "blue2", "n": "blue0", "s": "9fc0e0",
    "l": "leaf3", "L": "leaf4", "d": "leaf2", "D": "leaf1", "m": "metal3", "M": "metal4", "i": "metal2", "I": "metal1", "t": "teal2", "T": "teal3", "u": "teal1", "U": "teal4",
    "a": "stone2", "A": "stone3", "e": "stone4", "E": "stone5", "f": "bloom2", "F": "bloom3", "p": "bloom4", "v": "bloom0", "V": "bloom1", "y": "dirt1", "Y": "dirt3", "z": "dirt0", "Z": "dirt4", "j": "water3", "J": "water4", "W": "water5",
}
PICTURES = {
    "wood": [
        "....2333......",
        "...2455533....",
        "...2543452333.",
        "...25435244441",
        "....2555233331",
        ".2333.22211111",
        "24555331233332",
        "25434523245554",
        "25445244254345",
        ".2555233254455",
        "..222111.2555.",
        "..........22..",
    ],
    "stone": [
        "....eEEe......",
        "...eEEEeA.....",
        "..eEEeeeAa....",
        "..eeeeAAAa....",
        ".eAeeAAAaaee..",
        "eEEeAAaaeEEeA.",
        "EEeeeAaeEEeeAa",
        "eeeeAAaeeeeAAa",
        "eeeAAaaeeAAAaa",
        ".AAAaaa.AAaaa.",
    ],
    "flower": [
        "....pp..pp...",
        "...pFFppFFp..",
        "...pFFFFFFf..",
        "..ppFFGGFFff.",
        ".pFFFGGggFFFf",
        ".pFFFGgggFFFf",
        "..ffFFggFFff.",
        "...fFFFFFFf..",
        "...fFFffFFf..",
        "....ff.dff...",
        ".LL....d.....",
        "..LLl.dd.....",
        "...lldd......",
    ],
    "berry": [
        "......d.LL..",
        "..LLl.dLLl..",
        "...lldddl...",
        "..FVd..dFV..",
        ".FfVVv.FfVVv",
        ".fVVVvvfVVVv",
        ".VVVvFVVVVvv",
        "..vvFfVVvvv.",
        "....fVVVv...",
        "....VVVvv...",
        ".....vvv....",
    ],
    "glowcap": [
        "....WWWJ....",
        "..WWWwWJJJ..",
        ".WWwwWJJJJj.",
        "WWWWWJJwJJjj",
        "WJJJJJJJJjjj",
        ".jjjjjjjjjj.",
        "....cCCx....",
        "....cCCx....",
        ".WJ.cCCx....",
        "WJJjcCCx....",
        ".cC.cCCx....",
        ".cC.CCxx....",
    ],
    "clay": [
        ".....ZZZY....",
        "...ZZZYYYYy..",
        "..ZZYYYYYyyy.",
        "..ZYYYyYYyyy.",
        ".ZYYYYYyyyyz.",
        "ZZYYYYYYyyyzz",
        "ZYYyYYYYYyyyz",
        "YYYYYyyYyyyzz",
        "yyYYYyyyyyzzz",
        ".zyyyyyyzzzz.",
    ],
    "kaolin": [
        ".....wwwc....",
        "...wwwwccEE..",
        "..wwwwwcEEEe.",
        "..wwwEwwEEee.",
        ".wwwwwwEEEeA.",
        "wwwwwwwwEEeeA",
        "wwwEwwwwwEEeA",
        "wwwwwEEwEEeeA",
        "EEwwwEEEEeeAA",
        ".AeeeeeeeAAA.",
    ],
    "notebook": [
        ".rrrrrrrrr..",
        "RRrrrrrrrrq.",
        "Rq5555555rqc",
        "Rq5222225rqc",
        "Rq5555555rqc",
        "Rq5222255rqc",
        "Rq5555555rqc",
        "Rqrrrrrrrrqc",
        "RqrrrgGrrrqc",
        "Rqrrrgorrrqc",
        "Rqrrrrrrrrqc",
        ".qcccccccccx",
        "..CCCCCCCCx.",
    ],
    "letter": [
        "cccccccccccccc",
        "cxccccccccccxC",
        "ccxccccccccxcC",
        "cccxccccccxccC",
        "ccccxcrrcxcccC",
        "cccccrRRrccccC",
        "ccccxrRrrxcccC",
        "cccxccrrccxccC",
        "ccxccccccccxcC",
        "CCCCCCCCCCCCCC",
    ],
    "map": [
        "55.......55...",
        "Z555...555Z555",
        "ZZ55555ZZZ5555",
        "ZllZ555ZjZ5555",
        "ZlLlZ55ZjjZ5r5",
        "ZZll5r5ZZjZr5r",
        "ZZZ5r55rZjjZr5",
        "ZZZr555ZrjjZ55",
        "ZLZ5555ZZrjrZ5",
        "ZZZ5555ZZZjjZ5",
        "..Z5555ZZZ.jZ5",
        "....55ZZ.....5",
    ],
    "hammer": [
        "..IMMMMm....",
        ".MMMMMMmmi..",
        "MMmmmmmmmii.",
        "Im.mmmmmmiiI",
        "....ii45iiiI",
        ".....45.....",
        "....542.....",
        "....452.....",
        "...542......",
        "...rRq......",
        "..rRq.......",
        "..rRq.......",
        "..rq........",
    ],
    "vase": [
        "...TTTTT....",
        "...ukkku....",
        "....UTt.....",
        "...UTTtu....",
        "..UTTTttu...",
        ".UwTTTTttu..",
        ".UwTTTtttu..",
        ".gGgGgGgGg..",
        ".TTTTttttu..",
        "..TTttttu...",
        "...ttttu....",
        "...5444.....",
    ],
    "pin": [
        "...PRRR...",
        "..PRRRrr..",
        ".PRRwwrrq.",
        ".RRwwwwrq.",
        ".RRwwwwrq.",
        ".RRrwwrrq.",
        "..RRrrrq..",
        "..Rrrrrq..",
        "...rrrq...",
        "...rrqq...",
        "....rq....",
        "....qq....",
    ],
    "check": [
        "...........LL",
        "..........LLl",
        ".........LLll",
        "LL......LLll.",
        "LLl....LLll..",
        "LLll..LLll...",
        ".LLllLLll....",
        "..LLLLll.....",
        "...LLll......",
        "....ll.......",
    ],
    "lock": [
        "...MMMM....",
        "..Mm..mi...",
        "..Mk..ki...",
        "..Mk..ki...",
        ".GGGGGGGg..",
        ".GggggggoO.",
        ".GggkkggoO.",
        ".GggkkggoO.",
        ".GgggkggoO.",
        ".GggggggoO.",
        ".oooooooOO.",
    ],
    "clock": [
        "...gGGGg....",
        "..GcwwwCo...",
        ".GcwwkwwCo..",
        ".gwwwkwwCo..",
        ".GwwwkwwwCo.",
        ".gwwwkkkwCo.",
        ".gwwwwwwwCo.",
        ".gcwwwwwCCo.",
        "..gCwwwCCo..",
        "...oCCCoo...",
        "..OO...OO...",
    ],
    "speaker": [
        "....45.......",
        "...455.....B.",
        "..4455......B",
        "444553......B",
        "544553..B...B",
        "544553...B..B",
        "544553...B..B",
        "544553..B...B",
        "333442......B",
        "..3344......B",
        "...334.....B.",
        "....33.......",
    ],
    "charm": [
        "......G....w.",
        ".....rRr..wGw",
        "..w.rRRrr..w.",
        "...rRRrrrq...",
        "..rRRrrrrrq..",
        ".rRRrrrrrrrq.",
        "..cccccccCC..",
        "..cgGccuuCC..",
        "..cggccutCC..",
        "..cccccutCC..",
        "..CCCCCuuCx..",
        ".llLlllZZlLl.",
    ],
    "wish": [
        ".....W......",
        "..w..W....w.",
        ".....wW.....",
        "....WwwJ....",
        ".WWWwwwJJJj.",
        "..WwwwwWJj..",
        "...WwwWJj...",
        "...WwWWJj...",
        "..WWWJJJJj..",
        "..WJj..jJj..",
        ".Wj......jj.",
        "...w........",
    ],
}


def arrow():
    """Chunky golden arrow for a goal off the screen, clockwise from east."""
    frames = []
    shape = [(-8, -3), (0, -3), (0, -8), (8.4, 0), (0, 8), (0, 3), (-8, 3)]
    for i in range(8):
        a = TAU * i / 8
        ca, sa = math.cos(a), math.sin(a)
        pts = [(9.5 + x * ca - y * sa, 9.5 + x * sa + y * ca) for x, y in shape]
        b = Canvas(20, 20)
        for y in range(20):
            for x in range(20):
                hit = False
                for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                    if (y0 > y + 0.01) != (y1 > y + 0.01) and x < (x1 - x0) * (y + 0.01 - y0) / (y1 - y0) + x0:
                        hit = not hit
                if hit:
                    b.px(x, y, "gold2")
        m = b.a[:, :, 3] > 0
        for y in range(1, 19):
            for x in range(1, 19):
                if m[y, x] and not (m[y - 1, x] and m[y, x - 1]):
                    b.px(x, y, "fff6c2" if not m[y - 1, x] and not m[y, x - 1] else "gold3")
                elif m[y, x] and not (m[y + 1, x] and m[y, x + 1]):
                    b.px(x, y, "gold1")
        frames.append(b.outline())
    return {"arrow": (1, frames)}


def bubble():
    out = []
    for f in range(2):
        c = Canvas(40, 28)
        b = Canvas(40, 28)
        b.rect(3, 1, 34, 20, "cream4"); b.rect(2, 2, 36, 18, "cream4"); b.rect(17, 21, 6, 1, "cream4"); b.rect(18, 22, 4, 1, "cream4"); b.rect(19, 23, 2, 1, "cream4")
        b.rect(3, 19, 34, 2, "cream3")
        c.blit(b.outline())
        out.append(c)
    small = Canvas(40, 28)
    b = Canvas(40, 28)
    b.rect(10, 5, 20, 15, "cream4"); b.rect(9, 6, 22, 13, "cream4"); b.rect(18, 20, 4, 1, "cream4"); b.rect(19, 21, 2, 1, "cream4")
    small.blit(b.outline())
    dots = [small.copy() for _ in range(4)]
    for f, c in enumerate(dots):
        for i in range(3):
            c.rect(14 + i * 5, 11 - (1 if i == f else 0), 3, 3, "coffee2" if i == f else "coffee4")
    return {"order": (1, out[:1]), "wait": (4, dots)}


def marker():
    frames = []
    for f in range(6):
        c = Canvas(14, 18)
        dy = round(1.6 + 1.6 * math.sin(TAU * f / 6))
        b = Canvas(14, 18)
        for i in range(5):
            b.rect(2 + i, 5 + i + dy, 10 - 2 * i, 1, "gold3" if i < 2 else "gold2")
        b.rect(5, 2 + dy, 4, 3, "gold3")
        frames.append(c.blit(b.outline()))
    return {"bob": (9, frames)}


def keycap():
    """The key to press, up and pressed down."""
    def frame(down):
        c = Canvas(11, 12)
        y = 1 + down
        c.rect(1, y, 9, 11 - y, "cream1"); c.rect(1, y, 9, 8, "cream3"); c.rect(2, y, 7, 7, "cream4")
        c.rect(1, y - 1, 9, 1, "ink"); c.rect(1, 11, 9, 1, "ink"); c.rect(0, y, 1, 11 - y, "ink"); c.rect(10, y, 1, 11 - y, "ink")
        c.ascii(4, y + 1, ["kkk", "k..", "kk.", "k..", "kkk"], {"k": "ink"})
        return c
    return {"key": (1, [frame(False), frame(True)])}


def glow():
    """Warm light falling off in dithered steps."""
    c = Canvas(128, 128)
    bayer = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
    for y in range(128):
        for x in range(128):
            d = math.hypot(x - 63.5, y - 63.5) / 64
            v = max(0, 1 - d) ** 1.5 * 6 + bayer[y % 4][x % 4] / 16 - 0.5
            if int(v) > 0:
                c.px(x, y, "ffd98a", min(255, int(v) * 34))
    return {"glow": (1, [c])}


def _big_leaf(c, x0, y0, angle, length, width, seed):
    ca, sa = math.cos(angle), math.sin(angle)
    for y in range(int(y0 - length - 4), int(y0 + length + 4)):
        for x in range(int(x0 - length - 4), int(x0 + length + 4)):
            u = ((x - x0) * ca + (y - y0) * sa) / length
            v = -(x - x0) * sa + (y - y0) * ca - 6 * math.sin(max(0, u) * 2.4)
            if not 0 <= u <= 1:
                continue
            half = width * math.sin(math.pi * u ** 0.8) * (1 - 0.25 * u) + 0.8 * math.sin(u * 46)
            if abs(v) > half:
                continue
            k = v / max(half, 1)
            vein = abs(v) < 0.9 or abs((u * 9 - abs(k) * 1.6) % 1) < 0.09
            t = 0.62 - 0.32 * k + (0.14 if (u * 9 - abs(k) * 1.6) % 1 < 0.5 else 0) - 0.12 * u
            c.px(x, y, "leaf5" if vein and k <= 0.1 else "leaf4" if vein else ramp("leaf", max(0.18, min(0.82, t))))


def big_cherry():
    stages = [("3f7f46", "69a34c", "a5c95a", "dbe38a"), ("7c9440", "b3b84a", "dcd866", "f6f0a0"), ("b5602c", "e58f3a", "f7bb5c", "fde2a0"),
              ("8f2230", "cf3a3c", "ee6a52", "fbb09a"), ("6b1730", "a52238", "cc3f4c", "ee8f88"), ("35182a", "5a2438", "7c3a48", "a8686c")]
    out = []
    for dark, base, light, shine in stages:
        c = Canvas(30, 34)
        b = Canvas(30, 34)
        b.rect(14, 2, 2, 9, "leaf1")
        b.ellipse(14.5, 20, 11, 11.5, lambda nx, ny: light if nx + ny < -0.75 else base if nx + ny * 0.9 < 0.55 else dark)
        b.ellipse(14.5, 30, 2.4, 1.2, dark)
        c.blit(b.outline())
        c.rect(8, 13, 4, 3, shine); c.rect(7, 16, 2, 3, shine); c.px(21, 26, light); c.px(20, 27, light)
        out.append(c)
    return {"ripening": (1, out)}


UI = {"panel": panel, "icons": icons, "bubble": bubble, "marker": marker, "keycap": keycap, "glow": glow, "big_cherry": big_cherry, "arrow": arrow}
