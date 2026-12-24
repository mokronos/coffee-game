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
from PIL import Image, ImageDraw
from scipy import ndimage

from px import RAMPS, rgb

ROOT = Path(__file__).resolve().parent.parent
W, H, CELL = 2560, 2560, 4
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)
GRASS = ["2f6645", "417c49", "57934d", "6da552", "87b85a", "a9cc68"]
MOSS = ["1f4a44", "2a5c4b", "377052", "478358", "5f9a5f", "84b56c"]


def noise(scale, seed, octaves=2):
    out, total = np.zeros((H, W), np.float32), 0
    for o in range(octaves):
        s = scale / 2 ** o
        grid = np.random.default_rng(seed + o).random((int(H / s) + 3, int(W / s) + 3)).astype(np.float32)
        gx, gy = X[0] / s, Y[:, :1] / s
        ix, iy = gx.astype(int), gy[:, 0].astype(int)
        fx, fy = gx - ix, gy - iy[:, None]
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        lines = grid[iy] * (1 - fy) + grid[iy + 1] * fy
        out += (lines[:, ix] * (1 - fx) + lines[:, ix + 1] * fx) / 2 ** o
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

RIVER = smooth([(1930, -20), (1900, 130), (1915, 280), (1960, 420), (1905, 560), (1870, 700), (1900, 850), (1875, 1000), (1905, 1140), (1870, 1290), (1800, 1430), (1820, 1580), (1770, 1720), (1750, 1960), (1800, 2120), (1858, 2280), (1830, 2430), (1800, 2590)])
BROOK = smooth([(782, 1868), (770, 1950), (810, 2040), (846, 2140), (812, 2240), (836, 2340), (806, 2450), (826, 2590)])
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
    ("Quiet Clearing", "meadow", 1960, 1590, 2520, 1890), ("Heather Moor", "meadow", 60, 1980, 740, 2500), ("Whispering Timber", "forest", 880, 1970, 1720, 2520),
    ("Copper Hollow", "garden", 1950, 2000, 2520, 2500),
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
    [(1010, 1760), (1034, 1880), (1060, 2000), (1130, 2110), (1220, 2210), (1300, 2290)],
    [(1430, 1770), (1446, 1900), (1480, 2030), (1420, 2160), (1300, 2290)],
    [(1300, 2290), (1470, 2324), (1640, 2300), (1740, 2290), (1980, 2290), (2050, 2262)],
    [(2180, 1680), (2226, 1790), (2180, 1890), (2070, 1970), (1980, 2080), (1950, 2200), (1970, 2290)],
    [(2180, 1680), (2350, 1770), (2450, 1890), (2520, 2030), (2520, 2170), (2470, 2262), (2390, 2236)],
    [(2050, 2262), (2150, 2246), (2280, 2236), (2390, 2236)],
    [(690, 1690), (650, 1820), (560, 1920), (490, 2030), (470, 2130)],
    [(430, 1530), (270, 1600), (150, 1740), (170, 1900), (290, 2030), (470, 2130)],
    [(470, 2130), (600, 2200), (740, 2226), (900, 2232), (1010, 2262), (1150, 2296), (1300, 2290)],
    [(470, 2130), (320, 2160), (236, 2270), (270, 2390), (420, 2430), (590, 2390), (670, 2214)],
    [(1300, 2290), (1250, 2400), (1110, 2450), (970, 2390), (1010, 2262)],
    [(1470, 2324), (1540, 2430), (1640, 2470), (1730, 2440)],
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
CAMP = (1190, 2236, 1410, 2352)
BRIDGES = [(1812, 776, 1964, 822), (1742, 1376, 1894, 1420), (1776, 2268, 1936, 2314)]
STAIRS = [(600, 366, 644, 420), (1480, 366, 1524, 420), (2270, 2274, 2310, 2326)]
PONDS = [(440, 1740, 118, 62), (420, 130, 86, 38), (782, 1862, 24, 13)]
SPRING = (440, 2286, 104, 54)
POOL = (2350, 2392, 40, 15)
QUARRY = (2236, 2262, 240, 214)  # middle and half size of the hole
PIT = (2290, 2360, 136, 76)
RAILS = smooth([(2196, 2112), (2196, 2146), (2226, 2176), (2290, 2182), (2400, 2182)])
STEPS = [(round(river_x(1660)) - 48 + i * 19, 1660 + (3 if i % 2 else -3)) for i in range(6)]

