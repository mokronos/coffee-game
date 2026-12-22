"""The valley: paints assets/ground.png and writes assets/world.json (props, collision, spots).

Usage: world.py [preview.png]
"""
import json
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from px import RAMPS, rgb

ROOT = Path(__file__).resolve().parent.parent
W, H, CELL = 1440, 1080, 4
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


def line_distance(points):
    d = np.full((H, W), 1e9, np.float32)
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        dx, dy = x1 - x0, y1 - y0
        t = np.clip(((X - x0) * dx + (Y - y0) * dy) / (dx * dx + dy * dy), 0, 1)
        d = np.minimum(d, np.hypot(X - x0 - t * dx, Y - y0 - t * dy))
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

RIVER = smooth([(1190, -20), (1160, 120), (1178, 250), (1215, 360), (1160, 480), (1135, 580), (1172, 720), (1150, 860), (1090, 980), (1080, 1100)])
PATHS = [smooth(p) for p in (
    [(190, 424), (230, 462), (348, 474), (480, 470), (560, 500)],
    [(348, 262), (344, 360), (348, 474)],
    [(348, 474), (330, 540), (300, 566)],
    [(560, 610), (500, 600), (440, 620)],
    [(720, 660), (712, 730), (724, 800)],
    [(724, 830), (860, 836), (960, 780), (1050, 764)],
    [(890, 606), (990, 596), (1090, 582)],
    [(1190, 582), (1260, 588), (1450, 592)],
    [(1050, 764), (1024, 690), (1010, 596)],
    [(348, 226), (380, 170), (520, 136), (700, 172), (850, 130), (948, 104)],
    [(380, 170), (280, 178), (176, 162)],
    [(280, 836), (270, 880), (300, 916)],
    [(440, 700), (560, 740), (712, 730)],
)]
DECK = (548, 400, 892, 540)
TERRACE = (536, 540, 904, 672)
PATIO = (604, 782, 846, 892)
PLAZA = (1232, 470, 1424, 668)
FIELD = (92, 560, 452, 842)
BRIDGE = (1078, 560, 1200, 606)
STAIRS = (328, 222, 368, 270)
POND = (220, 972, 84, 46)

SOLID = {  # half width, depth of the footprint behind the feet
    "oak": (8, 7), "birch": (6, 6), "blossom": (8, 7), "maple": (8, 7), "pine": (7, 6), "bush": (13, 8), "rock": (12, 8),
    "cottage": (56, 52), "roast_shed": (58, 40), "cafe_wall": (166, 40), "counter": (92, 26), "back_bar": (56, 12), "water_mill": (54, 14),
    "stall": (60, 26), "table": (12, 9), "cafe_corner": (30, 12), "barrel": (9, 7), "crate": (12, 8), "sack": (8, 6), "lantern": (4, 4),
    "sign": (3, 3), "fence": (17, 4), "drying_bed": (36, 14), "roaster": (26, 16), "coffee_plant": (9, 6), "wild_coffee": (12, 7), "well": (18, 14),
    "chalkboard": (8, 4),
}
rnd = random.Random(12)
props, spots, blocks = [], [], []


def prop(sheet, x, y, tag=None, frame=None, solid=True, sort=None, flat=False):
    entry = {"sheet": sheet, "x": x, "y": y}
    if tag:
        entry["tag"] = tag
    if frame is not None:
        entry["frame"] = frame
    if sort is not None:
        entry["sort"] = sort
    if flat:
        entry["flat"] = True
    props.append(entry)
    if solid and sheet in SOLID:
        half, depth = SOLID[sheet]
        blocks.append((x - half, y - depth, x + half, y))


def spot(kind, x, y, index=0, to=None):
    spots.append({"kind": kind, "index": index, "x": x, "y": y, "standX": (to or (x, y))[0], "standY": (to or (x, y))[1]})


