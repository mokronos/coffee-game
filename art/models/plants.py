"""Plants and stones as solid models, run by art/sculpt.py: blender -b -P plants.py -- <folder> <texels per map pixel> <sheets.json> [name ...]

One unit is one map pixel, x to the right, z up, and everything stands at the origin.
Every frame is rendered twice: its colours in even light, and which way each pixel faces.
"""
import json
import math
import random
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector, noise

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from px import RAMPS  # noqa: E402
import wild  # noqa: E402, F401  its ramps

TAU = math.tau
HALF = math.sqrt(0.5)
PITCH = math.radians(28)
rnd, rng = random.Random(1), np.random.default_rng(1)
parts = []  # vertices, faces, colours of the vertices, normals or None, how much the wind moves them, their phase


def linear(colour):
    c = np.array([int(colour[i:i + 2], 16) for i in (0, 2, 4)]) / 255
    return np.where(c > 0.04045, ((c + 0.055) / 1.055) ** 2.4, c / 12.92)


def tones(ramp, picks):
    """Colours out of a ramp for positions from 0 to 1."""
    steps = np.array([linear(c) for c in RAMPS[ramp]])
    at = np.clip(np.asarray(picks), 0, 1) * (len(steps) - 1)
    low = np.floor(at).astype(int)
    k = (at - low)[..., None]
    return steps[low] * (1 - k) + steps[np.minimum(low + 1, len(steps) - 1)] * k


def add(verts, faces, colours, normals=None, sway=0.0, phase=0.0):
    verts = np.asarray(verts, float)
    parts.append((verts, np.asarray(faces), np.broadcast_to(colours, (len(verts), 3)), normals, np.broadcast_to(sway, len(verts)), np.broadcast_to(phase, len(verts))))


def leaves(at, outward, size, colours, sway, phase, slim=0.55, wild_=0.7, about=None):
    """Small folded leaves that face more or less outwards."""
    n = len(at)
    facing = outward + rng.normal(0, wild_, (n, 3))
    facing /= np.linalg.norm(facing, axis=1)[:, None]
    along = np.cross(facing, rng.normal(0, 1, (n, 3))) if about is None else about + rng.normal(0, 0.25, (n, 3))
    along /= np.linalg.norm(along, axis=1)[:, None]
    across = np.cross(facing, along)
    s = (size * rng.uniform(0.75, 1.3, n))[:, None]
    verts = np.stack([at - along * s / 2, at + across * s * slim / 2 + facing * s * 0.08, at + along * s / 2, at - across * s * slim / 2 + facing * s * 0.08], 1).reshape(-1, 3)
    seen = outward * 0.72 + facing * 0.5
    seen /= np.linalg.norm(seen, axis=1)[:, None]
    faces = np.arange(4 * n).reshape(-1, 4)
    add(verts, faces, np.repeat(colours, 4, 0), np.repeat(seen, 4, 0), np.repeat(np.broadcast_to(sway, n), 4), np.repeat(np.broadcast_to(phase, n), 4))


def ball(rings=14, around=20):
    a, b = np.meshgrid(np.linspace(0, math.pi, rings), np.linspace(0, TAU, around, endpoint=False), indexing="ij")
    unit = np.stack([np.sin(a) * np.cos(b), np.sin(a) * np.sin(b), np.cos(a)], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(rings - 1), np.arange(around), indexing="ij")
    k = (j + 1) % around
    return unit, np.stack([i * around + j, (i + 1) * around + j, (i + 1) * around + k, i * around + k], -1).reshape(-1, 4)


def lump(x, y, z, r, ramp, size=3.0, flat=0.92, dense=1.0, light=0.0, tall=100.0, most=1.6):
    """A cushion of leaves around a dark heart."""
    phase, middle = rnd.uniform(0, TAU), np.array([x, y, z])
    unit, faces = ball()
    shape = np.array([1, 1, flat])
    sway = most * np.clip(z / tall, 0, 1.2)
    add(middle + unit * shape * r * 0.8, faces, tones(ramp, 0.16 + 0.1 * unit[:, 2]), None, sway, phase)
    n = int(26 * dense * (r / size) ** 2 * 4)
    out = rng.normal(0, 1, (n, 3))
    out /= np.linalg.norm(out, axis=1)[:, None]
    depth = rng.uniform(0.72, 1.06, n)
    # leaves grow in tufts, so the edge is not a circle
    tuft = np.array([noise.noise(Vector(o * 3.1 + phase)) for o in out])
    at = middle + out * shape * (r * (depth + 0.17 * tuft))[:, None]
    shade = 0.42 + 0.36 * out[:, 2] + (depth - 0.9) * 0.6 + 0.14 * tuft + rng.normal(0, 0.045, n) + light
    leaves(at, out, size, tones(ramp, np.clip(shade, 0.14, 0.97)), sway, phase)


def tube(points, radius, ramp, around=14, furrow=0.16, light=0.0, sway=None, base=0.52):
    """Bark along a line."""
    line = [Vector(p) for p in points]
    line = [line[0] * 2 - line[1], *line, line[-1] * 2 - line[-2]]
    path = []
    for i in range(1, len(line) - 2):
        a, b, c, d = line[i - 1:i + 3]
        for k in range(10):
            t = k / 10
            path.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    path.append(line[-2])
    verts, shade = [], []
    side = None
    for i, p in enumerate(path):
        t = i / (len(path) - 1)
        way = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        side = way.orthogonal() if side is None else side - way * side.dot(way)
        side.normalize()
        other = way.cross(side)
        for j in range(around):
            a = TAU * j / around
            groove = noise.noise(Vector((math.cos(a) * 3.2, math.sin(a) * 3.2, p.z * 0.07 + p.x * 0.05)))
            r = radius(t) * (1 + furrow * groove)
            verts.append(p + (side * math.cos(a) + other * math.sin(a)) * r)
            shade.append(base + 0.5 * groove + light)
    rings = len(path)
    i, j = np.meshgrid(np.arange(rings - 1), np.arange(around), indexing="ij")
    k = (j + 1) % around
    faces = np.stack([i * around + j, i * around + k, (i + 1) * around + k, (i + 1) * around + j], -1).reshape(-1, 4)
    verts = np.array(verts)
    add(verts, faces, tones(ramp, np.clip(shade, 0.12, 0.92)), None, 0.0 if sway is None else sway * np.clip(verts[:, 2] / 100, 0, 1.2), 0.0)


def trunk(top, width, ramp="bark", x=0.0, flare=1.5, lean=0.0, roots=5):
    tube([(x, 0, -1), (x + lean * 0.2, 0, top * 0.35), (x + lean * 0.7, 0, top * 0.7), (x + lean, 0, top)], lambda t: width / 2 * (1 + (flare - 1) * max(0, 1 - t * 4.5) ** 2) * (1 - 0.25 * t), ramp)
    for i in range(roots):
        a = TAU * (i + 0.3) / roots
        c, s = math.cos(a), math.sin(a)
        tube([(x + c * width * 0.2, s * width * 0.2, width * 0.55), (x + c * width * 0.6, s * width * 0.4, width * 0.2), (x + c * width * 0.95, s * width * 0.55, -0.8)], lambda t: width * 0.2 * (1 - 0.6 * t), ramp, 8)


def branch(a, b, thick, ramp="bark"):
    middle = [(p + q) / 2 for p, q in zip(a, b)]
    middle[2] -= abs(a[0] - b[0]) * 0.12
    tube([a, middle, b], lambda t: thick * (1 - 0.55 * t), ramp, 8)


