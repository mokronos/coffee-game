"""The valley: paints assets/ground.png and writes assets/world.json (props, collision, spots).

Usage: world.py [preview.png]
"""
import json
import math
import os
import random
import sys
from pathlib import Path

# Big arrays come and go here. Without this, giving the memory back each time takes longer than the painting.
if "MALLOC_TOP_PAD_" not in os.environ:
    os.environ |= {"MALLOC_MMAP_THRESHOLD_": "4000000000", "MALLOC_TRIM_THRESHOLD_": "8000000000", "MALLOC_TOP_PAD_": "200000000"}
    os.execv(sys.executable, [sys.executable, *sys.argv])

import numpy as np
from PIL import Image
from scipy import ndimage

from px import RAMPS, rgb

ROOT = Path(__file__).resolve().parent.parent
W, H, CELL = 2560, 1920, 4
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)
GRASS = ["2f6645", "417c49", "57934d", "6da552", "87b85a", "a9cc68"]
MOSS = ["1f4a44", "2a5c4b", "377052", "478358", "5f9a5f", "84b56c"]


def noise(scale, seed, octaves=2):
    out, total = np.zeros((H, W), np.float32), 0
    for o in range(octaves):
        s = scale / 2 ** o
        grid = np.random.default_rng(seed + o).random((int(H / s) + 3, int(W / s) + 3)).astype(np.float32)
        gx, gy = X / s, Y / s
        ix, iy = gx.astype(int), gy.astype(int)
        fx, fy = gx - ix, gy - iy
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        top = grid[iy, ix] * (1 - fx) + grid[iy, ix + 1] * fx
        bottom = grid[iy + 1, ix] * (1 - fx) + grid[iy + 1, ix + 1] * fx
        out += (top * (1 - fy) + bottom * fy) / 2 ** o
        total += 1 / 2 ** o
    return out / total


def line_distance(points, reach=90):
    """Distance to a line of points, only worked out close to it."""
    d = np.full((H, W), 1e9, np.float32)
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        left, right = max(0, int(min(x0, x1) - reach)), min(W, int(max(x0, x1) + reach))
        top, bottom = max(0, int(min(y0, y1) - reach)), min(H, int(max(y0, y1) + reach))
        if left >= right or top >= bottom:
            continue
        near = (slice(top, bottom), slice(left, right))
        dx, dy = x1 - x0, y1 - y0
        t = np.clip(((X[near] - x0) * dx + (Y[near] - y0) * dy) / max(1e-6, dx * dx + dy * dy), 0, 1)
        d[near] = np.minimum(d[near], np.hypot(X[near] - x0 - t * dx, Y[near] - y0 - t * dy))
    return d


def box_distance(x0, y0, x1, y1, r=0):
    dx = np.maximum(np.maximum(x0 + r - X, X - x1 + r), 0)
    dy = np.maximum(np.maximum(y0 + r - Y, Y - y1 + r), 0)
    return np.hypot(dx, dy) - r


def smooth(points, n=12):
    """Catmull-Rom through the points."""
    p = [points[0], *points, points[-1]]
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for i in range(n):
            t = i / n
            out.append(tuple(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t
                                    + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in (0, 1)))
    return out + [points[-1]]


# --- layout ----------------------------------------------------------------

RIVER = smooth([(1930, -20), (1900, 130), (1915, 280), (1960, 420), (1905, 560), (1870, 700), (1900, 850), (1875, 1000), (1905, 1140), (1870, 1290), (1800, 1430), (1820, 1580), (1770, 1720), (1750, 1960)])
RIVER_WIDTH = 44
LIP = 380
CLIFF = 36


def river_x(y):
    return next(x0 + (x1 - x0) * (y - y0) / (y1 - y0) for (x0, y0), (x1, y1) in zip(RIVER, RIVER[1:]) if y0 <= y < y1)


# name, sound of the place, left, top, right, bottom
AREAS = [
    ("Cloud Forest", "forest", 0, 0, W, LIP + 10), ("Home Hollow", "garden", 110, 430, 570, 850), ("Roasting Yard", "garden", 680, 460, 1020, 800),
    ("Your Cafe", "cafe", 1130, 540, 1640, 1080), ("Market Village", "village", 2010, 540, 2560, 1010), ("Birch Walk", "forest", 190, 870, 760, 1090),
    ("Flower Meadow", "meadow", 800, 830, 1110, 1230), ("Coffee Fields", "meadow", 140, 1110, 760, 1500), ("Sun Patio", "meadow", 1150, 1200, 1520, 1420),
    ("River Mill", "river", 1640, 1060, 1960, 1290), ("Blossom Orchard", "garden", 800, 1450, 1190, 1880), ("Duck Pond", "river", 200, 1550, 700, 1900),
    ("Potter's Bank", "river", 1260, 1530, 1770, 1900), ("Old Ruins", "forest", 2040, 1030, 2500, 1220), ("Carpenter's Clearing", "garden", 2030, 1250, 2520, 1530),
    ("Quiet Clearing", "meadow", 1960, 1590, 2520, 1890),
]
PATHS = [smooth(p) for p in (
    [(330, 660), (340, 700), (430, 726), (620, 735), (800, 706), (960, 735), (1080, 830), (1180, 930)],
    [(622, 414), (606, 560), (620, 735)],
    [(1502, 414), (1610, 500), (1660, 660), (1640, 850), (1580, 950)],
    [(430, 726), (390, 850), (470, 950), (420, 1050), (440, 1140)],
    [(640, 1300), (800, 1290), (950, 1240), (1080, 1290), (1190, 1316)],
    [(800, 706), (850, 850), (980, 960), (950, 1100), (950, 1240)],
    [(1180, 960), (1070, 990), (980, 960)],
    [(1380, 1030), (1390, 1130), (1340, 1240)],
    [(1480, 1310), (1600, 1290), (1700, 1220), (1790, 1180)],
    [(1580, 960), (1690, 900), (1780, 815), (1850, 800)],
    [(1790, 1180), (1750, 1050), (1740, 930), (1700, 893)],
    [(1940, 800), (2060, 806), (2160, 800)],
    [(2440, 800), (2500, 806), (2580, 800)],
    [(2290, 940), (2260, 1040), (2290, 1130), (2250, 1240), (2260, 1340)],
    [(2180, 1390), (2020, 1410), (1860, 1398)],
    [(1760, 1398), (1640, 1420), (1560, 1340), (1470, 1326)],
    [(1640, 1420), (1610, 1540), (1530, 1640), (1470, 1700)],
    [(1250, 1400), (1200, 1490), (1080, 1550), (1000, 1620), (1010, 1760)],
    [(1040, 1590), (1200, 1660), (1340, 1710)],
    [(1000, 1640), (850, 1700), (690, 1690)],
    [(420, 1430), (430, 1530), (540, 1600), (690, 1690)],
    [(2260, 1470), (2190, 1570), (2180, 1680), (1860, 1660)],
    [(1500, 1730), (1600, 1770), (1690, 1800)],
    [(1700, 1660), (1600, 1650), (1530, 1650)],
    [(622, 372), (620, 290), (480, 270), (300, 215)],
    [(620, 290), (760, 180), (960, 210), (1180, 262), (1400, 240), (1502, 330), (1502, 372)],
    [(1400, 240), (1560, 170), (1690, 190), (1800, 260)],
    [(2140, 1100), (2280, 1100), (2420, 1110)],
)]
CAFE = (1380, 722)
DECK = (1208, 720, 1552, 860)
TERRACE = (1166, 860, 1594, 1046)
PATIO = (1170, 1240, 1490, 1402)
PLAZA = (2110, 690, 2460, 950)
YARD = (704, 632, 960, 772)
POTTERY = (1310, 1650, 1540, 1780)
FIELD = (226, 1136, 652, 1450)
SAWDUST = (2140, 1330, 2400, 1470)
BRIDGES = [(1812, 776, 1964, 822), (1742, 1376, 1894, 1420)]
STAIRS = [(600, 366, 644, 420), (1480, 366, 1524, 420)]
PONDS = [(440, 1740, 118, 62), (420, 130, 86, 38)]
STEPS = [(round(river_x(1660)) - 48 + i * 19, 1660 + (3 if i % 2 else -3)) for i in range(6)]