def layout():
    # home
    prop("cottage", 190, 420, "idle"); spot("Home", 190, 420, to=(190, 430))
    prop("barrel", 268, 424); prop("lantern", 280, 446, "glow"); prop("crate", 108, 424, frame=2)
    for x in (68, 102, 136):
        prop("fence", x, 500)
    # roasting yard
    prop("roast_shed", 470, 410, "shed"); prop("roaster", 462, 420, "roast"); spot("Roast", 462, 420, to=(494, 436))
    prop("sack", 510, 424); prop("sack", 526, 430); prop("sack", 420, 426); prop("sign", 404, 452, "roast")
    # the cafe: open towards the terrace
    prop("cafe_wall", 720, 402, "idle"); prop("back_bar", 640, 416, frame=0)
    prop("espresso_machine", 662, 394, "brew", solid=False, sort=417); prop("grinder", 612, 394, "idle", solid=False, sort=417)
    spot("Brew", 646, 416, to=(646, 428))
    prop("counter", 730, 488, "counter"); prop("barrel", 574, 426); prop("coffee_plant", 566, 520, "sway"); prop("coffee_plant", 876, 428, "sway")
    prop("cafe_front", 720, 542, "twinkle", solid=False)
    blocks.extend([(548, 534, 562, 542), (878, 534, 892, 542)])
    prop("chalkboard", 566, 566, frame=0); spot("Sign", 566, 566, to=(566, 574))
    for i, (x, y) in enumerate(((690, 498), (722, 502), (754, 498))):
        spot("Queue", x, y, i)
    seats = 0
    for x, y, shade in ((614, 606, True), (706, 640, False), (798, 612, True), (840, 514, False)):
        prop("table", x, y)
        if shade:
            prop("parasol", x, y - 5, "flutter", solid=False)
        for side in (-1, 1):
            prop("chair", x + side * 27, y - 4, frame=0 if side < 0 else 1, solid=False)
            spot("Seat", x + side * 27, y - 3, seats, to=(x + side * 27, y + 6)); seats += 1
    prop("cafe_corner", 866, 660, "idle"); spot("Cat", 884, 652, to=(880, 668))
    for x in (544, 896):
        prop("lantern", x, 676, "glow")
    prop("sign", 916, 590, "river"); prop("sign", 520, 588, "field"); prop("sign", 372, 292, "forest")
    # field
    for i in range(15):
        x, y = 144 + (i % 5) * 64, 634 + (i // 5) * 72
        prop("plot", x, y + 8, frame=0, flat=True); spot("Plot", x, y, i, to=(x, y + 10))
    for x in range(110, 450, 34):
        prop("fence", x, 852) if abs(x - 280) > 24 else None
        prop("fence", x, 572) if abs(x - 300) > 28 else None
    prop("well", 484, 664, "still"); spot("Well", 484, 664, to=(484, 674))
    prop("crate", 112, 586, frame=1); prop("barrel", 440, 592)
    # drying patio
    for i, x in enumerate((656, 736, 816)):
        prop("drying_bed", x - 12, 858, frame=0); spot("Bed", x - 12, 858, i, to=(x - 12, 868))
    prop("lantern", 598, 800, "glow"); prop("sack", 850, 800)
    # washing
    prop("water_mill", 1086, 744, "turn"); spot("Wash", 1060, 744, to=(1052, 756))
    prop("lantern", 1008, 744, "glow"); prop("crate", 1014, 716, frame=1)
    # market
    prop("stall", 1322, 540, "flutter"); spot("Market", 1322, 540, to=(1322, 552))
    prop("crate", 1408, 528, frame=3); prop("crate", 1236, 520, frame=2); prop("barrel", 1240, 548); prop("sign", 1216, 556, "market")
    prop("lantern", 1230, 640, "glow"); prop("lantern", 1412, 640, "glow"); prop("lantern", 1066, 616, "glow"); prop("lantern", 1210, 616, "glow")
    spot("Entrance", 1436, 592); spot("Vendor", 1322, 511)
    # wild coffee in the cloud forest
    for i, (x, y) in enumerate(((180, 142), (510, 112), (708, 150), (940, 84))):
        prop("wild_coffee", x, y, frame=0); spot("Wild", x, y, i, to=(x, y + 10))
    for x, y in ((420, 208), (600, 196), (820, 60)):
        prop("mushrooms", x, y, "glow", solid=False)
    prop("waterfall", 1180, 286, "fall", solid=False, sort=0)


def quantise(value, colors, lo=0.25, hi=0.75):
    index = np.clip(((value - lo) / (hi - lo) * len(colors)).astype(int), 0, len(colors) - 1)
    return np.array([rgb(c) for c in colors], np.uint8)[index]


def paint():
    fine, mid, broad = noise(5, 1, 1), noise(26, 3, 3), noise(170, 7, 2)
    wobble = (noise(22, 11, 2) - 0.5) * 2
    img = quantise(broad * 0.55 + mid * 0.35 + fine * 0.1, GRASS[1:5], 0.3, 0.68)
    lip = 234 + np.round((noise(60, 21, 2) - 0.5) * 18)
    lip = np.repeat(lip[240:241], H, axis=0)
    upper = Y < lip
    img[upper] = quantise(broad * 0.45 + mid * 0.4 + fine * 0.15, MOSS[1:5], 0.3, 0.7)[upper]

    def put(mask, colors):
        img[mask] = colors[mask] if isinstance(colors, np.ndarray) else rgb(colors)

    stamps = random.Random(5)
    for _ in range(9500):
        x, y = stamps.randrange(3, W - 4), stamps.randrange(3, H - 4)
        pal = MOSS if upper[y, x] else GRASS
        light = stamps.random() < 0.55
        c = rgb(pal[5 if light and stamps.random() < 0.35 else 4 if light else 1])
        for dx, dy in ((-1, -1), (0, 0), (1, -1), (0, -1)) if stamps.random() < 0.5 else ((-1, 0), (0, -1), (0, 0), (2, 0), (2, -1)):
            img[y + dy, x + dx] = c
    for _ in range(900):
        x, y = stamps.randrange(3, W - 4), stamps.randrange(260, H - 4)
        if broad[y, x] > 0.5:
            c = rgb(stamps.choice(("fffaea", "ffe58a", "f0a3bb", "fbd0d6", "b9b4ea")))
            img[y, x] = c; img[y, x + 1] = c; img[y - 1, x] = c; img[y - 1, x + 1] = c; img[y + 1, x] = rgb(GRASS[1])

    # dirt paths with a ragged grass edge
    path = np.min([line_distance(p) for p in PATHS], axis=0) - 11 + wobble * 4 + (fine - 0.5) * 3
    put(path < 2.2, GRASS[1]); put(path < 0.8, "dirt1")
    put(path < -0.6, quantise(mid * 0.5 + fine * 0.5, ["b98253", "c4905d", "cf9d68", "d9a972"], 0.3, 0.7))
    field = box_distance(*FIELD, 22) + wobble * 5 + (fine - 0.5) * 3
    put(field < 1.5, GRASS[1]); put(field < 0, "7a4b35"); put(field < -1.5, quantise(mid * 0.6 + fine * 0.4, ["8f5a3d", "9c6643", "a8714b"], 0.3, 0.7))
    dirt = (path < -3) | (field < -4)
    for _ in range(2600):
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

    flagstones(TERRACE, 10, ["c9a98c", "d8bb9b", "e5ccaa", "f0dcbc"], "a1806f", seed=2)
    flagstones(PLAZA, 26, ["a99fa6", "b9b0b2", "c9c1bf", "dad3cc"], "7b778c", (13, 9), 4)
    flagstones(PATIO, 8, ["bfae9c", "cfbfa9", "dccfb8", "e9dfc9"], "93827c", (22, 15), 6)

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
    # rug where the guests order
    for y in range(496, 526):
        for x in range(664, 796):
            edge = min(x - 664, 795 - x, y - 496, 525 - y)
            c = "8f2a35" if edge < 1 else "efb845" if edge in (2, 3) else "c2443f"
            if edge > 6 and (abs((x - 664) % 22 - 11) + abs(y - 511)) in (6, 7):
                c = "f6d596"
            img[y, x] = rgb(c)
        if y % 2:
            img[y, 661:664] = rgb("fbeccb"); img[y, 796:799] = rgb("fbeccb")

    # cliff between forest and valley
    face = (Y >= lip) & (Y < lip + 32)
    strata = noise(9, 31, 2) * 0.5 + np.repeat(noise(7, 33, 1)[:1], H, axis=0) * 0.3 + 0.2 * (1 - (Y - lip) / 32)
    put(face, quantise(strata, ["565269", "6c6880", "7f7b8f", "97929f", "b0aab0"], 0.3, 0.7))
    put(face & (((Y - lip) + np.round(wobble * 3)) % 11 == 0), "4a4660")
    fringe = 3 + np.repeat(np.random.default_rng(8).integers(0, 5, (1, W // 2 + 1)), 2, axis=1)[:, :W]
    put((Y >= lip) & (Y < lip + fringe), MOSS[3]); put((Y >= lip) & (Y == lip + fringe), MOSS[1]); 
    shade = (Y >= lip + 32) & (Y < lip + 38)
    put(shade, np.array(img * 0.72, np.uint8))
    moss = face & (noise(14, 41, 2) > 0.62); put(moss, MOSS[2])

    sx0, sy0, sx1, sy1 = STAIRS
    stairs = (X >= sx0) & (X < sx1) & (Y >= sy0) & (Y < sy1)
    put(stairs, "c6c4c8"); put(stairs & ((Y - sy0) % 6 == 0), "e6e4de"); put(stairs & ((Y - sy0) % 6 >= 4), "7b778c")
    put(stairs & ((X < sx0 + 4) | (X >= sx1 - 4)), "7b778c"); put(stairs & ((X == sx0) | (X == sx1 - 1)), "39354a")

    # water
    pool = np.hypot(X - 1180, (Y - 296) * 1.5) - 62
    pond = (np.hypot((X - POND[0]) / POND[2], (Y - POND[1]) / POND[3]) - 1) * 46
    river = np.minimum(line_distance(RIVER) - 40, pool)
    water = np.minimum(river, pond) + wobble * 4
    water = np.where(face & (water > -14), 9, water)
    put((water < 9) & ~face, quantise(mid * 0.5 + fine * 0.5, ["cf9d68", "dcb27f", "e8c795"], 0.3, 0.7)); put((water >= 8) & (water < 9) & ~face, GRASS[1])
    put(water < 2, "b98253"); put(water < 0, "93d3d6")
    depth = np.clip(-water / 30, 0, 1) + (mid - 0.5) * 0.35
    put(water < -2, quantise(depth, ["5cb0c4", "4a9fb9", "3a8bab", "327d9f"], 0.0, 0.85))
    glint = (water < -5) & (noise(7, 71, 1) > 0.72) & ((Y + np.round(wobble * 2)) % 6 == 0); put(glint, "7cc4d0")
    put((water < -6) & (noise(9, 73, 1) > 0.88), "327d9f")

    # bridge
    x0, y0, x1, y1 = BRIDGE
    deck = (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
    put((X >= x0 + 6) & (X < x1 - 6) & (Y >= y1) & (Y < y1 + 7) & (water < 0), "1f4a6e")
    plank = ((X - x0) // 8).astype(int)
    put(deck, np.array([rgb(c) for c in ("b5774a", "c4804a", "cd8d57")], np.uint8)[(plank * 7) % 3])
    put(deck & ((X - x0) % 8 == 7), "6b3a2e"); put(deck & ((X - x0) % 8 == 0), "e3ab68")
    for y in (y0, y1 - 5):
        put(deck & (Y >= y) & (Y < y + 5), "96573a"); put(deck & (Y == y), "f6d596"); put(deck & (Y == y + 4), "3f2229")

    wet = (water < 1) & ~((X >= x0) & (X < x1) & (Y >= y0) & (Y < y1))
    cliff = face & ~stairs
    return img, wet | cliff, water, path, field


def scatter(water, path, field):
    """Trees and undergrowth wherever nothing else happens."""
    busy = [(a[0] - 14, a[1] - 14, a[2] + 14, a[3] + 14) for a in (DECK, TERRACE, PATIO, PLAZA, FIELD, STAIRS)]
    busy += [(110, 280, 270, 440), (396, 290, 550, 470), (540, 240, 900, 410), (1020, 640, 1150, 780), (440, 620, 540, 700)]
    taken = [(p["x"], p["y"], 26) for p in props if not p.get("flat")]

    def free(x, y, r, gap):
        if not (0 <= x < W and 24 <= y < H):
            return False
        lip = 234
        if lip - 16 < y < lip + 46 or water[min(H - 1, y), x] < 12 or path[min(H - 1, y), x] < gap or field[min(H - 1, y), x] < gap:
            return False
        if any(a <= x <= c and b <= y <= d for a, b, c, d in busy):
            return False
        return all(math.hypot(x - tx, (y - ty) * 1.4) > r + tr for tx, ty, tr in taken)

    keep = (path < 2) | (field < 0) | ((water < 0) & (X < 330)) | (water < -26)
    for x0, y0, x1, y1 in (DECK, TERRACE, PATIO, PLAZA, STAIRS, (120, 268, 262, 440), (400, 282, 540, 440), (546, 232, 894, 410), (1000, 640, 1150, 760), (1250, 430, 1394, 560), (462, 604, 506, 670)):
        keep |= (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
    for s in spots:
        keep |= np.hypot(X - s["x"], Y - s["y"] + 14) < 30
    total = np.pad(np.cumsum(np.cumsum(keep, axis=0, dtype=np.int64), axis=1), ((1, 0), (1, 0)))

    def hides(x, y, tall):
        x0, x1, y0, y1 = max(0, x - 28), min(W, x + 28), max(0, y - tall), max(1, y - 14)
        return (total[y1, x1] - total[y0, x1] - total[y1, x0] + total[y0, x0]) > 0.05 * (x1 - x0) * (y1 - y0)

    for _ in range(5200):
        x, y = rnd.randrange(8, W - 8), rnd.randrange(24, H - 2)
        edge = min(x, W - x, (H - y) * 1.2)
        forest = y < 234
        if not forest and edge > 110 and rnd.random() > 0.05:
            continue
        kind = rnd.choice(("pine", "pine", "oak", "birch") if forest else ("oak", "birch", "maple", "blossom", "oak") if x < 1000 else ("maple", "birch", "oak", "pine"))
        r = 17 if forest else 18
        if free(x, y, r, 16) and not hides(x, y, 92 if kind == "pine" else 80):
            prop(kind, x, y, "sway"); taken.append((x, y, r))
    for kind, count, r, tag, tries in (("bush", 46, 13, "sway", 900), ("rock", 34, 12, None, 700)):
        for _ in range(tries):
            x, y = rnd.randrange(12, W - 12), rnd.randrange(30, H - 4)
            if count and free(x, y, r, 9):
                prop(kind, x, y, tag, None if tag else rnd.randrange(3)); taken.append((x, y, r)); count -= 1
    for _ in range(2600):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(30, H - 4)
        if free(x, y, 4, 4):
            near = noise_at(x, y)
            tag = "grass" if near < 0.42 or y < 234 else rnd.choice(("daisy", "poppy", "bell", "wheat", "daisy"))
            prop("tuft", x, y, tag, solid=False); taken.append((x, y, 5))
            if len([p for p in props if p["sheet"] == "tuft"]) > 330:
                break
    for _ in range(900):
        x, y = rnd.randrange(6, W - 6), rnd.randrange(300, H - 4)
        if 1 < water[y, x] < 7 and path[y, x] > 14 and all(math.hypot(x - a, y - b) > 22 for a, b, _ in taken) and not 540 < y < 640:
            prop("reeds", x, y, "sway", solid=False); taken.append((x, y, 8))
    ripples = 0
    for _ in range(900):
        x, y = rnd.randrange(30, W - 30), rnd.randrange(20, H - 10)
        if water[y, x] < -20 and not 540 < y < 630 and not 236 < y < 300 and all(math.hypot(x - a, y - b) > 34 for a, b, _ in taken):
            if water[y, x] > -34 and y > 300 and rnd.random() < 0.3:
                prop("lily", x, y, "bob", solid=False, flat=True)
            else:
                prop("ripple", x, y, "abc"[ripples % 3], solid=False, flat=True); ripples += 1
            taken.append((x, y, 8))


_meadow = noise(90, 91, 2)


def noise_at(x, y):
    return float(_meadow[y, x])


def collision(solid):
    grid = solid.reshape(H // CELL, CELL, W // CELL, CELL).mean(axis=(1, 3)) > 0.4
    for x0, y0, x1, y1 in blocks:
        grid[max(0, int(y0 // CELL)):int(math.ceil(y1 / CELL)), max(0, int(x0 // CELL)):int(math.ceil(x1 / CELL))] = True
    grid[:3] = True; grid[-1:] = True; grid[:, :1] = True; grid[:, -1:] = True
    return grid


def preview(img, grid, out, show_grid=False):
    im = Image.fromarray(img).convert("RGBA")
    if show_grid:
        o = np.zeros((H, W, 4), np.uint8); o[np.kron(grid, np.ones((CELL, CELL), bool))] = (255, 0, 60, 110)
        im.alpha_composite(Image.fromarray(o))
    for p in sorted(props, key=lambda p: (not p.get("flat", False), p.get("sort", p["y"]))):
        meta = json.loads((ROOT / "assets" / f"{p['sheet']}.json").read_text())
        w, h = meta["frames"][0]["frame"]["w"], meta["frames"][0]["frame"]["h"]
        first = p.get("frame") if "frame" in p else next(t["from"] for t in meta["meta"]["frameTags"] if p.get("tag") in (None, t["name"]))
        sprite = Image.open(ROOT / "assets" / f"{p['sheet']}.png").convert("RGBA").crop((first * w, 0, (first + 1) * w, h))
        layer = Image.new("RGBA", (w, h)); x, y = p["x"] - w // 2, p["y"] - h
        layer.paste(im.crop((x, y, x + w, y + h))); layer.alpha_composite(sprite); im.paste(layer, (x, y))
    im.convert("RGB").save(out)


if __name__ == "__main__":
    img, solid, water, path, field = paint()
    layout()
    scatter(water, path, field)
    grid = collision(solid)
    Image.fromarray(img).save(ROOT / "assets" / "ground.png")
    lights = [[p["x"], p["y"] - 44, 58] for p in props if p["sheet"] == "lantern"]
    lights += [[599, 299, 54], [841, 299, 54], [720, 452, 130], [163, 384, 40], [229, 384, 40], [462, 396, 48], [1322, 500, 60]]
    (ROOT / "assets" / "world.json").write_text(json.dumps({
        "width": W, "height": H, "cell": CELL, "walls": ["".join("#" if c else "." for c in row) for row in grid],
        "props": props, "spots": spots, "lights": lights}, separators=(",", ":")))
    print(len(props), "props", len(spots), "spots")
    if len(sys.argv) > 1:
        preview(img, grid, sys.argv[1], "grid" in sys.argv)
