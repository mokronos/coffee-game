"""What the light has to know about a picture: assets/relief/<name>.png beside every sheet that stands in the valley.

Red and green say where a pixel faces, to the right and up on the screen, with 128 for neither.
Blue is its height above the ground in map pixels. The valley is seen from 45 degrees above, so level ground faces halfway up.
Usage: relief.py [name ...]
"""
import json
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

from px import pack
from sculpt import SHEETS

ROOT = Path(__file__).resolve().parent.parent
LEVEL = 0.7071
FLAT = {"ripple", "lily", "picnic", "rug", "spring_veil", "trunk_bridge", "fairy_ring", "splash_ring", "clover", "plot", "home_room", "round_rug", "home_window"}
GLOWS = {"light_shaft", "spring_steam"}  # nothing solid
MOVING = ["coffee_plant", "butterfly", "bird", "hen", "duck", "alma", "marlo", "wren", "ilse", "tobi", "pia", "juno", "basil",
          *(f"visitor{i}" for i in range(8)), "forage", "chair", "stool", "table", "square_table", "barrel_table", "parasol", "planter", "hedge",
          "lamp", "bookshelf", "bird_bath", "phonograph", "potted_plant", "rug", "belt_crate", "belt_end", "jar"]


def slope(surface):
    """Which way a surface faces that bulges towards the viewer."""
    down, right = np.gradient(surface)
    length = np.sqrt(right ** 2 + down ** 2 + 1)
    return -right / length, down / length


def luminance(colour):
    return colour[..., :3].astype(float) @ (0.3, 0.59, 0.11) / 255


def frame(colour, flat, foot):
    solid = colour[..., 3] > 127
    if flat:
        light = ndimage.gaussian_filter(luminance(colour), 0.6)
        right, up = slope(light * 1.6)
        return pack(right, LEVEL + up * LEVEL, np.zeros(solid.shape))
    inside = np.pad(ndimage.distance_transform_edt(np.pad(solid, 1)), 0)[1:-1, 1:-1]
    reach = max(4.0, inside.max())
    round_ = np.sqrt(np.clip(1 - (1 - np.minimum(inside, reach) / reach) ** 2, 0, 1)) * reach * 0.8
    light = ndimage.gaussian_filter(luminance(colour) * solid, 0.7) / np.maximum(ndimage.gaussian_filter(solid.astype(float), 0.7), 0.05)
    right, up = slope(ndimage.gaussian_filter(round_, 1.2) + light * 3.2)
    height = np.broadcast_to((foot - np.arange(solid.shape[0]))[:, None], solid.shape)
    relief = pack(right, np.clip(up * 0.9 + 0.22, -1, 1), np.maximum(height, 0))
    relief[~solid] = 0
    return relief


def sheet(name):
    meta = json.loads((ROOT / "assets" / f"{name}.json").read_text())
    colour = np.array(Image.open(ROOT / "assets" / f"{name}.png").convert("RGBA"))
    w = meta["frames"][0]["frame"]["w"]
    solid = (colour[..., 3] > 127).any(axis=1)
    foot = np.nonzero(solid)[0].max() if solid.any() else colour.shape[0] - 1
    frames = [frame(colour[:, x:x + w], name in FLAT, foot) for x in range(0, colour.shape[1], w)]
    Image.fromarray(np.concatenate(frames, axis=1)).save(ROOT / "assets" / "relief" / f"{name}.png")


def index():
    """Which sheets have a relief: whether they lie flat, and how far their foot is above the lower edge."""
    known = {}
    for name in names():
        foot = SHEETS[name][2] if name in SHEETS else None
        if foot is None:
            solid = (np.array(Image.open(ROOT / "assets" / f"{name}.png").convert("RGBA"))[..., 3] > 127).any(axis=1)
            foot = len(solid) - 1 - int(np.nonzero(solid)[0].max())
        known[name] = [name in FLAT, foot]
    worn(known)
    (ROOT / "assets" / "relief" / "index.json").write_text(json.dumps(known, separators=(",", ":")))


def worn(known):
    """The player's sheets are painted in the game, and so are their reliefs."""
    for name, about in json.loads((ROOT / "assets" / "sheets.json").read_text()).items():
        if "worn" in about:
            solid = (np.array(Image.open(ROOT / "assets" / "wardrobe" / f"{about['worn']}_0_0.png"))[..., 1] > 127).any(axis=1)
            known[name] = [False, len(solid) - 1 - int(np.nonzero(solid)[0].max())]


def ground():
    colour = np.array(Image.open(ROOT / "assets" / "ground.png").convert("RGB"))
    light = luminance(colour)
    right, up = slope((ndimage.gaussian_filter(light, 0.6) - 0.5 * ndimage.gaussian_filter(light, 4)) * 2.2)
    Image.fromarray(pack(right, LEVEL + up * LEVEL, np.zeros(light.shape))).save(ROOT / "assets" / "relief" / "ground.png")


def names():
    props = json.loads((ROOT / "assets" / "world.json").read_text())["props"]
    return sorted({p["sheet"] for p in props} - GLOWS | set(MOVING))


if __name__ == "__main__":
    (ROOT / "assets" / "relief").mkdir(exist_ok=True)
    wanted = sys.argv[1:] or [*names(), "ground"]
    with Pool(3) as pool:
        pool.map(sheet, [n for n in wanted if n != "ground" and n not in SHEETS], chunksize=1)
    if "ground" in wanted:
        ground()
    index()
