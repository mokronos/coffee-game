"""Axe and pickaxe at work, for wardrobe.py: one picture with the body, both hands and the tool, for every direction.

A pose says where the hands hold the handle and which way it points. Poses in between follow from KEYS.
src/tools.rs plays the tags along with the button, so the names and what happens in them belong together.
"""
import math

import numpy as np

from people import PLAYER, _key, _limb, person, shadow
from px import Canvas

# around the 32 by 40 pixels of a person
LEFT, ABOVE = 20, 22
W, H = 32 + 2 * LEFT, 40 + ABOVE
# where the lower hand holds the handle on the picture of a tool, and how fine the tool is cut out of it
HOLD, CUTS = (12, 23), 5
SWEAT, PALE = "8fd0e6", "e6f8fb"

# Hands: x, y of the lower hand on the person. angle: where the handle points, 0 is up, 90 is backwards and 180 is down.
# spread: how far up the other hand holds it. long: how much of its length is seen when it points at the viewer or away.
REST = {"bob": 0, "nod": 0, "lean": 0, "sway": 0, "grip": (17, 31), "angle": -35, "spread": 5, "long": 1, "legs": ((-2, 0), (2, 0)), "behind": False, "face": "open", "sweat": 0, "shake": 0}
KEYS = {
    ("axe", "side"): {
        "ready": {"grip": (18, 29), "angle": 46, "spread": 5},
        "lift": {"grip": (19, 27), "angle": 26, "spread": 8, "lean": 1, "legs": ((-3, 0), (3, 0))},
        "drawn": {"grip": (12, 24), "angle": 122, "spread": 7, "lean": -2, "bob": 1, "legs": ((-4, 0), (3, 1)), "face": "strain"},
        "swing": {"grip": (17, 22), "angle": 18, "spread": 5, "lean": 1, "bob": 1, "legs": ((-4, 0), (5, 1)), "face": "strain"},
        "hit": {"grip": (22, 24), "angle": -74, "spread": 3, "lean": 3, "bob": 2, "legs": ((-5, 1), (5, 0)), "face": "shut"},
    },
    ("pick", "side"): {
        "ready": {"grip": (18, 29), "angle": 46, "spread": 5},
        "lift": {"grip": (20, 24), "angle": 14, "spread": 7, "lean": 1, "legs": ((-3, 0), (3, 0))},
        "drawn": {"grip": (9, 8), "angle": 104, "spread": 6, "lean": -2, "bob": -1, "legs": ((-3, 0), (3, 1)), "face": "strain"},
        "swing": {"grip": (17, 9), "angle": 4, "spread": 5, "lean": 1, "bob": 0, "legs": ((-4, 1), (4, 0)), "face": "strain"},
        "hit": {"grip": (22, 28), "angle": -78, "spread": 4, "lean": 3, "bob": 3, "legs": ((-5, 1), (4, 0)), "face": "shut"},
    },
    ("axe", "up"): {
        "ready": {"grip": (20, 30), "angle": -44, "spread": 6},
        "lift": {"grip": (22, 28), "angle": -60, "spread": 7, "sway": 1},
        "drawn": {"grip": (22, 27), "angle": -122, "spread": 6, "long": 0.95, "sway": 2, "bob": 1, "legs": ((2, 0), (-3, 0)), "face": "strain"},
        "swing": {"grip": (22, 24), "angle": -66, "spread": 5, "sway": 1, "bob": 1, "behind": True, "legs": ((-2, 0), (3, 1)), "face": "strain"},
        "hit": {"grip": (15, 22), "angle": 10, "spread": 4, "long": 0.95, "sway": -1, "bob": 1, "behind": True, "legs": ((-3, 1), (3, 0)), "face": "shut"},
    },
    ("pick", "up"): {
        "ready": {"grip": (20, 30), "angle": -44, "spread": 6},
        "lift": {"grip": (18, 18), "angle": -8, "spread": 7, "bob": -1, "behind": True},
        "drawn": {"grip": (16, 7), "angle": -176, "spread": 4, "long": 0.8, "bob": -1, "legs": ((2, 0), (-2, 0)), "face": "strain"},
        "over": {"grip": (16, 6), "angle": -176, "spread": 4, "long": 0.3, "bob": -1, "face": "strain"},
        "swing": {"grip": (16, 8), "angle": 0, "spread": 4, "long": 0.35, "bob": 0, "behind": True, "legs": ((-2, 1), (2, 0)), "face": "strain"},
        "hit": {"grip": (16, 24), "angle": 2, "spread": 4, "long": 0.95, "bob": 3, "behind": True, "legs": ((-3, 1), (3, 0)), "face": "shut"},
    },
    ("axe", "down"): {
        "ready": {"grip": (11, 30), "angle": 44, "spread": 6},
        "lift": {"grip": (10, 28), "angle": 55, "spread": 7, "sway": -1, "behind": True},
        "drawn": {"grip": (9, 26), "angle": 74, "spread": 6, "sway": -2, "bob": 1, "behind": True, "legs": ((-3, 0), (2, 0)), "face": "strain"},
        "swing": {"grip": (11, 27), "angle": 118, "spread": 5, "long": 0.9, "sway": 0, "bob": 1, "legs": ((3, 1), (-2, 0)), "face": "strain"},
        "hit": {"grip": (16, 27), "angle": 196, "spread": 3, "long": 0.5, "sway": 1, "bob": 2, "legs": ((3, 0), (-3, 1)), "face": "shut"},
    },
    ("pick", "down"): {
        "ready": {"grip": (11, 30), "angle": 44, "spread": 6},
        "lift": {"grip": (15, 17), "angle": 6, "spread": 6, "bob": -1, "behind": True},
        "drawn": {"grip": (16, 6), "angle": 0, "spread": 4, "long": 0.8, "bob": -1, "behind": True, "legs": ((-2, 0), (2, 0)), "face": "strain"},
        "swing": {"grip": (16, 9), "angle": 0, "spread": 4, "long": 0.35, "behind": True, "legs": ((2, 0), (-2, 1)), "face": "strain"},
        "over": {"grip": (16, 19), "angle": 180, "spread": 4, "long": 0.35, "bob": 1, "legs": ((2, 0), (-2, 1)), "face": "strain"},
        "hit": {"grip": (16, 27), "angle": 180, "spread": 3, "long": 0.5, "bob": 3, "legs": ((3, 0), (-3, 1)), "face": "shut"},
    },
}


