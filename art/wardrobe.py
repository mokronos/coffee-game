"""What the player can look like. Instead of colours the pictures in assets/wardrobe/ hold numbers, and wardrobe.json says what they stand for.

<sheet>_<body>_<outfit>.png is somebody without hair; <sheet>_face_<n>.png and <sheet>_hair_<n>.png hold only the pixels that a face or a hairstyle changes.
crates/sim/src/look.rs puts them on top of each other and paints them. Its lists have the same order as BODIES, OUTFITS, FACES and HAIRS.
Usage: wardrobe.py [preview.png]
"""
import json
import math
import sys
from functools import partial
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

import labour
import people
from px import Canvas, rgb
from sprites import HEAD_BLINK, HEAD_DOWN, HEAD_SIDE, HEAD_UP, K, TORSO_DOWN, TORSO_SIDE, TORSO_UP
from wild import TOOLS as TONES, hand_tool

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "wardrobe"
# Everything that gets its colour in the game: hair, headband, skin, shirt, apron, trousers, and the metal and wood of a tool.
ROLES = ["h", "H", "J", "L", "q", "r", "R", "D", "d", "s", "S", "p", "u", "t", "T", "b", "B", "A", "a", "N", "n", "l", "back", "side", "face", "edge", "wood0", "wood1", "wood2"]
MARK = {role: f"fe00{i:02x}" for i, role in enumerate(ROLES)}
KEY = K | {role: MARK[role] for role in ROLES if len(role) == 1}

# --- heads ---------------------------------------------------------------------------------------------

