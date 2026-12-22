"""Render every hero: assets/<name>.png + .json (Aseprite sheet format), plus a contact sheet for review.

Usage: build.py [contact-sheet.png] [name ...]
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from props import PROPS
from sprites import HEROES

ROOT = Path(__file__).resolve().parent.parent
BG = (112, 128, 104)


def build(name):
    anims = (HEROES | PROPS)[name]()
    frames, tags = [], []
    for tag, (fps, canvases) in anims.items():
        tags.append({"name": tag, "from": len(frames), "to": len(frames) + len(canvases) - 1, "direction": "forward"})
        frames += [(c, round(1000 / fps)) for c in canvases]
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


def on_bg(c, scale):
    im = Image.new("RGBA", (c.w, c.h), BG)
    im.alpha_composite(Image.fromarray(c.a))
    return im.resize((c.w * scale, c.h * scale), Image.NEAREST)


if __name__ == "__main__":
    out, names = (sys.argv[1] if len(sys.argv) > 1 else None), sys.argv[2:] or list(HEROES | PROPS)
    rows = []
    for name in names:
        frames, tags = build(name)
        step = max(1, len(frames) // 6) if len(tags) == 1 else 1
        picks = [frames[i][0] for i in range(0, len(frames), step)]
        if name == "barista":
            picks = [frames[i][0] for i in (0, 7, 12, 13, 14, 16, 17, 20, 21, 22)]
        if name == "coffee_plant":
            picks = [frames[i][0] for i in (0, 1, 2, 3, 4, 7, 11)]
        rows.append([on_bg(c, 6) for c in picks[:10]])
    if out:
        W = max(sum(i.width + 6 for i in r) for r in rows)
        H = sum(r[0].height + 6 for r in rows)
        sheet, y = Image.new("RGB", (W, H), (40, 34, 44)), 0
        for r in rows:
            x = 0
            for i in r:
                sheet.paste(i, (x, y)); x += i.width + 6
            y += r[0].height + 6
        sheet.save(out)