def _pose(kind, view, name, **more):
    return REST | KEYS[kind, view][name] | more


def _between(a, b, k):
    mix = lambda x, y: tuple(mix(i, j) for i, j in zip(x, y)) if isinstance(x, tuple) else x + (y - x) * k
    late = b if k > 0.5 else a
    # a tool that points at the viewer or away from him goes straight over the head, not around the side
    if abs(a["angle"] - b["angle"]) > 120 and max(a["long"], b["long"]) < 0.4:
        a, b = a | {"angle": late["angle"]}, b | {"angle": late["angle"]}
    return {name: late[name] if isinstance(a[name], (bool, str)) or name == "sweat" else mix(a[name], b[name]) for name in a}


def _path(poses, ks):
    """Poses along a chain, with ks counting its links."""
    out = []
    for k in ks:
        i = min(int(k), len(poses) - 2)
        out.append(_between(poses[i], poses[i + 1], k - i))
    return out


def _turned(pose):
    a = math.radians(pose["angle"])
    return np.array((-math.sin(a), -math.cos(a))), np.array((math.cos(a), -math.sin(a)))


_CUT = {}


def _tool(picture, pose, mirrored):
    known = (id(picture), pose["grip"], pose["angle"], pose["long"], mirrored)
    if known not in _CUT:
        _CUT[known] = _cut_tool(picture, pose, mirrored)
    return _CUT[known]