def dots(points, r, ramp, light=0.6, sway=1.0):
    unit, faces = ball(7, 10)
    for x, y, z in points:
        add(np.array([x, y, z]) + unit * r, faces, tones(ramp, light + 0.22 * unit[:, 2]), None, sway * z / 100, 0.0)


def crown(blobs, foot, middle, ramp, size=3.0, most=1.6, light=0.0):
    """The cushions of the old pictures, as far in front or behind as they are thick."""
    tall = foot - min(y for _, y, _ in blobs)
    wide = max(abs(x - middle) for x, _, _ in blobs) or 1
    for i, (x, y, r) in enumerate(blobs):
        side = (x - middle) / wide
        reach = 0.75 * wide * math.sqrt(max(0, 1 - side * side))
        lump(x - middle, (-1 if i % 2 else 0.8) * reach * 0.6 - (0 if i % 2 else 2), foot - y - 5, r * 1.02, ramp, size, tall=tall, most=most, light=light)
        lump(x - middle, (0.9 if i % 2 else -0.5) * reach * 0.6, foot - y - 6, r * 0.92, ramp, size, tall=tall, most=most, dense=0.6, light=light)


def broadleaf(ramp, seed, size=3.0):
    r = random.Random(seed)
    blobs = [(36, 22, 15), (22, 30, 14), (50, 30, 14), (36, 36, 17), (17, 44, 12), (55, 44, 12), (28, 50, 12), (45, 51, 12)]
    trunk(38, 7)
    branch((0, 0, 24), (-13, -1, 38), 1.9)
    branch((0, 0, 22), (14, -2, 36), 1.7)
    crown([(x + r.randint(-2, 2), y + r.randint(-2, 2), q) for x, y, q in blobs], 83, 36, ramp, size)


def fruit_tree():
    trunk(26, 6)
    branch((0, 0, 17), (-10, -2, 27), 1.6)
    branch((0, 0, 16), (11, -2, 26), 1.5)
    crown([(32, 18, 11), (21, 25, 10), (43, 25, 10), (32, 30, 12), (18, 34, 8), (46, 34, 8), (27, 39, 8), (38, 39, 8)], 65, 32, "leaf")
    dots([(-14, -11, 38), (-6, -15, 46), (4, -16, 40), (12, -13, 47), (17, -8, 36), (-18, -7, 30), (-3, -16, 32), (8, -14, 29), (0, -12, 54), (-10, -13, 53)], 1.7, "red", 0.5)


def birch_tree():
    trunk(62, 5.4, "moonbark", flare=1.3, roots=3, lean=1.0)
    for i in range(9):
        z, side = 5 + i * 5.3 + rnd.uniform(-1, 1), rnd.uniform(-1.6, 1.2)
        unit, faces = ball(6, 10)
        add(np.array([side + z * 0.01, -2.25, z]) + unit * (rnd.uniform(0.9, 1.7), 0.7, 0.42), faces, linear("3b3442"))
    crown([(32, 16, 11), (23, 26, 11), (42, 26, 11), (32, 32, 12), (20, 38, 9), (45, 37, 9), (30, 42, 9), (39, 43, 8)], 91, 32, "birch", 2.6, 2.2)


def column(ramp, foot, size, flame):
    trunk(26, 5, roots=4)
    top = foot - 5
    for i in range(15):
        t = i / 14
        r = 12.5 * math.sin(math.pi * (0.16 + 0.8 * t) ** 0.85) ** 0.7 + 2.0
        a = i * 2.4
        lump(2.6 * math.cos(a), 2.6 * math.sin(a), 24 + (top - 27) * t, r * 0.92, ramp, size, flat=1.15 if flame else 0.95, tall=top, most=2.4)


def pine():
    trunk(30, 5, roots=4)
    tiers = [(82, 25), (68, 22), (54, 18), (40, 14), (27, 10), (17, 6)]
    for i, (base, half) in enumerate(tiers):
        needles((95 - base) * 0.93 + 3, half, 22 - i, "pine", 13 - i, i)


def needles(foot, half, high, ramp, arms, i, tall=95):
    """One tier of a conifer: drooping arms full of needles over a dark cone."""
    unit, faces = ball(8, 26)
    cone = np.stack([unit[:, 0] * half * 0.82 * np.clip(0.5 - unit[:, 2] / 2, 0, 1) ** 0.8, unit[:, 1] * half * 0.82 * np.clip(0.5 - unit[:, 2] / 2, 0, 1) ** 0.8, foot + 2 + high * (0.5 + unit[:, 2] / 2)], 1)
    cone[:, :2] = np.stack([np.arctan2(unit[:, 1], unit[:, 0]), unit[:, 2]], 1)
    r = half * 0.82 * np.clip(0.5 - cone[:, 1] / 2, 0, 1)
    cone[:, :2] = np.stack([np.cos(cone[:, 0]) * r, np.sin(cone[:, 0]) * r], 1)
    sway, phase = 0.4 + 2.2 * foot / tall, -i * 0.5
    add(cone, faces, tones(ramp, np.full(len(cone), 0.1)), None, sway, phase)
    n = int(half * 95)
    turn = rng.uniform(0, TAU, n)
    t = np.sqrt(rng.uniform(0.01, 1, n))
    wave = np.abs(np.sin(turn * arms / 2 + i))
    reach = half * t * (1.04 - 0.24 * t * (1 - wave) ** 1.5)
    z = foot + high * (1 - t) ** 0.82 - 2.0 * t ** 3 * wave + rng.normal(0, 0.5, n) + 1
    at = np.stack([reach * np.cos(turn), reach * np.sin(turn), z], 1)
    out = np.stack([np.cos(turn) * 0.75, np.sin(turn) * 0.75, np.full(n, 0.6)], 1)
    along = np.stack([np.cos(turn), np.sin(turn), np.full(n, -0.55)], 1)
    shade = 0.16 + 0.5 * t ** 1.5 * (0.55 + 0.45 * wave) + rng.normal(0, 0.07, n)
    leaves(at, out, 3.6, tones(ramp, np.clip(shade, 0.12, 0.95)), sway, phase, 0.32, 0.45, along)


def moor_pine():
    tube([(0, 0, -1), (-3, 0, 14), (3, 0, 28), (0, 0, 40), (8, 0, 50)], lambda t: 3.6 * (1 - 0.5 * t) * (1 + 0.45 * max(0, 1 - t * 6)), "bark")
    branch((2, 0, 28), (-22, -2, 42), 1.8)
    branch((1, 0, 38), (26, -2, 44), 1.8)
    for x, y, z, r in ((8, 0, 58, 9), (-3, 3, 54, 8), (18, -2, 54, 8), (-20, -2, 45, 8), (-28, 1, 42, 6), (-13, 2, 47, 6.5), (28, -1, 46, 8), (20, 3, 44, 7), (34, 1, 43, 5)):
        lump(x, y, z, r, "moor", 2.6, flat=0.62, tall=60)


def willow():
    trunk(46, 11, flare=1.7, lean=-2)
    blobs = [(48, 17, 13), (33, 23, 12), (64, 23, 12), (48, 30, 14), (22, 32, 10), (76, 32, 10), (36, 36, 10), (61, 36, 10)]
    crown(blobs, 95, 49, "willow", 2.8)
    for i in range(64):
        a = i * 2.39996
        reach = 20 + 20 * ((i * 7) % 10) / 10
        x, y = reach * math.cos(a) * 1.05, reach * math.sin(a) * 0.62
        top = 66 + 8 * (1 - (reach / 42) ** 2) - 3 * rnd.random()
        long, n = rnd.uniform(26, 50), 120
        t = rng.uniform(0, 1, n)
        at = np.stack([x + math.cos(a) * 3 * np.sin(t * 2) + rng.normal(0, 0.9, n), y + rng.normal(0, 0.9, n), np.maximum(top - long * t, 4)], 1)
        out = np.tile([math.cos(a) * 0.8, math.sin(a) * 0.8, 0.25], (n, 1))
        leaves(at, out, 3.2, tones("willow", np.clip(0.62 - 0.32 * t + (0.1 if y < 0 else -0.14) + rng.normal(0, 0.07, n), 0.12, 0.95)), 0.8 + 4.2 * t, i * 0.4, 0.36, 0.4, np.tile([0.0, 0.0, -1.0], (n, 1)))


