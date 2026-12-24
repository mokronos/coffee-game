"""How built things grow into the valley: stairs, bridges, and the ground around everything that stands somewhere."""
import math
import random
from types import SimpleNamespace

import numpy as np

from px import Canvas, rgb

STONE = ["545868", "6a6f79", "82878a", "9a9e99", "b4b5aa"]


def pick(tones, at):
    """One of the tones for values from 0 to 1."""
    index = np.clip((at * len(tones)).astype(int), 0, len(tones) - 1)
    return np.array([rgb(c) for c in tones], np.uint8)[index]


def window(land, x0, y0, x1, y1):
    """Views of everything that is known about a piece of the land. What is painted in there lands in the picture."""
    cut = (slice(max(0, y0), y1), slice(max(0, x0), x1))
    here = SimpleNamespace(**{name: layer[cut] for name, layer in vars(land).items()})

    def put(mask, colour):
        here.img[mask] = colour[mask] if isinstance(colour, np.ndarray) else rgb(colour)

    def dim(mask, share):
        here.img[mask] = (here.img[mask] * share).astype(np.uint8)
    here.put, here.dim = put, dim
    return here


def dice(seed, *shape):
    return np.random.default_rng(seed).random(shape)


def stairs(land, box, kind, seed):
    """Steps that were laid into a slope: `stone` slabs with moss, or `log` steps that hold gravel."""
    x0, y0, x1, y1 = box
    at = window(land, x0 - 26, y0 - 16, x1 + 26, y1 + 20)
    middle, half = (x0 + x1) / 2, (x1 - x0) / 2
    dx, down = at.X - middle, at.Y - y0
    share = down / (y1 - y0)
    # trodden earth where people arrive
    for y in (y0 - 2, y1 + 1):
        near = 1.25 - np.hypot(dx / (half + 7), (at.Y - y) / 13)
        at.put(near + at.wobble * 0.18 > at.bayer, pick(["6f573f", "7f6548", "8f7452", "a08660"] if kind == "stone" else ["8f7462", "a28571", "b59782", "c7aa92"], at.mid * 0.5 + at.fine * 0.5))
    # every step is a little wider than the one above, none is quite level, and all are worn in the middle
    step = np.clip(((down + 1.8 * (dx / half) ** 2) // 6).astype(int), 0, 12)
    rest = (down + 1.8 * (dx / half) ** 2) % 6
    ends = dice(seed, 2, 13) * 5
    reach = half - 5 + 7 * np.clip(share - 0.5, 0, 1) + np.where(dx < 0, ends[0][step], ends[1][step])
    on = (abs(dx) < reach) & (down >= 0) & (at.Y < y1)
    # rock on both sides, higher up than the steps
    cheek = (abs(dx) >= reach - 1) & (abs(dx) < reach + 6 + at.wobble * 2.5) & (down > -3) & (down < y1 - y0 - 6 + at.wobble * 5)
    rock = ["565269", "6c6880", "7f7b8f", "97929f"] if kind == "stone" else ["5d4a52", "77605f", "917670", "a98d81"]
    at.put(cheek, pick(rock, at.fine * 0.7 + 0.3 * (1 - share)))
    at.put(cheek & ((down + np.round(at.wobble * 4)) % 9 < 1), "3f3a4e" if kind == "stone" else "4f3f4b")
    stone = ((dx + 60 + 17 * dice(seed + 1, 13)[step]) // (12 + 6 * dice(seed + 2, 13)[step])).astype(int)
    tone = dice(seed + 3, 13, 24)[step, np.clip(stone, 0, 23)]
    worn = 0.16 * np.clip(1 - abs(dx) / (half * 0.7), 0, 1)
    if kind == "stone":
        at.put(on, pick(STONE, 0.24 + 0.36 * tone + worn + 0.16 * at.fine))
        at.put(on & (rest < 1), pick(STONE, 0.62 + 0.3 * tone + worn))
        at.put(on & (rest >= 4), pick(["33324a", "41415a", "4f5068"], at.fine * 0.6 + tone * 0.4))
        joint = (dx + 60 + 17 * dice(seed + 1, 13)[step]) % (12 + 6 * dice(seed + 2, 13)[step]) < 1
        at.put(on & joint & (rest >= 1), "3f4152")
        moss = on & (at.fine * 0.6 + 0.55 * abs(dx) / half > 0.66 + 0.12 * at.bayer) & (rest < 4.5)
        at.put(moss, pick(["2f6146", "3f7a4c", "549056", "6da552"], at.mid * 0.5 + at.fine * 0.5))
    else:
        at.put(on, pick(["8f7462", "a28571", "b59782", "c7aa92"], at.fine * 0.7 + worn + 0.1))
        at.put(on & (at.fine > 0.72) & (rest < 3), "7d6a68")
        at.put(on & (rest >= 3), pick(["5a3a30", "6b4636", "7d5440"], tone))
        at.put(on & (rest >= 3) & (rest < 4), pick(["96684a", "ad7c58", "c19468"], tone))
        peg = (abs(abs(dx) - reach + 3) < 1.5) & on & (rest >= 2)
        at.put(peg, "4a2f2a"); at.put(peg & (rest < 3), "d3a87a")
    at.dim(on & (abs(dx) > reach - 3), 0.8)
    # the last steps sink into the ground, and grass hangs over the edges
    green = ["3f7a4c", "57934d", "6da552"] if kind == "stone" else ["8f7462", "b59782", "938f62"]
    ragged = abs(dx) - reach + 7 * (at.fine - 0.5) + at.wobble * 2
    at.put((ragged > -1.5) & (ragged < 3) & (at.fine > 0.52) & (down > -4) & (at.Y < y1 + 2), pick(green, at.mid))
    foot = (at.Y > y1 - 7) & (at.Y < y1 + 3) & (abs(dx) < reach + 4) & (at.fine + (at.Y - y1) * 0.06 > 0.62)
    at.put(foot, pick(green if kind == "stone" else ["a28571", "b59782"], at.mid))


def bridge(land, box, kind, seed):
    """A bridge from west to east: `arch` is built of stone, `log` of whole trunks, `iron` of sleepers held by straps."""
    x0, y0, x1, y1 = box
    at = window(land, x0 - 26, y0 - 18, x1 + 26, y1 + 24)
    X, Y, wet = at.X, at.Y, at.water < 1
    # nobody mows where the bridge begins
    end = np.minimum(X - x0, x1 - X)
    ragged = end + 6 * (at.fine - 0.5) + at.wobble * 2.5
    deck = (Y >= y0) & (Y < y1) & (end >= 0)
    banks = (at.water < 13) & ~wet & (Y > y0 - 8) & (Y < y1 + 8) & (end > -4)
    at.put(banks, pick(["5f4a37", "6f573f", "7f6548"], at.mid * 0.5 + at.fine * 0.5))
    if kind == "arch":
        _stone_deck(at, x0, y0, x1, y1, end, deck, wet, seed)
    else:
        _wooden_deck(at, x0, y0, x1, y1, end, deck, wet, kind, seed)
    # stones that keep the bank in place
    lay = random.Random(seed)
    for x, way in ((x0, 1), (x1, -1)):
        shore = next((i for i in range(60) if (at.water[(Y == y1) & (X == x + way * i)] < 4).any()), 20)
        for y, side in ((y0 - 3, -1), (y1 + 4, 1)):
            for k in range(5):
                cx, cy, r = x + way * (shore - 13 + k * 5 + lay.randrange(-1, 2)), y + side * lay.randrange(-1, 5), lay.randrange(4, 7)
                body = np.hypot((X - cx) / r, (Y - cy) / (r * 0.72))
                at.put(body < 1.18, "2f3140"); at.put(body < 1, pick(STONE, 0.42 - 0.34 * (Y - cy) / r + 0.25 * at.fine))
                at.put((body < 0.9) & (Y < cy - r * 0.2) & (at.fine > 0.55), "549056")
    # the way runs on over the first boards, and grass closes in from the sides
    if kind != "arch":
        at.put(deck & (ragged < 9) & (np.clip(ragged / 11, 0, 1) < at.bayer), pick(["8f6a45", "a17a50", "b38a5c"] if kind == "log" else ["8f7c6a", "a5937f", "b5a38e"], at.fine))
    tuft = (end > -3) & (end < 13) & (np.minimum(abs(Y - y0), abs(Y - y1)) < 5 + 3 * at.wobble) & (at.fine > 0.5) & ~wet
    at.put(tuft, pick(["3a7a45", "549056", "6da552"], at.mid * 0.4 + at.fine * 0.6))


def _stone_deck(at, x0, y0, x1, y1, end, deck, wet, seed):
    X, Y = at.X, at.Y
    row = np.clip(((Y - y0) // 7).astype(int), 0, 9)
    x = X + (dice(seed, 10) * 9).astype(int)[row]
    tone = dice(seed + 1, 10, 400)[row, (x // 9).astype(int) % 400]
    tones = ["9a8f98", "aaa0a4", "bab0b0", "cac1bc"]
    at.put(deck, pick(tones, tone)); at.put(deck & (((Y - y0) % 7 < 1) | (x % 9 < 1)), "776d79")
    at.put(deck & ((Y - y0) % 7 >= 1) & ((Y - y0) % 7 < 2) & (tone > 0.5) & (x % 9 >= 1), "cac1bc")
    at.put(deck & (at.mid > 0.6) & (at.fine > 0.62), "5f8a56")
    # walls to lean on: the far one is seen from inside, the near one from outside
    wall = lambda top, foot: (Y >= top) & (Y < foot) & (end >= 0)
    block = ((X + 6 * ((Y // 5) % 2)) // 11).astype(int)
    face = pick(["655f70", "787284", "8b8694", "9d98a2"], dice(seed + 2, 400)[block % 400] * 0.6 + 0.4 * at.fine)
    far = wall(y0 - 7, y0 + 3)
    at.put(far, face); at.put(far & (Y < y0 - 3), pick(["b2acb0", "c5bfbe", "d8d2cb"], dice(seed + 3, 400)[(X // 13).astype(int) % 400])); at.put(far & ((Y == y0 - 3) | (X % 13 == 0) & (Y < y0 - 3)), "6f6976")
    at.dim((Y >= y0 + 3) & (Y < y0 + 6) & (end >= 0), 0.8)
    low = y1 + 12
    near = wall(y1 - 5, low) & ((Y < y1 + 2) | wet | (at.water < 9))
    at.put(near, face); at.put(near & (Y % 5 < 1) | near & ((X + 6 * ((Y // 5) % 2)) % 11 < 1), "565064")
    at.put(near & (Y < y1), pick(["b2acb0", "c5bfbe", "d8d2cb"], dice(seed + 4, 400)[(X // 13).astype(int) % 400])); at.put(near & ((Y == y1) | (X % 13 == 0) & (Y < y1)), "565064")
    under = np.unique(X[(Y == y1 + 6) & wet & (end > 0)])
    left, right = under.min(), under.max()
    span = (right - left) / 3
    for i in range(3):
        cx = left + span * (i + 0.5)
        arc = np.hypot((X - cx) / (span / 2 - 3), (Y - low) / 11)
        at.put((arc < 1.22) & near & (Y > y1), "a8a2aa"); at.put((arc < 1) & near & (Y > y1), "17324c")
    at.put((Y >= low - 1) & (Y < low) & wet & (end > 0) & (at.fine > 0.4), "93d3d6")
    at.dim((Y >= low) & (Y < low + 7) & wet & (end > 4), 0.62)
    at.put(near & (Y > y1 + 1) & (at.mid * 0.5 + at.fine * 0.5 > 0.6), "4c7a52")
    # a pillar at each corner
    for x in (x0 - 1, x1 - 8):
        for top, foot in ((y0 - 11, y0 + 3), (y1 - 10, y1 + 6)):
            post = (X >= x) & (X < x + 9) & (Y >= top) & (Y < foot)
            at.put(post, face); at.put(post & (Y < top + 5), "d8d2cb"); at.put(post & (Y == top + 5), "565064"); at.put(post & ((X == x) | (X == x + 8)) & (Y > top + 4), "4a4458")


def _wooden_deck(at, x0, y0, x1, y1, end, deck, wet, kind, seed):
    X, Y = at.X, at.Y
    log = kind == "log"
    wide = 9 if log else 11
    board = ((X - x0) // wide).astype(int)
    tone, out = dice(seed, 40)[np.clip(board, 0, 39)], np.round(dice(seed + 1, 2, 40) * 5 - 1)[:, np.clip(board, 0, 39)]
    # no two boards are equally long
    boards = (end >= 0) & (Y >= y0 - out[0]) & (Y < y1 + out[1])
    at.dim((Y >= y1) & (Y < y1 + 13) & wet & (end > 3), 0.55)
    # posts in the water carry it
    for x in range(x0 + 30, x1 - 24, 26):
        pile = (abs(X - x) < 3.5) & (Y >= y1) & (Y < y1 + 11) & wet
        at.put(pile, pick(["33241f", "4a332a", "5d4334"], (X - x + 3) / 7)); at.put((abs(X - x) < 6) & (Y >= y1 + 10) & (Y < y1 + 12) & wet, "7cc4d0")
    tones = ["7d5a43", "8c674b", "9b7655", "a98562"] if log else ["6b4238", "794c3e", "885846", "966650"]
    grain = at.fine * 0.35 + tone * 0.65
    at.put(boards, pick(tones, grain))
    at.put(boards & ((X - x0) % wide == 0), "bd9a74" if log else "a9775c"); at.put(boards & ((X - x0) % wide >= wide - 1), "38262a")
    at.put(boards & (Y >= y1 + out[1] - 2), "3f2a2a")
    if log:
        for y in ((y0 + y1) / 2 - 8, (y0 + y1) / 2 + 8):
            at.put(boards & (abs(Y - y + at.wobble) < 2.6) & (at.fine > 0.3) & ((X - x0) % wide < wide - 1), pick(["b08c66", "c09c74"], at.fine))
        at.put(boards & (at.mid > 0.6) & (at.fine > 0.56), "5f8a4c")
    else:
        at.put(boards & (at.fine > 0.74), "a5937f")
    for y in (y0 + 1, y1 - 5):
        beam = (Y >= y) & (Y < y + 5) & (end > 2)
        if log:
            at.put(beam, pick(["5d4031", "77543c", "93704d", "a9865f"], 0.95 - (Y - y) / 6 + 0.2 * (at.fine - 0.5)))
            at.put(beam & (at.mid + at.fine > 1.15), "6a9450")
        else:
            at.put(beam, "4c485e"); at.put(beam & (Y == y), "8f8ca6"); at.put(beam & (Y == y + 4), "231f29"); at.put(beam & ((X - x0) % 22 < 2) & (Y == y + 2), "b98a5e")
        at.dim((Y == y + 5) & (end > 2), 0.7)
    if log:
        posts = list(range(x0 + 8, x1 - 4, 34))
        for y in (y0 + 2, y1 - 3):
            for a, b in zip(posts, posts[1:]):
                hang = np.round(y - 8 + 4 * (1 - ((X - (a + b) / 2) / ((b - a) / 2)) ** 2))
                at.put((X > a) & (X < b) & (Y == hang), "d9b98a"); at.put((X > a) & (X < b) & (Y == hang + 1), "7a5c42")
            for x in posts:
                post = (abs(X - x) < 3) & (Y >= y - 11) & (Y < y + 3)
                at.put(post, pick(["4a332a", "6b4a38", "8a6548"], 1 - (X - x + 3) / 6)); at.put(post & (Y < y - 8), "c9a578"); at.put(post & (Y == y + 2), "2b1d1c")


# What stands on the floor of a house or in the water needs no ground around it.
AFLOAT = {"boat", "angler", "water_mill", "cafe_wall", "counter", "back_bar", "cafe_corner"}
GREENS = {"grass": ["2f6a41", "57934d", "87b85a"], "dry": ["6d7a42", "93a656", "bcc862"], "dark": ["23483a", "3b6547", "5f8f58"], "heath": ["57633f", "7d8858", "ada870"], "sand": ["7d6a5c", "a98d74", "cbb090"]}
SPANS = (16, 32, 64, 120)


def skirts():
    """Grass and small stones that lean against whatever stands there: one frame for every colour and width."""
    grow, frames = random.Random(3), {}
    for name, (low, mid, high) in GREENS.items():
        frames[name] = (1, [])
        for span in SPANS:
            c = Canvas(128, 12)
            left = 64 - span // 2
            for x in range(left - 2, left + span + 2):
                edge = min(x - left + 2, left + span + 1 - x) / span
                door = span == 120 and abs(x - 64) < 17
                if door or grow.random() > (0.62 if edge < 0.2 else 0.3):
                    continue
                tall, lean = grow.randrange(2, 7 if edge < 0.2 else 5) - 2 * (name == "sand"), grow.choice((-1, 0, 0, 1))
                for k in range(max(1, tall)):
                    c.px(x + (lean if k > tall * 0.6 else 0), 11 - k, low if k == 0 else high if k >= tall - 1 else mid)
            for _ in range(1 + span // 24):
                x = left + grow.randrange(0, span)
                if not (span == 120 and abs(x - 64) < 19):
                    c.rect(x, 10, 3, 2, "7b778c"); c.rect(x, 9, 2, 1, "b9b4bd"); c.px(x + 2, 11, "4a4458")
            frames[name][1].append(c)
    return frames


def settle(land, feet, letter):
    """Treads down the ground around everything that was put there, and says which skirt it gets: (colour, frame, x, y)."""
    out = []
    ramps = {name: np.array([rgb(c) for c in tones], int).mean(axis=0) for name, tones in GREENS.items()}
    for x0, y0, x1, y1 in feet:
        at = window(land, x0 - 14, y0 - 12, x1 + 14, y1 + 13)
        off = np.hypot(np.maximum(np.maximum(x0 - at.X, at.X - x1), 0), np.maximum(np.maximum(y0 - at.Y, at.Y - y1), 0) * 1.3)
        paved = letter(min(x1, (x0 + x1) // 2), y1 + 8) in "=_-"
        if not paved:
            earth = np.clip(1 - (off + at.wobble * 2.5) / 10, 0, 1) * 0.85 > at.bayer
            at.img[earth] = (at.img[earth] * 0.5 + np.array(rgb("6f573f")) * 0.5 * (0.8 + 0.5 * at.fine[earth])[:, None]).clip(0, 255).astype(np.uint8)
        at.dim(off < 1.5, 0.72); at.dim((off >= 1.5) & (off < 3), 0.86)
        if paved:
            continue
        around = at.img[(off > 9) & (off < 13)].astype(int)
        tint = around.mean(axis=0) if len(around) else ramps["grass"]
        name = min(ramps, key=lambda n: ((ramps[n] - tint) ** 2).sum())
        width = x1 - x0
        frame = min(range(len(SPANS)), key=lambda i: abs(SPANS[i] - width))
        out.append((name, frame, (x0 + x1) // 2, y1 + 1))
    return out


def old_bench():
    """Places to sit that have been there for a while: planks on stones, half a trunk, a slab with moss."""
    plank, log, slab = (Canvas(50, 32) for _ in range(3))
    for x in (7, 36):
        plank.rect(x, 19, 8, 10, "stone2"); plank.rect(x, 19, 8, 2, "stone4"); plank.rect(x + 1, 24, 6, 1, "stone1"); plank.rect(x + 6, 19, 2, 10, "stone1")
        plank.rect(x + 2, 4, 3, 13, "wood1"); plank.rect(x + 2, 4, 1, 13, "wood2")
    for y, tone in ((4, 3), (9, 2)):
        plank.rect(3, y, 44, 4, f"wood{tone}"); plank.rect(3, y, 44, 1, "wood4"); plank.rect(4, y + 3, 42, 1, "wood1")
    plank.rect(2, 15, 46, 5, "wood3"); plank.rect(2, 15, 46, 1, "wood5"); plank.rect(3, 17, 44, 1, "wood2"); plank.rect(2, 19, 46, 1, "wood1")
    for x, y, w in ((3, 4, 5), (30, 9, 6), (41, 15, 6), (8, 23, 4)):
        plank.rect(x, y, w, 1, "leaf3"); plank.rect(x + 1, y + 1, w - 2, 1, "leaf2")
    for x in (9, 35):
        log.rect(x, 21, 7, 8, "wood1"); log.rect(x, 21, 2, 8, "wood2"); log.rect(x, 21, 7, 1, "wood0")
    log.rect(3, 13, 44, 4, "wood4"); log.rect(3, 13, 44, 1, "wood5"); log.rect(6, 15, 30, 1, "wood3"); log.rect(24, 14, 18, 1, "wood3")
    for j, tone in enumerate(("wood2", "wood2", "wood1", "wood1", "wood0")):
        log.rect(3 + j // 2, 17 + j, 44 - j, 1, tone)
    log.ellipse(46, 16.5, 2.6, 4.2, "wood4"); log.ellipse(46, 16.5, 1.4, 2.4, "wood3")
    for x, y, w in ((5, 17, 9), (7, 18, 5), (28, 17, 7), (12, 13, 5)):
        log.rect(x, y, w, 1, "leaf3")
    log.rect(18, 19, 3, 1, "cream3"); log.rect(18, 20, 3, 1, "cream1")
    for x, w in ((8, 9), (34, 8)):
        slab.rect(x, 19, w, 10, "stone1"); slab.rect(x, 19, 3, 10, "stone2"); slab.rect(x + 2, 25, w - 2, 1, "stone0")
    slab.rect(3, 13, 44, 4, "stone3"); slab.rect(5, 12, 40, 2, "stone4"); slab.rect(3, 17, 44, 3, "stone2"); slab.rect(4, 19, 42, 1, "stone1")
    slab.line(29, 13, 32, 19, "stone1"); slab.rect(12, 15, 5, 1, "stone2"); slab.rect(37, 14, 4, 1, "stone2")
    for x, y, w in ((4, 13, 8), (6, 14, 4), (5, 17, 5), (39, 17, 7), (41, 18, 4), (35, 27, 5)):
        slab.rect(x, y, w, 1, "leaf3" if y < 17 else "leaf2")
    return {"bench": (1, [c.outline() for c in (plank, log, slab)])}


JOINS = {"skirt": skirts, "old_bench": old_bench}