def _cut_tool(picture, pose, mirrored):
    """The tool as it is held, cut out of its upright picture."""
    along, across = _turned(pose)
    gx, gy = pose["grip"][0] + LEFT, pose["grip"][1] + ABOVE
    fine = (np.arange(CUTS) + 0.5) / CUTS - 0.5
    ys, xs = np.mgrid[0:H, 0:W]
    votes, colours = np.zeros((H, W)), {}
    for dy in fine:
        for dx in fine:
            x, y = xs + dx - gx, ys + dy - gy
            up = (x * along[0] + y * along[1]) / max(0.3, pose["long"])
            right = (x * across[0] + y * across[1]) * (-1 if mirrored else 1)
            u, v = np.round(HOLD[0] - 0.5 + right).astype(int), np.round(HOLD[1] - up).astype(int)
            inside = (u >= 0) & (u < picture.w) & (v >= 0) & (v < picture.h)
            texel = np.zeros((H, W, 4), np.uint8)
            texel[inside] = picture.a[v[inside], u[inside]]
            votes += texel[..., 3] > 0
            for colour in {tuple(c) for c in texel[texel[..., 3] > 0]}:
                colours[colour] = colours.get(colour, 0) + (texel == colour).all(axis=-1)
    c = Canvas(W, H)
    names = list(colours)
    best = np.argmax([colours[n] for n in names], axis=0)
    c.a[votes > CUTS * CUTS * 0.45] = np.array(names, np.uint8)[best[votes > CUTS * CUTS * 0.45]]
    return c.outline()


def _bent(shoulder, hand, way):
    """The elbow of an arm with two bones of the same length."""
    dx, dy = hand[0] - shoulder[0], hand[1] - shoulder[1]
    far = max(0.01, math.hypot(dx, dy))
    out = math.sqrt(max(0, 4.6 ** 2 - far * far / 4)) * way
    return (shoulder[0] + dx / 2 - out * dy / far, shoulder[1] + dy / 2 + out * dx / far)


def _face(c, view, head, pose, beat, key):
    """Eyes, cheeks and sweat of somebody who works hard. head is the upper left corner of the head."""
    x, y = head
    if view == "side":
        if pose["face"] != "open":
            c.px(x + 11, y + 10, key["S"]); c.rect(x + 10, y + 11, 3, 1, "ink") if pose["face"] == "shut" else (c.px(x + 10, y + 10, "ink"), c.px(x + 11, y + 11, "ink"), c.px(x + 12, y + 10, key["S"]))
            c.px(x + 10, y + 12, key["p"])
    elif view == "down" and pose["face"] != "open":
        for a, b in ((3, 2), (10, 11)):
            c.px(x + a, y + 10, key["S"])
            c.px(x + a, y + 11, "ink"); c.px(x + b, y + (11 if pose["face"] == "shut" else 10), "ink")
        c.rect(x + 6, y + 12, 2, 1, "8f2a35" if pose["face"] == "strain" else "b5594c")
        c.px(x + 4, y + 12, key["p"]); c.px(x + 9, y + 12, key["p"])
    if not pose["sweat"]:
        return
    # beads run down the temples, and some fly off
    tracks = {"side": ((5, 7, 5), (8, 7, 2)), "down": ((1, 7, 5), (12, 7, 5)), "up": ((1, 9, 4), (12, 9, 4))}[view]
    for i, (tx, ty, far) in enumerate(tracks[:pose["sweat"]]):
        drop = y + ty + round(((beat + i / 2) % 1) * far)
        c.px(x + tx, drop, SWEAT)
    if pose["sweat"] > 1:
        for i, (sx, sy) in enumerate(((-2, 3), (15, 2), (12, -3))):
            k = (beat + i / 3) % 1
            c.px(x + sx + (1 if sx > 7 else -1) * round(2 * k), y + sy - round(3 * k) + round(5 * k * k), SWEAT if k > 0.3 else PALE)


