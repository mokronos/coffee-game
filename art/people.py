"""Everyone in the valley, drawn from one rig: parts are ASCII, looks are palettes plus extras."""
import math

import numpy as np

from px import Canvas
from sprites import HEAD_BLINK, HEAD_DOWN, HEAD_SIDE, HEAD_UP, K, TORSO_DOWN, TORSO_SIDE, TORSO_UP

TAU = 2 * math.pi
W, H = 32, 40
# the row under the soles, and the one where the water starts for a swimmer
FLOOR, SURFACE = 37, 34
HAIR = {
    "auburn": None, "black": ("1c1a2b", "2c2a40", "45425f", "6a6788"), "brown": ("32201f", "4f3129", "704738", "94654a"),
    "blond": ("8a5a2c", "c08a3a", "e6b95a", "f8e08c"), "grey": ("5b5a70", "85849a", "b2b1c0", "dddce4"), "white": ("8d8ba2", "bab9c8", "dedde6", "fafafa"),
    "red": ("6b2418", "a63c20", "d5622c", "f29550"), "blue": ("24386b", "35589a", "5686c4", "8cb8e4"), "pink": ("7c2f5e", "b34d84", "de7aa9", "f7b2cc"),
    "green": ("1f4a42", "2f7059", "4f9c70", "86c98f"), "silver": ("7884a0", "a9b6ca", "d3dce6", "ffffff"),
}
SKIN = {
    "fair": None, "tan": ("7a4334", "b97348", "dfa06c", "f2c191"), "brown": ("4d2a25", "7f4a34", "a86a48", "c98d64"), "deep": ("3b1e20", "68392f", "93593f", "b0785a"),
}


def _dark(hexcolor, k):
    return "".join(f"{max(0, min(255, int(int(hexcolor[i:i + 2], 16) * k))):02x}" for i in (0, 2, 4))


def _key(look):
    """Recolour the shared part key for one person. wardrobe.py brings a key of its own."""
    if "key" in look:
        return look["key"]
    key = dict(K) | {"l": "blue2"}
    if HAIR[look.get("hair", "auburn")]:
        h = HAIR[look["hair"]]
        key |= {"h": h[1], "H": h[2], "J": h[3], "L": h[3], "q": h[1], "r": h[2], "R": h[3]}
    if look.get("band"):
        b = look["band"]
        key |= {"R": b, "r": _dark(b, 0.85), "q": _dark(b, 0.6)}
    if SKIN[look.get("skin", "fair")]:
        s = SKIN[look["skin"]]
        key |= {"d": s[1], "s": s[1], "S": s[2], "p": s[1]}
    if "shirt" in look:
        t = look["shirt"]
        key |= {"T": _dark(t, 1.2), "t": t, "u": _dark(t, 0.72)}
        a = look.get("apron", t)
        key |= {"a": a, "A": _dark(a, 0.8), "b": _dark(a, 0.6), "B": look.get("badge", _dark(a, 0.88))}
    if "trousers" in look:
        key |= {"n": look["trousers"], "N": _dark(look["trousers"], 0.75), "l": _dark(look["trousers"], 1.25)}
    return key