CEDAR = [(45, 14, 9), (38, 25, 11), (54, 28, 11), (46, 36, 13), (29, 43, 12), (61, 45, 12), (45, 52, 15), (23, 61, 12), (67, 63, 12), (36, 68, 13), (55, 71, 13), (45, 80, 11)]


def cedar(ramp="cedar", bark="bark", mark=False, cut=0):
    foot = 144
    tube([(0, 0, cut - 1), (0.4, 0, 30 + cut * 0.5), (0, 0, 60), (0, 0, 92)], lambda t: 7.6 * (1 - 0.35 * t) * (1 + (0 if cut else 0.75) * max(0, 1 - t * 5) ** 2), bark, 20, 0.2)
    if cut:
        disc(cut, 7.4)
    else:
        for i in range(7):
            a = TAU * (i + 0.3) / 7
            c, s = math.cos(a), math.sin(a)
            tube([(c * 5, s * 5, 9), (c * 10, s * 8, 3), (c * 16, s * 12, -1)], lambda t: 3.2 * (1 - 0.6 * t), bark, 8)
    branch((-2, 0, 46), (-18, -2, 60), 1.5, bark)
    branch((2, 0, 41), (19, -2, 56), 1.5, bark)
    if mark:
        ring = [(math.cos(TAU * i / 24) * 7.9, math.sin(TAU * i / 24) * 7.9) for i in range(24)]
        verts = [(x, y, z) for z in (24, 28) for x, y in ring]
        add(verts, [(i, (i + 1) % 24, 24 + (i + 1) % 24, 24 + i) for i in range(24)], linear("c2443f"))
        add([(-6, -5.6, 26), (-3.4, -7.2, 26), (-3.8, -7.8, 18), (-6.4, -6.2, 19)], [(0, 1, 2, 3)], linear("c2443f"))
    crown(CEDAR, foot, 45, ramp, 3.4, light=0.24 if ramp == "moonleaf" else 0.1)


def disc(z, r, x=0.0, pale="wood"):
    """The face of cut wood with its rings."""
    turn = np.linspace(0, TAU, 28, endpoint=False)
    for i, share in enumerate(np.linspace(1, 0.12, 9)):
        ring = np.stack([x + np.cos(turn) * r * share, np.sin(turn) * r * share, np.full(28, z + 0.05 * (i + 1))], 1)
        add(ring, [tuple(range(28))], tones(pale, 0.94 if i % 2 else 0.72) if i else tones(pale, 0.5))


def timber(frame, ramp="cedar", bark="bark", pale="wood", mark=True):
    if frame == 1:
        tube([(0, 0, -1), (0, 0, 6), (0, 0, 12), (0, 0, 17)], lambda t: 9.4 * (1 + 0.6 * max(0, 1 - t * 2.4) ** 2), bark, 22, 0.2)
        disc(17, 9.2, pale=pale)
        for i in range(7):
            a = TAU * (i + 0.3) / 7
            c, s = math.cos(a), math.sin(a)
            tube([(c * 7, s * 7, 6), (c * 13, s * 10, 2), (c * 18, s * 13, -1)], lambda t: 3.2 * (1 - 0.6 * t), bark, 8)
        tube([(19, -4, 0), (19, -4, 6), (19, -4, 12)], lambda t: 0.7, bark, 6)
        for x, z, r in ((19, 16, 4), (16, 12, 3.4), (22, 12, 3.4)):
            lump(x, -4, z, r, ramp, 2.4)
    else:
        cedar(ramp, bark, mark, 17 if frame == 2 else 0)


def bush():
    crown([(12, 17, 8), (28, 17, 8), (20, 13, 9), (20, 21, 9)], 30, 20, "leaf", 2.6)
    dots([(-9, -8, 16), (0, -7, 22), (7, -9, 15), (-2, -11, 11), (11, -8, 10), (-12, -8, 9), (3, -10, 18), (-5, -9, 20)], 1.0, "bloom", 0.7)


def blades(count, spread, tall, ramp, light=0.5, lean=0.5, wide=0.55, sway=2.0, deep=0.5):
    """Grass that bends outwards from the middle."""
    for i in range(count):
        a = i * 2.39996
        q = math.sqrt((i + 0.5) / count)
        x, y = q * spread * math.cos(a), q * spread * deep * math.sin(a)
        h = tall * rnd.uniform(0.65, 1.05) * (1 - 0.3 * q)
        side = lean * (x / max(spread, 0.1)) * h * 0.55 + rnd.uniform(-0.8, 0.8)
        steps, turn = 5, rnd.uniform(-0.5, 0.5)
        verts, shade = [], []
        for k in range(steps + 1):
            t = k / steps
            w = wide * (1 - t ** 1.6) + 0.05
            c = np.array([x + side * t * t, y - 0.12 * h * t * t, h * (t - 0.12 * t * t)])
            verts += [c - (w * math.cos(turn), w * math.sin(turn), 0), c + (w * math.cos(turn), w * math.sin(turn), 0)]
            shade += [0.2 + 0.6 * t] * 2
        faces = [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(steps)]
        out = np.tile([side / h * 0.5, -0.6, 0.65], (len(verts), 1))
        verts = np.array(verts)
        add(verts, faces, tones(ramp, np.array(shade) + light - 0.5 + rnd.uniform(-0.08, 0.08)), out / np.linalg.norm(out, axis=1)[:, None], sway * (verts[:, 2] / tall) ** 1.4, 0.0)


def fern(ramp="leaf"):
    """Fronds that rise from one point and bow outwards."""
    count = 9
    for i in range(count):
        k = i / (count - 1) * 2 - 1
        front = i % 2 == 0
        long = (15.5 - 2.5 * abs(k)) * rnd.uniform(0.9, 1.08)
        out = 13.5 * k + rnd.uniform(-1, 1)
        deep = -4.5 * (1 - abs(k)) if front else 3.5
        rise = long * (1.5 - 0.6 * abs(k)) * (0.7 if front else 1.0)
        n, wide = 14, 2.3
        bone = [np.array([out * t ** 1.15, deep * t, 1 + rise * (1.72 * t - 0.98 * t * t)]) for t in np.linspace(0, 1, n + 1)]
        tube(bone[::4] + [bone[-1]], lambda t: 0.42 - 0.2 * t, ramp, 5, base=0.5 if front else 0.3)
        for j in range(2, n + 1):
            t = j / n
            way = bone[j] - bone[j - 1]
            way /= np.linalg.norm(way)
            side = np.cross(way, (0.0, -1.0, 0.25))
            side /= np.linalg.norm(side)
            size = wide * math.sin(math.pi * min(1, 0.2 + t * 0.78)) + 0.5
            for sign in (-1, 1):
                along = side * sign + way * 0.55
                tone = (0.62 if front else 0.36) + 0.22 * t + rnd.uniform(-0.05, 0.05) - (0.12 if sign * side[2] < 0 else 0)
                leaves((bone[j] + along * size * 0.5)[None], np.array([[0.35 * k + 0.25 * sign * side[0], -0.45, 0.75]]), size * 1.15, tones(ramp, [tone]), 1.3 * t, 0.0, 0.42, 0.06, along[None])