BALD = {
    "down": ["." * 14, "." * 14, "...kkkkkkkk...", "..kSSSSSSSSk..", ".kSSSSSSSSSSk.", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSssk", "ksSeSSSSSSeSsk", *HEAD_DOWN[11:]],
    "up": ["." * 14, "." * 14, "...kkkkkkkk...", "..kSSSSSSSSk..", ".kSSSSSSSSSSk.", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSSsk", "kSSSSSSSSSSssk", "ksSSSSSSSSsssk", ".ksSSSSSSsssk.",
           ".kkssSSSssskk.", "..kkssssssk...", "...kkddddkk..."],
    "side": ["." * 14, "." * 14, "....kkkkkkk...", "..kkSSSSSSSkk.", ".kSSSSSSSSSSk.", ".kSSSSSSSSSSSk", ".kSSSSSSSSSSSk", ".kSSSSSSSSSSSk", ".ksSSSSSSSSSSk", ".ksssSSSSSSSSk", ".kdssSssSSSeSk", "..kdsdsSSSpeSk", "...kddssSSSSk.",
             "....kkdddsskk.", ".....kkkkkk..."],
}
BALD["blink"] = BALD["down"][:10] + ["ksSSSSSSSSSSsk", *HEAD_BLINK[11:]]


def _only_hair(rows):
    """The hair of a painted head, with the outline around it."""
    return ["".join(c if c in "hHJLqrRk" else "." for c in row) for row in rows]


BUN = {"down": _only_hair(HEAD_DOWN[:11]), "side": _only_hair(HEAD_SIDE), "up": HEAD_UP}
CAP = {
    "down": ["." * 14, "." * 14, "..kkkkkkkkkk..", ".kHHJJJHHHHHk.", "kHHJLLJJHHHHHk", "kHJLJJHHHHHHhk", "kHHJJHHHHHHHhk", "kHHJHHHHHJHHhk", "kHJ.HHH..HHHhk", "kH....H....Hhk", "kh..........hk"],
    "side": ["." * 14, "." * 14, "...kkkkkkkk...", ".kkHHJJJHHHkk.", ".kHHJLLJHHHHk.", ".kHJLJHHHHHHHk", ".kHJJHHHHHHHHk", ".khHHHHHHHJHHk", ".khHHHHHHH..Hk", ".khhHHH......k", ".kkhhH........", "..kkhh........"],
    "up": ["." * 14, "." * 14, "..kkkkkkkkkk..", ".kHHJJJHHHHHk.", "kHHJLLJJHHHHHk", "kHJLJJHHHHHHhk", "kHHJJHHHHHHHhk", "kHHJHHHHHHHHhk", "kHJHHHHHHHHHhk", "kHHHHHHHHHHhhk", "khHHJHHHHHHhhk", ".khHhHhHhhhhk.", ".kkhshhshhskk.",
           ".............."],
}


INK = np.array((*rgb("ink"), 255), np.uint8)


def _style(rows):
    return lambda c, view, x, y, key: c.ascii(x, y, rows[view], key)


def _extra(**look):
    return lambda c, view, x, y, key: people._extras(c, look, view, x, y, key)


def _grown(paint, neck="s"):
    """One shape out of the cap and whatever `paint` adds to it, with a line around it but none across the face."""
    def draw(c, view, x, y, key):
        p = Canvas(c.w, c.h)
        paint(p, view, x, y, key)
        p.ascii(x, y, [row.replace("k", ".").replace("s", neck) for row in CAP[view]], key)
        p.outline()
        _free_face(p, view, x, y)
        c.blit(p)
    return draw


def _free_face(p, view, x, y):
    if view != "up":
        face = p.a[y + 6:y + 14, (x + 2 if view == "down" else x + 7):(x + 12 if view == "down" else x + 15)]
        face[(face == INK).all(axis=2)] = 0


def _curtain(p, x, y, key, wide, tall, wave=0, folds=()):
    """A sheet of hair, lit from the left. It gets narrower towards the ends."""
    for j in range(tall):
        a = round(wave * math.sin(j * 1.15))
        inset = max(0, j - tall + 2) if wide > 3 else j == tall - 1
        for i in range(int(inset), wide - int(inset)):
            tone = "h" if i == wide - 1 or i in folds else "J" if i == 0 or i - 1 in folds and j % 5 else "H"
            p.px(x + a + i, y + j, key[tone])


def _long(p, view, x, y, key, wave=0):
    if view == "down":
        _curtain(p, x - 1, y + 5, key, 3, 12, wave); _curtain(p, x + 12, y + 5, key, 3, 12, wave)
    elif view == "side":
        _curtain(p, x - 1, y + 5, key, 6, 12, wave, (2,))
    else:
        _curtain(p, x - 1, y + 5, key, 16, 13, wave, (4, 9))


def _waves(p, view, x, y, key):
    _long(p, view, x, y, key, 0.9)


def _tail(c, view, x, y, key):
    c.ascii(x, y, CAP[view], key)
    p = Canvas(c.w, c.h)
    if view == "side":
        for j, (a, w) in enumerate(((1, 3), (-1, 4), (-2, 4), (-2, 4), (-3, 4), (-3, 4), (-3, 4), (-3, 3), (-2, 3), (-2, 2), (-2, 1))):
            p.rect(x + a, y + 5 + j, w, 1, key["H"]); p.px(x + a + 1, y + 5 + j, key["J"]); p.px(x + a + w - 1, y + 5 + j, key["h"])
        p.rect(x + 1, y + 5, 2, 2, key["r"])
    elif view == "up":
        for j, w in enumerate((4, 5, 6, 6, 6, 6, 5, 5, 4, 4, 3, 2)):
            a = x + 7 - w // 2
            p.rect(a, y + 6 + j, w, 1, key["H"]); p.rect(a + 1, y + 6 + j, 1, 1, key["J"]); p.px(a + w - 1, y + 6 + j, key["h"])
        p.rect(x + 5, y + 5, 4, 2, key["r"]); p.px(x + 5, y + 5, key["R"])
    else:
        p.rect(x + 11, y + 1, 3, 3, key["H"]); p.px(x + 12, y + 1, key["J"]); p.rect(x + 10, y + 3, 2, 1, key["r"])
    c.blit(p.outline())


def _curls(c, view, x, y, key):
    """A cloud of locks. The face stays free."""
    p = Canvas(c.w, c.h)
    locks = {"down": [(0, 9), (-1, 6), (1, 3), (4, 1), (8, 1), (12, 3), (14, 6), (13, 9), (4, 5), (8, 4), (11, 5)], "side": [(1, 9), (0, 6), (2, 3), (5, 1), (9, 1), (12, 4), (5, 5), (9, 4), (4, 9)],
             "up": [(0, 9), (-1, 6), (1, 3), (4, 1), (8, 1), (12, 3), (14, 6), (13, 9), (4, 5), (8, 4), (11, 6), (4, 9), (8, 9), (11, 10)]}[view]
    for a, b in locks:
        p.ellipse(x + a, y + b, 2.7, 2.6, lambda nx, ny: key["J"] if nx + ny < -0.6 else key["H"] if nx + ny < 0.6 else key["h"])
    p.outline()
    if view == "down":
        p.a[y + 8:y + 14, x + 2:x + 12] = 0
    elif view == "side":
        p.a[y + 7:y + 14, x + 8:x + 16] = 0
    c.blit(p)


def _braids(p, view, x, y, key):
    for a in {"down": (-1, 12), "up": (-1, 12), "side": (2,)}[view]:
        for j in range(9):
            left = j // 2 % 2
            p.rect(x + a, y + 8 + j, 3, 1, key["H"]); p.px(x + a + 2 * left, y + 8 + j, key["J"]); p.px(x + a + 2 - 2 * left, y + 8 + j, key["h"])
        p.rect(x + a, y + 17, 3, 1, key["r"]); p.rect(x + a, y + 18, 3, 1, key["H"]); p.px(x + a + 1, y + 19, key["h"])


def _spikes(p, view, x, y, key):
    tips = ((0, 2, -1.5), (3, 4, -1), (6, 5, 0), (9, 4, 1), (12, 2, 1.5)) if view != "side" else ((1, 3, -2), (4, 4, -1), (7, 5, 0), (10, 4, 2))
    for a, tall, lean in tips:
        for j in range(tall + 2):
            half = 0.5 + j * 0.45
            mid = x + a + 0.5 + lean * (1 - j / (tall + 1))
            p.rect(round(mid - half), y + 3 - tall + j, max(1, round(2 * half)), 1, key["L"] if j < 1 else key["J"] if j < 3 else key["H"])


def _buzz(c, view, x, y, key):
    rows = [r.replace("S", "h").replace("s", "h") if 3 <= j <= {"down": 7, "side": 9, "up": 11}[view] else "." * 14 for j, r in enumerate(BALD[view])]
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch == "h" and not (view == "side" and i > 14 - j // 2 + 1) and not (view == "side" and j > 7 and i > 6):
                c.px(x + i, y + j, key["H" if (i + 2 * j) % 5 == 0 and i < 8 else "h"])


HAIRS = {
    "bun": _style(BUN), "short": _style(CAP), "long": _grown(_long, "H"), "waves": _grown(_waves, "H"), "tail": _tail,
    "curls": _curls, "braids": _grown(_braids), "spikes": _grown(_spikes), "buzz": _buzz,
}


def _freckles(c, view, x, y, key):
    spots = {"down": ((3, 12), (5, 11), (8, 11), (10, 12)), "side": ((8, 11), (9, 12)), "up": ()}[view]
    for a, b in spots:
        c.px(x + a, y + b, key["d"])


FACES = {"plain": None, "glasses": _extra(glasses=True), "beard": _extra(beard=True), "freckles": _freckles}

# --- bodies and clothes --------------------------------------------------------------------------------

APRON = {"down": TORSO_DOWN, "side": TORSO_SIDE, "up": TORSO_UP}
JUMPER = {
    "down": [".kttttttttk.", "kTttttttttuk", "kTaaaaaaaAuk", ".kttttttttk.", ".kaaaaaaaAk.", ".kTttttttuk.", ".kttttttuuk.", ".kuTuTuTuuk."],
    "up": [".ktttttttuk.", "kTttttttttuk", "kTaaaaaaaAuk", ".kttttttttk.", ".kaaaaaaaAk.", ".kTttttttuk.", ".kttttttuuk.", ".kuTuTuTuuk."],
    "side": ["..ktttttk.", "..kttttttk", "..kaaaaaAk", "..kutttttk", "..kaaaaaAk", "..kutttttk", "..kutttttk", "..kuTuTuuk"],
}
DUNGAREES = {
    "down": [".kttnttnttk.", "kTttnttnttuk", "kTtnlllnntuk", ".ktnnnnnNtk.", ".knnNNNnnNk.", ".knnnnnnnNk.", ".knnnnnnnNk.", ".kNNNNNNNNk."],
    "up": [".kttnttnttk.", "kTttnttnttuk", "kTtttnnttuuk", ".kttnttnnuk.", ".knnnnnnnNk.", ".knnnnnnnNk.", ".knnnnnnnNk.", ".kNNNNNNNNk."],
    "side": ["..ktnnttk.", "..kttnttnk", "..kutttnnk", "..kuttnnnk", "..knnnnnnk", "..knnnnnNk", "..knnnnnNk", "..kNNNNNNk"],
}
DRESS = {
    "down": [".ktaattaatk.", "kTttaaaattuk", "kTttttttttuk", ".ktTttttttk.", ".kttttttuuk.", ".kaaaaaaaAk.", ".kTttttttuk.", ".kTttttttuk."],
    "up": [".ktaaaaaatk.", "kTtttttttuuk", "kTttttttttuk", ".ktTttttttk.", ".kttttttuuk.", ".kaaaaaaaAk.", ".kTtttttuuk.", ".kTttttttuk."],
    "side": ["..ktttaak.", "..kttttaak", "..kutttttk", "..kutttttk", "..kutttttk", "..kaaaaaAk", "..kutttttk", "..kTttttuk"],
}


def _skirt(c, view, x, hip, legs, key):
    """Down to the knees, and it swings with the steps."""
    p = Canvas(c.w, c.h)
    stride = max(abs(f) for f, _ in legs)
    if view == "sit":
        p.rect(x - 4, hip - 3, 10, 3, key["t"]); p.rect(x - 4, hip, 10, 1, key["u"]); p.rect(x - 4, hip - 3, 2, 3, key["T"])
        c.blit(p.outline())
        return
    tall = max(2, min(6, people.FLOOR - 4 - hip))
    for j in range(tall):
        k = (j + 1) / tall
        if view == "side":
            a = x - 3 + round(min(0, *(f for f, _ in legs)) * 0.55 * k); b = x + 3 + round(max(0, *(f for f, _ in legs)) * 0.55 * k + k)
        else:
            a, b = x - 4 - round((1.2 + stride * 0.12) * k), x + 5 + round((1.2 + stride * 0.12) * k)
        p.rect(a, hip - 1 + j, b - a + 1, 1, key["t"]); p.rect(a, hip - 1 + j, 2, 1, key["T"]); p.rect(b - 1, hip - 1 + j, 2, 1, key["u"])
        for fold in range(a + 4, b - 1, 4):
            p.px(fold, hip - 1 + j, key["u"]) if j else None
    p.rect(a, hip - 2 + tall, b - a + 1, 1, key["a"])
    c.blit(p.outline())


OUTFITS = {"apron": (APRON, None), "jumper": (JUMPER, None), "dungarees": (DUNGAREES, None), "dress": (DRESS, _skirt)}


def _waist(rows):
    return [f"..k{r[3:9]}k.." if 3 <= j <= 5 else r for j, r in enumerate(rows)]


def _shoulders(rows):
    return [f"k{r[2]}{r[2:10]}{r[9]}k" if j == 0 else r for j, r in enumerate(rows)]


def _with(rows, *spots):
    out = [list(r) for r in rows]
    for x, y, c in spots:
        out[y][x] = c
    return ["".join(r) for r in out]


def _heads(body):
    if body == "woman":  # lashes and a small mouth
        lashes = ((2, 9, "k"), (11, 9, "k"))
        return BALD | {"down": _with(BALD["down"], *lashes, (6, 12, "R"), (7, 12, "r")), "blink": _with(BALD["blink"], (2, 11, "k"), (11, 11, "k"), (6, 12, "R"), (7, 12, "r")), "side": _with(BALD["side"], (12, 9, "k"))}
    brows = ((3, 9, "h"), (4, 9, "h"), (9, 9, "h"), (10, 9, "h"))
    return BALD | {"down": _with(BALD["down"], *brows), "blink": _with(BALD["blink"], *brows), "side": _with(BALD["side"], (10, 9, "h"), (11, 9, "h"))}


BODIES = ("woman", "man")


def look(body, outfit, face="plain", hair=None):
    torsos, skirt = OUTFITS[outfit]
    shape = _waist if body == "woman" else _shoulders
    torsos = {view: rows if view == "side" else shape(rows) for view, rows in torsos.items()}

    def style(c, view, x, y, key):
        for part in (FACES[face], HAIRS[hair] if hair else None):
            part(c, view, x, y, key) if part else None
    return {"key": KEY, "heads": _heads(body), "torsos": torsos, "skirt": skirt, "style": style}


# --- sheets --------------------------------------------------------------------------------------------

TOOLS = {kind: hand_tool(kind, *(MARK[r] for r in ("back", "side", "face", "edge")), [MARK[f"wood{i}"] for i in range(3)], rim=False) for kind in ("axe", "pick")}
SHEETS = {"player": people.player, "axe": partial(labour.sheet, "axe", TOOLS["axe"]), "pick": partial(labour.sheet, "pick", TOOLS["pick"])}


PLAIN = (("woman", "apron"), ("man", "dress"))


def draw(sheet, *what):
    people.PLAYER.clear()
    people.PLAYER.update(look(*what))
    return SHEETS[sheet]()


def strip(sheet, *what):
    return np.concatenate([c.a for _, frames in draw(sheet, *what).values() for c in frames], axis=1)


def about(sheet):
    """What the game has to know about the frames."""
    tags, at = {}, 0
    anims = draw(sheet, *PLAIN[0])
    for tag, (fps, frames) in anims.items():
        tags[tag] = [at, at + len(frames) - 1, round(1000 / fps)]
        at += len(frames)
    frame = next(iter(anims.values()))[1][0]
    return {"width": frame.w, "height": frame.h, "density": 1, "frames": at, "tags": tags}


def looks():
    """Every picture that is needed, by the name of its layer. Layers of faces and hair are worn by two bodies."""
    for sheet in SHEETS:
        yield from ((f"{sheet}_{b}_{o}", (sheet, body, outfit)) for b, body in enumerate(BODIES) for o, outfit in enumerate(OUTFITS))
        yield from ((f"{sheet}_face_{i}", (sheet, *plain, face)) for i, face in enumerate(FACES) if FACES[face] for plain in PLAIN)
        yield from ((f"{sheet}_hair_{i}", (sheet, *plain, "plain", hair)) for i, hair in enumerate(HAIRS) for plain in PLAIN)


def layer(name, worn, bare):
    """Only what differs. What stays the same on one body may still be needed on another."""
    if len(worn) == 1:
        return worn[0]
    changed = np.any([(a != b).any(axis=2) for a, b in zip(worn, bare)], axis=0)
    assert (worn[0][..., 3] >= bare[0][..., 3]).all(), name
    return np.where(changed[..., None], worn[0], 0)


def numbered(layers):
    """Every colour becomes a number: first the roles, then whatever has the same colour for everybody."""
    known = {rgb(MARK[role]): i for i, role in enumerate(ROLES)}
    fixed, out = [], {}
    for name, colour in layers.items():
        flat = (colour[..., 0].astype(int) << 16) | (colour[..., 1].astype(int) << 8) | colour[..., 2]
        flat[colour[..., 3] == 0] = -1
        picture = np.zeros((*flat.shape, 2), np.uint8)
        for value in np.unique(flat):
            if value < 0:
                continue
            tone = (value >> 16, value >> 8 & 255, value & 255)
            if tone not in known:
                assert tone[0] < 150 or tone[1] > 20, f"{name} mixes a colour of its own: {tone}"
                known[tone] = len(ROLES) + len(fixed)
                fixed.append([int(v) for v in tone])
            picture[flat == value] = (known[tone], 0)
        picture[..., 1] = colour[..., 3]
        out[name] = picture
    return out, fixed


def sheets():
    """Entries for sheets.json. The pictures of these sheets are painted in the game."""
    known = json.loads((ROOT / "assets" / "wardrobe.json").read_text())["sheets"]
    return {"player": known["player"] | {"worn": "player"}, **{f"{kind}_{metal}_work": known[kind] | {"worn": kind} for kind in ("axe", "pick") for metal in TONES}}


def build():
    names, wanted = zip(*looks())
    with Pool(6) as pool:
        frames = pool.map_async(about, SHEETS, chunksize=1)
        strips = dict(zip(wanted, pool.starmap(strip, wanted, chunksize=1)))
        frames = dict(zip(SHEETS, frames.get()))
    worn = {}
    for name, what in zip(names, wanted):
        worn.setdefault(name, []).append(strips[what])
    pictures, fixed = numbered({name: layer(name, strips_, [strips[name.split("_")[0], *plain] for plain in PLAIN]) for name, strips_ in worn.items()})
    OUT.mkdir(exist_ok=True)
    for old in OUT.glob("*.png"):
        old.unlink()
    for name, picture in pictures.items():
        Image.fromarray(picture, "LA").save(OUT / f"{name}.png", optimize=True)
    (ROOT / "assets" / "wardrobe.json").write_text(json.dumps({"fixed": fixed, "metals": [[rgb(tone) for tone in (*tones[:4], *tones[4])] for tones in TONES.values()], "sheets": frames}, separators=(",", ":")))


if __name__ == "__main__":
    build()