SOLID = {  # half width, depth of the footprint behind the feet. Bushes, reeds and tufts can be walked through.
    "oak": (5, 5), "birch": (4, 4), "birch_tree": (4, 4), "blossom": (5, 5), "maple": (5, 5), "pine": (4, 4), "rock": (9, 5),
    "cottage": (56, 52), "roast_shed": (58, 40), "cafe_wall": (166, 40), "counter": (92, 26), "back_bar": (56, 12), "water_mill": (54, 14),
    "stall": (60, 26), "cafe_corner": (28, 10), "barrel": (7, 5), "crate": (9, 6), "sack": (6, 4), "lantern": (2, 3),
    "sign": (2, 3), "fence": (17, 3), "roaster": (24, 14), "wild_coffee": (9, 5), "well": (16, 12),
    "chalkboard": (6, 3), "house_blue": (48, 44), "house_green": (48, 44), "house_red": (48, 44), "fountain": (34, 20), "workshop": (68, 12), "workbench": (30, 12),
    "woodpile": (24, 8), "kiln": (30, 24), "potters_wheel": (18, 12), "pot_shelf": (30, 8), "scarecrow": (3, 3), "hay": (14, 9), "coop": (26, 20), "mailbox": (3, 3),
    "veg_bed": (28, 16), "standing_stone": (7, 5), "stump": (7, 5), "log": (19, 5), "bench": (18, 5), "notice_board": (22, 6),
    "cedar": (9, 6), "timber": (10, 7), "ironbark": (10, 7), "moonwood": (10, 7), "iron_rock": (21, 9), "sky_rock": (21, 9), "forge": (40, 16), "store_chest": (15, 8), "willow": (7, 5), "moor_pine": (4, 4), "poplar": (4, 4), "cypress": (4, 4), "fruit_tree": (4, 4), "hollow_oak": (19, 9), "snag": (4, 4), "swing": (5, 5),
    "boulder": (18, 9), "slab": (17, 8), "copper_rock": (14, 7), "ore_rock": (21, 9), "crystal": (13, 7), "cairn": (9, 6), "giant_log": (52, 12), "cart": (26, 9), "stone_lantern": (6, 5),
    "beehives": (31, 6), "campfire": (16, 8), "tent": (36, 26), "sawbuck": (28, 7), "axe_stump": (7, 5), "minecart": (19, 7), "crane": (20, 7), "shrine": (15, 8), "easel": (11, 5), "birdhouse": (2, 3),
}
ARCH = ((-58, -50), (50, 58))
POSTS = ((-42, -36), (38, 44))
RUINS = [[(-12, 12)], [(-12, 12)], [(-29, -15), (14, 29)]]
FORAGE = {  # what grows where: item, how many, area
    "Birch Walk": (("wood", 5), ("berry", 2)), "Flower Meadow": (("flower", 7),), "Blossom Orchard": (("flower", 2), ("wood", 2)), "Old Ruins": (("stone", 5),),
    "Cloud Forest": (("glowcap", 6), ("wood", 2), ("stone", 2)), "Carpenter's Clearing": (("wood", 4),), "Quiet Clearing": (("berry", 5), ("flower", 2)),
    "Duck Pond": (("stone", 3), ("berry", 2)), "Home Hollow": (("flower", 2),), "River Mill": (("stone", 2),),
}
FAR_FORAGE = {"Whispering Timber": (("wood", 6), ("glowcap", 4), ("berry", 2)), "Copper Hollow": (("stone", 6),), "Heather Moor": (("flower", 5), ("berry", 4), ("stone", 2))}
CLAY = [("clay", 1640, 1720), ("clay", 1680, 1776), ("clay", 1624, 1800), ("clay", 1664, 1850), ("kaolin", 1760, 236), ("kaolin", 1836, 300), ("kaolin", 1812, 470)]
# What grows and lies where. A place is an ellipse or a line of points with a width; beyond it everything thins out slowly and mixes with the neighbours.
# ground: four tones of grass. The numbers are shares. few: how many trees stand there, 1 is a dense wood.
BIOMES = {
    "dale": dict(ground=["417c49", "57934d", "6da552", "87b85a"], trees={"oak": 4, "birch": 2, "fruit_tree": 1, "birch_tree": 1, "poplar": 0.5}, few=0.5,
                 under={"bush": 4, "fern:green": 2}, stones={"rock": 3, "boulder": 2}, floor={"clover": 3, "pebbles": 1}, tufts=("grass", "grass", "daisy", "wheat", "bell")),
    "hollow": dict(at=[(330, 700, 210, 150)], ground=["4f9150", "64a857", "7fba5e", "98cb6a"], trees={"fruit_tree": 4, "oak": 2, "blossom": 2}, few=0.45,
                   under={"bush": 4, "heather:violet": 1}, stones={"rock": 1}, floor={"clover": 4}, tufts=("grass", "daisy", "daisy", "poppy")),
    "birches": dict(at=[(470, 975, 280, 90)], ground=["6d9a48", "86a94e", "a0b856", "bcc862"], trees={"birch_tree": 6, "birch": 1, "snag": 0.2}, few=0.85,
                    under={"fern:rust": 3, "bush": 1, "fern:green": 1}, stones={"boulder": 2, "rock": 1}, floor={"leaves": 5, "toadstool": 1}, tufts=("grass", "wheat", "wheat")),
    "meadow": dict(at=[(955, 1030, 150, 190)], ground=["5e9a4e", "74aa55", "8fba5c", "abcb68"], trees={"fruit_tree": 2, "birch": 1}, few=0.3,
                   under={"heather:violet": 3, "bush": 1}, stones={"rock": 1}, floor={"clover": 5}, tufts=("daisy", "poppy", "bell", "wheat")),
    "fields": dict(at=[(440, 1300, 290, 180)], ground=["5f9346", "78a34c", "93b254", "afc25f"], trees={"poplar": 3, "oak": 2, "birch": 1}, few=0.6,
                   under={"bush": 2, "fern:green": 1}, stones={"slab": 1, "rock": 1}, floor={"clover": 2, "pebbles": 1}, tufts=("wheat", "wheat", "grass", "poppy")),
    "court": dict(at=[(1360, 820, 250, 210), (1330, 1320, 200, 100), (850, 640, 160, 130)], ground=["4d9150", "62a455", "79b35a", "93c465"], trees={"cypress": 4, "poplar": 2, "blossom": 2, "oak": 1}, few=0.5,
                  under={"heather:violet": 4, "bush": 3}, stones={"slab": 3, "rock": 1}, floor={"clover": 3, "pebbles": 1}, tufts=("grass", "daisy", "bell")),
    "orchard": dict(at=[(1000, 1660, 200, 200)], ground=["4f9150", "64a257", "7bb35f", "92c26a"], trees={"blossom": 6, "fruit_tree": 2}, few=0.7,
                    under={"bush": 2, "heather:pale": 1}, stones={"rock": 2}, floor={"clover": 4}, tufts=("daisy", "grass", "bell")),
    "waterside": dict(at=[(440, 1740, 190, 110)], along=[(RIVER, 70), (BROOK, 26)], ground=["3d8450", "519858", "68aa5e", "84bb68"], trees={"willow": 5, "birch": 2, "poplar": 0.6}, few=0.6,
                      under={"fern:green": 3, "bush": 2}, stones={"boulder": 3, "rock": 2}, floor={"pebbles": 4, "clover": 2}, tufts=("grass", "grass", "bell")),
    "bank": dict(at=[(1500, 1720, 200, 140)], ground=["7a9a4e", "93a656", "aab062", "bfbe72"], trees={"maple": 3, "cypress": 2, "snag": 0.5}, few=0.55,
                 under={"fern:rust": 3, "bush": 1}, stones={"slab": 5}, floor={"pebbles": 4, "leaves": 1}, tufts=("wheat", "grass")),
    "village": dict(at=[(2290, 780, 270, 240)], ground=["5a964c", "72a852", "8db85a", "a8c866"], trees={"maple": 6, "oak": 1, "poplar": 2}, few=0.7,
                    under={"bush": 3, "fern:rust": 2}, stones={"rock": 1, "boulder": 1}, floor={"leaves": 5, "clover": 1}, tufts=("grass", "poppy", "daisy")),
    "ruins": dict(at=[(2280, 1120, 230, 80)], ground=["5f8f5c", "739c66", "88a873", "9db381"], trees={"cypress": 5, "maple": 1, "snag": 1}, few=0.6,
                  under={"fern:green": 3, "bush": 1}, stones={"boulder": 5, "cairn": 1}, floor={"pebbles": 4, "clover": 2}, tufts=("grass", "grass", "bell")),
    "joinery": dict(at=[(2270, 1400, 220, 120)], ground=["7f9450", "98a158", "b0ae62", "c6be70"], trees={"maple": 2, "pine": 3, "birch_tree": 2}, few=0.7,
                    under={"stump": 2, "fern:rust": 3, "bush": 1}, stones={"rock": 1, "boulder": 1}, floor={"leaves": 4, "toadstool": 2}, tufts=("grass", "wheat")),
    "clearing": dict(at=[(2240, 1740, 250, 130)], ground=["6ba552", "83b55a", "9dc463", "b4d06e"], trees={"maple": 2, "blossom": 1, "oak": 2, "birch": 2}, few=0.7,
                     under={"bush": 3, "heather:violet": 1}, stones={"boulder": 1}, floor={"clover": 5, "toadstool": 1}, tufts=("daisy", "poppy", "bell", "wheat")),
    "moor": dict(at=[(390, 2300, 340, 290)], ground=["66784f", "7d8858", "959862", "ada870"], trees={"moor_pine": 7, "snag": 1}, few=0.3,
                 under={"heather:purple": 9, "heather:pale": 3, "fern:rust": 1}, stones={"cairn": 2, "boulder": 2, "rock": 1}, floor={"pebbles": 3}, tufts=("wheat", "grass", "bell")),
    "timber": dict(at=[(1290, 2300, 400, 290)], ground=["335942", "416a48", "54794c", "6d8a52"], trees={"cedar": 7, "pine": 2, "snag": 0.4}, few=1.0,
                   under={"fern:dark": 5, "fern:green": 5, "stump": 1, "log": 0.7}, stones={"boulder": 4}, floor={"toadstool": 4, "leaves": 3}, tufts=("grass", "bell")),
    "copper": dict(at=[(2236, 2290, 290, 290)], ground=["79825a", "938f62", "aa9c6b", "c0ad79"], trees={"moor_pine": 3, "snag": 2, "pine": 2}, few=0.4,
                   under={"fern:rust": 3, "bush": 1}, stones={"copper_rock": 5, "rock": 2, "slab": 1}, floor={"pebbles": 6}, tufts=("wheat", "grass")),
    # above the cliff
    "cloud": dict(high=True, ground=["2a5c4b", "377052", "478358", "5f9a5f"], trees={"pine": 6, "oak": 1}, few=1.0,
                  under={"fern:dark": 3, "bush": 2}, stones={"rock": 2, "boulder": 3}, floor={"toadstool": 2, "clover": 1}, tufts=("grass",)),
    "grove": dict(high=True, at=[(150, 160, 230, 170), (2330, 200, 200, 150)], ground=["27523f", "35664a", "47794f", "5f8f58"], trees={"cedar": 5, "pine": 2}, few=1.0,
                  under={"fern:dark": 5, "fern:green": 2}, stones={"boulder": 3}, floor={"toadstool": 4}, tufts=("grass",)),
    "circle": dict(high=True, at=[(1190, 190, 160, 100)], ground=["3a7a58", "4c8f60", "64a468", "82b974"], trees={"birch_tree": 5, "pine": 1}, few=0.6,
                   under={"fern:green": 4, "heather:violet": 3}, stones={"boulder": 4, "cairn": 1}, floor={"clover": 5}, tufts=("bell", "grass", "daisy")),
    "high_moor": dict(high=True, at=[(760, 170, 170, 110), (1700, 200, 110, 120)], ground=["4a6a50", "5c7b58", "728c62", "8a9d6e"], trees={"moor_pine": 5, "pine": 2, "snag": 0.6}, few=0.6,
                      under={"heather:purple": 5, "heather:pale": 2, "fern:dark": 1}, stones={"boulder": 2, "cairn": 1}, floor={"pebbles": 2}, tufts=("bell", "grass")),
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
        shares.append(np.exp(np.maximum(pull, -30))[::SHARE, ::SHARE])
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
    if solid and sheet == "ruin":
        blocks.extend((x + a, y - 8, x + b, y) for a, b in RUINS[frame])
    elif solid and sheet in ("arch", "hammock"):
        blocks.extend((x + a, y - 5, x + b, y) for a, b in (ARCH if sheet == "arch" else POSTS))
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


def layout(solid):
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
    prop("store_chest", 1566, 866, frame=0); spot("Store", 1566, 866, to=(1566, 876))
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
    prop("woodpile", 2380, 1352, frame=0); prop("woodpile", 2390, 1374, frame=0); prop("woodpile", 2164, 1366, frame=0); prop("log", 2140, 1452, frame=0)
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


    far_places(bench, solid)
    small_scenes()


def far_places(bench, solid):
    # the timber: trees to fell, and the camp in the middle
    for i, (x, y) in enumerate(((1060, 2240), (930, 2200), (1270, 2160), (1360, 2494), (1510, 2284), (1620, 2274), (1450, 2500), (1140, 2100), (1010, 2130), (1390, 2150), (1580, 2170), (1130, 2480), (1010, 2400), (1540, 2430))):
        prop("timber", x, y, frame=0); spot("Tree", x, y, i, to=(x, y + 10), item="wood")
    # harder ones: ironbark deep in the timber, moonwood up in the fog
    for i, (sheet, x, y) in enumerate((("ironbark", 870, 2350), ("ironbark", 900, 2470), ("ironbark", 1250, 2520), ("ironbark", 1650, 2466), ("ironbark", 1690, 2110), ("moonwood", 120, 110), ("moonwood", 640, 60), ("moonwood", 1480, 80)), 14):
        prop(sheet, x, y, frame=0); spot("Tree", x, y, i, to=(x, y + 10), item=sheet)
    prop("tent", 1298, 2228); prop("campfire", 1316, 2338, "fire"); prop("sawbuck", 1396, 2268); prop("axe_stump", 1222, 2264); prop("log", 1262, 2350, frame=0); prop("log", 1368, 2352, frame=0)
    prop("woodpile", 1186, 2310, frame=0); prop("woodpile", 1194, 2330, frame=0); prop("crate", 1176, 2262, frame=2); prop("lantern", 1414, 2300, "glow"); prop("lantern", 1188, 2354, "glow")
    prop("giant_log", 970, 2016); prop("giant_log", 1620, 2390)
    for x, y in ((1130, 2150), (960, 2300), (1500, 2130), (1250, 2470), (1590, 2290), (1420, 2480), (1060, 2430)):
        prop("light_shaft", x, y, "shine", sort=y + 70)
    for x, y in ((960, 2330), (1200, 2470), (1470, 2400), (1090, 2230), (1660, 2350)):
        prop("mushrooms", x, y, "glow", solid=False)
    prop("sign", 1078, 1966, "timber"); prop("sign", 1474, 1910, "timber"); prop("sign", 1700, 2262, "copper"); prop("sign", 976, 2216, "moor"); bench(1730, 2424)
    # the quarry: a mine in the wall, rails to the loading place, a crane over the pit
    prop("mine_mouth", 2196, 2118, solid=False); prop("minecart", 2300, 2188, frame=0); prop("minecart", 2352, 2188, frame=1); prop("crane", 2126, 2350, "lift")
    for i, (x, y) in enumerate(((2080, 2180), (2130, 2140), (2400, 2140), (2230, 2372), (2370, 2346), (2070, 2400), (2010, 2300), (2160, 2470), (2300, 2450), (2440, 2300), (2130, 2260))):
        prop("ore_rock", x, y, frame=0); spot("Rock", x, y, i, to=(x, y + 10), item="copper")
    # iron further in, and what fell from the sky onto the moor
    for i, (sheet, x, y) in enumerate((("iron_rock", 2190, 2230), ("iron_rock", 2360, 2236), ("iron_rock", 2060, 2350), ("iron_rock", 2232, 2440), ("iron_rock", 2340, 2466), ("sky_rock", 330, 2070), ("sky_rock", 640, 2450), ("sky_rock", 120, 2330)), 11):
        prop(sheet, x, y, frame=0); spot("Rock", x, y, i, to=(x, y + 10), item={"iron_rock": "iron", "sky_rock": "skystone"}[sheet])
    for x, y in ((2196, 2392), (2408, 2378), (2290, 2136), (2084, 2300)):
        prop("crystal", x, y, "glint")
    prop("crate", 2408, 2206, frame=3); prop("barrel", 2424, 2198); prop("lantern", 2436, 2222, "glow"); prop("lantern", 2046, 2236, "glow"); prop("lantern", 2236, 2282, "glow")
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
    prop("sign", 612, 1866, "moor"); prop("sign", 130, 1800, "moor"); prop("sign", 706, 2196, "timber"); bench(592, 2324); bench(360, 2130)
    critters.extend(("bird", x, y) for x, y in ((300, 2090), (640, 2300), (1200, 2150), (1500, 2450), (2060, 2150)))


def small_scenes():
    """Something to come across on the way from one place to the next."""
    for x, y in ((1056, 566), (1084, 566), (1112, 566), (1056, 592), (1084, 592), (1112, 592), (1056, 618), (1084, 618), (1112, 618)):
        prop("heather", x, y, "violet", solid=False)
    prop("hollow_oak", 1236, 1606, "sway"); prop("swing", 540, 846, "sway"); prop("arch", 2204, 1840, "sway"); prop("arch", 1046, 1938, "sway")
    prop("cart", 880, 1330); prop("picnic", 1744, 640, solid=False); prop("beehives", 742, 1396, "buzz"); prop("easel", 1766, 520); prop("shrine", 716, 230); prop("shrine", 1560, 1960)
    prop("hammock", 760, 1610, "sway"); prop("birdhouse", 560, 700); prop("birdhouse", 1130, 1130); prop("birdhouse", 2060, 1560); prop("angler", 1822, 936, "bob", solid=False); prop("angler", 330, 1812, "bob", solid=False)
    prop("fairy_ring", 730, 1010, "glow", solid=False); prop("fairy_ring", 1360, 1980, "glow", solid=False); prop("giant_log", 2012, 1176); prop("giant_log", 520, 1600)
    prop("trunk_bridge", 824, 2246, solid=False, flat=True); prop("campfire", 2110, 1800, "fire"); prop("log", 2060, 1806, frame=0); prop("axe_stump", 2070, 1766)
    for x, y in ((1344, 1106), (1424, 1106), (640, 2176), (890, 2206), (1000, 1930), (560, 440), (1450, 446), (2060, 1080)):
        prop("stone_lantern", x, y, "glow")
    for x, y in ((1990, 758), (2034, 760), (2078, 758), (1996, 934), (2040, 938)):
        prop("poplar", x, y, "sway")
    prop("picnic", 1580, 2524, solid=False); prop("tent", 2440, 1720); prop("cart", 2000, 2010)


def quantise(value, colors, lo=0.25, hi=0.75):
    index = np.clip(((value - lo) / (hi - lo) * len(colors)).astype(int), 0, len(colors) - 1)
    return np.array([rgb(c) for c in colors], np.uint8)[index]


def hole(place, seed, rough):
    """Distance to the edge of a hole in the ground, negative inside."""
    cx, cy, rx, ry = place
    out = ((abs((X - cx) / rx) ** 2.6 + abs((Y - cy) / ry) ** 2.6) ** (1 / 2.6) - 1) * ry
    return out + (noise(48, seed, 2) - 0.5) * 2 * rough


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

    # dirt paths with a ragged grass edge
    path = np.min([line_distance(p) for p in PATHS], axis=0) - 11 + wobble * 4 + (fine - 0.5) * 3
    put(path < 2.2, GRASS[1]); put((path < 2.2) & (quarry < 4), "8f7462"); put(path < 0.8, "dirt1")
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
        put((wall | rim | crown) & (path < 0), quantise(mid * 0.5 + fine * 0.5, ["b98253", "c4905d", "cf9d68", "d9a972"], 0.3, 0.7))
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
        one = (X >= sx0) & (X < sx1) & (Y >= sy0) & (Y < sy1)
        put(one, "c6c4c8"); put(one & ((Y - sy0) % 6 == 0), "e6e4de"); put(one & ((Y - sy0) % 6 >= 4), "7b778c")
        put(one & ((X < sx0 + 4) | (X >= sx1 - 4)), "7b778c"); put(one & ((X == sx0) | (X == sx1 - 1)), "39354a")
        stairs |= one

    # water
    pool = np.hypot(X - 1934, (Y - (LIP + 66)) * 1.5) - 74
    river = np.minimum(line_distance(RIVER) - RIVER_WIDTH, pool)
    ponds = np.min([(np.hypot((X - x) / rx, (Y - y) / ry) - 1) * ry for x, y, rx, ry in PONDS], axis=0)
    small = [np.minimum((np.hypot((X - x) / rx, (Y - y) / ry) - 1) * ry, 60) for x, y, rx, ry in (SPRING, POOL)]
    warm = np.minimum(*small)
    water = np.minimum(np.minimum(river, ponds), np.minimum(line_distance(BROOK) - 8, warm)) + wobble * np.where(warm < 20, 2, np.where(line_distance(BROOK) < 24, 2.5, 4))
    water = np.where(face & (water > -14), 9, water)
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
        put((X >= x0 + 6) & (X < x1 - 6) & (Y >= y1) & (Y < y1 + 7) & (water < 0), "1f4a6e")
        plank = ((X - x0) // 8).astype(int)
        put(deck, np.array([rgb(c) for c in ("b5774a", "c4804a", "cd8d57")], np.uint8)[(plank * 7) % 3])
        put(deck & ((X - x0) % 8 == 7), "6b3a2e"); put(deck & ((X - x0) % 8 == 0), "e3ab68")
        for y in (y0, y1 - 5):
            put(deck & (Y >= y) & (Y < y + 5), "96573a"); put(deck & (Y == y), "f6d596"); put(deck & (Y == y + 4), "3f2229")
        dry |= deck
    dry |= (X > 797) & (X < 851) & (Y > 2222) & (Y < 2246)
    for x, y in STEPS:
        for grow, dy, c in ((1.16, 3, "1f4a6e"), (1, 1, "7b778c"), (1, -1, "c6c4c8"), (0.7, -2, "e6e4de")):
            put(np.hypot((X - x) / (9 * grow), (Y - y - dy) / (6 * grow)) < 1, c)
    first, last = STEPS[0], STEPS[-1]
    dry |= (X > first[0] - 14) & (X < last[0] + 14) & (abs(Y - first[1]) < 12)

    return img, ((water < 1) | face | walls) & ~dry, water, path, field, np.minimum(abs(quarry + 1), np.where(quarry < 0, abs(pit + 1), 99)), shares


def scatter(img, water, path, field, edge, shares):
    """Finds, trees and undergrowth wherever nothing else happens."""
    sheets = json.loads((ROOT / "assets" / "sheets.json").read_text())
    places = (DECK, TERRACE, PATIO, PLAZA, FIELD, YARD, POTTERY, SAWDUST, CAMP, *STAIRS)
    busy = [(a[0] - 14, a[1] - 14, a[2] + 14, a[3] + 14) for a in places]
    busy += [(140, 440, 560, 800), (756, 500, 910, 690), (1190, 540, 1570, 740), (1120, 850, 1640, 1070), (1690, 1080, 1850, 1200), (2060, 520, 2500, 980), (2080, 1050, 2490, 1180), (2190, 1240, 2350, 1400),
             (1640, 1420, 1700, 1470), (1590, 1690, 1720, 1870), (2030, 1610, 2380, 1860), (820, 850, 1100, 1210), (810, 1440, 1190, 1850), (1095, 110, 1285, 270), (650, 1200, 740, 1260),
             (1030, 530, 1130, 630), (2000, 2060, 2470, 2470)]
    cells = {}

    def take(x, y, r):
        cells.setdefault((x // 64, y // 64), []).append((x, y, r))

    for p in props:
        if not p.get("flat") and p["sheet"] not in ("light_shaft", "spring_steam", "spring_veil"):
            take(p["x"], p["y"], 40 if p["sheet"] in ("hollow_oak", "giant_log", "cart", "tent", "beehives", "hammock", "fairy_ring", "picnic") else 26)
    for s in spots:
        take(s["standX"], s["standY"], 26)

    def clear(x, y, r):
        return all(math.hypot(x - tx, (y - ty) * 1.4) > r + tr for i in (-1, 0, 1) for j in (-1, 0, 1) for tx, ty, tr in cells.get((x // 64 + i, y // 64 + j), ()))

    def free(x, y, r, gap, roomy=False):
        if not (8 <= x < W - 8 and 24 <= y < H - 4) or LIP - 16 < y < LIP + CLIFF + 14:
            return False
        if water[y, x] < 12 or path[y, x] < gap or field[y, x] < gap or edge[y, x] < 16 or edge[max(0, y - 24), x] < 16:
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
            prop(sheet, x, y, tag or "sway", solid=sheet in SOLID)

    wide = {"cedar": 23, "willow": 27, "moor_pine": 21, "boulder": 21, "slab": 21, "log": 22, "poplar": 13, "cypress": 13, "fruit_tree": 17, "cairn": 14, "copper_rock": 16}
    thick = noise(150, 301, 2)
    for _ in range(36000):
        x, y = rnd.randrange(8, W - 8), rnd.randrange(24, H - 5)
        border = min(x, W - x, (H - y) * 1.2)
        here = biome(x, y)
        if border > 90 and rnd.random() > (here["few"] if here["few"] == 1 else here["few"] * max(0.0, (thick[y, x] - 0.4) * 4)):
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
    count = 150
    for _ in range(6000):
        x, y = rnd.randrange(16, W - 16), rnd.randrange(30, H - 6)
        here = biome(x, y)
        kind = one_of(here["stones"])
        r = wide.get(kind, 12)
        if count and free(x, y, r, r + 2):
            grow(kind, x, y); take(x, y, r); count -= 1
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
        lush = here["few"] == 1 or "heather:purple" in here["under"]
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


def rows(grid, water, path, field):
    """One letter per cell: # wall, ~ water to swim in, - a bridge over water, : dirt, = stone, _ wood, . grass."""
    out = np.full(grid.shape, ".")
    middle = (slice(CELL // 2, None, CELL), slice(CELL // 2, None, CELL))
    out[(path < 0)[middle] | (field < 0)[middle]] = ":"
    for letter, areas in (("=", (TERRACE, PATIO, PLAZA, YARD, POTTERY, *STAIRS)), ("_", (DECK, *BRIDGES))):
        for x0, y0, x1, y1 in areas:
            out[y0 // CELL:-(-y1 // CELL), x0 // CELL:x1 // CELL] = letter
    out[grid] = "#"
    out[grid & (water < 0)[middle] & ~collision(np.zeros_like(grid))] = "~"
    out[(out == "_") & (water < 0)[middle]] = "-"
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
    img, solid, water, path, field, edge, shares = paint()
    layout(solid)
    planned = {id(p) for p in props}
    scatter(img, water, path, field, edge, shares)
    scattered = {id(p) for p in props} - planned
    ground = solid.reshape(H // CELL, CELL, W // CELL, CELL).mean(axis=(1, 3)) > 0.5
    for gap in clear_ways(ground):
        print("narrow gap at", gap)
    grid = collision(ground)
    Image.fromarray(img).save(ROOT / "assets" / "ground.png")
    lights = [[p["x"], p["y"] - 44, 58, 44] for p in props if p["sheet"] == "lantern"]
    cx, cy = CAFE
    lights += [[cx - 121, cy - 103, 54, 60], [cx + 121, cy - 103, 54, 60], [cx, cy + 50, 130, 50], [303, 614, 40, 40], [369, 614, 40, 40], [824, 626, 48, 30], [2200, 732, 60, 40], [2270, 1320, 70, 40]]
    shine = {"stone_lantern": (24, 40), "crystal": (18, 34), "mine_mouth": (54, 56), "fairy_ring": (16, 40)}
    lights += [[p["x"], p["y"] - shine[p["sheet"]][0], shine[p["sheet"]][1], shine[p["sheet"]][0]] for p in props if p["sheet"] in shine]
    lights += [[p["x"] + (19 if p["sheet"] != "house_green" else -19), p["y"] - 30, 36, 30] for p in props if p["sheet"].startswith("house")]
    (ROOT / "assets" / "world.json").write_text(json.dumps({
        "width": W, "height": H, "cell": CELL, "walls": rows(grid, water, path, field),
        "props": props, "spots": spots, "lights": lights, "critters": critters,
        "roof": DECK,
        "river": {"points": [[round(x), round(y)] for x, y in RIVER], "half": RIVER_WIDTH},
        "areas": [{"name": n, "ambience": a, "rect": r} for n, a, *r in AREAS]}, separators=(",", ":")))
    print(len(props), "props", len(spots), "spots", len(lights), "lights")
    preview(img, grid, None)
    if len(sys.argv) > 1:
        preview(img, grid, sys.argv[1], "grid" in sys.argv)