def heather(ramp="heath"):
    """Stalks in flower, high in the middle, over a low green cushion."""
    blades(34, 13.5, 8, "leaf", 0.32, 0.4, 0.6, 0.6)
    for i in range(17):
        k = (i / 16 * 2 - 1) + rnd.uniform(-0.05, 0.05)
        y = (-3.5, 1.5, 4.5)[i % 3]
        h = (18.5 - 6.5 * k * k) * rnd.uniform(0.86, 1.08) - (2.5 if y < 0 else 0)
        lean, n = 3.2 * k, 44
        tube([(12 * k, y, 0), (12 * k + lean * 0.4, y, h * 0.5), (12 * k + lean, y, h * 0.96)], lambda t: 0.34, "leaf", 5)
        t = rng.uniform(0, 1, n)
        turn = rng.uniform(0, TAU, n)
        fat = 1.25 * (1 - t) ** 0.6 + 0.15
        out = np.stack([np.cos(turn), np.sin(turn), np.full(n, 0.35)], 1)
        up = h * (0.36 + 0.64 * t)
        at = np.stack([12 * k + lean * (up / h) ** 1.4 + fat * np.cos(turn), y + fat * np.sin(turn), up], 1)
        leaves(at, out, 1.35, tones(ramp, np.clip(0.3 + 0.55 * t + rng.normal(0, 0.07, n) - (0.16 if y > 2 else 0), 0.05, 1)), 1.4 * up / h, 0.0, 0.8, 0.3)


def tuft(flower=None):
    blades(17, 5.0, 12, "leaf", 0.56, 0.7, 0.42, 1.8)
    if flower == "wheat":
        for x, h in ((-4, 11), (0, 14), (4, 12)):
            tube([(x * 0.6, -1, 0), (x * 0.8, -1.2, h / 2), (x, -1.4, h)], lambda t: 0.34, "sand", 6, sway=12)
            n = 16
            t = rng.uniform(0, 1, n)
            at = np.stack([x + rng.normal(0, 0.45, n), np.full(n, -1.5), h - 3.4 + 4.6 * t], 1)
            leaves(at, np.tile([0, -0.8, 0.5], (n, 1)), 1.7, tones("sand", 0.5 + 0.4 * t), 1.7, 0.0, 0.5, 0.3, np.tile([0, 0, 1.0], (n, 1)))
    elif flower:
        ramp, heart = flower
        for x, h in ((-4.2, 10), (0.4, 14), (4.4, 11)):
            tube([(x * 0.6, -1, 0), (x * 0.8, -1.2, h / 2), (x, -1.4, h)], lambda t: 0.36, "leaf", 6, sway=12)
            for k in range(6):
                a = TAU * k / 6
                way = np.array([[math.cos(a), -0.45 * math.sin(a), 0.9 * math.sin(a)]])
                leaves(np.array([[x, -1.5, h]]) + way * 1.15, np.array([[0, -0.9, 0.45]]), 2.2, tones(ramp, [0.72 + 0.1 * math.sin(a)]), 1.7, 0.0, 0.75, 0.08, way)
            dots([(x, -2.3, h)], 0.72, heart, 0.75, 14)


def reeds():
    blades(18, 8, 23, "leaf", 0.45, 0.3, 0.5, 2.2)
    for x, h in ((-6, 22), (0, 27), (6, 20)):
        tube([(x, -1, 0), (x + 0.2, -1, h / 2), (x + 0.4, -1, h)], lambda t: 0.36, "leaf", 6, sway=8)
        tube([(x + 0.4, -1, h - 6), (x + 0.4, -1, h - 3), (x + 0.5, -1, h)], lambda t: 1.15 * math.sin(math.pi * (0.2 + 0.62 * t)), "wood", 8, sway=8, base=0.3)


def stone(x, y, r, shape, seed, ramp="stone", moss=0.0, light=0.0, layers=0, paint=None, cracks=0, fine=1):
    unit, faces = ball(64 * fine, 96 * fine)
    chance = np.random.default_rng(seed)
    p = unit.copy()
    for _ in range(18):
        n = chance.normal(0, 1, 3) * (1, 1, 0.8)
        n /= np.linalg.norm(n)
        p -= np.maximum(p @ n - chance.uniform(0.74, 0.96), 0)[:, None] * n * 0.94
    rough = np.array([noise.fractal(Vector(v * 2.6 + seed), 0.8, 2.1, 5) for v in unit])
    p *= (1 + 0.05 * rough)[:, None]
    if layers:
        step = p[:, 2] * layers
        p[:, :2] *= (1 + 0.09 * np.sin(np.floor(step + 0.3 * rough) * 2.4) - 0.07 * (np.abs(step - np.round(step)) < 0.1))[:, None]
    split = np.zeros(len(unit))
    for i in range(cracks):
        way = np.array([noise.noise(Vector(v * 1.5 + 7.3 * i + 0.25 * seed)) + 0.12 * noise.noise(Vector(v * 7)) for v in unit])
        split = np.maximum(split, np.clip(1 - np.abs(way) / 0.035, 0, 1))
    p *= (1 - 0.07 * split)[:, None]
    at = p * np.array(shape) * r + (x, y + shape[1] * r * 0.55, shape[2] * r * 0.6)
    at[:, 2] = np.maximum(at[:, 2], -0.5)
    grain = np.array([noise.noise(Vector(v * r * 0.9 + seed)) for v in unit])
    crack = np.abs(np.array([noise.noise(Vector(v * 1.7 - seed)) for v in unit])) < 0.022
    colour = tones(ramp, np.clip(0.52 + 0.1 * rough + 0.13 * grain + 0.16 * p[:, 2] - 0.3 * crack + light, 0.1, 0.95))
    if paint:
        colour = paint(unit, np.clip(0.55 + 0.12 * rough + 0.2 * grain + 0.14 * p[:, 2] - 0.3 * crack, 0.1, 0.95))
    add(at, faces, colour * (1 - 0.85 * split[:, None]))
    if moss:
        n = int(60 * r * moss)
        pick = chance.integers(0, len(at), n * 6)
        pick = pick[(p[pick, 2] + 0.25 * rough[pick] > 0.62 - 0.4 * moss)][:n * 3]
        out = p[pick] * (0.6, 0.6, 1) + (0, 0, 0.5)
        leaves(at[pick] + out * 0.3, out / np.linalg.norm(out, axis=1)[:, None], 1.7, tones("leaf", np.clip(0.52 + 0.3 * rough[pick] + chance.normal(0, 0.08, len(pick)), 0.15, 0.95)), 0.0, 0.0, 0.7)


def rock(frame):
    for i, (x, y, r) in enumerate((((1, 0, 12),), ((0, 0, 15.5),), ((0, 0, 8.5),))[frame]):
        stone(x, y, r, (1, 0.8, 0.62), 3 + frame * 5 + i, light=0.12)


def boulder(frame):
    for i, (x, y, r) in enumerate((((1, 0, 18),), ((-4, 0, 25), (21, -8, 6)), ((-1, 0, 13), (14, -5, 5)))[frame]):
        stone(x, y, r, (1.05, 0.75, 0.74), 21 + frame * 5 + i, moss=0.75 if r > 7 else 0.3)


def slab(frame):
    piles = (((0, 22, 6), (-1, 19, 13), (2, 15, 20)), ((0, 17, 6), (-2, 13, 12)), ((3, 25, 6), (-2, 15, 12)))[frame]
    for i, (x, r, z) in enumerate(piles):
        before = len(parts)
        stone(x, 0, r, (1, 0.62, 5.6 / r), 41 + frame * 5 + i, "sand", light=0.02 - 0.05 * i, layers=2)
        for k in range(before, len(parts)):
            parts[k][0][:, 2] += z - 6