def worker(kind, view, picture, pose, beat=0.0, trail=None, gleam=0):
    """One frame. trail is the pose the tool comes from, for the streak behind it."""
    pose = dict(pose)
    pose["grip"] = (pose["grip"][0] + pose["shake"], pose["grip"][1])
    bob, nod, lean, sway = (round(pose[k]) for k in ("bob", "nod", "lean", "sway"))
    legs = tuple((f, max(0, u)) for f, u in pose["legs"])
    side = view == "side"
    mirrored = kind == "axe" and view in ("up", "down")
    key = _key(PLAYER)
    skin = (key["S"], key["s"])
    top = 24 + bob
    along, _ = _turned(pose)
    low = np.array(pose["grip"], float)
    high = low + along * pose["spread"] * pose["long"]
    c = shadow(Canvas(W, H), LEFT, ABOVE)
    tool = _tool(picture, pose, mirrored)

    def arm(shoulder, hand, way, dark):
        path = [shoulder, _bent(shoulder, hand, way), tuple(hand)]
        limb = _limb(path, 2, key["u" if dark else "t"], key["u"])
        big = Canvas(W, H).blit(limb.outline(), LEFT, ABOVE)
        x, y = round(hand[0]) + LEFT, round(hand[1]) + ABOVE
        fist = Canvas(W, H)
        fist.rect(x, y, 2, 2, skin[0]); fist.px(x + 1, y + 1, skin[1])
        return big.blit(fist.outline())
    if trail:
        _streak(c, trail, pose)
    if pose["behind"]:
        c.blit(tool)
    if side:
        near, far = (13 + lean, top + 2), (17 + lean, top + 2)
        c.blit(arm(far, high, -1 if high[1] < top else 1, True))
        c.blit(person(PLAYER, view, legs, bob, nod, lean, arms=None, shaded=False), LEFT, ABOVE)
        c.blit(tool)
        c.blit(arm(near, low, 1, False))
        head = (8 + round(lean * 1.4), top - 14 + nod)
    else:
        body = person(PLAYER, view, legs, bob, nod, 0, sway, arms=None, shaded=False)
        # arms that reach over the head pass behind it, and the back hides hands that work on the far side
        hidden = low[1] < top - 8 or view == "up" and pose["behind"]
        hands = sorted((low, high), key=lambda hand: hand[0])
        arms = [arm((x + sway, top + 1), hand, way, False) for x, hand, way in ((9.5, hands[0], 1), (20.5, hands[1], -1))]
        if hidden:
            [c.blit(a) for a in arms]
        c.blit(body, LEFT, ABOVE)
        if not pose["behind"]:
            c.blit(tool)
        if not hidden:
            [c.blit(a) for a in arms]
        head = (9 + sway, top - 14 + nod)
    _face(c, view, (head[0] + LEFT, head[1] + ABOVE), pose, beat, key)
    if gleam:
        x, y = low + along * 18 * pose["long"]
        x, y = round(x) + LEFT, round(y) + ABOVE
        for r in range(gleam + 1):
            for dx, dy in ((r, 0), (-r, 0), (0, r), (0, -r)):
                c.px(x + dx, y + dy, "ffffff" if r < gleam else "fff6c2")
    return c


def _streak(c, a, b):
    """The air behind a fast blade, wide where the tool is now."""
    steps = 26
    for i in range(steps + 1):
        k = i / steps
        pose = _between(a, b, k)
        along, _ = _turned(pose)
        for r in range(12, 22):
            if k * 10 > 21 - r + 2 * (r < 15):
                x, y = np.array(pose["grip"]) + along * r * pose["long"]
                x, y = round(x) + LEFT, round(y) + ABOVE
                if 0 <= x < W and 0 <= y < H and not c.a[y, x, 3]:
                    c.px(x, y, "fffaea" if r > 18 else "dfe8ee", int(40 + 125 * k))


