"""The valley: paints assets/ground.png and writes assets/world.json (props, collision, spots).

Usage: world.py [preview.png]
"""
import json
import math
import os
import random
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from types import SimpleNamespace

# Big arrays come and go here. Without this, giving the memory back each time takes longer than the painting.
if "MALLOC_TOP_PAD_" not in os.environ:
    os.environ |= {"MALLOC_MMAP_THRESHOLD_": "4000000000", "MALLOC_TRIM_THRESHOLD_": "8000000000", "MALLOC_TOP_PAD_": "200000000"}
    os.execv(sys.executable, [sys.executable, *sys.argv])

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

import home
import joins
from nature import FALL
from px import RAMPS, rgb

ROOT = Path(__file__).resolve().parent.parent
W, H, CELL = 2560, 2560, 4
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)
GRASS = ["2f6645", "417c49", "57934d", "6da552", "87b85a", "a9cc68"]
MOSS = ["1f4a44", "2a5c4b", "377052", "478358", "5f9a5f", "84b56c"]


CREW = ThreadPoolExecutor(8)
BANDS = [slice(k * H // 8, (k + 1) * H // 8) for k in range(8)]


def noise(scale, seed, octaves=2):
    out, total = np.zeros((H, W), np.float32), 0
    for o in range(octaves):
        s = scale / 2 ** o
        grid = np.random.default_rng(seed + o).random((int(H / s) + 3, int(W / s) + 3)).astype(np.float32)
        gx, gy = X[0] / s, Y[:, :1] / s
        ix, iy = gx.astype(int), gy[:, 0].astype(int)
        fx, fy = gx - ix, gy - iy[:, None]
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

        def add(band):
            lines = grid[iy[band]] * (1 - fy[band]) + grid[iy[band] + 1] * fy[band]
            out[band] += (lines[:, ix] * (1 - fx) + lines[:, ix + 1] * fx) / 2 ** o

        list(CREW.map(add, BANDS))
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


def along_line(points, reach=40):
    """Distance to a line of points, and how far along the line the closest one is."""
    d, along, gone = np.full((H, W), 1e9, np.float32), np.zeros((H, W), np.float32), 0
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        dx, dy = x1 - x0, y1 - y0
        step = math.hypot(dx, dy)
        near = (slice(max(0, int(min(y0, y1) - reach)), int(max(y0, y1) + reach)), slice(max(0, int(min(x0, x1) - reach)), int(max(x0, x1) + reach)))
        t = np.clip(((X[near] - x0) * dx + (Y[near] - y0) * dy) / max(1e-6, step * step), 0, 1)
        far = np.hypot(X[near] - x0 - t * dx, Y[near] - y0 - t * dy)
        closer = far < d[near]
        d[near] = np.where(closer, far, d[near])
        along[near] = np.where(closer, gone + t * step, along[near])
        gone += step
    return d, along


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

RIVER = smooth([(1930, -20), (1900, 130), (1915, 280), (1960, 420), (1905, 560), (1870, 700), (1900, 850), (1875, 1000), (1905, 1140), (1870, 1290), (1800, 1430), (1820, 1580), (1770, 1720), (1750, 1960), (1800, 2120), (1858, 2280), (1830, 2430), (1800, 2590)])
BROOK = smooth([(782, 1868), (770, 1950), (810, 2040), (846, 2140), (812, 2240), (836, 2340), (806, 2450), (826, 2590)])
RIVER_WIDTH = 44
LIP = 380
CLIFF = 36


def river_x(y):
    return next(x0 + (x1 - x0) * (y - y0) / (y1 - y0) for (x0, y0), (x1, y1) in zip(RIVER, RIVER[1:]) if y0 <= y < y1)


# The river breaks off at the cliff and goes on below it.
FALL_X = round(river_x(LIP))
FALL_HALF = 42


# name, sound of the place, left, top, right, bottom
AREAS = [
    ("Cloud Forest", "forest", 0, 0, W, LIP + 10), ("Home Hollow", "garden", 110, 430, 570, 850), ("Roasting Yard", "garden", 680, 460, 1020, 800),
    ("Your Cafe", "cafe", 1130, 540, 1640, 1080), ("Market Village", "village", 2010, 540, 2560, 1010), ("Birch Walk", "forest", 190, 870, 760, 1090),
    ("Flower Meadow", "meadow", 800, 830, 1110, 1230), ("Coffee Fields", "meadow", 140, 1110, 760, 1500), ("Sun Patio", "meadow", 1150, 1200, 1520, 1420),
    ("River Mill", "river", 1640, 1060, 1960, 1290), ("Blossom Orchard", "garden", 800, 1450, 1190, 1880), ("Duck Pond", "river", 200, 1550, 700, 1900),
    ("Potter's Bank", "river", 1260, 1530, 1770, 1900), ("Old Ruins", "forest", 2040, 1030, 2500, 1220), ("Carpenter's Clearing", "garden", 2030, 1250, 2520, 1530),
    ("Quiet Clearing", "meadow", 1960, 1590, 2520, 1890), ("Heather Moor", "meadow", 60, 1980, 740, 2500), ("Whispering Timber", "forest", 880, 1970, 1720, 2520),
    ("Copper Hollow", "garden", 1950, 2000, 2520, 2500),
]
# Every way looks like what goes along it. The first number is half its width.
#   road: paved, between the cafe and the village   old: the same, long forgotten   track: two ruts for carts   gravel: from the quarry
#   steps: flat stones in the lawn   foot: trodden grass   trail: needles and roots   sand: along water and over the moor   planks: over wet ground
WAYS = {
    "road": (13, "=", [
        [(960, 735), (1080, 830), (1180, 930)],
        [(1384, 1030), (1384, 1130), (1350, 1240)],
        [(1580, 960), (1690, 900), (1780, 815), (1850, 800)],
        [(1940, 800), (2060, 806), (2160, 800)],
        [(2440, 800), (2500, 806), (2580, 800)],
    ]),
    "old": (12, "=", [
        [(2290, 940), (2264, 1000), (2264, 1080), (2280, 1140), (2252, 1240), (2260, 1340)],
        [(2150, 1112), (2268, 1106), (2404, 1112)],
    ]),
    "track": (12, ":", [
        [(640, 1300), (800, 1290), (950, 1240), (1080, 1290), (1190, 1316)],
        [(800, 706), (850, 850), (980, 960), (950, 1100), (950, 1240)],
        [(1480, 1310), (1600, 1290), (1700, 1220), (1790, 1180)],
        [(2180, 1390), (2020, 1410), (1860, 1398)],
        [(1760, 1398), (1640, 1420), (1560, 1340), (1470, 1326)],
        [(1640, 1420), (1610, 1540), (1530, 1640), (1470, 1700)],
        [(1300, 2290), (1470, 2324), (1640, 2300), (1790, 2290)],
    ]),
    "gravel": (12, ":", [
        [(1920, 2290), (1980, 2290), (2050, 2262), (2150, 2246), (2280, 2236), (2390, 2236)],
        [(2070, 1970), (1980, 2080), (1950, 2200), (1970, 2290)],
    ]),
    "steps": (8, "=", [
        [(330, 656), (336, 690), (380, 716), (440, 728), (540, 736)],
        [(336, 690), (290, 700), (228, 742)],
    ]),
    "foot": (8, ":", [
        [(540, 736), (620, 735), (720, 712), (800, 706)],
        [(622, 414), (606, 560), (620, 735)],
        [(1502, 414), (1610, 500), (1660, 660), (1640, 850), (1580, 950)],
        [(400, 720), (390, 850), (470, 950), (420, 1050), (440, 1140)],
        [(1180, 960), (1070, 990), (980, 960)],
        [(1250, 1400), (1200, 1490), (1080, 1550), (1000, 1620), (1010, 1760), (1034, 1880)],
        [(1040, 1590), (1200, 1660), (1340, 1710)],
        [(1000, 1640), (850, 1700), (690, 1690)],
        [(420, 1430), (430, 1530), (540, 1600), (690, 1690)],
        [(2260, 1470), (2190, 1570), (2180, 1680), (1860, 1660)],
        [(2180, 1680), (2226, 1790), (2180, 1890), (2070, 1970)],
        [(1700, 1660), (1600, 1650), (1530, 1650)],
    ]),
    "trail": (7, ".", [
        [(622, 372), (620, 290), (480, 270), (300, 215)],
        [(620, 290), (760, 180), (960, 210), (1180, 262), (1400, 240), (1502, 330), (1502, 372)],
        [(1400, 240), (1560, 170), (1690, 190), (1800, 260)],
        [(1034, 1880), (1060, 2000), (1130, 2110), (1220, 2210), (1300, 2290)],
        [(1430, 1770), (1446, 1900), (1480, 2030), (1420, 2160), (1300, 2290)],
        [(850, 2234), (900, 2232), (1010, 2262), (1150, 2296), (1300, 2290)],
        [(1300, 2290), (1250, 2400), (1110, 2450), (970, 2390), (1010, 2262)],
        [(1470, 2324), (1540, 2430), (1640, 2470), (1730, 2440)],
        [(2180, 1680), (2350, 1770), (2450, 1890), (2520, 2030), (2520, 2170), (2470, 2262), (2390, 2236)],
    ]),
    "sand": (8, ":", [
        [(1790, 1180), (1750, 1050), (1740, 930), (1700, 893)],
        [(1500, 1730), (1600, 1770), (1690, 1800)],
        [(690, 1690), (650, 1820), (560, 1920)],
        [(430, 1530), (270, 1600), (150, 1740), (170, 1900)],
        [(490, 2030), (470, 2130)],
        [(290, 2030), (470, 2130)],
        [(470, 2130), (600, 2200), (740, 2226), (800, 2234)],
        [(470, 2130), (320, 2160), (236, 2270), (270, 2390)],
        [(590, 2390), (670, 2214)],
    ]),
    "planks": (9, "_", [
        [(560, 1920), (520, 1976), (490, 2030)],
        [(170, 1900), (220, 1970), (290, 2030)],
        [(270, 2390), (420, 2430), (590, 2390)],
        [(440, 2356), (440, 2430)],
    ]),
}
CAFE = (1380, 722)
DECK = (1208, 720, 1552, 860)
TERRACE = (1166, 860, 1594, 1046)
PATIO = (1170, 1240, 1490, 1402)
PLAZA = (2110, 690, 2460, 950)
YARD = (704, 632, 960, 772)
POTTERY = (1310, 1650, 1540, 1780)
FIELD = (226, 1136, 652, 1450)
SAWDUST = (2140, 1330, 2400, 1470)
CAMP = (1190, 2236, 1410, 2352)
BRIDGES = {(1812, 776, 1964, 822): "arch", (1742, 1376, 1894, 1420): "log", (1776, 2268, 1936, 2314): "iron"}
STAIRS = {(600, 366, 644, 420): "stone", (1480, 366, 1524, 420): "stone", (2270, 2274, 2310, 2326): "log"}
PONDS = [(440, 1740, 118, 62), (420, 130, 86, 38), (782, 1862, 24, 13)]
SPRING = (440, 2286, 104, 54)
POOL = (2350, 2392, 40, 15)
QUARRY = (2236, 2262, 240, 214)  # middle and half size of the hole
PIT = (2290, 2360, 136, 76)
RAILS = smooth([(2196, 2112), (2196, 2146), (2226, 2176), (2290, 2182), (2400, 2182)])
STEPS = [(round(river_x(1660)) - 48 + i * 19, 1660 + (3 if i % 2 else -3)) for i in range(6)]

# The foot of everything that stands in the way: left, right, depth. It ends a little inside the picture, so that passing by is easy.
# Several feet are full rectangles, and a list has one foot for each frame.
SOLID = {
    "oak": (-6, 6, 6), "birch": (-5, 5, 5), "birch_tree": (-5, 5, 5), "blossom": (-6, 6, 6), "maple": (-6, 6, 6), "pine": (-5, 5, 5), "fruit_tree": (-5, 5, 5),
    "moor_pine": (-5, 5, 5), "poplar": (-5, 5, 5), "cypress": (-5, 5, 5), "snag": (-6, 6, 5), "willow": (-9, 9, 7), "hollow_oak": (-23, 23, 13), "swing": (-18, -6, 6),
    "cedar": (-12, 12, 9), "timber": (-12, 12, 9), "ironbark": (-12, 12, 9), "moonwood": (-12, 12, 9), "wild_coffee": (-12, 12, 8), "bush": (-13, 13, 9),
    "stump": (-11, 11, 9), "axe_stump": (-11, 11, 9), "log": (-20, 20, 9), "giant_log": (-52, 46, 16), "mushrooms": (-7, 8, 5),
    "rock": [(-9, 12, 8), (-11, 11, 9), (-8, 8, 6)], "boulder": [(-14, 17, 12), (-23, 25, 14), (-12, 18, 10)], "slab": [(-17, 18, 11), (-14, 14, 9), (-18, 23, 11)],
    "copper_rock": [(-13, 14, 10), (-10, 11, 8)], "ore_rock": (-15, 20, 14), "iron_rock": (-15, 20, 14), "sky_rock": (-15, 20, 14), "crystal": (-14, 14, 9), "cairn": (-10, 10, 8),
    "standing_stone": (-9, 9, 7), "stone_lantern": (-6, 6, 5),
    "cottage": (-56, 56, 52), "house_blue": (-48, 48, 44), "house_green": (-48, 48, 44), "house_red": (-48, 48, 44), "roast_shed": (-58, 58, 40), "water_mill": (-54, 54, 14), "workshop": (-68, 68, 12),
    "cafe_wall": (-166, 166, 40), "counter": (-92, 92, 26), "back_bar": (-56, 56, 12), "cafe_corner": (-28, 28, 10), "stall": (-60, 60, 26), "coop": (-26, 26, 20), "tent": (-40, 40, 28),
    "barrel": (-10, 10, 8), "crate": (-11, 11, 9), "sack": (-8, 9, 7), "hay": (-16, 16, 12), "woodpile": (-26, 26, 9), "store_chest": (-15, 15, 10), "cart": (-23, 34, 10), "minecart": (-17, 17, 8),
    "lantern": (-2, 2, 3), "sign": (-3, 3, 3), "fence": (-17, 17, 3), "mailbox": (-3, 3, 3), "birdhouse": (-3, 3, 3), "scarecrow": (-3, 3, 3), "chalkboard": (-10, 10, 5), "notice_board": (-22, 22, 6),
    "roaster": (-21, 18, 14), "kiln": (-30, 30, 24), "forge": (-42, 34, 16), "potters_wheel": (-20, 20, 14), "pot_shelf": (-30, 30, 8), "workbench": (-30, 30, 12), "sawbuck": (-28, 28, 7),
    "veg_bed": (-28, 28, 16), "beehives": (-31, 31, 7), "well": (-18, 20, 15), "fountain": (-33, 33, 24), "old_bench": (-20, 20, 7), "campfire": (-16, 16, 10), "shrine": (-15, 15, 8), "easel": (-13, 20, 6),
    "crane": (-34, 18, 8), "windpump": (-22, 28, 11), "sprinkler": (-6, 6, 5), "bucket_ladder": (-22, 21, 8), "boat": (-24, 24, 10), "angler": (-21, 18, 6),
}
SEVERAL = {
    "arch": [(-58, -5, -50, 0), (50, -5, 58, 0)], "hammock": [(-44, -5, 44, 0)], "laundry": [(-44, -4, -38, 0), (38, -4, 44, 0)],
    "picnic": [(-1, -29, 13, -19)],
}
RUINS = [[(-12, -8, 12, 0)], [(-12, -8, 12, 0)], [(-29, -8, -15, 0), (14, -8, 29, 0)]]
# Plants that give way, things that hang or stand on something else, and what has its walls elsewhere.
BUILT = {name for name in list(SOLID)[list(SOLID).index("cottage"):] if name not in joins.AFLOAT} | {"stone_lantern", "laundry", "hammock"}
FOOTLESS = {"cottage_door", "skirt", "fern", "heather", "reeds", "tuft", "light_shaft", "waterfall", "spring_steam", "spring_veil", "balloon", "espresso_machine", "grinder", "scale", "wares", "rake_beetle",
            "cafe_front", "drying_bed", "mine_mouth"}
FORAGE = {  # what grows where: item, how many, area
    "Birch Walk": (("wood", 5), ("berry", 2)), "Flower Meadow": (("flower", 7),), "Blossom Orchard": (("flower", 2), ("wood", 2)), "Old Ruins": (("stone", 5),),
    "Cloud Forest": (("glowcap", 6), ("wood", 2), ("stone", 2)), "Carpenter's Clearing": (("wood", 4),), "Quiet Clearing": (("berry", 5), ("flower", 2)),
    "Duck Pond": (("stone", 3), ("berry", 2)), "Home Hollow": (("flower", 2),), "River Mill": (("stone", 2),),
}
FAR_FORAGE = {"Whispering Timber": (("wood", 6), ("glowcap", 4), ("berry", 2)), "Copper Hollow": (("stone", 6),), "Heather Moor": (("flower", 5), ("berry", 4), ("stone", 2))}
CLAY = [("clay", 1640, 1720), ("clay", 1680, 1776), ("clay", 1624, 1800), ("clay", 1664, 1850), ("kaolin", 1760, 236), ("kaolin", 1836, 300), ("kaolin", 1812, 470)]
# What grows and lies where. A place is an ellipse or a line of points with a width; beyond it everything thins out slowly and mixes with the neighbours.
# ground: four tones of grass. The numbers are shares. few: how many trees stand there, 1 is a dense wood.
# stones: how many lie there, 0 to 1. carpet: how much low green covers the open ground. Nothing at all grows wild in the orchard.
BIOMES = {
    "dale": dict(ground=["417c49", "57934d", "6da552", "87b85a"], trees={"oak": 5, "birch": 2}, few=0.45,
                 under={"bush": 1}, floor={"clover": 1}, tufts=("grass", "grass", "grass", "daisy")),
    "hollow": dict(at=[(330, 670, 230, 160)], ground=["4f9150", "64a857", "7fba5e", "98cb6a"], trees={"oak": 3, "fruit_tree": 2}, few=0.25,
                   under={"bush": 1}, floor={"clover": 1}, tufts=("grass", "daisy", "daisy")),
    "birches": dict(at=[(470, 975, 290, 90)], ground=["6d9a48", "86a94e", "a0b856", "bcc862"], trees={"birch_tree": 6, "birch": 1}, few=0.95,
                    under={"fern:rust": 3, "bush": 1}, carpet=0.3, floor={"leaves": 1}, tufts=("grass", "wheat", "wheat")),
    "meadow": dict(at=[(955, 1030, 170, 190)], ground=["5e9a4e", "74aa55", "8fba5c", "abcb68"], trees={"oak": 1}, few=0,
                   under={"bush": 1}, floor={"clover": 1}, tufts=("daisy", "poppy", "bell", "wheat")),
    "fields": dict(at=[(440, 1300, 300, 190)], ground=["6d9a48", "83a84f", "9bb655", "b4c460"], trees={"oak": 2, "poplar": 2}, few=0.12,
                   under={"bush": 1}, floor={"clover": 1}, tufts=("wheat", "wheat", "grass", "poppy")),
    "court": dict(at=[(1360, 820, 260, 220), (1330, 1320, 210, 100), (840, 650, 150, 110)], ground=["4d9150", "62a455", "79b35a", "93c465"], trees={"oak": 3, "blossom": 1}, few=0.2,
                  under={"bush": 1}, floor={"clover": 1}, tufts=("grass", "grass", "daisy")),
    "orchard": dict(at=[(1000, 1660, 200, 200)], ground=["4f9150", "64a257", "7bb35f", "92c26a"], trees={"blossom": 1}, few=0,
                    under={"bush": 1}, floor={"clover": 1}, tufts=("daisy", "grass", "bell")),
    "waterside": dict(at=[(440, 1740, 190, 110)], along=[(RIVER, 72), (BROOK, 26)], ground=["3d8450", "519858", "68aa5e", "84bb68"], trees={"willow": 6, "birch": 1}, few=0.5,
                      under={"fern:green": 3, "bush": 1}, stones=0.25, kinds={"boulder": 1, "rock": 3}, floor={"pebbles": 3, "clover": 1}, tufts=("grass", "grass", "bell")),
    "bank": dict(at=[(1560, 1740, 180, 150)], ground=["7a9a4e", "93a656", "aab062", "bfbe72"], trees={"birch": 2, "willow": 1}, few=0.25,
                 under={"fern:rust": 1}, stones=0.5, kinds={"slab": 4, "rock": 1}, floor={"pebbles": 1}, tufts=("wheat", "grass")),
    "village": dict(at=[(2290, 780, 290, 250)], ground=["5a964c", "72a852", "8db85a", "a8c866"], trees={"maple": 6, "oak": 1}, few=0.5,
                    under={"bush": 1}, floor={"leaves": 4, "clover": 1}, tufts=("grass", "grass", "daisy")),
    "ruins": dict(at=[(2280, 1120, 230, 80)], ground=["5f8f5c", "739c66", "88a873", "9db381"], trees={"cypress": 5, "snag": 1}, few=0.6,
                  under={"fern:green": 3, "bush": 1}, carpet=0.35, stones=0.6, kinds={"boulder": 1, "rock": 3}, floor={"pebbles": 1}, tufts=("grass", "grass", "bell")),
    "joinery": dict(at=[(2270, 1400, 240, 120)], ground=["7f9450", "98a158", "b0ae62", "c6be70"], trees={"maple": 3, "birch_tree": 2, "pine": 1}, few=0.5,
                    under={"stump": 3, "fern:rust": 2}, carpet=0.25, floor={"leaves": 3, "toadstool": 1}, tufts=("grass", "wheat")),
    "clearing": dict(at=[(2220, 1740, 250, 130)], ground=["6ba552", "83b55a", "9dc463", "b4d06e"], trees={"oak": 3, "birch": 2, "maple": 1}, few=0.7,
                     under={"bush": 1, "fern:green": 1}, carpet=0.15, floor={"clover": 1}, tufts=("daisy", "poppy", "bell", "wheat")),
    # wet ground between the pond and the moor
    "fen": dict(at=[(380, 1955, 260, 42)], ground=["4c6f4a", "5f8252", "76935a", "8da265"], trees={"willow": 2, "snag": 2, "birch": 1}, few=0.45,
                under={"fern:green": 3, "reeds": 4}, carpet=0.8, floor={"pebbles": 1}, tufts=("wheat", "grass", "grass")),
    "moor": dict(at=[(390, 2310, 340, 270)], ground=["66784f", "7d8858", "959862", "ada870"], trees={"moor_pine": 8, "snag": 1}, few=0.3,
                 under={"heather:purple": 9, "heather:pale": 3}, carpet=1, stones=0.5, kinds={"boulder": 2, "cairn": 1, "rock": 2}, floor={"pebbles": 1}, tufts=("wheat", "grass", "bell")),
    "timber": dict(at=[(1290, 2300, 400, 290)], ground=["335942", "416a48", "54794c", "6d8a52"], trees={"cedar": 7, "pine": 2, "snag": 0.4}, few=1.0,
                   under={"fern:dark": 5, "fern:green": 5, "stump": 1, "log": 0.7}, carpet=0.8, stones=0.12, kinds={"boulder": 1}, floor={"toadstool": 3, "leaves": 1}, tufts=("grass",)),
    # dry slope between the clearing and the quarry
    "slope": dict(at=[(2230, 1960, 280, 60)], ground=["7a8a52", "8f985a", "a5a664", "b8b270"], trees={"moor_pine": 4, "birch": 2, "snag": 1}, few=0.45,
                  under={"fern:rust": 1}, carpet=0.35, stones=0.6, kinds={"rock": 3, "boulder": 2, "slab": 1}, floor={"pebbles": 1}, tufts=("wheat", "wheat", "grass")),
    "copper": dict(at=[(2236, 2290, 290, 290)], ground=["79825a", "938f62", "aa9c6b", "c0ad79"], trees={"moor_pine": 4, "snag": 2}, few=0.35,
                   under={"fern:rust": 1}, carpet=0.15, stones=1, kinds={"copper_rock": 3, "rock": 3, "boulder": 2}, floor={"pebbles": 1}, tufts=("wheat", "grass")),
    # above the cliff
    "cloud": dict(high=True, ground=["2a5c4b", "377052", "478358", "5f9a5f"], trees={"pine": 1}, few=1.0,
                  under={"fern:dark": 4, "fern:green": 1}, carpet=0.6, stones=0.25, kinds={"rock": 2, "boulder": 3}, floor={"toadstool": 1}, tufts=("grass",)),
    "grove": dict(high=True, at=[(150, 160, 230, 170), (2330, 200, 200, 150)], ground=["27523f", "35664a", "47794f", "5f8f58"], trees={"cedar": 5, "pine": 2}, few=1.0,
                  under={"fern:dark": 5, "fern:green": 2}, carpet=0.7, stones=0.2, kinds={"boulder": 1}, floor={"toadstool": 1}, tufts=("grass",)),
    "circle": dict(high=True, at=[(1190, 190, 160, 100)], ground=["3a7a58", "4c8f60", "64a468", "82b974"], trees={"birch_tree": 1}, few=0.8,
                   under={"fern:green": 1}, carpet=0.2, floor={"clover": 1}, tufts=("bell", "grass", "daisy")),
    "high_moor": dict(high=True, at=[(760, 170, 170, 110), (1700, 200, 110, 120)], ground=["4a6a50", "5c7b58", "728c62", "8a9d6e"], trees={"moor_pine": 5, "snag": 0.6}, few=0.6,
                      under={"heather:purple": 5, "heather:pale": 2}, carpet=1, stones=0.4, kinds={"boulder": 2, "cairn": 1}, floor={"pebbles": 1}, tufts=("bell", "grass")),
}
SOFT = 62  # how far a place reaches out over its edge
SHARE = 8  # map pixels per value of the shares below
rnd = random.Random(12)
props, spots, blocks, critters, owners = [], [], [], [], {}


def biomes(upper):
    """Which ground lies at every pixel, and how much of every biome there is around a spot."""
    bend_x, bend_y = (noise(150, 501, 3) - 0.5) * 170, (noise(150, 511, 3) - 0.5) * 170
    best, which, shares = np.full((H, W), -1e9, np.float32), np.zeros((H, W), np.uint8), []
    for i, biome in enumerate(BIOMES.values()):
        far = np.full((H, W), 1e9, np.float32)
        for cx, cy, rx, ry in biome.get("at", ()):
            far = np.minimum(far, (np.hypot((X + bend_x - cx) / rx, (Y + bend_y - cy) / ry) - 1) * min(rx, ry))
        for line, width in biome.get("along", ()):
            far = np.minimum(far, line_distance(line, 260) - width + bend_x * 0.3)
        pull = -np.maximum(far, 0) / SOFT if far.min() < 1e8 else np.full((H, W), -1.9, np.float32)
        pull = np.where(upper == biome.get("high", False), pull, -99)
        shares.append(np.exp(np.maximum(pull * 1.8, -30))[::SHARE, ::SHARE])
        # each ground breaks up into flecks of its own, large and small
        pull = pull + (noise(34, 601 + 5 * i, 2) - 0.5) * 4.5 + (noise(5, 603 + 5 * i, 1) - 0.5) * 1.6
        ahead = pull > best
        best[ahead], which[ahead] = pull[ahead], i
    shares = np.array(shares)
    return which, shares / shares.sum(axis=0)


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
    feet = [(x + x0, y + y0, x + x1, y + y1) for x0, y0, x1, y1 in footprint(sheet, frame)] if solid else []
    if upgrade:
        entry["feet"] = feet
        return
    for foot in feet:
        owners[len(blocks)] = entry
        blocks.append(foot)


def footprint(sheet, frame):
    if sheet == "ruin":
        return RUINS[frame]
    if sheet in SEVERAL:
        return SEVERAL[sheet]
    foot = SOLID.get(sheet)
    if foot is None:
        return []
    left, right, depth = foot[frame] if isinstance(foot, list) else foot
    return [(left, -depth, right, 0)]


def spot(kind, x, y, index=0, to=None, item=None):
    entry = {"kind": kind, "index": index, "x": x, "y": y, "standX": (to or (x, y))[0], "standY": (to or (x, y))[1]}
    if item:
        entry["item"] = item
    spots.append(entry)


def row(sheet, x0, x1, y, step=34, gaps=(), **how):
    for x in range(x0, x1 + 1, step):
        if all(abs(x - g) > 26 for g in gaps):
            prop(sheet, x, y, **how)


def layout(solid):
    benches = []

    def bench(x, y, kind):
        prop("old_bench", x, y, frame=("plank", "log", "slab").index(kind)); spot("Bench", x, y, len(benches), to=(x, y + 8)); benches.append((x, y))

    # home hollow: hens and vegetables to the west, washing and a swing to the east, a fence with two gates around it
    prop("cottage", 330, 650, "idle"); spot("Home", 330, 650, to=(330, 662))
    prop("cottage_door", 330, 641, frame=0, solid=False, sort=650.5)
    prop("mailbox", 398, 694, frame=0); prop("barrel", 412, 646); prop("woodpile", 452, 640, frame=0); prop("crate", 262, 650, frame=2); prop("lantern", 364, 688, "glow")
    prop("coop", 190, 600, frame=0); prop("hay", 234, 596)
    row("fence", 150, 252, 540); row("fence", 150, 218, 688)
    for i, (x, y) in enumerate(((180, 736), (250, 778), (180, 778), (320, 778))):
        prop("veg_bed", x, y, frame=i % 3)
    row("fence", 150, 354, 812); row("fence", 434, 536, 812)
    prop("laundry", 486, 610, "flutter"); prop("swing", 494, 700, "sway"); prop("birdhouse", 440, 780)
    for x, y in ((420, 556), (478, 546), (536, 560)):
        prop("fruit_tree", x, y, "sway")
    for y in (578, 604, 630, 656, 682, 780, 806):
        prop("bush", 560, y, "sway")
    prop("sign", 578, 756, "home")
    critters.extend([("hen", 170, 640), ("hen", 226, 652), ("hen", 250, 626), ("hen", 206, 660)])
    # roasting yard: brick, firewood, sacks
    prop("roast_shed", 832, 640, "shed"); prop("roaster", 824, 650, "roast"); spot("Roast", 824, 650, to=(856, 666))
    prop("balloon", 841, 591, "hover", sort=651, upgrade="AutoRoaster")
    for x, y in ((872, 654), (888, 660), (782, 656), (904, 652)):
        prop("sack", x, y)
    prop("woodpile", 736, 656, frame=0); prop("woodpile", 742, 676, frame=0); prop("barrel", 930, 664); prop("crate", 934, 690, frame=7)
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
    prop("store_chest", 1566, 866, frame=0); spot("Store", 1566, 866, to=(1566, 876))
    prop("notice_board", 1086, 896, frame=0); spot("Board", 1086, 896, to=(1086, 908))
    prop("cafe_corner", 1550, 1034, "idle"); spot("Cat", 1568, 1026, to=(1562, 1042))
    prop("sign", 1610, 916, "market"); prop("sign", 1146, 950, "field"); prop("sign", 1424, 1094, "river"); prop("sign", 1546, 476, "forest"); prop("sign", 654, 470, "forest")
    # a clipped garden around the terrace
    row("bush", 1184, 1576, 1070, 28, gaps=(1384, 1392), tag="sway")
    for x, y in ((1150, 1070), (1610, 1070), (1330, 1130), (1438, 1130), (1308, 1200), (1420, 1200), (1160, 846), (1608, 838)):
        prop("cypress", x, y, "sway")
    for x, y in ((1140, 640), (1116, 706), (1152, 768), (1612, 640), (1598, 716)):
        prop("blossom", x, y, "sway")
    # fields: a row of poplars keeps the wind off
    for i in range(15):
        x, y = 296 + (i % 5) * 70, 1206 + (i // 5) * 84
        prop("plot", x, y + 8, frame=0, flat=True); spot("Plot", x, y, i, to=(x, y + 10))
    row("fence", 216, 660, 1118, gaps=(420, 454)); row("fence", 216, 660, 1476, gaps=(420,))
    prop("scarecrow", 400, 1166, "sway"); prop("well", 706, 1236, "still"); spot("Well", 706, 1236, to=(706, 1246))
    prop("windpump", 756, 1240, "turn", upgrade="Sprinkler")
    for i in range(15):
        prop("sprinkler", 331 + (i % 5) * 70, 1206 + (i // 5) * 84, "spray", upgrade="Sprinkler")
    prop("crate", 676, 1164, frame=1); prop("barrel", 700, 1168); prop("crate", 676, 1462, frame=1)
    for x, y in ((690, 1410), (722, 1410), (706, 1440)):
        prop("hay", x, y, frame=0)
    for y in range(1136, 1470, 46):
        prop("poplar", 186, y, "sway")
    prop("cart", 758, 1338)
    prop("sign", 690, 1330, "field"); prop("lantern", 664, 1276, "glow")
    # drying patio
    for i, x in enumerate((1236, 1330, 1424)):
        prop("drying_bed", x, 1336, frame=0); spot("Bed", x, 1336, i, to=(x, 1346))
    prop("rake_beetle", 1236, 1337, "walk", upgrade="AutoRake")
    prop("lantern", 1164, 1262, "glow"); prop("lantern", 1498, 1262, "glow"); prop("sack", 1192, 1276); prop("sack", 1208, 1282); prop("crate", 1466, 1274, frame=6)
    # river mill
    mx = round(river_x(1180)) - 84
    prop("water_mill", mx, 1180, "turn"); spot("Wash", mx - 26, 1180, to=(mx - 34, 1192))
    prop("bucket_ladder", mx - 62, 1170, "climb", sort=1181, upgrade="AutoMill")
    prop("lantern", mx - 136, 1184, "glow"); prop("crate", mx - 100, 1150, frame=1); prop("crate", mx - 122, 1156, frame=4); prop("barrel", mx - 112, 1172); prop("sign", 1690, 1262, "river")
    prop("boat", round(river_x(1060)) - 14, 1062, "bob")
    # potter's bank
    prop("kiln", 1360, 1684, "cold"); spot("Kiln", 1360, 1684, to=(1360, 1696))
    prop("potters_wheel", 1450, 1690, "still"); spot("Wheel", 1450, 1690, to=(1450, 1702))
    prop("pot_shelf", 1516, 1662, frame=0); prop("woodpile", 1296, 1700, frame=0); prop("barrel", 1397, 1662); prop("crate", 1322, 1772, frame=4)
    prop("lantern", 1548, 1712, "glow"); prop("lantern", 1306, 1764, "glow"); prop("sign", 1556, 1610, "clay")
    # market village
    prop("house_blue", 2150, 660, "idle"); prop("house_red", 2282, 636, "idle"); prop("house_green", 2414, 660, "idle"); prop("house_red", 2120, 1000, "idle"); prop("house_blue", 2470, 1000, "idle")
    prop("stall", 2200, 772, "flutter"); spot("Market", 2200, 772, to=(2200, 784)); spot("Vendor", 2200, 743)
    prop("fountain", 2318, 846, "splash"); prop("crate", 2284, 726, frame=3); prop("crate", 2131, 752, frame=2); prop("barrel", 2130, 780); prop("crate", 2392, 708, frame=1); prop("barrel", 2370, 700)
    for x, y in ((2120, 856), (2452, 746), (2452, 868), (2210, 938), (2370, 938), (1976, 836), (1800, 836)):
        prop("lantern", x, y, "glow")
    prop("cart", 2166, 880); bench(2250, 906, "plank"); bench(2390, 900, "plank"); prop("sign", 1994, 784, "market"); prop("sign", 2480, 836, "cafe"); prop("sign", 2316, 966, "wood")
    spot("Entrance", 2550, 802)
    # ruins on the way to the carpenter
    for x, y, kind in ((2264, 1040, 2), (2190, 1076, 0), (2340, 1076, 1), (2190, 1160, 1), (2340, 1160, 0), (2410, 1076, 0), (2410, 1160, 1), (2124, 1160, 0)):
        prop("ruin", x, y, frame=kind)
    prop("axe_stump", 2126, 1096, frame=0)
    # carpenter's clearing
    prop("workshop", 2270, 1360, frame=0); prop("workbench", 2262, 1382, frame=0); spot("Workbench", 2262, 1382, to=(2262, 1394))
    prop("woodpile", 2380, 1352, frame=0); prop("woodpile", 2390, 1374, frame=0); prop("woodpile", 2160, 1366, frame=0); prop("log", 2140, 1452, frame=0)
    for x, y in ((2430, 1330), (2450, 1396), (2100, 1330), (2360, 1480), (2090, 1470)):
        prop("stump", x, y, frame=0)
    prop("lantern", 2190, 1440, "glow"); prop("lantern", 2316, 1450, "glow"); prop("sign", 2070, 1384, "wood")
    prop("forge", 2376, 1446, "cold"); spot("Forge", 2376, 1446, to=(2376, 1458)); prop("store_chest", 2176, 1412, frame=0); spot("Store", 2176, 1412, 1, to=(2176, 1422))
    prop("lantern", 1730, 1430, "glow"); prop("lantern", 1908, 1430, "glow"); prop("sign", 1660, 1456, "clay")
    # orchard in rows
    for r in range(4):
        for i in range(4):
            x, y = 850 + i * 100 + (r % 2) * 14, 1530 + r * 96
            if abs(x - 1004) > 34 and abs(x - (1076 if r == 0 else 0)) > 30:
                prop("blossom", x, y, "sway")
    prop("crate", 940, 1560, frame=1); prop("crate", 958, 1572, frame=1); bench(1060, 1790, "plank"); prop("lantern", 1026, 1758, "glow")
    # pond, lookout, stone circle, birch walk
    bench(600, 1650, "plank"); prop("lantern", 640, 1650, "glow"); prop("hammock", 250, 1700, "sway"); prop("picnic", 470, 1862, flat=True)
    for x, y in ((190, 1690), (312, 1690), (400, 1650), (560, 1840), (380, 1860)):
        prop("willow", x, y, "sway")
    critters.extend([("duck", 400, 1736), ("duck", 470, 1750), ("duck", 440, 1722), ("duck", round(river_x(960)), 960)])
    bench(1420, 346, "slab"); bench(2330, 1700, "log"); bench(520, 1010, "log")
    for i in range(6):
        a = math.tau * (i + 0.5) / 6
        prop("standing_stone", round(1190 + 78 * math.cos(a)), round(180 + 48 * math.sin(a)), "dark")
    spot("Stones", 1190, 180, to=(1190, 188))
    prop("log", 330, 960, frame=0); prop("stump", 560, 930, frame=0); prop("lantern", 440, 900, "glow"); prop("lantern", 590, 700, "glow"); prop("lantern", 1050, 780, "glow"); prop("lantern", 1700, 940, "glow")
    prop("lantern", 910, 1000, "glow"); prop("lantern", 1660, 1330, "glow"); prop("lantern", 1240, 1480, "glow"); prop("lantern", 2300, 1200, "glow"); prop("lantern", 2130, 1650, "glow")
    # the beekeeper's corner of the meadow, and one old oak with a cloth in its shade
    bench(1040, 1060, "plank"); prop("beehives", 1056, 1206, "buzz")
    for y in (1112, 1138, 1164):
        for x in (1014, 1042, 1070, 1098):
            prop("heather", x, y, "violet")
    prop("oak", 850, 984, "sway"); prop("picnic", 878, 1020, flat=True)
    # wild coffee in the cloud forest
    for i, (x, y) in enumerate(((250, 200), (780, 130), (1330, 170), (1660, 140))):
        prop("wild_coffee", x, y, frame=0); spot("Wild", x, y, i, to=(x, y + 10))
    # bushes with a recipe page in them, in the order of HIDDEN in game.rs
    for i, (x, y) in enumerate(((2404, 1124), (1166, 1806), (930, 94), (326, 1866), (1290, 222), (2446, 1846))):
        prop("bush", x, y, "sway"); spot("Page", x, y, i, to=(x, y + 10))
    for x, y in ((420, 230), (700, 250), (1080, 120), (1560, 250), (1000, 130), (180, 300)):
        prop("mushrooms", x, y, "glow")
    prop("waterfall", FALL_X, LIP + CLIFF + FALL["below"], "fall", solid=False, sort=0)
    critters.extend(("bird", x, y) for x, y in ((560, 800), (880, 780), (1060, 900), (1700, 780), (2240, 870), (2400, 860), (480, 1520), (1180, 1560), (900, 230), (2260, 1700), (1560, 1480), (1150, 1180)))


    far_places(bench, solid)
    small_scenes()


def far_places(bench, solid):
    # the timber: trees to fell, and the camp in the middle
    for i, (x, y) in enumerate(((1060, 2240), (930, 2200), (1270, 2160), (1360, 2494), (1510, 2284), (1620, 2274), (1450, 2500), (1140, 2100), (1010, 2130), (1390, 2150), (1580, 2170), (1130, 2480), (1010, 2400), (1540, 2430))):
        prop("timber", x, y, frame=0); spot("Tree", x, y, i, to=(x, y + 10), item="wood")
    # harder ones: ironbark deep in the timber, moonwood up in the fog
    for i, (sheet, x, y) in enumerate((("ironbark", 870, 2350), ("ironbark", 900, 2470), ("ironbark", 1250, 2520), ("ironbark", 1650, 2466), ("ironbark", 1690, 2110), ("moonwood", 120, 110), ("moonwood", 640, 60), ("moonwood", 1480, 80)), 14):
        prop(sheet, x, y, frame=0); spot("Tree", x, y, i, to=(x, y + 10), item=sheet)
    prop("tent", 1298, 2228); prop("campfire", 1316, 2338, "fire"); prop("sawbuck", 1396, 2268); prop("axe_stump", 1222, 2264, frame=0); prop("log", 1262, 2350, frame=0); prop("log", 1368, 2352, frame=0)
    prop("woodpile", 1186, 2310, frame=0); prop("woodpile", 1194, 2330, frame=0); prop("crate", 1176, 2262, frame=6); prop("lantern", 1414, 2300, "glow"); prop("lantern", 1188, 2354, "glow")
    prop("giant_log", 970, 2016); prop("giant_log", 1620, 2390)
    for x, y in ((1130, 2150), (960, 2300), (1500, 2130), (1250, 2470), (1590, 2290), (1420, 2480), (1060, 2430)):
        prop("light_shaft", x, y, "shine", sort=y + 70)
    for x, y in ((960, 2330), (1200, 2470), (1470, 2400), (1090, 2230), (1660, 2350)):
        prop("mushrooms", x, y, "glow")
    prop("sign", 1078, 1966, "timber"); prop("sign", 1474, 1910, "timber"); prop("sign", 1700, 2262, "copper"); prop("sign", 976, 2216, "moor"); bench(1730, 2424, "log")
    # the quarry: a mine in the wall, rails to the loading place, a crane over the pit
    prop("mine_mouth", 2196, 2118, solid=False); prop("minecart", 2300, 2188, frame=0); prop("minecart", 2352, 2188, frame=1); prop("crane", 2126, 2350, "lift")
    for i, (x, y) in enumerate(((2080, 2180), (2130, 2140), (2400, 2140), (2230, 2372), (2370, 2346), (2070, 2400), (2010, 2300), (2160, 2470), (2300, 2450), (2440, 2300), (2130, 2260))):
        prop("ore_rock", x, y, frame=0); spot("Rock", x, y, i, to=(x, y + 10), item="copper")
    # iron further in, and what fell from the sky onto the moor
    for i, (sheet, x, y) in enumerate((("iron_rock", 2190, 2230), ("iron_rock", 2360, 2236), ("iron_rock", 2060, 2350), ("iron_rock", 2232, 2440), ("iron_rock", 2340, 2466), ("sky_rock", 330, 2070), ("sky_rock", 640, 2450), ("sky_rock", 120, 2330)), 11):
        prop(sheet, x, y, frame=0); spot("Rock", x, y, i, to=(x, y + 10), item={"iron_rock": "iron", "sky_rock": "skystone"}[sheet])
    for i, (x, y) in enumerate(((2196, 2392), (2272, 2394), (2290, 2136), (2084, 2300)), 19):
        prop("crystal", x, y, frame=0); spot("Rock", x, y, i, to=(x, y + 10), item="crystal")
    prop("crate", 2408, 2206, frame=5); prop("barrel", 2424, 2198); prop("lantern", 2436, 2222, "glow"); prop("lantern", 2046, 2236, "glow"); prop("lantern", 2236, 2282, "glow")
    prop("sign", 1996, 2250, "copper"); prop("sign", 2494, 2060, "copper"); prop("lantern", 1766, 2264, "glow"); prop("lantern", 1946, 2264, "glow"); prop("sign", 1920, 2340, "timber")
    # the moor: a seat in the warm shallows, stones piled up by everybody who passed
    sx, sy, _, ry = SPRING
    shore = next(y for y in range(sy, sy + ry + 30) if not solid[y:y + 8, sx - 8:sx + 8].any())
    spot("Spring", sx, shore - 9, to=(sx, shore + 8))
    prop("spring_veil", sx, shore - 3, "ripple", solid=False, sort=shore + 1); prop("spring_steam", sx - 6, sy + 30, "steam", solid=False, sort=shore + 2)
    for x, y, kind in ((sx - 112, sy - 30, 0), (sx + 116, sy + 6, 1), (sx + 90, sy - 44, 2), (sx - 100, sy + 44, 2)):
        prop("boulder", x, y, frame=kind)
    prop("stone_lantern", sx - 44, shore + 14, "glow"); prop("stone_lantern", sx + 44, shore + 14, "glow")
    for x, y, kind in ((520, 1956, 0), (452, 2030, 1), (196, 1936, 0), (516, 2110, 0), (206, 2210, 1), (222, 2420, 0), (640, 2380, 1), (330, 2450, 1)):
        prop("cairn", x, y, frame=kind)
    prop("sign", 612, 1866, "moor"); prop("sign", 130, 1800, "moor"); prop("sign", 706, 2196, "timber"); bench(592, 2324, "slab"); bench(360, 2130, "slab")
    critters.extend(("bird", x, y) for x, y in ((300, 2090), (640, 2300), (1200, 2150), (1500, 2450), (2060, 2150)))


def small_scenes():
    """Something to come across on the way from one place to the next."""
    # by the river: a painter at the fall, somebody fishing, a boat
    prop("easel", 1766, 520); prop("angler", 1822, 936, "bob"); prop("angler", 330, 1812, "bob")
    # shrines and lanterns stand where something begins
    prop("shrine", 716, 230); prop("shrine", 1504, 1960); prop("arch", 2204, 1840, "sway"); prop("arch", 1046, 1938, "sway")
    for x, y in ((590, 440), (656, 440), (1470, 446), (1540, 446), (990, 1950), (1102, 1950), (776, 2210), (776, 2258), (2060, 1420), (2060, 1376)):
        prop("stone_lantern", x, y, "glow")
    prop("birdhouse", 1130, 1130); prop("birdhouse", 2060, 1560); prop("fairy_ring", 730, 1010, "glow", flat=True); prop("fairy_ring", 1360, 1980, "glow", flat=True)
    prop("giant_log", 860, 300); prop("giant_log", 1570, 2230); prop("trunk_bridge", 824, 2246, solid=False, flat=True)
    # the quiet clearing: the oldest tree of the valley, and a fire at the edge of the wood
    prop("hollow_oak", 2286, 1664, "sway")
    prop("tent", 2068, 1770); prop("campfire", 2110, 1812, "fire"); prop("log", 2060, 1822, frame=0); prop("log", 2112, 1846, frame=0)
    # an avenue to the village
    for x in (2026, 2074):
        for y in (776, 900):
            prop("poplar", x, y, "sway")


def quantise(value, colors, lo=0.25, hi=0.75):
    index = np.clip(((value - lo) / (hi - lo) * len(colors)).astype(int), 0, len(colors) - 1)
    return np.array([rgb(c) for c in colors], np.uint8)[index]


def hole(place, seed, rough):
    """Distance to the edge of a hole in the ground, negative inside."""
    cx, cy, rx, ry = place
    out = ((abs((X - cx) / rx) ** 2.6 + abs((Y - cy) / ry) ** 2.6) ** (1 / 2.6) - 1) * ry
    return out + (noise(48, seed, 2) - 0.5) * 2 * rough


def pave(fine, mid, wobble, bayer):
    """Distance to the edge of the closest way, which kind it is, and its picture."""
    path, way, img = np.full((H, W), 1e9, np.float32), np.zeros((H, W), np.uint8), np.zeros((H, W, 3), np.uint8)
    grass = np.array([rgb("57934d"), rgb("6da552")])[(mid > 0.5).astype(int)]
    ragged = {"road": 0.8, "old": 3, "steps": 0, "planks": 0, "trail": 3.5, "foot": 3}
    tones = {
        "road": ["9a8f98", "aaa0a4", "bab0b0", "cac1bc"], "old": ["8a8a86", "9a9a92", "a8a89d", "b7b6a8"], "track": ["b07b4e", "bd8957", "c99864", "d6a873"], "gravel": ["93816f", "a5937f", "b5a38e", "c6b59f"],
        "steps": ["a8a3a8", "b7b2b3", "c6c1bf", "d5d0ca"], "foot": ["a98a55", "b69a60", "c0a76b", "cbb57a"], "trail": ["5f4a37", "6f573f", "7f6548", "8f7452"], "sand": ["c4a878", "d0b586", "dcc395", "e8d2a6"],
        "planks": ["a06a42", "b0784b", "bd8656", "ca9463"],
    }
    for number, (kind, (half, _, lines)) in enumerate(WAYS.items()):
        far, along = np.full((H, W), 1e9, np.float32), np.zeros((H, W), np.float32)
        for line in lines:
            d, a = along_line(smooth(line))
            closer = d < far
            far[closer], along[closer] = d[closer], a[closer]
        side = far + wobble * ragged.get(kind, 2) + (fine - 0.5) * (3 if ragged.get(kind, 2) >= 2 else 1.5)
        depth = side - half
        look = quantise(mid * 0.5 + fine * 0.5, tones[kind], 0.3, 0.7)

        def dab(mask, colour):
            look[mask] = colour[mask] if isinstance(colour, np.ndarray) else rgb(colour)

        def setts(joint, gone):
            row = (Y // 7).astype(int)
            x = X + np.random.default_rng(number).integers(0, 9, H)[row]
            tone = np.random.default_rng(number + 9).integers(0, 4, (H, 400))[row, (x // 9).astype(int)]
            dab(np.ones((H, W), bool), np.array([rgb(c) for c in tones[kind]], np.uint8)[tone])
            dab((Y % 7 < 1) | (x % 9 < 1), joint)
            dab((Y % 7 >= 1) & (Y % 7 < 2) & (tone > 1) & (x % 9 >= 1), tones[kind][3])
            dab((depth > -4) & (depth < -1) & (along % 9 >= 1), tones[kind][1])
            dab(noise(16, 640 + number, 3) > gone, grass)

        if kind == "road":
            setts("776d79", 0.8)
        elif kind == "old":
            setts("5f7358", 0.52)
        elif kind == "track":
            dab((abs(side - 6) < 2.2) & (fine > 0.2), "a06d45"); dab((abs(side - 8.6) < 0.6) & (fine > 0.4), "dcb27f")
            dab((side < 2.6) & (noise(9, 651, 2) > 0.45), grass)
        elif kind == "gravel":
            dab(noise(3, 653, 1) > 0.72, "d3c4ae"); dab(noise(3, 655, 1) > 0.78, "7b6b60"); dab(abs(side - 6) < 1.8, "93816f")
        elif kind == "foot":
            dab(np.clip(-depth / 6, 0, 1) * 0.95 < bayer, grass)
        elif kind == "trail":
            dab(np.clip(-depth / 4, 0, 1) * 1.1 < bayer, "4d5a3c"); dab(noise(5, 657, 2) > 0.7, "a07f4e"); dab(abs(noise(17, 661, 1) - 0.5) < 0.018, "4a3a2e")
        elif kind == "sand":
            dab(noise(4, 659, 1) > 0.83, "a89a86")
        elif kind == "steps":
            stone = np.hypot((along % 15 - 7.5) / 6.4, far / 7.4)
            depth = np.where(stone < 1, -5, 1).astype(np.float32) + np.maximum(0, far - half)
            dab((stone > 0.8) & (Y % 2 < 1), "8f8a92"); dab(stone > 0.92, "7b778c")
        elif kind == "planks":
            depth = far - half
            board = (along // 6).astype(int)
            dab(np.ones((H, W), bool), np.array([rgb(c) for c in tones[kind]], np.uint8)[(board * 7) % 4])
            dab(along % 6 < 1, "6b3a2e"); dab(depth > -1.4, "6b3a2e"); dab((abs(depth + 3) < 0.8) & (abs(along % 6 - 3) < 1), "5a3226")
        rim = {"sand": "8f9a5a", "gravel": "7d6d5c", "road": "5f6b58", "planks": "3f4a35"}.get(kind)
        if rim:
            dab((depth > -1) & (kind != "planks"), rim)
        here = depth < path
        path[here], way[here], img[here] = depth[here], number, look[here]
    return path, way, img


def paint():
    fine, mid, broad = noise(5, 1, 1), noise(26, 3, 3), noise(170, 7, 2)
    wobble = (noise(22, 11, 2) - 0.5) * 2
    lip = LIP + np.round((noise(60, 21, 2) - 0.5) * 18)
    lip = np.repeat(lip[LIP:LIP + 1], H, axis=0)
    upper = Y < lip
    which, shares = biomes(upper)
    grounds = np.array([[rgb(c) for c in b["ground"]] for b in BIOMES.values()], np.uint8)
    names = list(BIOMES)
    img = grounds[which, np.clip(((broad * 0.45 + mid * 0.4 + fine * 0.15 - 0.3) / 0.4 * 4).astype(int), 0, 3)]
    lip = np.where(abs(X - FALL_X) < FALL_HALF + 6, LIP, lip)
    bayer = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[Y.astype(int) % 4, X.astype(int) % 4] + 0.5) / 16

    def put(mask, colors):
        img[mask] = colors[mask] if isinstance(colors, np.ndarray) else rgb(colors)

    def patch(cx, cy, rx, ry, colors, strength=1.0):
        """Ground of another colour that frays out into the grass."""
        inside = (1 - np.hypot((X - cx) / rx, (Y - cy) / ry)) * 2.2 + wobble * 0.35
        put(np.clip(inside, 0, strength) > bayer, quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, colors, 0.3, 0.7))

    patch(1650, 1780, 150, 130, ["9a6444", "a87150", "b57f5b", "c18d67"], 0.86)
    heath = (which == names.index("moor")) | (which == names.index("high_moor"))
    put(heath & (noise(46, 541, 3) > 0.56 - 0.1 * bayer), quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, ["76526c", "8b6280", "a27594", "b98aa8"], 0.3, 0.7))
    needles = which == names.index("timber")
    put(needles & (noise(38, 551, 3) > 0.6 - 0.12 * bayer), quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, ["5a4a38", "6b563d", "7c6444", "8f754e"], 0.3, 0.7))

    stamps = random.Random(5)
    for _ in range(38000):
        x, y = stamps.randrange(3, W - 4), stamps.randrange(3, H - 4)
        light = stamps.random() < 0.55
        base = np.array(img[y, x], int)
        c = tuple(np.clip(base * (1.17 if light and stamps.random() < 0.35 else 1.09 if light else 0.8), 0, 255).astype(np.uint8))
        for dx, dy in ((-1, -1), (0, 0), (1, -1), (0, -1)) if stamps.random() < 0.5 else ((-1, 0), (0, -1), (0, 0), (2, 0), (2, -1)):
            img[y + dy, x + dx] = c

    def bloom(x, y, c):
        if 3 < x < W - 4 and LIP + 40 < y < H - 4:
            img[y, x:x + 2] = c; img[y - 1, x:x + 2] = c; img[y + 1, x] = rgb(GRASS[1])

    for _ in range(2900):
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

    quarry = hole(QUARRY, 61, 12); pit = hole(PIT, 63, 5)
    dust = (quarry < 12) & (quarry + wobble * 9 < 4)
    put(dust, quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, ["8f7462", "a28571", "b59782", "c7aa92"], 0.3, 0.7))
    put(pit < 0, quantise(broad * 0.3 + mid * 0.5 + fine * 0.2, ["7d6a68", "8f7b76", "a18d85", "b39f94"], 0.3, 0.7))
    # tracks out of the rock and pebbles on the floor
    put((quarry < -6) & (noise(9, 571, 2) > 0.7), "d3b99f"); put((quarry < -6) & (noise(6, 573, 1) > 0.86), "7d6a68")

    path, way, ways = pave(fine, mid, wobble, bayer)
    put(path < 0, ways)
    field = box_distance(*FIELD, 22) + wobble * 5 + (fine - 0.5) * 3
    put(field < 1.5, GRASS[1]); put(field < 0, "7a4b35"); put(field < -1.5, quantise(mid * 0.6 + fine * 0.4, ["8f5a3d", "9c6643", "a8714b"], 0.3, 0.7))
    dirt = (path < -3) & np.isin(way, [list(WAYS).index(k) for k in ("track", "gravel", "sand")]) | (field < -4)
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

    camp = box_distance(*CAMP, 40) + wobble * 8 + (fine - 0.5) * 6
    put((camp < 0) & ((path > 0) | (fine > 0.55)), quantise(mid * 0.4 + fine * 0.6, ["a87c50", "bb8e5e", "cda26e", "deb984"], 0.3, 0.7))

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
    veins = abs(noise(26, 581, 2) - 0.5)
    walls = np.zeros((H, W), bool)
    for depth, high, edge in ((quarry, 62, 5), (pit, 26, 5)):
        above = np.roll(depth, high, axis=0)
        wall = (depth < 0) & (above >= 0) & (Y < (QUARRY[1] if high > 40 else PIT[1]))
        level = noise(9, 31, 2) * 0.5 + np.repeat(noise(7, 33, 1)[:1], H, axis=0) * 0.3 + 0.2 * np.clip(above / high, 0, 1)
        put(wall, quantise(level, ["5d4a52", "77605f", "917670", "a98d81", "c0a593"], 0.3, 0.7))
        put(wall & ((Y + np.round(wobble * 3)) % 13 == 0), "4f3f4b")
        ore = wall & (veins < 0.022)
        put(ore, quantise(mid * 0.5 + fine * 0.5, ["94452a", "cc6b2f", "ea9a3e", "f7c65c"], 0.3, 0.7)); put(ore & (noise(6, 583, 1) > 0.68), "5eb59a")
        foot = (depth < 0) & ~wall & (np.roll(wall, 7, axis=0))
        put(foot, np.array(img * 0.72, np.uint8))
        rim = (abs(depth + edge / 2) < edge / 2 + 1) & ~wall
        put(rim, "5d4a52"); put(rim & (depth > -1.6), "c0a593")
        crown = (depth >= -1) & (depth < 3) & (Y < (QUARRY[1] if high > 40 else PIT[1]))
        put(crown, "d3b99f" if high < 40 else GRASS[3]); put(crown & (depth >= 2), GRASS[1] if high > 40 else "8f7462")
        put((wall | rim | crown) & (path < 2.2), GRASS[1] if high > 40 else "8f7462")
        put((wall | rim | crown) & (path < 0), ways)
        walls |= (wall | (abs(depth + 1) < 6)) & ((path >= 5) | (depth is pit))
    picture = Image.fromarray(img)
    draw = ImageDraw.Draw(picture)
    gone, last = 0, RAILS[0]
    for x, y in RAILS[1:]:
        dx, dy = x - last[0], y - last[1]
        step = math.hypot(dx, dy)
        gone += step
        if gone >= 7 and step:
            nx, ny = -dy / step, dx / step
            draw.line((x - 10 * nx, y - 8 * ny, x + 10 * nx, y + 8 * ny), "#6b3a2e", 3); draw.line((x - 10 * nx, y - 8 * ny - 1, x + 10 * nx, y + 8 * ny - 1), "#96573a", 1)
            gone = 0
        last = (x, y)
    for side in (-1, 1):
        points = []
        for (x0, y0), (x1, y1) in zip(RAILS, RAILS[1:]):
            step = math.hypot(x1 - x0, y1 - y0) or 1
            points.append((x0 - side * 6 * (y1 - y0) / step, y0 + side * 5 * (x1 - x0) / step))
        draw.line([(x + 1, y + 1) for x, y in points], "#332f42", 2); draw.line(points, "#b0bccb", 1)
    img = np.array(picture)

    shade = (Y >= lip + CLIFF) & (Y < lip + CLIFF + 7)
    put(shade, np.array(img * 0.72, np.uint8))
    put(face & (noise(14, 41, 2) > 0.62), MOSS[2])

    stairs = np.zeros((H, W), bool)
    for sx0, sy0, sx1, sy1 in STAIRS:
        stairs |= (X >= sx0) & (X < sx1) & (Y >= sy0) & (Y < sy1)

    # water
    pool = np.hypot(X - 1934, (Y - (LIP + 66)) * 1.5) - 74
    river = np.minimum(line_distance(RIVER) - RIVER_WIDTH, pool)
    ponds = np.min([(np.hypot((X - x) / rx, (Y - y) / ry) - 1) * ry for x, y, rx, ry in PONDS], axis=0)
    small = [np.minimum((np.hypot((X - x) / rx, (Y - y) / ry) - 1) * ry, 60) for x, y, rx, ry in (SPRING, POOL)]
    warm = np.minimum(*small)
    water = np.minimum(np.minimum(river, ponds), np.minimum(line_distance(BROOK) - 8, warm)) + wobble * np.where(warm < 20, 2, np.where(line_distance(BROOK) < 24, 2.5, 4))
    water = np.where(face, 9, water)
    beach = np.where(warm < 20, 5, 9)
    put((water < beach) & ~face, quantise(mid * 0.5 + fine * 0.5, ["cf9d68", "dcb27f", "e8c795"], 0.3, 0.7)); put((water >= beach - 1) & (water < beach) & ~face, GRASS[1])
    put((water < beach) & (pit < 0), "c7aa92"); put((water >= beach - 1) & (water < beach) & (pit < 0), "7d6a68")
    put(water < 2, "b98253"); put(water < 0, "93d3d6")
    depth = np.clip(-water / 30, 0, 1) + (mid - 0.5) * 0.35
    put(water < -2, quantise(depth, ["5cb0c4", "4a9fb9", "3a8bab", "327d9f"], 0.0, 0.85))
    glint = (water < -5) & (noise(7, 71, 1) > 0.72) & ((Y + np.round(wobble * 2)) % 6 == 0); put(glint, "7cc4d0")
    put((water < -6) & (noise(9, 73, 1) > 0.88), "327d9f")
    hot = (water < 0) & (warm < 20)
    put(hot, quantise(np.clip(-water / 40, 0, 1) + (mid - 0.5) * 0.4, ["c2f0dc", "8fdccb", "62c4bd", "43a9ad"], 0.0, 0.85)); put(hot & (noise(7, 71, 1) > 0.74) & ((Y + np.round(wobble * 2)) % 5 == 0), "d6f3ea")

    dry = stairs.copy()
    for x0, y0, x1, y1 in BRIDGES:
        deck = (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
        dry |= deck
    land = SimpleNamespace(img=img, X=X, Y=Y, fine=fine, mid=mid, wobble=wobble, bayer=bayer, water=np.where(face, 9, water))
    for i, (box, kind) in enumerate(STAIRS.items()):
        joins.stairs(land, box, kind, 40 + i)
    for i, (box, kind) in enumerate(BRIDGES.items()):
        joins.bridge(land, box, kind, 50 + i)
    dry |= (X > 797) & (X < 851) & (Y > 2222) & (Y < 2246)
    for x, y in STEPS:
        for grow, dy, c in ((1.16, 3, "1f4a6e"), (1, 1, "7b778c"), (1, -1, "c6c4c8"), (0.7, -2, "e6e4de")):
            put(np.hypot((X - x) / (9 * grow), (Y - y - dy) / (6 * grow)) < 1, c)
    first, last = STEPS[0], STEPS[-1]
    dry |= (X > first[0] - 14) & (X < last[0] + 14) & (abs(Y - first[1]) < 12)

    return img, ((water < 1) | face | walls) & ~dry, water, path, way, field, np.minimum(abs(quarry + 1), np.where(quarry < 0, abs(pit + 1), 99)), shares, land


def scatter(img, solid, water, path, field, edge, shares):
    """Finds, trees and undergrowth wherever nothing else happens."""
    sheets = json.loads((ROOT / "assets" / "sheets.json").read_text())
    places = (DECK, TERRACE, PATIO, PLAZA, FIELD, YARD, POTTERY, SAWDUST, CAMP, *STAIRS)
    busy = [(a[0] - 14, a[1] - 14, a[2] + 14, a[3] + 14) for a in places]
    busy += [(130, 440, 580, 890), (756, 500, 910, 690), (1190, 540, 1570, 740), (1100, 600, 1640, 1230), (150, 1110, 780, 1480), (1690, 1080, 1850, 1200), (2060, 520, 2500, 980), (2080, 1050, 2490, 1180), (2190, 1240, 2350, 1400),
             (1640, 1420, 1700, 1470), (1590, 1690, 1720, 1870), (2030, 1610, 2380, 1860), (800, 830, 1120, 1230), (810, 1440, 1190, 1850), (1095, 110, 1285, 270), (650, 1200, 740, 1260),
             (2000, 2060, 2470, 2470)]
    cells = {}

    def take(x, y, r):
        cells.setdefault((x // 64, y // 64), []).append((x, y, r))

    for p in props:
        if p["sheet"] in ("picnic", "fairy_ring") or not p.get("flat") and p["sheet"] not in ("light_shaft", "spring_steam", "spring_veil"):
            take(p["x"], p["y"], 40 if p["sheet"] in ("hollow_oak", "giant_log", "cart", "tent", "beehives", "hammock", "fairy_ring", "picnic") else 26)
    for s in spots:
        take(s["standX"], s["standY"], 26)

    def clear(x, y, r):
        return all(math.hypot(x - tx, (y - ty) * 1.4) > r + tr for i in (-1, 0, 1) for j in (-1, 0, 1) for tx, ty, tr in cells.get((x // 64 + i, y // 64 + j), ()))

    def free(x, y, r, gap, roomy=False):
        if not (8 <= x < W - 8 and 24 <= y < H - 4) or LIP - 16 < y < LIP + CLIFF + 14:
            return False
        if solid[y, x] or water[y, x] < 12 or path[y, x] < gap or field[y, x] < gap or edge[y, x] < 16 or edge[max(0, y - 24), x] < 16:
            return False
        return (roomy or not any(a <= x <= c and b <= y <= d for a, b, c, d in busy)) and clear(x, y, r)

    counts = 0
    spread = random.Random(77)
    named = {a[0]: a[2:] for a in AREAS}
    named["Cloud Forest"] = (0, 0, 1830, LIP)  # nobody gets across the river up there

    def finds(what):
        nonlocal counts
        for area, items in what.items():
            for item in (item for item, n in items for _ in range(n)):
                pick = spread_in(spread, named[area])
                for _ in range(400):
                    x, y = pick()
                    clearing = not any(a[0] - 6 <= x <= a[2] + 6 and a[1] - 6 <= y <= a[3] + 12 for a in places)
                    if clearing and free(x, y, 22, 6, roomy=True):
                        spot("Forage", x, y, counts, item=item); take(x, y, 24); counts += 1
                        break
                else:
                    raise SystemExit(f"no room for {item}")

    finds(FORAGE)
    for item, x, y in CLAY:
        spot("Forage", x, y, counts, item=item); take(x, y, 24); counts += 1
    finds(FAR_FORAGE)

    keep = (path < 2) | (field < 0) | ((water < 0) & (X < 700)) | (water < -26)
    for x0, y0, x1, y1 in (*places, (262, 500, 402, 670), (766, 512, 904, 670), (1206, 552, 1554, 730), (1690, 1080, 1850, 1190), (2060, 530, 2480, 780), (2190, 1240, 2350, 1390), (684, 1176, 728, 1242), (1320, 1590, 1400, 1690), (2060, 880, 2520, 1006), (1110, 120, 1270, 240), (2010, 2050, 2460, 2460)):
        keep |= (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
    for s in spots:
        keep[max(0, s["y"] - 40):s["y"] + 12, max(0, s["x"] - 26):s["x"] + 26] = True
    for p in props:
        if p["sheet"] in ("shrine", "cart", "picnic", "beehives", "easel", "hammock", "fairy_ring", "giant_log", "stone_lantern", "cairn", "campfire", "tent", "sign", "arch", "swing", "hollow_oak", "birdhouse", "angler"):
            size = sheets[p["sheet"]]
            keep[max(0, p["y"] - size["height"]):p["y"], max(0, p["x"] - size["width"] // 3):p["x"] + size["width"] // 3] = True
    total = np.pad(np.cumsum(np.cumsum(keep, axis=0, dtype=np.int64), axis=1), ((1, 0), (1, 0)))

    def hides(x, y, sheet):
        half, tall = sheets[sheet]["width"] * 0.42, sheets[sheet]["height"] - 6
        x0, x1, y0, y1 = max(0, int(x - half)), min(W, int(x + half)), max(0, y - tall), max(1, y - 14)
        return (total[y1, x1] - total[y0, x1] - total[y1, x0] + total[y0, x0]) > 0.05 * (x1 - x0) * (y1 - y0)

    kinds = list(BIOMES.values())

    def biome(x, y):
        """One of the biomes around, by its share here. So a border has some of both."""
        return rnd.choices(kinds, shares[:, y // SHARE, x // SHARE])[0]

    def one_of(what):
        return rnd.choices(list(what), what.values())[0]

    def grow(what, x, y):
        sheet, _, tag = what.partition(":")
        if sheet in ("rock", "boulder", "slab", "cairn", "copper_rock"):
            prop(sheet, x, y, frame=rnd.randrange(sheets[sheet]["frames"]))
        elif sheet in ("stump", "log", "snag"):
            prop(sheet, x, y, frame=0)
        else:
            prop(sheet, x, y, tag or "sway")

    wide = {"cedar": 23, "willow": 27, "moor_pine": 21, "boulder": 21, "slab": 21, "log": 22, "poplar": 13, "cypress": 13, "fruit_tree": 17, "cairn": 14, "copper_rock": 16}
    thick = noise(150, 301, 2)
    for _ in range(36000):
        x, y = rnd.randrange(8, W - 8), rnd.randrange(24, H - 5)
        border = min(x, W - x, (H - y) * 1.2)
        here = biome(x, y)
        if border > 90 and rnd.random() > (here["few"] if here["few"] == 1 else here["few"] * max(0.0, (thick[y, x] - 0.45) * 6)):
            continue
        kind = one_of(here["trees"])
        r = wide.get(kind, 17 if y < LIP else 19)
        if free(x, y, r, 16) and not hides(x, y, kind):
            grow(kind, x, y); take(x, y, r)
            # something small in its shade
            for _ in range(rnd.choice((0, 0, 1, 2))):
                what = one_of(here["under"])
                u, v = x + rnd.choice((-1, 1)) * rnd.randrange(17, 30), y + rnd.randrange(-4, 12)
                if what not in ("stump", "log") and free(u, v, -4, 8):
                    grow(what, u, v); take(u, v, 10)
    # stones lie together: a big one, smaller ones around it, and something green that found shelter
    for _ in range(9000):
        x, y = rnd.randrange(16, W - 16), rnd.randrange(30, H - 6)
        here = biome(x, y)
        # What broke off the cliff lies below it.
        fallen = LIP + CLIFF < y < LIP + CLIFF + 46 and thick[y, x] > 0.5
        if rnd.random() > (0.5 if fallen else 0.12 * here.get("stones", 0)):
            continue
        kind = one_of({"boulder": 2, "rock": 3} if fallen else here["kinds"])
        r = wide.get(kind, 12)
        if free(x, y, r, r + 2):
            grow(kind, x, y); take(x, y, r)
            for _ in range(rnd.choice((0, 1, 2, 3))):
                a = rnd.uniform(0, math.tau)
                u, v = round(x + (r + 13) * math.cos(a)), round(y + (r + 6) * 0.6 * math.sin(a))
                what = one_of(here["under"]) if rnd.random() < 0.6 else "rock"
                if what not in ("stump", "log") and free(u, v, -6, 9):
                    grow(what, u, v); take(u, v, 10)
    drift = noise(70, 311, 2)
    count = 620
    for _ in range(16000):
        x, y = rnd.randrange(12, W - 12), rnd.randrange(30, H - 4)
        here = biome(x, y)
        if rnd.random() > here.get("carpet", 0):
            continue
        lush = here["carpet"] > 0.5
        what = one_of(here["under"])
        r = {"log": 24, "stump": 13, "bush": 13}.get(what, 8 if lush else 11)
        if count and drift[y, x] > (0.45 if lush else 0.53) and free(x, y, r, 9):
            grow(what, x, y); take(x, y, r); count -= 1

    tufts = 0
    for _ in range(26000):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(30, H - 5)
        flowery = 800 < x < 1120 and 830 < y < 1230 or 2030 < x < 2460 and 1610 < y < 1860
        built = any(a[0] - 4 <= x <= a[2] + 4 and a[1] - 4 <= y <= a[3] + 10 for a in places)
        if tufts < 1500 and not built and free(x, y, 3 if flowery else 5, 3, roomy=True):
            prop("tuft", x, y, rnd.choice(biome(x, y)["tufts"]), solid=False); take(x, y, 6); tufts += 1
    for x, y in RAILS[::3]:
        take(round(x), round(y), 14)
    # what is too low to stand in the way is painted on the ground
    low = np.array(Image.open(ROOT / "assets" / "clover.png").convert("RGBA"))
    for _ in range(9000):
        x, y = rnd.randrange(20, W - 20), rnd.randrange(30, H - 12)
        built = any(a[0] - 4 <= x <= a[2] + 4 and a[1] - 4 <= y <= a[3] + 18 for a in places)
        if built or drift[H - 1 - y, x] < 0.5 or not free(x, y, 2, 14, roomy=True):
            continue
        kind = one_of(biome(x, y)["floor"])
        if kind != "pebbles" and QUARRY[1] - 190 < y < QUARRY[1] + 210 and abs(x - QUARRY[0]) < QUARRY[2]:
            continue
        first = sheets["clover"]["tags"][kind][0] * 30
        leaf = low[:, first:first + 30][:, ::rnd.choice((-1, 1))]
        there = leaf[:, :, 3] > 0
        img[y - 16:y, x - 15:x + 15][there] = leaf[:, :, :3][there]
        take(x, y, 9)
    for _ in range(6000):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(LIP + 50, H - 5)
        if 1 < water[y, x] < 7 and path[y, x] > 24 and clear(x, y, 14) and not (2000 < x < 2480 and y > 2000):
            prop("reeds", x, y, "sway", solid=False); take(x, y, 8)
    ripples = 0
    for _ in range(5000):
        x, y = rnd.randrange(30, W - 30), rnd.randrange(20, H - 10)
        crossing = any(a[1] - 20 < y < a[3] + 26 for a in BRIDGES) or abs(y - 1660) < 30 or LIP - 6 < y < LIP + 60
        if water[y, x] < -20 and not crossing and clear(x, y, 26) and math.hypot(x - SPRING[0], y - SPRING[1]) > 130:
            if water[y, x] > -34 and y > LIP and rnd.random() < 0.35:
                prop("lily", x, y, "bob", solid=False, flat=True)
            else:
                prop("ripple", x, y, "abc"[ripples % 3], solid=False, flat=True); ripples += 1
            take(x, y, 8)


def spread_in(spread, area):
    x0, y0, x1, y1 = area
    return lambda: (spread.randrange(x0 + 20, x1 - 20), spread.randrange(max(50, y0 + 20), y1 - 16))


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
    """Takes away scattered trees and stones until every gap is wide enough, and reports what is left. Next to a bush nobody expects a way."""
    while True:
        removed, left = set(), []
        for gap in tight_gaps(collision(ground)):
            beside = [i for i, b in enumerate(blocks) if b and b[0] < gap[2] + 5 and b[2] > gap[0] - 5 and b[1] < gap[3] + 5 and b[3] > gap[1] - 5]
            if any(owners[i]["sheet"] == "bush" for i in beside if i in owners):
                continue
            loose = [i for i in beside if i in owners and id(owners[i]) in scattered]
            if loose:
                removed.add(loose[-1])
            else:
                left.append(gap)
        if not removed:
            return left
        for i in removed:
            props.remove(owners[i])
            blocks[i] = None


def check_feet():
    """Reports what can be walked through, and feet that do not lie below the lowest painted pixels."""
    sheets = json.loads((ROOT / "assets" / "sheets.json").read_text())
    for name, number in sorted({(p["sheet"], p.get("frame", 0)) for p in props if not p.get("flat") and p["sheet"] not in FOOTLESS}):
        feet = footprint(name, number)
        if not feet:
            print("no foot:", name)
            continue
        size, density = sheets[name], sheets[name]["density"]
        w, h = size["width"] * density, size["height"] * density
        painted = np.array(Image.open(ROOT / "assets" / f"{name}.png").convert("RGBA").crop((number * w, 0, (number + 1) * w, h)))[..., 3] > 127
        low = np.nonzero(painted.any(axis=1))[0].max() + 1
        base = np.nonzero(painted[max(0, low - 7 * density):low].any(axis=0))[0] / density - size["width"] / 2
        left, right = min(f[0] for f in feet), max(f[2] for f in feet)
        shared = min(right, base.max()) - max(left, base.min())
        if shared < 0.65 * (right - left) or shared < 0.33 * (base.max() - base.min()):
            print(f"foot of {name} {number}: {left} to {right}, but painted {base.min():.0f} to {base.max():.0f}")


def rows(grid, water, path, way, field):
    """One letter per cell: # wall, v falling water, ~ water to swim in, - a bridge over water, : dirt, = stone, _ wood, . grass."""
    out = np.full(grid.shape, ".")
    middle = (slice(CELL // 2, None, CELL), slice(CELL // 2, None, CELL))
    step = np.array([letter for _, letter, _ in WAYS.values()])[way]
    out[(path < 0)[middle]] = step[middle][(path < 0)[middle]]
    out[(field < 0)[middle]] = ":"
    for letter, areas in (("=", (TERRACE, PATIO, PLAZA, YARD, POTTERY, *STAIRS)), ("_", (DECK, *BRIDGES))):
        for x0, y0, x1, y1 in areas:
            out[y0 // CELL:-(-y1 // CELL), x0 // CELL:x1 // CELL] = letter
    out[grid] = "#"
    wet = (water < 1).reshape(H // CELL, CELL, W // CELL, CELL).mean(axis=(1, 3)) > 0.5
    out[grid & wet & ~collision(np.zeros_like(grid))] = "~"
    out[LIP // CELL:(LIP + CLIFF) // CELL, (FALL_X - FALL_HALF) // CELL:(FALL_X + FALL_HALF) // CELL] = "v"
    out[(out == "_") & (water < 0)[middle]] = "-"
    return ["".join(row) for row in out]


def furnish_home():
    prop("home_room", home.MIDDLE[0], home.MIDDLE[1] + home.PICTURE[1] // 2, frame=0, solid=False, flat=True)
    prop("round_rug", *home.RUG, frame=0, solid=False, flat=True)
    for at in home.WINDOWS:
        prop("home_window", *at, "day", solid=False)
    for sheet, x, y, tag, _ in home.FURNITURE:
        prop(sheet, x, y, tag, None if tag else 0, solid=False)
    for x, y in home.BEDS:
        prop("bed_cover", x, y, "asleep", solid=False, sort=y + 2)
    for kind, i, at, to in home.SPOTS:
        spot(kind, *at, i, to=to)


def preview(img, grid, out, show_grid=False):
    im = Image.fromarray(img).convert("RGBA")
    if show_grid:
        o = np.zeros((H, W, 4), np.uint8); o[np.kron(grid, np.ones((CELL, CELL), bool))] = (255, 0, 60, 110)
        im.alpha_composite(Image.fromarray(o))
    sheets = json.loads((ROOT / "assets" / "sheets.json").read_text())
    cut = {}

    def sprite(sheet, frame):
        if (sheet, frame) not in cut:
            size, density = (sheets[sheet]["width"], sheets[sheet]["height"]), sheets[sheet]["density"]
            w, h = (side * density for side in size)
            cut[sheet, frame] = Image.open(ROOT / "assets" / f"{sheet}.png").convert("RGBA").crop((frame * w, 0, (frame + 1) * w, h)).resize(size, Image.BOX)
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
    img, solid, water, path, way, field, edge, shares, land = paint()
    layout(solid)
    planned = {id(p) for p in props}
    scatter(img, solid, water, path, field, edge, shares)
    props[:] = [p for p in props if not (p["sheet"] == "willow" and abs(p["x"] - FALL_X) < 110 and LIP < p["y"] < LIP + 170)]
    scattered = {id(p) for p in props} - planned
    ground = solid.reshape(H // CELL, CELL, W // CELL, CELL).mean(axis=(1, 3)) > 0.5
    check_feet()
    for gap in clear_ways(ground):
        print("narrow gap at", gap)
    grid = collision(ground)
    walls = rows(grid, water, path, way, field)
    built = [b for i, b in enumerate(blocks) if b and i in owners and id(owners[i]) in planned and owners[i]["sheet"] in BUILT]
    for tag, frame, x, y in joins.settle(land, built, lambda x, y: walls[y // CELL][x // CELL]):
        prop("skirt", x, y, frame=list(joins.GREENS).index(tag) * len(joins.SPANS) + frame, solid=False)
    furnish_home()
    walls += home.rows(CELL, W, H)
    Image.fromarray(img).save(ROOT / "assets" / "ground.png")
    lights = [[p["x"], p["y"] - 44, 58, 44] for p in props if p["sheet"] == "lantern"]
    cx, cy = CAFE
    lights += [[cx - 121, cy - 103, 54, 60], [cx + 121, cy - 103, 54, 60], [cx, cy + 50, 130, 50], [303, 614, 40, 40], [369, 614, 40, 40], [824, 626, 48, 30], [2200, 732, 60, 40], [2270, 1320, 70, 40]]
    shine = {"stone_lantern": (24, 40), "crystal": (18, 34), "mine_mouth": (54, 56), "fairy_ring": (16, 40)}
    lights += [[p["x"], p["y"] - shine[p["sheet"]][0], shine[p["sheet"]][1], shine[p["sheet"]][0]] for p in props if p["sheet"] in shine]
    lights += [[p["x"] + (19 if p["sheet"] != "house_green" else -19), p["y"] - 30, 36, 30] for p in props if p["sheet"].startswith("house")]
    lights += [[x, y, radius, height] for x, y, radius, height in home.LAMPS]
    (ROOT / "assets" / "world.json").write_text(json.dumps({
        "width": W, "height": H, "cell": CELL, "walls": walls,
        "props": props, "spots": spots, "lights": lights, "critters": critters,
        "fall": [FALL_X - FALL_HALF, LIP, FALL_X + FALL_HALF, LIP + CLIFF], "roof": DECK, "home": home.FLOOR,
        "river": {"points": [[round(x), round(y)] for x, y in RIVER], "half": RIVER_WIDTH, "fall": [LIP, LIP + CLIFF]},
        "areas": [{"name": n, "ambience": a, "rect": r} for n, a, *r in AREAS]}, separators=(",", ":")))
    print(len(props), "props", len(spots), "spots", len(lights), "lights")
    preview(img, grid, None)
    if len(sys.argv) > 1:
        preview(img, grid, sys.argv[1], "grid" in sys.argv)