def stump():
    tube([(0, 0, -1), (0, 0, 4), (0, 0, 8), (0, 0, 12)], lambda t: 7.4 * (1 + 0.45 * max(0, 1 - t * 2.4) ** 2), "bark", 20, 0.2)
    disc(12, 7.2)
    for i in range(6):
        a = TAU * (i + 0.2) / 6
        tube([(math.cos(a) * 6, math.sin(a) * 6, 4), (math.cos(a) * 9, math.sin(a) * 8, 1.4), (math.cos(a) * 12, math.sin(a) * 10, -1)], lambda t: 2.2 * (1 - 0.6 * t), "bark", 8)


def log():
    tube([(-23, 9, 7), (-8, 4, 7.4), (6, -1, 7), (20, -6, 7)], lambda t: 7.0, "bark", 22, 0.18)
    turn = np.linspace(0, TAU, 28, endpoint=False)
    for i, share in enumerate(np.linspace(1.02, 0.12, 9)):
        out = 0.05 * (i + 1)
        ring = np.stack([20 + out + np.cos(turn) * 7 * share * 0.34, -6 - out * 0.34 + np.cos(turn) * 7 * share * 0.94, 7 + np.sin(turn) * 7 * share], 1)
        add(ring, [tuple(range(28))], tones("wood", 0.94 if i % 2 else 0.72) if i else tones("wood", 0.45))
    tube([(-6, 3, 12), (-6, 3, 16), (-5, 3, 18)], lambda t: 1.9 - 0.4 * t, "bark", 8)
    spots = rng.uniform((-22, -3, 12.4), (14, 3, 14.2), (260, 3))
    spots[:, 1] += 1.2 - spots[:, 0] * 0.35
    spots = spots[[noise.noise(Vector((p[0] * 0.16, 0, 3))) > 0.02 for p in spots]]
    leaves(spots, np.tile([0, -0.3, 0.9], (len(spots), 1)), 1.8, tones("leaf", np.clip(rng.normal(0.56, 0.12, len(spots)), 0.1, 0.95)), 0, 0, 0.7)


def snag():
    tube([(-1, 0, -1), (0, 0, 14), (-1, 0, 28), (2, 0, 44)], lambda t: 4.2 * (1 - 0.5 * t) * (1 + 0.8 * max(0, 1 - t * 5) ** 2), "ash", 14, 0.22)
    for a, b, r in (((1, 0, 40), (12, 0, 62), 1.9), ((0, 0, 38), (-10, 0, 63), 1.9), ((9, 0, 54), (17, 0, 60), 1.0), ((-7, 0, 54), (-17, 0, 56), 1.0), ((0, 0, 26), (13, 0, 33), 1.3), ((0, 0, 30), (-14, 0, 38), 1.2), ((7, 0, 50), (6, 0, 64), 0.8), ((-10, 0, 35), (-13, 0, 46), 0.8)):
        branch(a, b, r, "ash")


def veins(unit, shade, ramp, width, seed, light=0.12, base="stone"):
    """Another colour that runs through a stone."""
    way = np.array([noise.noise(Vector((v[0] * 1.5 + seed, v[1] * 1.5, v[2] * 0.7))) + 0.25 * noise.noise(Vector(v * 5 + seed)) for v in unit])
    inside = np.clip((width - np.abs(way)) / 0.03, 0, 1)[:, None]
    return tones(base, shade) * (1 - inside) + tones(ramp, np.clip(shade + light, 0, 0.95)) * inside


def copper_rock(frame):
    r, seed = ((17, 4), (12.5, 8))[frame]
    stone(0, 0, r, (1.02, 0.78, 0.7), 60 + seed, paint=lambda unit, shade: veins(unit, shade, "amber", 0.075, seed), fine=2)


def prism(foot, tip, r, ramp, turn=0.3, light=0.0):
    """A six-sided crystal with a point."""
    foot, tip = np.array(foot, float), np.array(tip, float)
    way = (tip - foot) / np.linalg.norm(tip - foot)
    side = np.cross(way, (0.0, 1.0, 0.0))
    side /= np.linalg.norm(side)
    other = np.cross(way, side)
    shoulder = foot + (tip - foot) * 0.74
    ring = [side * math.cos(TAU * i / 6 + turn) + other * math.sin(TAU * i / 6 + turn) for i in range(6)]
    for i in range(6):
        a, b = ring[i] * r, ring[(i + 1) % 6] * r
        face = ring[i] + ring[(i + 1) % 6]
        face /= np.linalg.norm(face)
        tone = 0.5 - 0.3 * face[0] + 0.12 * face[2] + light
        add([foot + a, foot + b, shoulder + b, shoulder + a], [(0, 1, 2, 3)], tones(ramp, np.clip([tone - 0.24, tone - 0.24, tone + 0.12, tone + 0.12], 0, 1)), np.tile(face, (4, 1)))
        slope = face + way * 0.7
        slope /= np.linalg.norm(slope)
        add([shoulder + a, shoulder + b, tip], [(0, 1, 2)], tones(ramp, np.clip([tone + 0.18, tone + 0.18, tone + 0.42], 0, 1)), np.tile(slope, (3, 1)))


def ore_rock(frame, ramp="stone", ore="amber", spots="amber", width=0.085):
    """Whole, broken, and the two steps in between."""
    if frame == 1:
        for x, y, r, seed in ((-13, 0, 9.5, 71), (12, 0, 10.5, 72), (-1, -3, 7.5, 73), (4, -7, 2.4, 74), (-7, -6, 2.0, 75), (22, -5, 2.0, 76)):
            stone(x, y, r, (1, 0.8, 0.68), seed, ramp, light=-0.04)
        return

    def paint(unit, shade):
        if ramp != "sky":
            return veins(unit, shade - (0.1 if ramp == "iron" else 0), ore, width, 17, base=ramp)
        sparks = np.array([noise.noise(Vector(v * 14)) for v in unit]) > 0.52
        return tones("sky", np.where(sparks, 1.0, shade * 0.82))
    stone(0, 0, 22, (1.02, 0.78, 0.82), 90, paint=paint, cracks=(0, 0, 2, 4)[frame], fine=3)
    dots([(-11, -12, 17), (7, -10, 26), (-3, -17, 13), (12, -14, 12)], 1.25, spots, 0.8)
    for foot, tip, r in (((13, -9, 1), (12.5, -12, 13), 2.4), ((17, -7, 1), (21, -9, 10), 1.9), ((9, -9, 1), (6.5, -11, 8), 1.6)):
        prism(foot, tip, r, "gem")


def crystal(frame):
    stone(0, 1, 15, (1, 0.62, 0.36), 5, light=-0.06)
    for x, h, lean, r in ((-10, 18, -5, 3), (10, 20, 6, 3), (-5, 27, -2, 4), (5, 24, 3, 4), (0, 34, 0, 5)):
        y = -2 - 3 * (h < 22) + 2 * (h > 30)
        prism((x, y, 1), (x + lean, y, h + 1), r, "gem", 0.25 + 0.05 * x)
    for i, (x, z) in enumerate(((-7, 24), (5, 22), (0, 33), (12, 18))):
        size = (frame + i * 2) % 8
        if size < 2:
            for w, h in ((0.3, 1.2 + size), (1.2 + size, 0.3)):
                add([(x - w, -14, z - h - 6), (x + w, -14, z - h - 6), (x + w, -14, z + h - 6), (x - w, -14, z + h - 6)], [(0, 1, 2, 3)], (1.6, 1.6, 1.6), np.tile([0.0, 0.0, 1.0], (4, 1)))


