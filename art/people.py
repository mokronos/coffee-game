"""Everyone in the valley, drawn from one rig: parts are ASCII, looks are palettes plus extras."""
import math

from px import Canvas
from sprites import ARM, HEAD_BLINK, HEAD_DOWN, HEAD_SIDE, HEAD_UP, K, LEG, LEG_SIDE, TORSO_DOWN, TORSO_SIDE, TORSO_UP

TAU = 2 * math.pi
W, H = 32, 40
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
    """Recolour the shared part key for one person."""
    key = dict(K)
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
        key |= {"n": look["trousers"], "N": _dark(look["trousers"], 0.75)}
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


def person(look, view, stride=0.0, lift=(0, 0), bob=0, lean=0, blink=False, arms=None, sit=False):
    """stride -1..1 swings the limbs; lift raises the left and right foot; arms overrides (left dy, right dy, forward)."""
    key = _key(look)
    c = Canvas(W, H)
    c.ellipse(15.5, 37.5, 7.6, 2, "2b1a24")
    c.a[c.a[:, :, 3] > 0, 3] = 80
    y = 8 + bob
    hop = min(0, bob + 1) if arms else 0
    if view in ("down", "up"):
        if not sit:
            for side, x, up in ((1, 11, lift[0]), (-1, 16, lift[1])):
                c.ascii(x, 33 - up + hop, LEG, key, flip=side < 0)
        else:
            c.ascii(11, 31, LEG, key); c.ascii(16, 31, LEG, key, flip=True)
        left, right = (-round(2 * stride), round(2 * stride)) if arms is None else arms[:2]
        c.ascii(10, 18 + y, TORSO_DOWN if view == "down" else TORSO_UP, key) if look.get("coat") else None
        _coat(c, look, view, 10, 18 + y, stride) if look.get("coat") else None
        c.ascii(8, 18 + y + left, ARM, key); c.ascii(20, 18 + y + right, ARM, key, flip=True)
        c.ascii(10, 18 + y, TORSO_DOWN if view == "down" else TORSO_UP, key) if not look.get("coat") else None
        c.ascii(9, 4 + y + (1 if lean else 0), {"down": HEAD_BLINK if blink else HEAD_DOWN, "up": HEAD_UP}[view], key)
        _extras(c, look, view, 9, 4 + y + (1 if lean else 0), key)
    else:
        for s, up in ((-stride, lift[1]), (stride, lift[0])):
            c.ascii(13 + round(4 * s), 33 - up, LEG_SIDE, key)
        if lean > 2:  # a deep lunge needs hips between the trailing leg and the body
            c.rect(12, 31 + bob // 2, 5 + lean, 3, key["n"]); c.rect(11, 34 + bob // 2, 5 + lean, 1, "ink")
        fx = lean
        back, front = (13 + round(4 * stride), 13 - round(4 * stride)) if arms is None else (13 + arms[2], 13 + arms[2])
        dy = 0 if arms is None else arms[0]
        if arms is None:
            c.ascii(back + fx, 19 + y, ARM, key)
        c.ascii(10 + fx, 18 + y, TORSO_SIDE, key)
        _coat(c, look, view, 10 + fx, 18 + y, stride) if look.get("coat") else None
        c.ascii(front + fx, 19 + y + dy, ARM, key)
        c.ascii(8 + round(fx * 1.6), 4 + y, HEAD_SIDE, key)
        _extras(c, look, view, 8 + round(fx * 1.6), 4 + y, key)
    return c


def _cycle(look, view, n, swing, hop, lean=0):
    out = []
    for f in range(n):
        a = TAU * f / n
        lift = (round(max(0, math.cos(a)) * hop), round(max(0, -math.cos(a)) * hop))
        out.append(person(look, view, math.sin(a) * swing, lift, -round(abs(math.cos(a)) * (1 if hop < 3 else 1.6)), lean))
    return out


def _walks(look, n=8):
    side = _cycle(look, "side", n, 0.8, 2)
    return {
        "walk_down": (11, _cycle(look, "down", n, 1, 2)), "walk_up": (11, _cycle(look, "up", n, 1, 2)),
        "walk_right": (11, side), "walk_left": (11, [f.flip() for f in side]),
    }


def _idle(look):
    frames = [person(look, "down", bob=b) for b in (0, 0, 0, 1, 1, 1)] * 2
    frames[7] = person(look, "down", blink=True)
    return frames


def _holding(frame, view, tool):
    """Draw a tool on top of a finished frame."""
    t = Canvas(W, H)
    x = 23 if view != "left" else 3
    if tool == "cup":
        t.rect(13, 27, 6, 5, "cream4"); t.rect(13, 27, 6, 1, "coffee3"); t.rect(12, 32, 8, 1, "cream2"); t.px(19, 29, "cream2"); t.rect(17, 28, 2, 4, "cream2")
    return frame.blit(t.outline())


PLAYER = {}


def player():
    look = PLAYER
    out = {"idle": (5, _idle(look))}
    for name, view in (("up", "up"), ("right", "side")):
        out[f"idle_{name}"] = (3, [person(look, view), person(look, view, bob=1)])
    out["idle_left"] = (3, [f.flip() for f in out["idle_right"][1]])
    out |= _walks(look)
    run = _cycle(look, "side", 8, 1.25, 4, 2)
    out |= {"run_down": (15, _cycle(look, "down", 8, 1.6, 4, 1)), "run_up": (15, _cycle(look, "up", 8, 1.6, 4)),
            "run_right": (15, run), "run_left": (15, [f.flip() for f in run])}
    dash = [person(look, "side", 1.2, (0, 2), 1, 3, arms=(0, 0, -4)), person(look, "side", 1.3, (0, 3), 2, 3, arms=(-1, 0, -5))]
    out |= {"dash_right": (12, dash), "dash_left": (12, [f.flip() for f in dash]),
            "dash_down": (12, [person(look, "down", 0, (3, 0), 3, 1, arms=(-3, -3, 0)), person(look, "down", 0, (4, 0), 4, 1, True, arms=(-4, -4, 0))]),
            "dash_up": (12, [person(look, "up", 0, (3, 0), 2, arms=(3, 3, 0)), person(look, "up", 0, (4, 0), 3, arms=(3, 3, 0))])}
    # work: wind up, reach, hold, recover
    side = [person(look, "side", lean=0, arms=(-3, 0, -1)), person(look, "side", lean=1, arms=(-2, 0, 3)), person(look, "side", lean=2, bob=1, arms=(1, 0, 5)), person(look, "side", lean=1, arms=(0, 0, 3))]
    out |= {"work_right": (9, side), "work_left": (9, [f.flip() for f in side]),
            "work_down": (9, [person(look, "down", bob=b, arms=(a, a, 0)) for a, b in ((-4, -1), (-1, 0), (2, 1), (1, 0))]),
            "work_up": (9, [person(look, "up", bob=b, arms=(a, a, 0)) for a, b in ((-4, -1), (-2, 0), (1, 1), (0, 0))])}
    # on a bench: breathe, look up with closed eyes, swing the arms a little
    out["sit"] = (4, [person(look, "down", bob=b, sit=True, arms=(a, a, 0), blink=e) for a, b, e in ((0, 0, False), (0, 0, False), (0, 1, False), (0, 1, True), (0, 1, True), (0, 0, False), (0, 0, False), (-1, 0, False))])
    out["cheer"] = (8, [person(look, "down", bob=b, arms=(a, a, 0), blink=b < 0) for a, b in ((-2, 1), (-7, -3), (-8, -4), (-7, -3))])
    for tag in ("walk_down", "walk_up", "walk_right", "walk_left"):
        view = {"walk_down": "down", "walk_up": "up"}.get(tag, "side")
        frames = []
        for f in range(8):
            a = TAU * f / 8
            lift = (round(max(0, math.cos(a)) * 2), round(max(0, -math.cos(a)) * 2))
            fr = person(look, view, math.sin(a) * 0.8, lift, -round(abs(math.cos(a))), arms=(1, 1, 4) if view == "side" else (1, 1, 0))
            if view != "up":
                bob = -round(abs(math.cos(a)))
                cup = Canvas(W, H)
                x, y = (13, 28) if view == "down" else (20, 28)
                cup.rect(x, y + bob, 6, 4, "cream4"); cup.rect(x, y + bob, 6, 1, "coffee3"); cup.rect(x + 4, y + 1 + bob, 2, 3, "cream2")
                fr.blit(cup.outline())
            frames.append(fr.flip() if tag == "walk_left" else fr)
        out[tag.replace("walk", "carry")] = (11, frames)
    out["carry_idle"] = (3, [out["carry_down"][1][2]] * 3 + [out["carry_down"][1][1]])
    return out


def _npc(look):
    def draw():
        sit = [person(look, "down", bob=b, sit=True, arms=(a, a, 0)) for a, b in ((0, 0), (0, 0), (0, 1), (-2, 0), (-3, 0), (0, 0))]
        happy = [person(look, "down", bob=b, arms=(a, a, 0), blink=True) for a, b in ((-1, 1), (-5, -2), (-6, -3), (-5, -2))]
        return {"idle": (5, _idle(look)), "idle_up": (3, [person(look, "up"), person(look, "up", bob=1)]), **_walks(look), "sit": (4, sit), "happy": (8, happy)}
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
    c.a = full.a[6:30, 4:28].copy()
    return c


def portraits():
    return {"faces": (1, [portrait(v) for v in VILLAGERS.values()] + [portrait(v) for v in VISITORS] + [portrait(ALMA)])}


PEOPLE = {"player": player, "portraits": portraits, "alma": _npc(ALMA), **{k: _npc(v) for k, v in VILLAGERS.items()}, **{f"visitor{i}": _npc(v) for i, v in enumerate(VISITORS)}}