SOLID = {  # half width, depth of the footprint behind the feet. Bushes, reeds and tufts can be walked through.
    "oak": (5, 5), "birch": (4, 4), "birch_tree": (4, 4), "blossom": (5, 5), "maple": (5, 5), "pine": (4, 4), "rock": (9, 5),
    "cottage": (56, 52), "roast_shed": (58, 40), "cafe_wall": (166, 40), "counter": (92, 26), "back_bar": (56, 12), "water_mill": (54, 14),
    "stall": (60, 26), "cafe_corner": (28, 10), "barrel": (7, 5), "crate": (9, 6), "sack": (6, 4), "lantern": (2, 3),
    "sign": (2, 3), "fence": (17, 3), "roaster": (24, 14), "wild_coffee": (9, 5), "well": (16, 12),
    "chalkboard": (6, 3), "house_blue": (48, 44), "house_green": (48, 44), "house_red": (48, 44), "fountain": (34, 20), "workshop": (68, 12), "workbench": (30, 12),
    "woodpile": (24, 8), "kiln": (30, 24), "potters_wheel": (18, 12), "pot_shelf": (30, 8), "scarecrow": (3, 3), "hay": (14, 9), "coop": (26, 20), "mailbox": (3, 3),
    "veg_bed": (28, 16), "standing_stone": (7, 5), "stump": (7, 5), "log": (19, 5), "bench": (18, 5), "notice_board": (22, 6),
}
RUINS = [[(-12, 12)], [(-12, 12)], [(-29, -15), (14, 29)]]
FORAGE = {  # what grows where: item, how many, area
    "Birch Walk": (("wood", 5), ("berry", 2)), "Flower Meadow": (("flower", 7),), "Blossom Orchard": (("flower", 2), ("wood", 2)), "Old Ruins": (("stone", 5),),
    "Cloud Forest": (("glowcap", 6), ("wood", 2), ("stone", 2)), "Carpenter's Clearing": (("wood", 4),), "Quiet Clearing": (("berry", 5), ("flower", 2)),
    "Duck Pond": (("stone", 3), ("berry", 2)), "Home Hollow": (("flower", 2),), "River Mill": (("stone", 2),),
}
CLAY = [("clay", 1640, 1720), ("clay", 1680, 1776), ("clay", 1624, 1800), ("clay", 1664, 1850), ("kaolin", 1760, 236), ("kaolin", 1836, 300), ("kaolin", 1812, 470)]
rnd = random.Random(12)
props, spots, blocks, critters, owners = [], [], [], [], {}


def prop(sheet, x, y, tag=None, frame=None, solid=True, sort=None, flat=False, upgrade=None):
    entry = {"sheet": sheet, "x": x, "y": y}
    if upgrade:
        entry["upgrade"] = upgrade
    if tag:
        entry["tag"] = tag
    if frame is not None:
        entry["frame"] = frame
    if sort is not None:
        entry["sort"] = sort
    if flat:
        entry["flat"] = True
    props.append(entry)
    if solid and sheet == "ruin":
        blocks.extend((x + a, y - 8, x + b, y) for a, b in RUINS[frame])
    elif solid and sheet in SOLID:
        half, depth = SOLID[sheet]
        blocks.append((x - half, y - depth, x + half, y))
        owners[len(blocks) - 1] = entry


def spot(kind, x, y, index=0, to=None, item=None):
    entry = {"kind": kind, "index": index, "x": x, "y": y, "standX": (to or (x, y))[0], "standY": (to or (x, y))[1]}
    if item:
        entry["item"] = item
    spots.append(entry)


def row(sheet, x0, x1, y, step=34, gaps=(), **how):
    for x in range(x0, x1 + 1, step):
        if all(abs(x - g) > 26 for g in gaps):
            prop(sheet, x, y, **how)