def cairn(frame):
    z, seed = 0, 31 + frame * 9
    for i, (w, h) in enumerate((((22, 9), (18, 8), (13, 7), (10, 6), (6, 5)), ((17, 8), (13, 7), (8, 6)))[frame]):
        before = len(parts)
        stone(rnd.uniform(-1.5, 1.5), 0, w / 2, (1, 0.8, h / w * 0.95), seed + i, light=0.05 * (i % 2), moss=0.35 if i == 0 else 0)
        for part in parts[before:]:
            part[0][:, 2] += z - 1
        z += h - 2.2


def strand(x, y, top, long, ramp, light=0.55):
    """Something thin that hangs down."""
    n = int(long * 2.4)
    t = np.linspace(0, 1, n)
    at = np.stack([x + rng.normal(0, 0.4, n), y + rng.normal(0, 0.4, n), top - long * t], 1)
    leaves(at, np.tile([0.0, -0.7, 0.6], (n, 1)), 1.8, tones(ramp, np.clip(light - 0.2 * t + rng.normal(0, 0.08, n), 0.1, 0.95)), 1.0 + 1.6 * t, x, 0.5, 0.4)


def hollow_oak(awake):
    tube([(0, 0, -1), (0, 0, 18), (0, 0, 38), (0, 0, 60)], lambda t: 13.5 * (1 - 0.1 * t) * (1 + 0.55 * max(0, 1 - t * 3.4) ** 2), "bark", 40, 0.2)
    for i in range(9):
        a = TAU * (i + 0.3) / 9
        c, s_ = math.cos(a), math.sin(a)
        tube([(c * 8, s_ * 6, 12), (c * 17, s_ * 9, 4), (c * 27, s_ * 11, -2)], lambda t: 5.0 * (1 - 0.7 * t), "bark", 10)
    branch((-6, 0, 46), (-30, -2, 66), 4)
    branch((6, 0, 46), (32, -2, 66), 4)
    unit, faces = ball(12, 26)
    for size, y, tone in (((8.4, 2.2, 11.6), -11.6, tones("bark", 0.72)), ((6.2, 2.4, 9.2), -12.4, linear("140d14"))):
        add(unit * size + (0, y, 26), faces, tone)
    if awake:
        dots([(-2.6, -15, 28.5), (2.6, -15, 28.5)], 1.35, "gold", 0.8, 0)
        dots([(-2.4, -16.4, 28.3), (2.8, -16.4, 28.3)], 0.6, "coal", 0.0, 0)
        dots([(0, -15.2, 25.6)], 0.7, "gold", 0.3, 0)
    crown([(58, 20, 17), (36, 26, 16), (80, 26, 16), (20, 39, 14), (96, 39, 14), (46, 38, 17), (72, 38, 17), (30, 50, 12), (86, 50, 12), (58, 48, 11)], 104, 58, "leaf", 3.2, 1.4)
    for x, long in ((-35, 10), (-26, 15), (25, 14), (34, 9)):
        strand(x, -9, 54, long, "leaf", 0.7)


def arch():
    for side in (-1, 1):
        line = [(side * (54 - 34 * k ** 2.1), 0, 76 * k - 1) for k in (0, 0.2, 0.4, 0.6, 0.8, 1)]
        tube(line, lambda t: (4.8 - 2.2 * t) * (1 + 0.6 * max(0, 1 - t * 7) ** 2), "bark", 16)
    blobs = [(74, 20, 15), (52, 22, 14), (96, 22, 14), (34, 32, 14), (114, 32, 14), (66, 34, 12), (84, 34, 12), (20, 46, 12), (128, 46, 12), (46, 40, 11), (102, 40, 11)]
    for i, (x, y, r) in enumerate(blobs):
        lump(x - 74, (-5, 4)[i % 2], 104 - y, r, "leaf", 2.9, tall=92, most=1.3)
        for _ in range(5):
            a, b = rnd.uniform(0, TAU), rnd.uniform(0.1, 0.9)
            c = math.sqrt(1 - b * b)
            dots([(x - 74 + r * c * math.cos(a), (-5, 4)[i % 2] - r * b * 1.04, 104 - y + r * c * math.sin(a))], 1.15, "bloom", 0.72, 1.3)
    for x, long in ((-14, 13), (-3, 9), (16, 15), (27, 8)):
        strand(x, -8, 68, long + 7, "leaf", 0.7)


def swing(shift):
    broadleaf("leaf", 1)
    for part in parts:
        part[0][:, 0] -= 12
    y, up = -30, 13.3  # in front of the crown
    tube([(-12, y, 34 + up), (10, y, 38 + up), (34, y, 42 + up)], lambda t: 1.8 - 0.7 * t, "bark", 10)
    z = 11 + up + shift * shift * 0.04
    for x in (18, 29):
        tube([(x, y, 40 + up), (x + shift / 2, y, (40 + up + z) / 2), (x + shift, y, z)], lambda t: 0.5, "cream", 6, 0, base=0.7)
    seat = np.array([(a, b, c) for c in (0, 1.5) for a, b in ((-8.5, -2), (8.5, -2), (8.5, 2), (-8.5, 2))]) + (23.5 + shift, y, z)
    add(seat, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)], tones("wood", [0.5] * 4 + [0.84] * 4))


def giant_log():
    points = [(-54, 9, 12), (-30, 6, 13), (0, 2, 12.5), (26, -2, 12), (46, -5, 13)]
    tube(points, lambda t: 11.5 + 1.8 * t, "bark", 40, 0.2)
    turn = np.linspace(0, TAU, 40, endpoint=False)
    for i, share in enumerate(np.linspace(1.02, 0.08, 13)):
        out = 0.05 * (i + 1)
        ring = np.stack([46 + out + np.cos(turn) * 13.3 * share * 0.3, -5 - out * 0.3 + np.cos(turn) * 13.3 * share * 0.95, 13 + np.sin(turn) * 13.3 * share], 1)
        add(ring, [tuple(range(40))], tones("wood", 0.94 if i % 2 else 0.74) if i else tones("wood", 0.45))
    branch((-34, 6, 22), (-41, 4, 38), 1.8)
    branch((8, 1, 22), (15, 0, 36), 1.8)
    n = 1500
    x, a = rng.uniform(-52, 42, n), rng.normal(0, 0.62, n)
    middle = 6.0 - (x + 30) * 0.142
    at = np.stack([x, middle + 12.6 * np.sin(a), 12.6 + 12.8 * np.cos(a)], 1)
    at = at[[noise.noise(Vector((p[0] * 0.11, p[1] * 0.2, 4))) > -0.08 for p in at]]
    leaves(at, np.stack([np.zeros(len(at)), (at[:, 1] - 2) * 0.05, np.ones(len(at))], 1), 2.1, tones("leaf", np.clip(rng.normal(0.58, 0.13, len(at)), 0.1, 0.95)), 0, 0, 0.7)
    unit, faces = ball(8, 16)
    for x, z in ((-20, 13), (-13, 9), (-7, 14), (20, 11), (27, 7)):
        shelf = unit * (4.2, 3.4, 1.3)
        shelf[:, 2] = np.where(shelf[:, 2] < 0, shelf[:, 2] * 0.4, shelf[:, 2])
        add(shelf + (x, 5 - (x + 30) * 0.142 - 12.6, z), faces, tones("amber", 0.62 + 0.3 * unit[:, 2]))
    for x, h in ((-5, 7), (1, 6)):
        tube([(x, 0, 24), (x, 0, 24 + h / 2), (x, 0, 24 + h)], lambda t: 0.7, "cream", 8, 0)
        add(unit * (2.3, 2.3, 1.7) + (x, 0, 24 + h), faces, tones("red", 0.5 + 0.2 * unit[:, 2]))
        dots([(x - 0.8, -2, 25.2 + h), (x + 1, -1.6, 24.8 + h)], 0.45, "cream", 0.9, 0)