def _extras(c, look, view, hx, hy, key):
    """Hats, buns, beards and glasses, on top of the 14x15 head at hx, hy."""
    if look.get("waves"):  # loose wavy hair, under the hat
        p = Canvas(W, H)
        rows = {"down": ((-1, 2), (-1, 2), (-2, 3), (-2, 3), (-1, 2), (-1, 3), (-2, 4), (-2, 3), (-1, 2)), "side": ((0, 6), (0, 6), (-1, 6), (-1, 6), (0, 6), (0, 5), (-1, 5), (-1, 5), (0, 4), (1, 2)),
                "up": ((0, 14), (0, 14), (0, 14), (1, 12), (1, 12), (0, 13), (1, 12), (2, 10), (3, 8), (5, 3))}[view]
        for j, (x, w) in enumerate(rows):
            for i in range(w):
                shade = "J" if i == (j // 2) % 2 or (view == "up" and i in (3 + (j // 3) % 2, 8 + (j // 3) % 2)) else "h" if i == w - 1 or (view == "up" and i in (6 + (j // 3) % 2, 10)) else "H"
                p.px(hx + x + i, hy + 7 + j, key[shade])
                if view == "down":
                    p.px(hx + 13 - x - i, hy + 7 + j, key["h" if i == 0 else "J" if i == w - 1 else "H"])
        c.blit(p.outline())
    p = Canvas(W, H)
    kind = look.get("top")
    if kind == "straw":
        p.rect(hx - 2, hy + 5, 18, 3, "e8c777"); p.rect(hx - 2, hy + 7, 18, 1, "c49a4e"); p.rect(hx + 1, hy, 12, 5, "f2d88f"); p.rect(hx + 1, hy, 12, 1, "fbeeb8")
        p.rect(hx + 1, hy + 4, 12, 2, look.get("trim", "c2443f"))
    elif kind == "beanie":
        col = look.get("trim", "3d5a94")
        p.rect(hx + 1, hy + 1, 12, 5, col); p.rect(hx + 3, hy - 1, 8, 2, col); p.rect(hx + 3, hy - 1, 4, 1, _dark(col, 1.35)); p.rect(hx, hy + 5, 14, 3, _dark(col, 1.25)); p.rect(hx, hy + 7, 14, 1, _dark(col, 0.8))
        for i in range(0, 14, 3):
            p.rect(hx + i, hy + 5, 1, 3, _dark(col, 0.9))
    elif kind == "cap":
        col = look.get("trim", "3d5a94")
        p.rect(hx + 1, hy + 1, 12, 5, col); p.rect(hx + 3, hy, 8, 1, _dark(col, 1.3)); p.rect(hx + 3, hy + 1, 4, 1, _dark(col, 1.3))
        if view == "side":
            p.rect(hx + 8, hy + 5, 9, 2, _dark(col, 0.7))
        elif view == "down":
            p.rect(hx, hy + 5, 14, 2, _dark(col, 0.7))
    elif kind == "beret":
        col = look.get("trim", "c2443f")
        p.rect(hx - 1, hy + 1, 14, 4, col); p.rect(hx + 1, hy, 9, 1, _dark(col, 1.25)); p.rect(hx, hy + 1, 5, 1, _dark(col, 1.25)); p.rect(hx, hy + 5, 13, 1, _dark(col, 0.65)); p.px(hx + 6, hy - 1, col)
    elif kind == "bun":
        p.rect(hx + (4 if view != "side" else 0), hy - 3, 6, 4, key["H"]); p.rect(hx + (5 if view != "side" else 1), hy - 3, 3, 1, key["J"])
    elif kind == "travel":  # floppy felt hat with a sea-blue band
        p.rect(hx - 3, hy + 5, 20, 2, "a8784e"); p.rect(hx - 4, hy + 6, 22, 2, "8f6242"); p.rect(hx - 3, hy + 5, 9, 1, "cf9d68"); p.rect(hx - 4, hy + 7, 22, 1, "6b4632")
        p.rect(hx + 1, hy + 1, 12, 4, "b98253"); p.rect(hx + 2, hy, 4, 1, "cf9d68"); p.rect(hx + 8, hy, 4, 1, "cf9d68"); p.rect(hx + 1, hy + 1, 4, 2, "cf9d68"); p.rect(hx + 11, hy + 1, 2, 3, "8f6242")
        p.rect(hx + 1, hy + 3, 12, 2, look.get("trim", "3d5a94")); p.rect(hx + 1, hy + 3, 4, 1, _dark(look.get("trim", "3d5a94"), 1.35))
        p.rect(hx + (11 if view != "side" else 3), hy, 1, 4, "fffaea"); p.px(hx + (12 if view != "side" else 2), hy - 1, "fffaea")  # gull feather
    p.outline() if kind else None
    c.blit(p)
    f = Canvas(W, H)
    if look.get("long") and view != "side":
        for x in (hx - 1, hx + 12):
            f.rect(x, hy + 7, 3, 10, key["H"]); f.rect(x, hy + 7, 1, 10, key["J"])
        if view == "up":
            f.rect(hx + 1, hy + 9, 12, 9, key["H"]); f.rect(hx + 3, hy + 9, 2, 9, key["J"]); f.rect(hx + 9, hy + 10, 1, 8, key["h"])
        c.blit(f.outline())
    elif look.get("long"):
        f.rect(hx, hy + 6, 5, 12, key["H"]); f.rect(hx + 1, hy + 6, 1, 12, key["J"]); f.rect(hx + 4, hy + 7, 1, 10, key["h"])
        c.blit(f.outline())
    if view == "down":
        if look.get("beard"):
            c.rect(hx + 2, hy + 11, 10, 3, key["H"]); c.rect(hx + 3, hy + 14, 8, 1, key["h"]); c.rect(hx + 5, hy + 11, 4, 1, key["J"]); c.rect(hx + 6, hy + 12, 2, 1, key["s"])
        if look.get("glasses"):
            for x in (hx + 2, hx + 8):
                c.rect(x, hy + 9, 4, 1, "ink"); c.rect(x, hy + 12, 4, 1, "ink"); c.rect(x, hy + 9, 1, 4, "ink"); c.rect(x + 3, hy + 9, 1, 4, "ink")
            c.rect(hx + 6, hy + 10, 2, 1, "ink")
    elif view == "side":
        if look.get("beard"):
            c.rect(hx + 6, hy + 11, 7, 3, key["H"]); c.rect(hx + 8, hy + 11, 3, 1, key["J"])
        if look.get("glasses"):
            c.rect(hx + 9, hy + 9, 4, 1, "ink"); c.rect(hx + 9, hy + 12, 4, 1, "ink"); c.rect(hx + 9, hy + 9, 1, 4, "ink"); c.rect(hx + 12, hy + 9, 1, 4, "ink")


def _coat(c, look, view, x, y, stride):
    """Open knee-length coat and a scarf, over torso and thighs. x, y: top left of the torso."""
    col, scarf = look["coat"], look["scarf"]
    p = Canvas(W, H)
    s = round(stride)
    if view == "down":
        apron = look["apron"]
        p.rect(x + 3, y + 2, 6, 7, apron); p.rect(x + 8, y + 2, 1, 7, _dark(apron, 0.82)); p.rect(x + 3, y + 8, 6, 1, _dark(apron, 0.82)); p.rect(x + 4, y + 5, 3, 1, _dark(apron, 0.7))
        for i, side in enumerate((1, 9)):
            p.rect(x + side - (1 if i == 0 and s < 0 else 0), y + 3, 2, 8, col if i == 0 else _dark(col, 0.72))
        p.rect(x + 1, y + 3, 1, 8, _dark(col, 1.2))
    elif view == "up":
        p.rect(x + 1, y + 1, 10, 10, col); p.rect(x + 1, y + 1, 2, 10, _dark(col, 1.2)); p.rect(x + 9, y + 1, 2, 10, _dark(col, 0.72)); p.rect(x + 6, y + 6, 1, 5, _dark(col, 0.6)); p.rect(x + 3, y + 5, 6, 1, _dark(col, 0.72))
    else:
        p.rect(x + 2 - max(0, s), y + 3, 5, 8, col); p.rect(x + 2 - max(0, s), y + 3, 1, 8, _dark(col, 1.2)); p.rect(x + 6, y + 3, 1, 8, _dark(col, 0.72))
    c.blit(p.outline())
    p = Canvas(W, H)
    if view == "side":
        p.rect(x + 3, y, 6, 2, scarf); p.rect(x + 7, y + 2, 2, 3, _dark(scarf, 0.82))
    else:
        p.rect(x + 2, y, 8, 2, scarf); p.rect(x + 2, y, 3, 1, _dark(scarf, 1.15))
        if view == "down":
            p.rect(x + 7, y + 2, 2, 2, _dark(scarf, 0.82))
    c.blit(p.outline())


HANG = ((0, 0), (0, 0))
STAND = ((0, 0), (0, 0))


def _limb(path, width, fill, shade, tip=None):
    """A tube of cloth along the path, darker on its right side, with something else at its end."""
    c = Canvas(W, H)
    for (x0, y0), (x1, y1) in zip(path, path[1:]):
        steps = max(1, math.ceil(2 * max(abs(x1 - x0), abs(y1 - y0))))
        for i in range(steps + 1):
            c.rect(round(x0 + (x1 - x0) * i / steps), round(y0 + (y1 - y0) * i / steps), width, 2, fill)
    filled = c.a[:, :, 3] > 0
    for y, x in zip(*np.nonzero(filled)):
        if x + 1 >= W or not filled[y, x + 1]:
            c.px(x, y, shade)
    if tip:
        x, y = (round(v) for v in path[-1])
        c.rect(x, y + (path[-1][1] >= path[0][1]), 2, 1, tip[0]); c.px(x + 1, y + (path[-1][1] >= path[0][1]), tip[1])
    return c


def _knee(hip, ankle, bone):
    """Where a leg bends: always forwards, which is to the right."""
    dx, dy = ankle[0] - hip[0], ankle[1] - hip[1]
    far = max(0.01, math.hypot(dx, dy))
    out = math.sqrt(max(0, bone * bone - far * far / 4))
    return (hip[0] + dx / 2 + out * dy / far, hip[1] + dy / 2 - out * dx / far)


def _leg_side(x, hip, fwd, up, key, far):
    cloth, shade = (key["N"], key["N"]) if far else (key["n"], key["N"])
    ankle = (x + fwd, FLOOR - 3 - up)
    c = _limb([(x, hip), _knee((x, hip), ankle, 3.3), ankle], 3, cloth, shade)
    toe, sole = round(ankle[0]), round(FLOOR - 1 - up)
    tips = up > 1 and fwd < 0  # the heel comes up first
    c.rect(toe, sole - (2 if tips else 1), 3, 2, key["O"]); c.rect(toe + 1, sole - 1, 3, 1, key["O"]); c.rect(toe + (1 if tips else 0), sole, 3 if tips else 4, 1, key["o"])
    return c.outline()


def _leg_front(x, hip, near, up, key):
    """near is 1 for the foot in front and -1 for the one behind, as seen by the viewer."""
    c = Canvas(W, H)
    sole = FLOOR - 1 + round(0.8 * near - up)
    boot = 3 if near > 0.4 else 2
    c.rect(x, hip, 3, max(1, sole - boot + 1 - hip), key["n"]); c.rect(x + 2, hip, 1, max(1, sole - boot + 1 - hip), key["N"])
    c.rect(x, sole - boot + 1, 3, boot, key["O"]); c.rect(x, sole, 3, 1, key["o"])
    return c.outline()


def _sheared(rows, lean):
    """Leans the upper body forward, or back if lean is negative, without moving the hips."""
    wide = len(rows[0]) + abs(lean)
    out = []
    for j, row in enumerate(rows):
        shift = round(lean * (1 - j / (len(rows) - 1))) - min(0, lean)
        out.append("." * shift + row + "." * (wide - len(row) - shift))
    return out


HEADS = {"down": HEAD_DOWN, "blink": HEAD_BLINK, "side": HEAD_SIDE, "up": HEAD_UP}
TORSOS = {"down": TORSO_DOWN, "side": TORSO_SIDE, "up": TORSO_UP}


def shadow(c, x=0, y=0):
    s = Canvas(c.w, c.h)
    s.ellipse(x + 15.5, y + FLOOR + 0.5, 7.6, 2, "2b1a24")
    s.a[s.a[:, :, 3] > 0, 3] = 80
    return c.blit(s)


def person(look, view, legs=STAND, bob=0, nod=0, lean=0, sway=0, blink=False, arms=HANG, over=False, bend=0, sit=None, folded=False, afloat=None, shaded=True):
    """One frame. The feet stay where legs puts them, as (forward, up) for the left and right one, and the body sinks by bob.

    arms are how far the hands are from hanging down, and None leaves them out, over draws them in front of the body, bend bends the elbows.
    sit swings the dangling feet, folded crosses the arms, afloat is the phase of the ripples around a swimmer."""
    key = _key(look)
    c = Canvas(W, H)
    if afloat is None and not sit and shaded:
        shadow(c)
    top = 24 + bob + (4 if sit else 0)
    hip = top + 7
    side = view == "side"
    skin = (key["S"], key["s"])
    heads, torsos = look.get("heads", HEADS), look.get("torsos", TORSOS)
    skirt = look.get("skirt")
    head = (8 + round(lean * 1.4), top - 14 + nod) if side else (9 + sway, top - 14 + nod)
    if side:
        shoulder = (14 + lean, top + 2)
        hands = [(shoulder[0] + dx, shoulder[1] + 3 + dy) for dx, dy in arms or ()]

        def arm(i, dark):
            (x0, y0), (x1, y1) = shoulder, hands[i]
            elbow = ((x0 + x1) / 2 - bend, (y0 + y1) / 2 + bend)
            return _limb([shoulder, elbow, hands[i]], 2, key["u" if dark else "t"], key["u"], skin).outline()
        if afloat is None:
            c.blit(arm(1, True)) if arms and not over else None
            c.blit(_leg_side(14, hip, *legs[1], key, True)); c.blit(_leg_side(14, hip, *legs[0], key, False))
            skirt(c, view, 15, hip, legs, key) if skirt else None
        c.ascii(10 + min(0, lean), top, _sheared(torsos["side"], lean), key)
        _coat(c, look, view, 10, top, legs[0][0] / 3) if look.get("coat") else None
        c.blit(arm(0, False)) if arms and afloat is None else None
    else:
        front = 1 if view == "down" else -1
        c.blit(_body_legs(hip, legs, front, key)) if not sit and afloat is None else None
        skirt(c, view, 15 + sway, hip, legs, key) if skirt and not sit and afloat is None else None

        def arm(i):
            (dx, dy), x = arms[i], (9, 21)[i] + sway
            return _limb([(x, top + 1), (x + dx, max(top - 7, top + 3 + dy))], 2, key["t"], key["u"], skin).outline()
        torso = torsos[view]
        if look.get("coat"):
            c.ascii(10 + sway, top, torso, key); _coat(c, look, view, 10 + sway, top, legs[0][0] / 3)
        if arms and not over and not folded or look.get("coat"):
            c.blit(arm(0)); c.blit(arm(1))
        c.ascii(10 + sway, top, torso, key) if not look.get("coat") else None
        if arms and over and not look.get("coat"):
            c.blit(arm(0)); c.blit(arm(1))
        if folded:
            p = Canvas(W, H)
            p.rect(10, top + 1, 2, 3, key["t"]); p.rect(20, top + 1, 2, 3, key["u"]); p.rect(10, top + 3, 12, 2, key["t"]); p.rect(11, top + 4, 11, 1, key["u"]); p.rect(12, top + 3, 2, 1, skin[0]); p.rect(18, top + 4, 2, 1, skin[1])
            c.blit(p.outline())
        if sit:
            for x, kick in ((12, sit[0]), (17, sit[1])):
                p = Canvas(W, H)
                p.rect(x, hip - 2, 3, 2, key["l"]); p.rect(x, hip, 3, 2 - kick, key["n"]); p.rect(x + 2, hip, 1, 2 - kick, key["N"])
                p.rect(x, hip + 1 - kick, 3, 2, key["O"]); p.rect(x, hip + 2 - kick, 3, 1, key["o"])
                c.blit(p.outline())
            skirt(c, "sit", 15, hip, legs, key) if skirt else None
    c.ascii(*head, heads["blink" if blink and view == "down" else view], key)
    look["style"](c, view, *head, key) if "style" in look else _extras(c, look, view, *head, key)
    if afloat is not None:
        _water(c, afloat, 14 + lean if side else 15)
    return c


def _body_legs(hip, legs, front, key):
    c = Canvas(W, H)
    order = sorted(zip((12, 17), legs), key=lambda leg: front * leg[1][0])
    c.rect(15, hip, 2, 2, key["N"])
    for x, (fwd, up) in order:
        c.blit(_leg_front(x, hip, front * max(-1, min(1, fwd / 4)), up, key))
    c.rect(15, hip, 2, 1, key["N"])
    return c


def _water(c, t, x):
    """Hides what is under water and draws the rings around the shoulders."""
    c.a[SURFACE:] = 0
    for ring in range(2):
        k = (t + ring / 2) % 1
        rx, ry = 8 + 6 * k, 2 + 1.8 * k
        for i in range(40):
            a = TAU * i / 40
            px, py = x + rx * math.cos(a), SURFACE - 1 + ry * math.sin(a)
            if math.sin(a) > -0.15 and (i + ring) % 5:
                c.px(px, py, "water5" if k < 0.5 else "water4", int(230 * (1 - k)))
    for px in range(x - 6, x + 8):
        if c.a[SURFACE - 1, min(W - 1, px), 3] > 0:
            c.px(px, SURFACE - 1, "water4")


def _gait(phase, stride, hop, stance):
    """Forward and up of one foot: on the ground it moves back evenly, then it swings to the front."""
    phase %= 1
    if phase < stance:
        return stride * (1 - 2 * phase / stance), 0
    k = (phase - stance) / (1 - stance)
    return stride * (2 * (k * k * (3 - 2 * k)) - 1), hop * math.sin(math.pi * k ** 0.75)


def _walking(look, view, n, stride=4.2, hop=2, stance=0.55, lean=0, swing=1.0, bend=0, flight=False, hands=None):
    """hands keeps the arms still, for somebody who carries something."""
    def height(phase):
        # walking is lowest with both feet on the ground, running with one foot under the body
        wave = math.cos(2 * TAU * phase)
        return round(-0.4 - 1.2 * wave) if flight else round(-0.5 + 0.55 * wave)
    out = []
    for f in range(n):
        phase = f / n
        legs = tuple(_gait(phase + p, stride, hop, stance) for p in (0, 0.5))
        a = math.cos(TAU * phase) * swing
        if hands:
            arms = hands
        elif view == "side":
            arms = tuple((4.2 * math.sin(k * 0.75) + bend * 0.8, 3 * math.cos(k * 0.75) - 3 - bend) for k in (-a, a))
        else:
            front = 1 if view == "down" else -1
            arms = ((max(0, -a) * 1.2, -1.2 * a * front), (min(0, -a) * 1.2, 1.2 * a * front))
        bob = height(phase)
        out.append(person(look, view, legs, bob, height(phase - 0.08) - bob, lean, 0, arms=arms, bend=bend / 2, over=bool(hands)))
    return out


def _both(name, fps, side):
    return {f"{name}_right": (fps, side), f"{name}_left": (fps, [f.flip() for f in side])}


STEPS = 12


def _walks(look):
    return {"walk_down": (16, _walking(look, "down", STEPS)), "walk_up": (16, _walking(look, "up", STEPS)), **_both("walk", 16, _walking(look, "side", STEPS))}


BREATH = (0, 0, 0, 0, 1, 1, 1, 1)


def _idle(look, view="down", blinks=(13,), n=24):
    """The chest sinks first and the head follows."""
    return [person(look, view, bob=BREATH[f % 8], nod=BREATH[(f - 1) % 8] - BREATH[f % 8], arms=((0, -BREATH[(f - 1) % 8]),) * 2, blink=f in blinks) for f in range(n)]


def _cup(frame, x, y):
    cup = Canvas(W, H)
    cup.rect(x, y, 4, 3, "cream4"); cup.rect(x, y, 4, 1, "coffee3"); cup.rect(x + 3, y + 1, 1, 2, "cream2")
    return frame.blit(cup.outline())


PLAYER = {}


def _crouching(look, view):
    """Down to the ground, take it, and up again."""
    out = []
    for depth in (1, 3, 4, 4, 2):
        k = depth / 4
        if view == "side":
            out.append(person(look, view, ((1.5 * k, 0), (-1.5 * k, 0)), depth, 0, round(2 * k), arms=((4 * k, 2 * k), (5 * k, 2 * k))))
        else:
            inner = 2 * k
            out.append(person(look, view, STAND, depth, round(k), arms=((inner, 2 * k), (-inner, 2 * k)), over=view == "down", blink=False))
    return out


def player():
    look = PLAYER
    out = {"idle": (5, _idle(look, blinks=(9, 21, 22))), "idle_up": (5, _idle(look, "up", n=8)), **_both("idle", 5, _idle(look, "side", n=8))}
    out |= _walks(look)
    run = {"stride": 5.6, "hop": 3.4, "stance": 0.4, "flight": True, "swing": 1.3}
    out |= {"run_down": (24, _walking(look, "down", STEPS, **run)), "run_up": (24, _walking(look, "up", STEPS, **run)), **_both("run", 24, _walking(look, "side", STEPS, lean=2, bend=1.5, **run))}
    leap = ((5, 1), (-6, 2))
    dash = [person(look, "side", leap, 1, 0, 3, arms=((-5, -2), (-6, -2))), person(look, "side", ((6, 1), (-6, 3)), 1, 1, 3, arms=((-6, -3), (-6, -3)))]
    out |= {**_both("dash", 12, dash),
            "dash_down": (12, [person(look, "down", ((4, 0), (-4, 2)), 1, arms=((-2, -2), (2, -2))), person(look, "down", ((4, 0), (-4, 3)), 2, 1, blink=True, arms=((-3, -3), (3, -3)))]),
            "dash_up": (12, [person(look, "up", ((4, 1), (-4, 1)), 1, arms=((-2, -1), (2, -1))), person(look, "up", ((4, 2), (-4, 1)), 1, arms=((-3, -2), (3, -2)))])}
    # work: wind up, reach, hold, recover
    apart = ((2, 0), (-2, 0))
    side = [person(look, "side", apart, 0, 0, 0, arms=((-1, -4), (0, -4))), person(look, "side", apart, 0, 0, 1, arms=((3, -3), (4, -3))),
            person(look, "side", ((3, 0), (-2, 0)), 1, 0, 2, arms=((5, 0), (6, 0))), person(look, "side", apart, 0, 0, 1, arms=((3, -1), (4, -1)))]
    out |= _both("work", 9, side)
    for view in ("down", "up"):
        out[f"work_{view}"] = (9, [person(look, view, bob=b, nod=n, arms=((x, a), (-x, a)), over=view == "down") for a, b, n, x in ((-5, 0, -1, 1), (-2, 0, 0, 2), (1, 1, 1, 2), (0, 1, 0, 1))])
        out[f"crouch_{view}"] = (11, _crouching(look, view))
    out |= _both("crouch", 11, _crouching(look, "side"))
    # sitting: breathe, close the eyes, let the feet dangle
    seat = ((0, 0), (0, 0), (0, 0), (0, 0), (1, 0), (1, 0), (0, 0), (0, 1), (0, 1), (0, 0), (0, 0), (0, 0))
    out["sit"] = (4, [person(look, "down", bob=0, nod=BREATH[f % 8], sit=(seat[f % 12][0], seat[f % 12][1]), arms=((1, 0), (-1, 0)), blink=f in (4, 5, 15, 16, 17, 18, 19)) for f in range(24)])
    out["doze"] = (3, [person(look, "down", nod=BREATH[f % 8] + 1, sit=(0, 0), arms=((1, 0), (-1, 0)), blink=True) for f in range(8)])
    out["lean"] = (4, [person(look, "down", ((0, 0), (0, 2)), nod=BREATH[f % 8], folded=True, blink=f in (6, 14, 15, 16, 17)) for f in range(24)])
    out["cheer"] = (10, [person(look, "down", ((0, u), (0, u)), b - u, arms=((-x, a), (x, a)), blink=u > 0) for a, b, u, x in ((-1, 1, 0, 0), (-6, 0, 1, 1), (-9, 0, 3, 2), (-9, 0, 3, 1), (-7, 0, 1, 2), (-3, 1, 0, 1))])
    # under the blanket only the head is seen, and it sinks into the pillow with every breath
    out["sleep"] = (6, [_lying(look, round(0.5 - 0.5 * math.cos(TAU * f / 12)), f) for f in range(12)])
    out["stretch"] = (9, _stretching(look))
    # swimming: glide, pull, breathe
    for view in ("down", "up", "side"):
        frames = []
        for f in range(8):
            low = round(0.5 + 0.7 * math.sin(TAU * f / 8))
            swimmer = person(look, view, bob=7 + low, lean=2 if view == "side" else 0, afloat=f / 8)
            frames.append(_strokes(swimmer, look, view, f / 8))
        out |= _both("swim", 8, frames) if view == "side" else {f"swim_{view}": (8, frames)}
    out["float"] = (4, [person(look, "down", bob=7 + BREATH[f % 8], afloat=f / 8, blink=f in (6, 7)) for f in range(8)])
    for view in ("down", "up", "side"):
        hands = ((2, 0), (-2, 0)) if view != "side" else ((4, -2), (4, -2))
        frames = _walking(look, view, STEPS, stride=3.6, hands=hands)
        if view != "up":
            for f, frame in enumerate(frames):
                dip = round(-0.5 + 0.55 * math.cos(2 * TAU * f / STEPS))
                _cup(frame, *((14, 26 + dip) if view == "down" else (20, 26 + dip)))
        out |= _both("carry", 16, frames) if view == "side" else {f"carry_{view}": (16, frames)}
    out["carry_idle"] = (5, [_cup(person(look, "down", bob=BREATH[f], nod=BREATH[(f - 1) % 8] - BREATH[f], arms=((2, 0), (-2, 0)), over=True), 14, 26 + BREATH[f]) for f in range(8)])
    # with a friend: arms around each other, hands that meet, cups that clink
    out |= _both("hug", 5, [person(look, "side", ((1, 0), (-1, 0)), BREATH[f], 1, 2, arms=((6, -2 + BREATH[f]), (5, -4)), bend=0.5) for f in range(8)])
    out |= _both("five", 9, [person(look, "side", ((1.5, u), (-1.5, 0)), -u, 0, n, arms=((x, a), (-2, 0))) for x, a, u, n in ((0, -5, 0, 0), (3, -10, 1, 1), (6, -10, 2, 2), (6, -10, 2, 2), (5, -8, 0, 1), (3, -4, 0, 0), (1, -1, 0, 0))])
    out |= _both("clink", 8, [_cup(person(look, "side", ((1, 0), (-1, 0)), 0, 0, n, arms=((x, a), (1, 0))), 16 + x, 26 + a) for x, a, n in ((4, -3, 0), (5, -5, 1), (6, -6, 1), (6, -6, 1), (5, -5, 1), (4, -5, 0), (3, -7, 0), (3, -7, 0))])
    return out


def _lying(look, breath, f):
    c = person(look, "down", nod=breath, arms=((1, 0), (-1, 0)), blink=True)
    c.a[FLOOR - 1:][c.a[FLOOR - 1:, :, 3] < 255] = 0
    if breath:
        c.rect(15, 24 + breath - 14 + 12, 2, 2, "8f2a35")
    return c


def _stretching(look):
    """Up on the toes, arms up high, a yawn, a lean to both sides, and down again."""
    out = []
    for lift, reach, sway, yawn in ((0, 1, 0, 0), (0, 4, 0, 0), (0, 7, 0, 1), (1, 9, 0, 1), (2, 10, 0, 2), (2, 10, -1, 2), (2, 10, -1, 2), (2, 10, 1, 2), (2, 10, 1, 1), (1, 8, 0, 1), (0, 5, 0, 0), (0, 2, 0, 0), (1, 0, 0, 0), (0, 0, 0, 0)):
        c = person(look, "down", ((0, 0), (0, 0)), -lift + (lift == 1 and reach == 0) * 2, sway=sway, arms=((-1 if reach > 3 else 0, -reach), (1 if reach > 3 else 0, -reach)), blink=yawn > 0 or reach == 4)
        if yawn:
            x, y = 9 + sway + 5, 24 - lift - 14 + 11
            c.rect(x, y, 4, 1 + yawn, "5c1a2b"); c.rect(x + 1, y + yawn, 2, 1, "e5735a")
        out.append(c)
    return out


def _strokes(c, look, view, t):
    """The arms of a swimmer, reaching out and pulling back."""
    key, reach = _key(look), 0.5 + 0.5 * math.cos(TAU * t)
    p = Canvas(W, H)
    y = SURFACE - 2
    if view == "side":
        x = 19 + round(5 * reach)
        p.rect(17, y, x - 17, 1, key["t"]); p.rect(x, y, 2, 1, key["S"])
    else:
        wide = round(3 + 4 * (1 - reach))
        for way, x in ((-1, 10), (1, 21)):
            hand = x + way * wide
            p.rect(min(x, hand), y, abs(hand - x) + 1, 1, key["t"]); p.rect(hand - (way > 0), y, 2, 1, key["S"])
    return c.blit(p.outline())


def _npc(look):
    def draw():
        sit = [person(look, "down", nod=BREATH[f % 8], sit=(0, 0), arms=((1, a), (-1, a))) for f, a in enumerate((0, 0, 0, 0, 0, -2, -3, -3, -2, 0, 0, 0, 0, 0, 0, 0))]
        happy = [person(look, "down", ((0, u), (0, u)), b - u, arms=((-1, a), (1, a)), blink=True) for a, b, u in ((-1, 1, 0), (-5, 0, 1), (-7, 0, 2), (-5, 0, 1))]
        return {"idle": (5, _idle(look)), "idle_up": (5, _idle(look, "up", n=8)), **_walks(look), "sit": (4, sit), "happy": (8, happy)}
    return draw


VILLAGERS = {
    "marlo": {"hair": "grey", "skin": "tan", "beard": True, "top": "beanie", "trim": "3d5a94", "shirt": "d9a441", "apron": "c08a34", "trousers": "3a4a63"},
    "wren": {"hair": "pink", "long": True, "top": "beret", "trim": "7a4f9c", "shirt": "f2e6d8", "apron": "6f9fc4", "trousers": "5b4a72"},
    "ilse": {"hair": "white", "top": "bun", "glasses": True, "shirt": "5f8f63", "apron": "e6d3a7", "trousers": "6b5140"},
    "tobi": {"hair": "red", "skin": "fair", "shirt": "f4efe6", "apron": "e0707c", "trousers": "57607c", "band": "fafafa"},
    "pia": {"hair": "black", "skin": "brown", "top": "bun", "long": False, "shirt": "8f2a4a", "apron": "b84a6a", "trousers": "3f2a44"},
    "juno": {"hair": "blue", "skin": "deep", "top": "cap", "trim": "e5735a", "shirt": "e5735a", "apron": "f2a65a", "trousers": "2f4a5a"},
    "basil": {"hair": "brown", "skin": "tan", "beard": True, "top": "straw", "trim": "4f8f5a", "shirt": "4f8f5a", "apron": "d8c08a", "trousers": "6b4a35"},
}
ALMA = {"hair": "silver", "skin": "tan", "waves": True, "top": "travel", "trim": "2f6f9f", "shirt": "3f7fae", "coat": "3f7fae", "scarf": "e5735a", "apron": "f3e2bd", "trousers": "4a4660"}
VISITORS = [
    {"hair": "blond", "long": True, "shirt": "7fb7a3", "apron": "7fb7a3", "trousers": "4a5a7a"},
    {"hair": "black", "skin": "tan", "shirt": "4a5a8f", "apron": "3d4a78", "trousers": "3a3548", "glasses": True},
    {"hair": "brown", "skin": "brown", "top": "cap", "trim": "e0b04a", "shirt": "c05a4a", "apron": "c05a4a", "trousers": "44506a"},
    {"hair": "green", "shirt": "3a3548", "apron": "4a4460", "trousers": "26283a"},
    {"hair": "grey", "skin": "deep", "top": "beret", "trim": "8a4a3a", "beard": True, "shirt": "d8c8a8", "apron": "8a6f5a", "trousers": "5a4a42"},
    {"hair": "auburn", "band": "8cc0d8", "long": True, "skin": "tan", "shirt": "f0c46a", "apron": "f0c46a", "trousers": "7a4f6a"},
    {"hair": "white", "top": "straw", "trim": "5686c4", "shirt": "b98ac0", "apron": "b98ac0", "trousers": "6a5a80"},
    {"hair": "black", "skin": "deep", "long": True, "shirt": "e88a5a", "apron": "f2b27a", "trousers": "3f5a5a"},
]


def portrait(look):
    """Bust at head size, scaled up by the game."""
    full = person(look, "down")
    c = Canvas(24, 24)
    c.a = full.a[4:28, 4:28].copy()
    return c


def portraits():
    return {"faces": (1, [portrait(v) for v in VILLAGERS.values()] + [portrait(v) for v in VISITORS] + [portrait(ALMA)])}


PEOPLE = {"portraits": portraits, "alma": _npc(ALMA), **{k: _npc(v) for k, v in VILLAGERS.items()}, **{f"visitor{i}": _npc(v) for i, v in enumerate(VISITORS)}}