def layout():
    benches = []

    def bench(x, y):
        prop("bench", x, y, frame=0); spot("Bench", x, y, len(benches), to=(x, y + 8)); benches.append((x, y))

    # home hollow: a cottage with its own garden
    prop("cottage", 330, 650, "idle"); spot("Home", 330, 650, to=(330, 662))
    prop("mailbox", 404, 676, frame=0); prop("barrel", 408, 648); prop("crate", 248, 652, frame=2); prop("lantern", 424, 690, "glow")
    prop("coop", 190, 610, frame=0); prop("laundry", 480, 610, "flutter", solid=False); prop("hay", 230, 606)
    for i, (x, y) in enumerate(((190, 716), (266, 716), (190, 768), (266, 768))):
        prop("veg_bed", x, y, frame=i % 3)
    row("fence", 150, 320, 808); row("fence", 150, 252, 540)
    prop("sign", 474, 742, "home"); prop("woodpile", 500, 676, frame=0)
    critters.extend([("hen", 170, 660), ("hen", 226, 672), ("hen", 262, 640), ("hen", 206, 650)])
    # roasting yard: brick, firewood, sacks
    prop("roast_shed", 832, 640, "shed"); prop("roaster", 824, 650, "roast"); spot("Roast", 824, 650, to=(856, 666))
    prop("balloon", 841, 591, "hover", sort=651, upgrade="AutoRoaster")
    for x, y in ((872, 654), (888, 660), (782, 656), (904, 652)):
        prop("sack", x, y)
    prop("woodpile", 736, 656, frame=0); prop("woodpile", 742, 676, frame=0); prop("barrel", 930, 664); prop("crate", 934, 690, frame=0); prop("stump", 720, 726)
    prop("lantern", 712, 772, "glow"); prop("lantern", 950, 764, "glow"); prop("sign", 690, 752, "roast")
    # the cafe: open towards the terrace. Tables and chairs belong to the player.
    cx, cy = CAFE
    prop("cafe_wall", cx, cy, "idle"); prop("back_bar", cx - 80, cy + 14, frame=0)
    prop("espresso_machine", cx - 58, cy - 8, "brew", solid=False, sort=cy + 15); prop("grinder", cx - 108, cy - 8, "idle", solid=False, sort=cy + 15)
    spot("Brew", cx - 74, cy + 14, to=(cx - 74, cy + 26))
    prop("counter", cx + 10, cy + 86, "counter"); prop("barrel", cx - 146, cy + 24)
    prop("cafe_front", cx, cy + 140, "twinkle", solid=False)
    blocks.extend([(DECK[0], cy + 132, DECK[0] + 14, cy + 140), (DECK[2] - 14, cy + 132, DECK[2], cy + 140)])
    prop("chalkboard", 1230, 888, frame=0); spot("Sign", 1230, 888, to=(1230, 896))
    for i, (x, y) in enumerate(((1350, 818), (1382, 822), (1414, 818))):
        spot("Queue", x, y, i)
    prop("scale", cx - 84, cy - 8, "tip", sort=cy + 15.5, upgrade="PreciseGrinder")
    for i in range(12):
        prop("wares", cx + (13 if i < 6 else 27) + 12 * i, cy - 32, frame=(i * 7) % 24, sort=cy + 1)
    prop("notice_board", 1086, 896, frame=0); spot("Board", 1086, 896, to=(1086, 908))
    prop("cafe_corner", 1550, 1034, "idle"); spot("Cat", 1568, 1026, to=(1562, 1042))
    prop("sign", 1610, 916, "market"); prop("sign", 1146, 950, "field"); prop("sign", 1420, 1076, "river"); prop("sign", 1546, 476, "forest"); prop("sign", 654, 470, "forest")
    # fields
    for i in range(15):
        x, y = 296 + (i % 5) * 70, 1206 + (i // 5) * 84
        prop("plot", x, y + 8, frame=0, flat=True); spot("Plot", x, y, i, to=(x, y + 10))
    row("fence", 216, 660, 1118, gaps=(420, 454)); row("fence", 216, 660, 1476, gaps=(420,))
    prop("scarecrow", 400, 1166, "sway"); prop("well", 706, 1236, "still"); spot("Well", 706, 1236, to=(706, 1246))
    prop("windpump", 756, 1240, "turn", upgrade="Sprinkler")
    for i in range(15):
        prop("sprinkler", 331 + (i % 5) * 70, 1206 + (i // 5) * 84, "spray", upgrade="Sprinkler")
    prop("hay", 184, 1200, frame=0); prop("hay", 176, 1226, frame=0); prop("hay", 196, 1390, frame=0); prop("crate", 676, 1164, frame=1); prop("barrel", 700, 1168); prop("crate", 672, 1420, frame=1)
    prop("sign", 690, 1330, "field"); prop("lantern", 664, 1276, "glow")
    # drying patio
    for i, x in enumerate((1236, 1330, 1424)):
        prop("drying_bed", x, 1336, frame=0); spot("Bed", x, 1336, i, to=(x, 1346))
    prop("rake_beetle", 1236, 1337, "walk", upgrade="AutoRake")
    prop("lantern", 1164, 1262, "glow"); prop("lantern", 1498, 1262, "glow"); prop("sack", 1192, 1276); prop("sack", 1208, 1282); prop("crate", 1466, 1274, frame=0)
    # river mill
    mx = round(river_x(1180)) - 84
    prop("water_mill", mx, 1180, "turn"); spot("Wash", mx - 26, 1180, to=(mx - 34, 1192))
    prop("bucket_ladder", mx - 62, 1170, "climb", sort=1181, upgrade="AutoMill")
    prop("lantern", mx - 136, 1184, "glow"); prop("crate", mx - 100, 1150, frame=1); prop("crate", mx - 122, 1156, frame=1); prop("barrel", mx - 112, 1172); prop("sign", 1690, 1262, "river")
    prop("boat", round(river_x(1060)) - 14, 1062, "bob", solid=False)
    # potter's bank
    prop("kiln", 1360, 1684, "cold"); spot("Kiln", 1360, 1684, to=(1360, 1696))
    prop("potters_wheel", 1450, 1690, "still"); spot("Wheel", 1450, 1690, to=(1450, 1702))
    prop("pot_shelf", 1516, 1662, frame=0); prop("woodpile", 1296, 1700, frame=0); prop("barrel", 1397, 1662); prop("crate", 1322, 1772, frame=0)
    prop("lantern", 1548, 1712, "glow"); prop("lantern", 1306, 1764, "glow"); prop("sign", 1556, 1610, "clay")
    # market village
    prop("house_blue", 2150, 660, "idle"); prop("house_red", 2282, 636, "idle"); prop("house_green", 2414, 660, "idle"); prop("house_red", 2120, 1000, "idle"); prop("house_blue", 2470, 1000, "idle")
    prop("stall", 2200, 772, "flutter"); spot("Market", 2200, 772, to=(2200, 784)); spot("Vendor", 2200, 743)
    prop("fountain", 2318, 846, "splash"); prop("crate", 2284, 726, frame=3); prop("crate", 2131, 752, frame=2); prop("barrel", 2130, 780); prop("crate", 2392, 708, frame=1); prop("barrel", 2370, 700)
    for x, y in ((2120, 856), (2452, 746), (2452, 868), (2210, 938), (2370, 938), (1976, 836), (1800, 836)):
        prop("lantern", x, y, "glow")
    bench(2250, 906); bench(2390, 900); prop("sign", 2004, 780, "market"); prop("sign", 2480, 836, "cafe"); prop("sign", 2316, 966, "wood")
    spot("Entrance", 2550, 802)
    # ruins on the way to the carpenter
    for x, y, kind in ((2120, 1090, 0), (2180, 1070, 1), (2350, 1080, 2), (2430, 1140, 0), (2470, 1090, 1), (2160, 1170, 1)):
        prop("ruin", x, y, frame=kind)
    # carpenter's clearing
    prop("workshop", 2270, 1360, frame=0); prop("workbench", 2262, 1382, frame=0); spot("Workbench", 2262, 1382, to=(2262, 1394))
    prop("woodpile", 2380, 1352, frame=0); prop("woodpile", 2390, 1374, frame=0); prop("woodpile", 2164, 1366, frame=0); prop("log", 2400, 1430, frame=0); prop("log", 2140, 1452, frame=0)
    for x, y in ((2430, 1330), (2450, 1396), (2100, 1330), (2360, 1480), (2090, 1470)):
        prop("stump", x, y, frame=0)
    prop("lantern", 2190, 1440, "glow"); prop("lantern", 2340, 1440, "glow"); prop("sign", 2070, 1384, "wood")
    prop("lantern", 1730, 1430, "glow"); prop("lantern", 1908, 1430, "glow"); prop("sign", 1660, 1456, "clay")
    # orchard in rows
    for r in range(4):
        for i in range(4):
            x, y = 850 + i * 100 + (r % 2) * 14, 1530 + r * 96
            if abs(x - 1004) > 34 and abs(x - (1076 if r == 0 else 0)) > 30:
                prop("blossom", x, y, "sway")
    prop("crate", 940, 1560, frame=1); prop("crate", 958, 1572, frame=1); prop("log", 880, 1650, frame=0); bench(1060, 1790); prop("lantern", 970, 1700, "glow")
    # pond, lookout, stone circle, birch walk
    bench(600, 1650); prop("log", 270, 1650, frame=0); prop("lantern", 640, 1650, "glow"); critters.extend([("duck", 400, 1736), ("duck", 470, 1750), ("duck", 440, 1722), ("duck", round(river_x(960)), 960)])
    bench(1000, 340); bench(1190, 330); bench(520, 1010)
    for i in range(6):
        a = math.tau * (i + 0.5) / 6
        prop("standing_stone", round(1190 + 78 * math.cos(a)), round(180 + 48 * math.sin(a)), "dark")
    spot("Stones", 1190, 180, to=(1190, 188))
    prop("log", 330, 960, frame=0); prop("stump", 560, 930, frame=0); prop("lantern", 440, 900, "glow"); prop("lantern", 590, 700, "glow"); prop("lantern", 1050, 780, "glow"); prop("lantern", 1700, 940, "glow")
    prop("lantern", 910, 1000, "glow"); prop("lantern", 1660, 1330, "glow"); prop("lantern", 1240, 1480, "glow"); prop("lantern", 2300, 1200, "glow"); prop("lantern", 2130, 1650, "glow")
    bench(1040, 1060)
    # wild coffee in the cloud forest
    for i, (x, y) in enumerate(((250, 200), (780, 130), (1330, 170), (1660, 140))):
        prop("wild_coffee", x, y, frame=0); spot("Wild", x, y, i, to=(x, y + 10))
    # bushes with a recipe page in them, in the order of HIDDEN in game.rs
    for i, (x, y) in enumerate(((2404, 1124), (1166, 1806), (930, 94), (326, 1866), (1290, 222), (2446, 1846))):
        prop("bush", x, y, "sway"); spot("Page", x, y, i, to=(x, y + 10))
    for x, y in ((420, 230), (700, 250), (1080, 120), (1560, 250), (1000, 130), (180, 300)):
        prop("mushrooms", x, y, "glow", solid=False)
    prop("waterfall", 1934, LIP + 56, "fall", solid=False, sort=0)
    critters.extend(("bird", x, y) for x, y in ((560, 800), (880, 780), (1060, 900), (1700, 780), (2240, 870), (2400, 860), (480, 1520), (1180, 1560), (900, 230), (2260, 1700), (1560, 1480), (1150, 1180)))


def quantise(value, colors, lo=0.25, hi=0.75):
    index = np.clip(((value - lo) / (hi - lo) * len(colors)).astype(int), 0, len(colors) - 1)
    return np.array([rgb(c) for c in colors], np.uint8)[index]


def paint():
    fine, mid, broad = noise(5, 1, 1), noise(26, 3, 3), noise(170, 7, 2)
    wobble = (noise(22, 11, 2) - 0.5) * 2
    img = quantise(broad * 0.55 + mid * 0.35 + fine * 0.1, GRASS[1:5], 0.3, 0.68)
    lip = LIP + np.round((noise(60, 21, 2) - 0.5) * 18)
    lip = np.repeat(lip[LIP:LIP + 1], H, axis=0)
    upper = Y < lip
    img[upper] = quantise(broad * 0.45 + mid * 0.4 + fine * 0.15, MOSS[1:5], 0.3, 0.7)[upper]
    bayer = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[Y.astype(int) % 4, X.astype(int) % 4] + 0.5) / 16

    def put(mask, colors):
        img[mask] = colors[mask] if isinstance(colors, np.ndarray) else rgb(colors)

    def patch(cx, cy, rx, ry, colors, strength=1.0):
        """Ground of another colour that frays out into the grass."""
        inside = (1 - np.hypot((X - cx) / rx, (Y - cy) / ry)) * 2.2 + wobble * 0.35
        put(np.clip(inside, 0, strength) > bayer, quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, colors, 0.3, 0.7))

    patch(330, 730, 230, 150, ["579b4e", "6bac55", "82bb5c", "98c866"])
    patch(960, 1030, 200, 230, ["5e9a4e", "74aa55", "8fba5c", "abcb68"])
    patch(1000, 1660, 230, 230, ["4f9150", "64a257", "7bb35f", "92c26a"])
    patch(470, 970, 330, 120, ["6d9a48", "86a94e", "a0b856", "bcc862"])
    patch(2240, 1740, 290, 170, ["6ba552", "83b55a", "9dc463", "b4d06e"])
    patch(2260, 1400, 230, 130, ["9c8a52", "b09a5c", "c4ab68", "d3bc78"], 0.72)
    patch(1650, 1780, 150, 130, ["9a6444", "a87150", "b57f5b", "c18d67"], 0.86)
    patch(2290, 1120, 240, 100, ["5f8f5c", "739c66", "88a873", "9db381"], 0.8)

    stamps = random.Random(5)
    for _ in range(30000):
        x, y = stamps.randrange(3, W - 4), stamps.randrange(3, H - 4)
        pal = MOSS if upper[y, x] else GRASS
        light = stamps.random() < 0.55
        c = rgb(pal[5 if light and stamps.random() < 0.35 else 4 if light else 1])
        for dx, dy in ((-1, -1), (0, 0), (1, -1), (0, -1)) if stamps.random() < 0.5 else ((-1, 0), (0, -1), (0, 0), (2, 0), (2, -1)):
            img[y + dy, x + dx] = c

    def bloom(x, y, c):
        if 3 < x < W - 4 and LIP + 40 < y < H - 4:
            img[y, x:x + 2] = c; img[y - 1, x:x + 2] = c; img[y + 1, x] = rgb(GRASS[1])

    for _ in range(2200):
        x, y = stamps.randrange(3, W - 4), stamps.randrange(LIP + 40, H - 4)
        if broad[y, x] > 0.5:
            bloom(x, y, rgb(stamps.choice(("fffaea", "ffe58a", "f0a3bb", "fbd0d6", "b9b4ea"))))
    # drifts of one colour each in the meadow, petals under the orchard, yellow leaves under the birches
    for k in range(26):
        cx, cy, c = stamps.randrange(810, 1120), stamps.randrange(860, 1220), rgb(("b9b4ea", "ffe58a", "f7a98a", "fffaea", "9d8fe0", "f0a3bb")[k % 6])
        for _ in range(90):
            bloom(round(stamps.gauss(cx, 26)), round(stamps.gauss(cy, 12)), c)
    for cx, cy, sx, sy, n, tones in ((1000, 1680, 110, 100, 1500, ("fbd0d6", "f0a3bb", "fff0ee")), (470, 980, 170, 60, 1100, ("f7c65c", "d9da74", "ea9a3e")), (2260, 1400, 110, 55, 700, ("f6d596", "e3ab68", "efcf9f"))):
        for _ in range(n):
            x, y = round(stamps.gauss(cx, sx)), round(stamps.gauss(cy, sy))
            if 2 < x < W - 3 and LIP + 40 < y < H - 3:
                img[y, x:x + stamps.randrange(1, 3)] = rgb(stamps.choice(tones))

    # dirt paths with a ragged grass edge
    path = np.min([line_distance(p) for p in PATHS], axis=0) - 11 + wobble * 4 + (fine - 0.5) * 3
    put(path < 2.2, GRASS[1]); put(path < 0.8, "dirt1")
    put(path < -0.6, quantise(mid * 0.5 + fine * 0.5, ["b98253", "c4905d", "cf9d68", "d9a972"], 0.3, 0.7))
    field = box_distance(*FIELD, 22) + wobble * 5 + (fine - 0.5) * 3
    put(field < 1.5, GRASS[1]); put(field < 0, "7a4b35"); put(field < -1.5, quantise(mid * 0.6 + fine * 0.4, ["8f5a3d", "9c6643", "a8714b"], 0.3, 0.7))
    dirt = (path < -3) | (field < -4)
    for _ in range(9000):
        x, y = stamps.randrange(2, W - 4), stamps.randrange(2, H - 4)
        if dirt[y, x] and dirt[y, x + 2]:
            c, d = stamps.choice((("efcf9f", "9c6643"), ("a19eac", "7b778c"), ("dcb27f", "a8714b")))
            img[y, x:x + 2] = rgb(c); img[y + 1, x:x + 2] = rgb(d)

    def flagstones(area, r, tones, joint, size=(17, 12), seed=1):
        d = box_distance(*area, r) + wobble * 1.5
        put(d < 1.5, GRASS[0]); put(d < 0, joint)
        rows = random.Random(seed)
        y = area[1]
        while y < area[3]:
            h, x = size[1] + rows.randrange(-2, 3), area[0] - rows.randrange(size[0])
            while x < area[2]:
                w, t = size[0] + rows.randrange(-5, 7), rows.randrange(len(tones) - 1)
                for j in range(y, y + h - 1):
                    for i in range(max(0, x), min(W, x + w - 1)):
                        corner = i in (x, x + w - 2) and j in (y, y + h - 2)
                        if d[j, i] < -1 and not corner:
                            worn = j == y + h - 2 and fine[j, i] > 0.4
                            img[j, i] = rgb(tones[t + 1] if j == y else (tones[t - 1] if t else joint) if worn else tones[t])
                x += w
            y += h
        cracks = (d < -2) & (noise(3, seed + 50, 1) > 0.86) & (mid > 0.52)
        put(cracks, GRASS[2])

    flagstones(TERRACE, 12, ["c9a98c", "d8bb9b", "e5ccaa", "f0dcbc"], "a1806f", seed=2)
    flagstones(PLAZA, 40, ["a99fa6", "b9b0b2", "c9c1bf", "dad3cc"], "7b778c", (13, 9), 4)
    flagstones(PATIO, 10, ["bfae9c", "cfbfa9", "dccfb8", "e9dfc9"], "93827c", (22, 15), 6)
    flagstones(YARD, 6, ["96493c", "a85543", "b5634c", "c47a5e"], "6e3530", (12, 7), 8)
    flagstones(POTTERY, 18, ["ad7c5c", "bb8a68", "c99a76", "d8ae8a"], "8a5a44", (15, 11), 9)
    sawdust = box_distance(*SAWDUST, 40) + wobble * 7 + (fine - 0.5) * 6
    put(sawdust < 0, quantise(mid * 0.4 + fine * 0.6, ["cf9d68", "dcb27f", "e8c795", "f1d8ad"], 0.3, 0.7))

    # cafe deck
    x0, y0, x1, y1 = DECK
    deck = (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
    tone = np.random.default_rng(3).integers(0, 3, (40, 12))
    row, shift = ((Y - y0) // 9).astype(int), (((Y - y0) // 9) % 2 * 38)
    col = ((X - x0 + shift) // 76).astype(int)
    plank = tone[np.clip(row, 0, 39), np.clip(col, 0, 11)]
    boards = np.array([rgb(c) for c in ("b06f42", "bb7a49", "c78652")], np.uint8)[plank]
    put(deck, boards); put(deck & ((Y - y0) % 9 == 8), "87502f"); put(deck & ((Y - y0) % 9 == 0), "d6985f")
    put(deck & ((X - x0 + shift) % 76 == 0), "87502f")
    grain = deck & (noise(4, 61, 1) > 0.8) & ((Y - y0) % 9 == 4)
    put(grain, "a2643b")
    put(deck & (Y < y0 + 8), np.array(img * 0.72, np.uint8)); put(deck & (Y >= y1 - 5), "6b3a2e"); put(deck & (Y == y1 - 5), "e3ab68")

    # cliff between forest and valley
    face = (Y >= lip) & (Y < lip + CLIFF)
    strata = noise(9, 31, 2) * 0.5 + np.repeat(noise(7, 33, 1)[:1], H, axis=0) * 0.3 + 0.2 * (1 - (Y - lip) / CLIFF)
    put(face, quantise(strata, ["565269", "6c6880", "7f7b8f", "97929f", "b0aab0"], 0.3, 0.7))
    put(face & (((Y - lip) + np.round(wobble * 3)) % 11 == 0), "4a4660")
    fringe = 3 + np.repeat(np.random.default_rng(8).integers(0, 5, (1, W // 2 + 1)), 2, axis=1)[:, :W]
    put((Y >= lip) & (Y < lip + fringe), MOSS[3]); put((Y >= lip) & (Y == lip + fringe), MOSS[1])
    shade = (Y >= lip + CLIFF) & (Y < lip + CLIFF + 7)
    put(shade, np.array(img * 0.72, np.uint8))
    put(face & (noise(14, 41, 2) > 0.62), MOSS[2])

    stairs = np.zeros((H, W), bool)
    for sx0, sy0, sx1, sy1 in STAIRS:
        one = (X >= sx0) & (X < sx1) & (Y >= sy0) & (Y < sy1)
        put(one, "c6c4c8"); put(one & ((Y - sy0) % 6 == 0), "e6e4de"); put(one & ((Y - sy0) % 6 >= 4), "7b778c")
        put(one & ((X < sx0 + 4) | (X >= sx1 - 4)), "7b778c"); put(one & ((X == sx0) | (X == sx1 - 1)), "39354a")
        stairs |= one

    # water
    pool = np.hypot(X - 1934, (Y - (LIP + 66)) * 1.5) - 74
    river = np.minimum(line_distance(RIVER) - RIVER_WIDTH, pool)
    ponds = np.min([(np.hypot((X - x) / rx, (Y - y) / ry) - 1) * ry for x, y, rx, ry in PONDS], axis=0)
    water = np.minimum(river, ponds) + wobble * 4
    water = np.where(face & (water > -14), 9, water)
    put((water < 9) & ~face, quantise(mid * 0.5 + fine * 0.5, ["cf9d68", "dcb27f", "e8c795"], 0.3, 0.7)); put((water >= 8) & (water < 9) & ~face, GRASS[1])
    put(water < 2, "b98253"); put(water < 0, "93d3d6")
    depth = np.clip(-water / 30, 0, 1) + (mid - 0.5) * 0.35
    put(water < -2, quantise(depth, ["5cb0c4", "4a9fb9", "3a8bab", "327d9f"], 0.0, 0.85))
    glint = (water < -5) & (noise(7, 71, 1) > 0.72) & ((Y + np.round(wobble * 2)) % 6 == 0); put(glint, "7cc4d0")
    put((water < -6) & (noise(9, 73, 1) > 0.88), "327d9f")

    dry = stairs.copy()
    for x0, y0, x1, y1 in BRIDGES:
        deck = (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
        put((X >= x0 + 6) & (X < x1 - 6) & (Y >= y1) & (Y < y1 + 7) & (water < 0), "1f4a6e")
        plank = ((X - x0) // 8).astype(int)
        put(deck, np.array([rgb(c) for c in ("b5774a", "c4804a", "cd8d57")], np.uint8)[(plank * 7) % 3])
        put(deck & ((X - x0) % 8 == 7), "6b3a2e"); put(deck & ((X - x0) % 8 == 0), "e3ab68")
        for y in (y0, y1 - 5):
            put(deck & (Y >= y) & (Y < y + 5), "96573a"); put(deck & (Y == y), "f6d596"); put(deck & (Y == y + 4), "3f2229")
        dry |= deck
    for x, y in STEPS:
        for grow, dy, c in ((1.16, 3, "1f4a6e"), (1, 1, "7b778c"), (1, -1, "c6c4c8"), (0.7, -2, "e6e4de")):
            put(np.hypot((X - x) / (9 * grow), (Y - y - dy) / (6 * grow)) < 1, c)
    first, last = STEPS[0], STEPS[-1]
    dry |= (X > first[0] - 14) & (X < last[0] + 14) & (abs(Y - first[1]) < 12)

    return img, ((water < 1) | face) & ~dry, water, path, field


def scatter(img, water, path, field, solid):
    """Finds, trees and undergrowth wherever nothing else happens."""
    places = (DECK, TERRACE, PATIO, PLAZA, FIELD, YARD, POTTERY, SAWDUST, *STAIRS)
    busy = [(a[0] - 14, a[1] - 14, a[2] + 14, a[3] + 14) for a in places]
    busy += [(140, 440, 560, 800), (756, 500, 910, 690), (1190, 540, 1570, 740), (1120, 850, 1640, 1070), (1690, 1080, 1850, 1200), (2060, 520, 2500, 980), (2080, 1050, 2490, 1180), (2190, 1240, 2350, 1400),
             (1640, 1420, 1700, 1470), (1590, 1690, 1720, 1870), (2030, 1610, 2460, 1860), (820, 850, 1100, 1210), (810, 1440, 1190, 1850), (1095, 110, 1285, 270), (650, 1200, 740, 1260)]
    # forest thickets between the places
    cells = {}

    def take(x, y, r):
        cells.setdefault((x // 64, y // 64), []).append((x, y, r))

    for p in props:
        if not p.get("flat"):
            take(p["x"], p["y"], 26)
    for s in spots:
        take(s["standX"], s["standY"], 26)

    def clear(x, y, r):
        return all(math.hypot(x - tx, (y - ty) * 1.4) > r + tr for i in (-1, 0, 1) for j in (-1, 0, 1) for tx, ty, tr in cells.get((x // 64 + i, y // 64 + j), ()))

    def free(x, y, r, gap, roomy=False):
        if not (8 <= x < W - 8 and 24 <= y < H - 4) or LIP - 16 < y < LIP + CLIFF + 14:
            return False
        if water[y, x] < 12 or path[y, x] < gap or field[y, x] < gap:
            return False
        return (roomy or not any(a <= x <= c and b <= y <= d for a, b, c, d in busy)) and clear(x, y, r)

    counts = 0
    spread = random.Random(77)
    named = {a[0]: a[2:] for a in AREAS}
    named["Cloud Forest"] = (0, 0, 1830, LIP)  # nobody gets across the river up there
    wanted = [(item, spread_in(spread, named[area])) for area, finds in FORAGE.items() for item, n in finds for _ in range(n)]
    for item, pick in wanted:
        for _ in range(400):
            x, y = pick()
            clearing = not any(a[0] - 6 <= x <= a[2] + 6 and a[1] - 6 <= y <= a[3] + 12 for a in places)
            if clearing and free(x, y, 22, 6, roomy=True):
                spot("Forage", x, y, counts, item=item); take(x, y, 24); counts += 1
                break
        else:
            raise SystemExit(f"no room for {item}")
    for item, x, y in CLAY:
        spot("Forage", x, y, counts, item=item); take(x, y, 24); counts += 1

    keep = (path < 2) | (field < 0) | (ponds_at(water) & (X < 700)) | (water < -26)
    for x0, y0, x1, y1 in (*places, (262, 500, 402, 670), (766, 512, 904, 670), (1206, 552, 1554, 730), (1690, 1080, 1850, 1190), (2060, 530, 2480, 780), (2190, 1240, 2350, 1390), (684, 1176, 728, 1242), (1320, 1590, 1400, 1690), (2060, 880, 2520, 1006), (1110, 120, 1270, 240)):
        keep |= (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
    for s in spots:
        keep[max(0, s["y"] - 40):s["y"] + 12, max(0, s["x"] - 26):s["x"] + 26] = True
    total = np.pad(np.cumsum(np.cumsum(keep, axis=0, dtype=np.int64), axis=1), ((1, 0), (1, 0)))

    def hides(x, y, tall):
        x0, x1, y0, y1 = max(0, x - 28), min(W, x + 28), max(0, y - tall), max(1, y - 14)
        return (total[y1, x1] - total[y0, x1] - total[y1, x0] + total[y0, x0]) > 0.05 * (x1 - x0) * (y1 - y0)

    def trees_at(x, y):
        if y < LIP:
            return ("pine", "pine", "oak", "pine"), 1.0
        if 180 < x < 780 and 860 < y < 1100:
            return ("birch_tree",), 0.85
        if x > 1960:
            return ("maple", "maple", "oak", "pine", "birch_tree"), 0.8 if y < 1240 or y > 1520 else 0.6
        if y > 1480:
            return ("oak", "birch", "maple", "oak"), 0.75
        return ("oak", "birch", "blossom", "oak", "birch_tree"), 0.6

    thick = noise(150, 301, 2)
    for _ in range(26000):
        x, y = rnd.randrange(8, W - 8), rnd.randrange(24, H - 5)
        edge = min(x, W - x, (H - y) * 1.2)
        kinds, density = trees_at(x, y)
        if y > LIP and edge > 90 and rnd.random() > density * max(0.0, (thick[y, x] - 0.4) * 4):
            continue
        kind = rnd.choice(kinds)
        r = 17 if y < LIP else 19
        if free(x, y, r, 16) and not hides(x, y, 92 if kind == "pine" else 84):
            prop(kind, x, y, "sway"); take(x, y, r)
    for kind, count, r, tag, tries in (("bush", 150, 13, "sway", 5000), ("rock", 90, 12, None, 4000), ("stump", 14, 11, None, 1500), ("log", 9, 24, None, 1500)):
        for _ in range(tries):
            x, y = rnd.randrange(12, W - 12), rnd.randrange(30, H - 4)
            if count and free(x, y, r, 9):
                prop(kind, x, y, tag, None if tag else rnd.randrange(3) if kind == "rock" else 0); take(x, y, r); count -= 1
    meadow, tufts = noise(90, 91, 2), 0
    for _ in range(16000):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(30, H - 5)
        flowery = 800 < x < 1120 and 830 < y < 1230 or 2030 < x < 2460 and 1610 < y < 1860
        built = any(a[0] - 4 <= x <= a[2] + 4 and a[1] - 4 <= y <= a[3] + 10 for a in places)
        if tufts < 1100 and not built and free(x, y, 3 if flowery else 5, 3, roomy=True):
            tag = "grass" if not flowery and (meadow[y, x] < 0.46 or y < LIP) else rnd.choice(("daisy", "poppy", "bell", "wheat", "daisy"))
            prop("tuft", x, y, tag, solid=False); take(x, y, 6); tufts += 1
    for _ in range(4000):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(LIP + 50, H - 5)
        if 1 < water[y, x] < 7 and path[y, x] > 14 and clear(x, y, 14):
            prop("reeds", x, y, "sway", solid=False); take(x, y, 8)
    ripples = 0
    for _ in range(4000):
        x, y = rnd.randrange(30, W - 30), rnd.randrange(20, H - 10)
        crossing = any(a[1] - 20 < y < a[3] + 26 for a in BRIDGES) or abs(y - 1660) < 30 or LIP - 6 < y < LIP + 60
        if water[y, x] < -20 and not crossing and clear(x, y, 26):
            if water[y, x] > -34 and y > LIP and rnd.random() < 0.35:
                prop("lily", x, y, "bob", solid=False, flat=True)
            else:
                prop("ripple", x, y, "abc"[ripples % 3], solid=False, flat=True); ripples += 1
            take(x, y, 8)


def spread_in(spread, area):
    x0, y0, x1, y1 = area
    return lambda: (spread.randrange(x0 + 20, x1 - 20), spread.randrange(max(50, y0 + 20), y1 - 16))


def ponds_at(water):
    return water < 0


def collision(ground):
    grid = ground.copy()
    for x0, y0, x1, y1 in filter(None, blocks):
        cols, lines = ((round(a / CELL), max(round(a / CELL) + 1, round(b / CELL))) for a, b in ((x0, x1), (y0, y1)))
        grid[max(0, lines[0]):lines[1], max(0, cols[0]):cols[1]] = True
    grid[:3] = True; grid[-1:] = True; grid[:, :1] = True; grid[:, -1:] = True
    return grid


def tight_gaps(grid):
    """Openings that look like a way through but are too narrow for a body, which is a bit more than two cells wide."""
    room = ndimage.binary_opening(~grid, np.ones((1, 3), bool))
    gaps, _ = ndimage.label(~grid & ~room)
    for i, where in enumerate(ndimage.find_objects(gaps), 1):
        around = tuple(slice(max(0, s.start - 1), s.stop + 1) for s in where)
        touching = ndimage.binary_dilation(gaps[around] == i) & room[around]
        if ndimage.label(touching, np.ones((3, 3)))[1] > 1:
            yield (where[1].start * CELL, where[0].start * CELL, where[1].stop * CELL, where[0].stop * CELL)


def clear_ways(ground):
    """Takes away scattered trees and stones until every gap is wide enough, and reports what is left."""
    while True:
        removed = set()
        for gap in tight_gaps(collision(ground)):
            beside = [i for i, b in enumerate(blocks) if b and b[0] < gap[2] + 5 and b[2] > gap[0] - 5 and b[1] < gap[3] + 5 and b[3] > gap[1] - 5]
            loose = [i for i in beside if owners.get(i) is not None and id(owners[i]) in scattered]
            if loose:
                removed.add(loose[-1])
        if not removed:
            break
        for i in removed:
            props.remove(owners[i])
            blocks[i] = None
    return list(tight_gaps(collision(ground)))


def rows(grid, path, field):
    """One letter per cell: # wall, : dirt, = stone, _ wood, . grass."""
    out = np.full(grid.shape, ".")
    middle = (slice(CELL // 2, None, CELL), slice(CELL // 2, None, CELL))
    out[(path < 0)[middle] | (field < 0)[middle]] = ":"
    for letter, areas in (("=", (TERRACE, PATIO, PLAZA, YARD, POTTERY, *STAIRS)), ("_", (DECK, *BRIDGES))):
        for x0, y0, x1, y1 in areas:
            out[y0 // CELL:y1 // CELL, x0 // CELL:x1 // CELL] = letter
    out[grid] = "#"
    return ["".join(row) for row in out]


def preview(img, grid, out, show_grid=False):
    im = Image.fromarray(img).convert("RGBA")
    if show_grid:
        o = np.zeros((H, W, 4), np.uint8); o[np.kron(grid, np.ones((CELL, CELL), bool))] = (255, 0, 60, 110)
        im.alpha_composite(Image.fromarray(o))
    sheets = json.loads((ROOT / "assets" / "sheets.json").read_text())
    cut = {}

    def sprite(sheet, frame):
        if (sheet, frame) not in cut:
            w, h = sheets[sheet]["width"], sheets[sheet]["height"]
            cut[sheet, frame] = Image.open(ROOT / "assets" / f"{sheet}.png").convert("RGBA").crop((frame * w, 0, (frame + 1) * w, h))
        return cut[sheet, frame]

    finds = [{"sheet": "forage", "tag": s["item"], "x": s["x"], "y": s["y"]} for s in spots if s["kind"] == "Forage"]
    animals = [{"sheet": k, "frame": 0, "x": x, "y": y} for k, x, y in critters]
    for p in sorted(props + finds + animals, key=lambda p: (not p.get("flat", False), p.get("sort", p["y"]))):
        if out is None and "upgrade" in p:
            continue
        s = sprite(p["sheet"], sheets[p["sheet"]]["tags"][p["tag"]][0] if "tag" in p else p.get("frame", 0))
        im.paste(s, (p["x"] - s.width // 2, p["y"] - s.height), s)
    im = im.convert("RGB")
    if out:
        im.save(out)
    else:
        im.resize((W // 4, H // 4), Image.BOX).save(ROOT / "assets" / "map.png")


if __name__ == "__main__":
    img, solid, water, path, field = paint()
    layout()
    planned = {id(p) for p in props}
    scatter(img, water, path, field, solid)
    scattered = {id(p) for p in props} - planned
    ground = solid.reshape(H // CELL, CELL, W // CELL, CELL).mean(axis=(1, 3)) > 0.5
    for gap in clear_ways(ground):
        print("narrow gap at", gap)
    grid = collision(ground)
    Image.fromarray(img).save(ROOT / "assets" / "ground.png")
    lights = [[p["x"], p["y"] - 44, 58] for p in props if p["sheet"] == "lantern"]
    cx, cy = CAFE
    lights += [[cx - 121, cy - 103, 54], [cx + 121, cy - 103, 54], [cx, cy + 50, 130], [303, 614, 40], [369, 614, 40], [824, 626, 48], [2200, 732, 60], [2270, 1320, 70]]
    lights += [[p["x"] + (19 if p["sheet"] != "house_green" else -19), p["y"] - 30, 36] for p in props if p["sheet"].startswith("house")]
    (ROOT / "assets" / "world.json").write_text(json.dumps({
        "width": W, "height": H, "cell": CELL, "walls": rows(grid, path, field),
        "props": props, "spots": spots, "lights": lights, "critters": critters,
        "areas": [{"name": n, "ambience": a, "rect": r} for n, a, *r in AREAS]}, separators=(",", ":")))
    print(len(props), "props", len(spots), "spots", len(lights), "lights")
    preview(img, grid, None)
    if len(sys.argv) > 1:
        preview(img, grid, sys.argv[1], "grid" in sys.argv)
