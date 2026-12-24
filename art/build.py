"""Render sprites: assets/<name>.png + .json (Aseprite sheet format), all sheets merged into sheets.json for the game,
and optionally a contact sheet for review.

Usage: build.py [contact-sheet.png] [name ...]
"""
import json
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

from bench import BENCH
from furniture import FURNITURE
from gadgets import GADGETS
from growth import GROWTH
from home import HOME
from joins import JOINS
from mills import MILLS
from nature import NATURE
from outdoors import OUTDOORS
from px import WIND
import wardrobe
from people import PEOPLE
from props import PROPS
from smithy import SMITHY
from sculpt import SHEETS
from sprites import HEROES
from town import TOWN
from ui import UI
from valley import VALLEY
from wild import WILD

ROOT = Path(__file__).resolve().parent.parent
BG = (112, 128, 104)
ALL = HEROES | PROPS | NATURE | TOWN | PEOPLE | UI | VALLEY | FURNITURE | GADGETS | BENCH | WILD | OUTDOORS | GROWTH | MILLS | SMITHY | JOINS | HOME


def build(name):
    anims = ALL[name]()
    frames, tags = [], []
    for tag, (fps, canvases) in anims.items():
        tags.append({"name": tag, "from": len(frames), "to": len(frames) + len(canvases) - 1, "direction": "forward"})
        frames += [(c, round(1000 / fps) if fps else WIND) for c in canvases]
    w, h = frames[0][0].w, frames[0][0].h
    sheet = np.concatenate([c.a for c, _ in frames], axis=1)
    Image.fromarray(sheet).save(ROOT / "assets" / f"{name}.png")
    meta = {
        "frames": [{"filename": f"{name} {i}.aseprite", "frame": {"x": i * w, "y": 0, "w": w, "h": h}, "duration": d}
                   for i, (_, d) in enumerate(frames)],
        "meta": {"image": f"{name}.png", "size": {"w": sheet.shape[1], "h": h}, "scale": "1", "frameTags": tags},
    }
    (ROOT / "assets" / f"{name}.json").write_text(json.dumps(meta, indent=1))
    return frames, tags


def merge():
    """One small index of all sheets for the game."""
    merged = {}
    for name in [*ALL, *SHEETS]:
        sheet = json.loads((ROOT / "assets" / f"{name}.json").read_text())
        first = sheet["frames"][0]["frame"]
        tags = {t["name"]: [t["from"], t["to"], sheet["frames"][t["from"]]["duration"]] for t in sheet["meta"]["frameTags"]}
        density = int(sheet["meta"]["scale"])
        merged[name] = {"width": first["w"] // density, "height": first["h"] // density, "density": density, "frames": len(sheet["frames"]), "tags": tags}
    merged |= wardrobe.sheets()
    (ROOT / "assets" / "sheets.json").write_text(json.dumps(merged, separators=(",", ":")))


def on_bg(c, scale):
    im = Image.new("RGBA", (c.w, c.h), BG)
    im.alpha_composite(Image.fromarray(c.a))
    return im.resize((c.w * scale, c.h * scale), Image.NEAREST)


if __name__ == "__main__":
    out, names = (sys.argv[1] if len(sys.argv) > 1 else None), sys.argv[2:] or list(ALL)
    with Pool(3) as pool:
        built = pool.map(build, names, chunksize=1)
    merge()
    if out:
        rows = []
        for frames, tags in built:
            step = max(1, len(frames) // 14)
            rows.append([on_bg(c, 3) for c, _ in frames[::step]])
        W = max(sum(i.width + 6 for i in r) for r in rows)
        H = sum(r[0].height + 6 for r in rows)
        sheet, y = Image.new("RGB", (W, H), (40, 34, 44)), 0
        for r in rows:
            x = 0
            for i in r:
                sheet.paste(i, (x, y)); x += i.width + 6
            y += r[0].height + 6
        sheet.save(out)