def axe_stump():
    stump()
    unit, faces = ball(8, 12)
    tube([(1, -2, 15), (6, -2, 24), (12, -2, 33)], lambda t: 0.95, "wood", 8, 0.05, base=0.72)
    blade = [(-8, -2, 11), (-7, -2, 18), (2, -2, 18.5), (3, -2, 14)]
    face = np.array([(x, y + d, z) for d in (-1.1, 1.1) for x, y, z in blade])
    add(face, [(0, 1, 2, 3), (4, 7, 6, 5), (1, 5, 6, 2)], tones("metal", [0.75, 0.95, 0.5, 0.5] * 2))


def big_leaf(foot, tip, width, ramp, light=0.5, droop=0.2, sway=1.2):
    """One broad leaf with a rib, bowed over."""
    foot, tip = np.array(foot, float), np.array(tip, float)
    along = tip - foot
    long = np.linalg.norm(along)
    across = np.cross(along / long, (0.0, -0.75, 0.66))
    across /= np.linalg.norm(across)
    up = np.cross(across, along / long)
    up *= 1 if up[2] > 0 else -1
    steps, verts, shade, normals = 9, [], [], []
    for i in range(steps + 1):
        t = i / steps
        w = width * math.sin(math.pi * t ** 0.8) ** 0.75 / 2
        middle = foot + along * t + up * long * droop * math.sin(math.pi * t)
        for k in (-1, -0.5, 0, 0.5, 1):
            verts.append(middle + across * w * k + up * w * 0.45 * abs(k))
            shade.append(light + 0.12 * (across[2] * k > 0) + (0.22 if k == 0 else 0) - 0.06 * (i % 2) * abs(k) - 0.12 * (1 - t))
            normals.append(up * 0.9 - across * 0.45 * k + (0, -0.25, 0))
    faces = [(5 * i + j, 5 * i + j + 1, 5 * i + j + 6, 5 * i + j + 5) for i in range(steps) for j in range(4)]
    verts, normals = np.array(verts), np.array(normals)
    add(verts, faces, tones(ramp, np.clip(shade, 0.05, 0.95)), normals / np.linalg.norm(normals, axis=1)[:, None], sway * np.clip(verts[:, 2] / 40, 0, 1), 0.0)


def coffee_plant(age):
    """From a seed to a bush full of cherries."""
    unit, faces = ball(12, 26)
    soil = unit * (10, 6, 2.6)
    soil[:, 2] = np.maximum(soil[:, 2], 0) + 0.5 * np.array([noise.noise(Vector(v * 4)) for v in unit])
    add(soil, faces, tones("coffee", np.array([0.42 + 0.3 * noise.noise(Vector(v * 6)) for v in unit])))
    if age == 0:
        dots([(0, -2, 3.2)], 1.3, "coffee", 0.8, 0)
        big_leaf((0, -2, 3.6), (1.4, -2.6, 6.5), 2, "leaf", 0.75)
        return
    if age == 1:
        tube([(0, -1, 1), (0, -1, 5), (0, -1, 9)], lambda t: 0.6, "leaf", 7)
        for side in (-1, 1):
            big_leaf((0, -1, 8.5), (side * 6.5, -3, 11.5), 4.4, "leaf", 0.7)
        return
    top, tiers, reach = ((16, 3, 9), (25, 4, 14), (30, 5, 18))[age - 2]
    tube([(0, 0, 0), (0.6, 0, top * 0.5), (0, 0, top)], lambda t: 1.3 * (1 - 0.5 * t), "bark", 9, sway=1.0)
    for i in range(tiers):
        t = (i + 0.6) / tiers
        z = 5 + (top - 6) * i / max(1, tiers - 1)
        far = reach * (1 - 0.5 * (i / tiers) ** 1.6)
        for j in range(6):
            a = TAU * j / 6 + i * 0.5 + 0.26
            x, y = math.cos(a) * far, math.sin(a) * far * 0.8
            big_leaf((x * 0.06, y * 0.06, z), (x, y, z + (1.5 if y > 0 else -2.5) + 4 * t), far * 0.42, "leaf", 0.52 + 0.14 * t - (0.16 if y > 2 else 0), 0.22)
        if age >= 3:
            spots = [(math.cos(TAU * (k + 0.5 * (i % 2)) / 8) * 2.9, -abs(math.sin(TAU * (k + 0.5 * (i % 2)) / 8)) * 4.5 - 3, z + 1.4 + rnd.uniform(-1.2, 0.8)) for k in range(5)]
            if i < tiers - 1:
                dots(spots, 1.0 if age == 3 else 1.75, "cream" if age == 3 else "red", 0.85 if age == 3 else 0.52)
    for side in (-1, 1):
        big_leaf((0, 0, top), (side * 5, -2, top + 5), 3.4, "leaf", 0.82)


def wild_coffee(ripe):
    count = 13 if ripe else 5
    for i in range(count):
        a = TAU * i / count + 0.2
        z = (2, 8, 13)[i % 3] if ripe else 1
        far = (15, 12, 8)[i % 3] if ripe else 8
        x, y = math.cos(a) * far, math.sin(a) * far * 0.7
        big_leaf((x * 0.1, y * 0.1, z), (x, y, z + 3 + (i % 3) * 2.5), far * 0.5, "leaf", 0.4 + 0.12 * (i % 3) - (0.12 if y > 2 else 0), 0.25)
    if ripe:
        dots([(-9, -9, 11), (-2, -10, 14), (6, -10, 10), (10, -7, 15), (-6, -6, 20), (3, -6, 21), (0, -11, 7)], 1.9, "gold", 0.62)


def hedge(blossoms):
    for i in range(11):
        k = i / 10 * 2 - 1
        lump(13 * k, (-3, 3)[i % 2], (8, 15, 11)[i % 3], 6.6, "leaf", 2.5, tall=26, most=0.7)
    if blossoms:
        chance = random.Random(4)
        dots([(chance.uniform(-15, 15), -9.6 + 0.12 * z, z) for z in (chance.uniform(6, 19) for _ in range(15))], 1.15, blossoms, 0.66)


def bending(count, make, *how):
    """Pictures from bent all the way to the left to all the way to the right."""
    return [(make, how, math.pi * (i / (count - 1) - 0.5)) for i in range(count)]


def still(count, make, *how):
    return [(make, (i, *how), None) for i in range(count)]