def _wiping(kind, picture):
    """Leans on the tool and wipes the forehead."""
    out = []
    for f in range(12):
        k = min(1, f / 2, (11 - f) / 2)
        breath = (0, 0, 1, 1)[f // 2 % 4]
        key = _key(PLAYER)
        skin = (key["S"], key["s"])
        c = shadow(Canvas(W, H), LEFT, ABOVE)
        pose = REST | {"grip": (24, 24 + breath), "angle": 183, "long": 0.82, "face": "strain" if 2 < f < 10 else "open", "sweat": 1 if f < 6 else 0}
        body = person(PLAYER, "down", ((0, 0), (0, 0)), breath, 0, arms=None, shaded=False)
        c.blit(body, LEFT, ABOVE)
        c.blit(_tool(picture, pose, False))
        wipe = (0, 0, 9, 11, 14, 17, 19, 16, 12, 10, 0, 0)[f]
        hand = (9 + (wipe - 9) * k, 29 - 11 * k + breath)
        top = 24 + breath
        _face(c, "down", (9 + LEFT, top - 14 + ABOVE), pose, f / 6, key)
        for shoulder, to, way in (((9.5, top + 1), hand, 1), ((20.5, top + 1), (23, 24 + breath), -1)):
            limb = _limb([shoulder, _bent(shoulder, to, way), to], 2, key["t"], key["u"], skin).outline()
            c.blit(limb, LEFT, ABOVE)
        out.append(c)
    return out


BREATH = (0, 0, 1, 1)


def sheet(kind, picture):
    out = {}
    for view in ("down", "up", "side"):
        key = lambda name, **more: _pose(kind, view, name, **more)
        ready, lift, drawn, swing, hit = (key(name) for name in ("ready", "lift", "drawn", "swing", "hit"))
        draw = lambda pose, beat=0.0, **more: worker(kind, view, picture, pose, beat, **more)
        tags = {}
        tags["ready"] = (4, [draw(ready | {"bob": b, "nod": -b, "grip": (ready["grip"][0], ready["grip"][1] + b)}) for b in BREATH])
        over = [key("over")] if "over" in KEYS[kind, view] else []
        chain = [ready, lift, *([swing, *over] if view == "up" else []), drawn] if over else [ready, lift, drawn]
        tags["raise"] = (16, [draw(p) for p in _path(chain, [k * (len(chain) - 1) / 2 for k in (0.25, 0.6, 1.0, 1.3, 1.6, 1.85, 2.0)])])
        tags["glint"] = (16, [draw(drawn | {"sweat": 1}, 0.2, gleam=g) for g in (3, 5, 2)])
        sag = drawn | {"grip": (drawn["grip"][0], drawn["grip"][1] + 4)} if over else _between(drawn, lift, 0.3)
        # the arms shake, and more so the longer it takes
        tags["strain"] = (14, [draw(_between(drawn, sag, f / 7) | {"shake": (0, 1, 0, -1)[f % 4] * (0.6 if f < 4 else 1), "sweat": 1 if f < 3 else 2, "face": "strain", "behind": drawn["behind"], "nod": f % 2}, f / 4) for f in range(8)])
        blow = {"up": [*over, swing, _between(swing, hit, 0.6)], "down": [_between(drawn, swing, 0.6), *over, _between(over[0], hit, 0.6)]}[view] if over else _path([drawn, swing, hit], (0.55, 1.15, 1.7))
        tags["strike"] = (40, [draw(pose, trail=None if over else before) for pose, before in zip(blow, (drawn, _between(drawn, swing, 0.5), swing))])
        deep = hit | {"bob": hit["bob"] + 1, "grip": (hit["grip"][0], hit["grip"][1] + 1)}
        tags["hit"] = (16, [draw(hit, trail=None if over else _between(swing, hit, 0.4)), draw(deep), draw(hit), draw(hit | {"face": "open"})])
        tags["back"] = (16, [draw(p) for p in _path([hit | {"face": "open", "behind": False} if view == "side" else hit | {"face": "open"}, ready], (0.25, 0.55, 0.8, 1.0))])
        recoil = (lift if over else _between(hit, drawn, 0.55)) | {"face": "shut", "sweat": 2}
        tags["bounce"] = (16, [draw(swing if over else _between(hit, recoil, 0.6), 0.1), draw(recoil | {"shake": 1}, 0.3), draw(recoil | {"shake": -1}, 0.5), draw(_between(recoil, ready, 0.5) | {"sweat": 1, "face": "open"}, 0.8)])
        for name, (fps, frames) in tags.items():
            if view == "side":
                out[f"{name}_right"], out[f"{name}_left"] = (fps, frames), (fps, [f.flip() for f in frames])
            else:
                out[f"{name}_{view}"] = (fps, frames)
    out["wipe"] = (6, _wiping(kind, picture))
    return out
