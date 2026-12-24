"""Turns the models of art/models into sheets of fine pixels with their reliefs: assets/<name>.png, .json and relief/<name>.png.

Needs Blender on the path. Usage: sculpt.py [name ...]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.cluster.vq import kmeans2

from px import WIND, pack

ROOT = Path(__file__).resolve().parent.parent
FINE = 2  # texels for every pixel of the map
OVER = 4  # rendered pixels for every texel
COLOURS = 48
TAU = 2 * np.pi
ROOTS = 26  # how far the roots of a tree reach to either side

# Width, height and how far the foot is above the lower edge, in pixels of the map. Then the tags: how many pictures, and how long each stays.
SWAY = {"sway": (7, WIND)}
LOW = {"sway": (5, WIND)}
SHEETS = {
    "oak": (72, 88, 4, SWAY), "birch": (72, 88, 4, SWAY), "maple": (72, 88, 4, SWAY), "blossom": (72, 88, 4, SWAY), "fruit_tree": (64, 70, 4, SWAY), "birch_tree": (64, 96, 4, SWAY),
    "poplar": (44, 108, 4, SWAY), "cypress": (44, 112, 4, SWAY), "willow": (100, 100, 5, SWAY), "pine": (56, 100, 4, SWAY), "moor_pine": (84, 76, 3, SWAY), "cedar": (92, 150, 6, SWAY),
    "timber": (92, 150, 6, {"timber": (3, 1000)}), "ironbark": (92, 150, 6, {"timber": (3, 1000)}), "moonwood": (92, 150, 6, {"timber": (3, 1000)}),
    "hollow_oak": (116, 116, 7, SWAY), "arch": (148, 116, 7, SWAY), "swing": (96, 90, 6, SWAY | {"ride": (20, 100)}),
    "bush": (40, 32, 2, LOW), "hedge": (40, 34, 3, {colour: (4, 333) for colour in ("red", "teal", "blue", "gold")}), "reeds": (24, 32, 2, LOW),
    "fern": (34, 26, 2, {tag: (5, WIND) for tag in ("green", "rust", "dark")}), "heather": (34, 24, 2, {tag: (5, WIND) for tag in ("purple", "violet", "pale")}),
    "tuft": (18, 18, 2, {tag: (5, WIND) for tag in ("grass", "daisy", "poppy", "bell", "wheat")}),
    "coffee_plant": (44, 48, 3, {"grow": (5, 667), "sway": (7, WIND)}), "wild_coffee": (40, 40, 3, {"ripe": (8, 167), "picked": (1, 1000)}),
    "rock": (40, 28, 3, {"rocks": (3, 1000)}), "boulder": (64, 48, 3, {"stones": (3, 1000)}), "slab": (64, 44, 4, {"stones": (3, 1000)}), "copper_rock": (56, 40, 3, {"stones": (2, 1000)}),
    "ore_rock": (64, 52, 4, {"ore": (4, 1000)}), "iron_rock": (64, 52, 4, {"ore": (4, 1000)}), "sky_rock": (64, 52, 4, {"ore": (4, 1000)}), "crystal": (44, 46, 3, {"ore": (4, 1000)}),
    "cairn": (36, 48, 3, {"stones": (2, 1000)}), "stump": (28, 24, 4, {"stump": (1, 1000)}), "log": (56, 26, 5, {"log": (1, 1000)}), "snag": (60, 80, 5, {"snag": (1, 1000)}),
    "giant_log": (128, 52, 6, {"log": (1, 1000)}), "axe_stump": (36, 40, 4, {"axe": (2, 1000)}),
}


def shrink(a):
    h, w = a.shape[0] // OVER, a.shape[1] // OVER
    return a.reshape(h, OVER, w, OVER, -1).mean(axis=(1, 3))


def read(path):
    a = np.array(Image.open(path)).astype(float) / 255
    solid = a[..., 3:]
    small = shrink(solid)
    return shrink(a[..., :3] * solid) / np.maximum(small, 1e-6), small[..., 0]


def fell(tree, cut):
    """The stump and the part that falls, sawn out of the very same picture of the tree."""
    face = cut[1]
    rows, columns = np.indices(face.shape)
    across = face.any(0)
    middle = round(rows[face].mean())
    edge = np.where(across, face.shape[0] - 1 - face[::-1].argmax(0), middle)
    near = np.abs(columns - columns[face].mean()) < ROOTS * FINE
    below = near & (rows > edge)
    stump = tuple(np.where(face if part.ndim == 2 else face[..., None], of_cut, part) for part, of_cut in zip(tree, cut))
    return (stump[0], face | tree[1] & below, stump[2]), (tree[0], tree[1] & ~below, tree[2])


def finish(name, folder):
    w, h, foot, tags = SHEETS[name]
    frames = sorted(p for p in folder.glob(f"{name}_*_colour.png") if re.fullmatch(rf"{name}_\d+_colour", p.stem))
    pictures = []
    for path in frames:
        colour, cover = read(path)
        facing, _ = read(path.with_name(path.name.replace("colour", "facing")))
        solid = cover > 0.45
        body = solid[..., None].astype(float)
        soft = ndimage.gaussian_filter(colour * body, (0.9, 0.9, 0)) / np.maximum(ndimage.gaussian_filter(body, (0.9, 0.9, 0)), 0.05)
        colour = np.clip(colour + 0.5 * (colour - soft), 0, 1)
        # a darker rim in its own colour instead of a black outline
        rim = solid & ~ndimage.binary_erosion(solid, border_value=1)
        colour[rim] *= (0.6, 0.54, 0.62)
        pictures.append((colour, solid, facing * 2 - 1))
    if "timber" in tags:
        pictures = [pictures[0], *fell(*pictures)]
    every = np.concatenate([c[s] for c, s, _ in pictures])
    sample = every[np.random.default_rng(0).choice(len(every), min(len(every), 40000), replace=False)]
    palette, _ = kmeans2(sample, COLOURS, minit="++", seed=1, iter=25)
    row = np.arange(h * FINE)[:, None]
    height = np.maximum(((h - foot) * FINE - row) / FINE, 0)
    out, shapes = [], []
    for colour, solid, facing in pictures:
        nearest = ((colour[solid][:, None] - palette[None]) ** 2).sum(-1).argmin(1)
        picture = np.zeros((*solid.shape, 4), np.uint8)
        picture[solid] = np.c_[np.round(np.clip(palette[nearest], 0, 1) * 255), np.full(solid.sum(), 255)].astype(np.uint8)
        shape = pack(facing[..., 0], facing[..., 1], np.broadcast_to(height, solid.shape))
        shape[~solid] = 0
        out.append(picture), shapes.append(shape)
    Image.fromarray(np.concatenate(out, axis=1)).save(ROOT / "assets" / f"{name}.png")
    Image.fromarray(np.concatenate(shapes, axis=1)).save(ROOT / "assets" / "relief" / f"{name}.png")
    named, millis = [], []
    for tag, (count, stay) in tags.items():
        named.append({"name": tag, "from": len(millis), "to": len(millis) + count - 1, "direction": "forward"})
        millis += [stay] * count
    assert len(millis) == len(pictures), f"{name} has {len(pictures)} pictures instead of {len(millis)}"
    wide, high = w * FINE, h * FINE
    meta = {"frames": [{"filename": f"{name} {i}.aseprite", "frame": {"x": i * wide, "y": 0, "w": wide, "h": high}, "duration": stay} for i, stay in enumerate(millis)],
            "meta": {"image": f"{name}.png", "size": {"w": len(millis) * wide, "h": high}, "scale": str(FINE), "frameTags": named}}
    (ROOT / "assets" / f"{name}.json").write_text(json.dumps(meta, indent=1))


if __name__ == "__main__":
    names = sys.argv[1:] or list(SHEETS)
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        plan = folder / "sheets.json"
        plan.write_text(json.dumps({n: {"width": s[0], "height": s[1], "foot": s[2]} for n, s in SHEETS.items()}))
        done = subprocess.run(["blender", "-b", "-P", ROOT / "art" / "models" / "plants.py", "--", folder, str(FINE * OVER), plan, *names], capture_output=True, text=True)
        if "Traceback" in done.stderr + done.stdout or done.returncode:
            raise SystemExit((done.stdout + done.stderr)[-3000:])
        for name in names:
            finish(name, folder)
            print(name)