SWING = 9  # how far the seat goes, see SWING in touch.rs
FLOWERS = (None, ("cream", "gold"), ("red", "coffee"), ("lav", "bloom"), "wheat")
MODELS = {  # what makes every picture, and how the wind stands in it
    "oak": bending(7, broadleaf, "leaf", 1), "birch": bending(7, broadleaf, "leaf", 2), "maple": bending(7, broadleaf, "amber", 3), "blossom": bending(7, broadleaf, "bloom", 4, 2.7),
    "fruit_tree": bending(7, fruit_tree), "birch_tree": bending(7, birch_tree), "poplar": bending(7, column, "birch", 103, 2.8, True), "cypress": bending(7, column, "pine", 107, 2.6, False),
    "willow": bending(7, willow), "pine": bending(7, pine), "moor_pine": bending(7, moor_pine), "cedar": bending(7, cedar),
    "timber": still(3, timber), "ironbark": still(3, timber, "ironleaf", "ironbark", "wood", False), "moonwood": still(3, timber, "moonleaf", "moonbark", "cream", False),
    "bush": bending(5, bush), "fern": [f for ramp in ("leaf", "amber", "cedar") for f in bending(5, fern, ramp)], "heather": [f for ramp in ("heath", "lav", "bloom") for f in bending(5, heather, ramp)],
    "tuft": [f for flower in FLOWERS for f in bending(5, tuft, flower)], "reeds": bending(5, reeds),
    "rock": still(3, rock), "boulder": still(3, boulder), "slab": still(3, slab), "stump": [(stump, (), None)], "log": [(log, (), None)], "snag": [(snag, (), None)],
    "hollow_oak": [(hollow_oak, (i > 0,), math.pi * (i / 6 - 0.5)) for i in range(7)], "arch": bending(7, arch),
    "swing": [(swing, (2 * (i / 3 - 1),), math.pi * (i / 6 - 0.5)) for i in range(7)] + [(swing, (SWING * math.sin(TAU * i / 20),), 0.0) for i in range(20)],
    "copper_rock": still(2, copper_rock), "ore_rock": still(4, ore_rock), "iron_rock": still(4, ore_rock, "iron", "ore", "metal", 0.15), "sky_rock": still(4, ore_rock, "sky", "sky", "sky"),
    "crystal": still(8, crystal), "cairn": still(2, cairn), "giant_log": [(giant_log, (), None)], "axe_stump": [(axe_stump, (), None)],
    "coffee_plant": still(5, coffee_plant) + bending(7, coffee_plant, 4), "wild_coffee": [(wild_coffee, (True,), 0.4 * math.sin(TAU * i / 8)) for i in range(8)] + [(wild_coffee, (False,), None)],
    "hedge": [(hedge, (blossoms,), 0.6 * math.sin(TAU * i / 4)) for blossoms in ("red", None, "lav", "gold") for i in range(4)],
}


# --- the studio -------------------------------------------------------------
def material(kind):
    m = bpy.data.materials.new(kind)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    if kind == "colour":
        shader, source = nodes.new("ShaderNodeBsdfDiffuse"), nodes.new("ShaderNodeVertexColor")
        source.layer_name = "colour"
        links.new(source.outputs[0], shader.inputs[0])
    else:
        shader, source = nodes.new("ShaderNodeEmission"), nodes.new("ShaderNodeVertexColor")
        source.layer_name = "facing"
        links.new(source.outputs[0], shader.inputs[0])
    links.new(shader.outputs[0], out.inputs[0])
    return m


def studio(w, h, foot, fine):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.type, camera.data.sensor_fit, camera.data.ortho_scale, camera.data.clip_end = "ORTHO", "HORIZONTAL", w, 2000
    camera.rotation_euler = (math.pi / 2 - PITCH, 0, 0)
    # a unit upwards is as long as one sideways
    stretch = 1 / math.cos(PITCH)
    middle = h / 2 - foot
    camera.location = Vector((0, -math.cos(PITCH), math.sin(PITCH))) * 600 + Vector((0, 0, middle))
    render = scene.render
    render.resolution_x, render.resolution_y, render.resolution_percentage = round(w * fine), round(h * fine), 100
    render.pixel_aspect_x, render.pixel_aspect_y = stretch, 1
    camera.data.ortho_scale = w
    render.film_transparent = True
    render.image_settings.file_format, render.image_settings.color_mode, render.image_settings.color_depth = "PNG", "RGBA", "8"
    render.engine = "CYCLES"
    cards = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "METAL", "ONEAPI"):
        try:
            cards.compute_device_type = kind
        except TypeError:
            continue
        cards.get_devices()
        if any(d.type == kind for d in cards.devices):
            for d in cards.devices:
                d.use = d.type == kind
            scene.cycles.device = "GPU"
            break
    scene.cycles.max_bounces = 3
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    nodes, links = world.node_tree.nodes, world.node_tree.links
    background = nodes.get("Background") or nodes.new("ShaderNodeBackground")
    if not world.node_tree.nodes.get("World Output"):
        links.new(background.outputs[0], nodes.new("ShaderNodeOutputWorld").inputs[0])
    place, split, ramp = nodes.new("ShaderNodeTexCoord"), nodes.new("ShaderNodeSeparateXYZ"), nodes.new("ShaderNodeValToRGB")
    links.new(place.outputs["Generated"], split.inputs[0])
    links.new(split.outputs[2], ramp.inputs[0])
    links.new(ramp.outputs[0], background.inputs[0])
    ramp.color_ramp.elements[0].color, ramp.color_ramp.elements[1].color = (0.62, 0.62, 0.7, 1), (1, 1, 0.97, 1)
    background.inputs[1].default_value = 1.45
    return scene


def photograph(scene, path, wind):
    verts, faces, colours, normals, sway, phase = [], [], [], [], [], []
    start = 0
    for v, f, c, n, s, p in parts:
        verts.append(v), colours.append(c), sway.append(s), phase.append(p)
        normals.append(n if n is not None else np.zeros_like(v))
        faces += [[start + i for i in face] for face in f]
        start += len(v)
    verts, colours, normals, sway, phase = (np.concatenate(a) for a in (verts, colours, normals, sway, phase))
    verts = verts.copy()
    if wind is not None:
        verts[:, 0] += np.sin(wind + 0.35 * np.sin(phase)) * sway
        verts[:, 2] += 0.4 * np.sin(wind + phase) * np.minimum(sway, 1)
    me = bpy.data.meshes.new("plant")
    me.from_pydata(verts.tolist(), [], faces)
    me.shade_smooth()
    me.update()
    own = np.zeros(len(verts) * 3)
    me.vertices.foreach_get("normal", own)
    normals = np.where((np.abs(normals).sum(1) > 0)[:, None], normals, own.reshape(-1, 3))
    facing = np.stack([normals[:, 0], (normals[:, 1] + normals[:, 2]) * HALF, np.zeros(len(verts)), np.ones(len(verts))], 1)
    facing[:, :2] = facing[:, :2] * 0.5 + 0.5
    for name, values in (("colour", np.c_[colours, np.ones(len(verts))]), ("facing", facing)):
        me.color_attributes.new(name, "FLOAT_COLOR", "POINT").data.foreach_set("color", values.astype(np.float32).ravel())
    thing = bpy.data.objects.new("plant", me)
    scene.collection.objects.link(thing)
    for kind in ("colour", "facing"):
        me.materials.clear()
        me.materials.append(bpy.data.materials.get(kind) or material(kind))
        scene.view_settings.view_transform = "Standard" if kind == "colour" else "Raw"
        scene.cycles.samples = 48 if kind == "colour" else 8
        scene.cycles.use_denoising = False
        scene.render.filepath = f"{path}_{kind}.png"
        bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(thing)
    bpy.data.meshes.remove(me)


if __name__ == "__main__":
    folder, fine, sheets, *names = sys.argv[sys.argv.index("--") + 1:]
    sheets = json.loads(Path(sheets).read_text())
    for name in names or MODELS:
        scene = studio(sheets[name]["width"], sheets[name]["height"], sheets[name]["foot"], float(fine))
        made = None
        for i, (make, how, wind) in enumerate(MODELS[name]):
            if made != (make, how):
                parts.clear()
                rnd.seed(name)
                rng = np.random.default_rng(sum(map(ord, name)))
                make(*how)
                made = make, how
            photograph(scene, f"{folder}/{name}_{i:02}", wind)
        print("made", name, flush=True)
