"""The shop's upgrades: little machines whose workings can be read from the picture, plus the wares and the workshop close-ups."""
import math
import random

from nature import _shadow
from px import RAMPS, Canvas, ramp, steam

TAU = 2 * math.pi
COPPER = ("amber0", "amber1", "amber2", "amber2", "amber3", "amber5")
BRASS = ("gold0", "gold1", "gold1", "gold2", "gold2", "gold3")
IRON = ("iron0", "iron1", "iron2", "iron3", "iron4")
TIMBER = ("wood1", "wood2", "wood3", "wood4")
LIGHT = (-0.6, -0.8)


# --- helpers ---------------------------------------------------------------

def _poly(c, pts, col):
    """Filled polygon. col is a colour or f(x, y) -> colour."""
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    for y in range(int(min(ys)) - 1, int(max(ys)) + 2):
        for x in range(int(min(xs)) - 1, int(max(xs)) + 2):
            hit = False
            for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                    hit = not hit
            if hit:
                c.px(x, y, col(x, y) if callable(col) else col)


def _tube(c, pts, r, cols):
    """Round bar or pipe along a polyline, lit from the top left."""
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    for y in range(int(min(ys) - r) - 1, int(max(ys) + r) + 2):
        for x in range(int(min(xs) - r) - 1, int(max(xs) + r) + 2):
            best = None
            for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
                dx, dy = x1 - x0, y1 - y0
                k = max(0, min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy or 1)))
                ox, oy = x - x0 - k * dx, y - y0 - k * dy
                d = math.hypot(ox, oy)
                if best is None or d < best[0]:
                    best = (d, ox, oy)
            if best[0] <= r:
                t = 0.5 + 0.5 * (best[1] * LIGHT[0] + best[2] * LIGHT[1]) / r
                c.px(x, y, cols[max(0, min(len(cols) - 1, int(t * len(cols))))])


def _bevel(c, hi, lo):
    """Light the top and left rim of a flat shape, shade the bottom and right one."""
    m = c.a[:, :, 3] > 0
    for y in range(c.h):
        for x in range(c.w):
            if m[y, x]:
                if y == 0 or x == 0 or not m[y - 1, x] or not m[y, x - 1]:
                    c.px(x, y, hi)
                elif y == c.h - 1 or x == c.w - 1 or not m[y + 1, x] or not m[y, x + 1]:
                    c.px(x, y, lo)
    return c


def _turned(c, cx, base, rows, cols, rim=None):
    """Anything thrown on a wheel. rows: half widths from top to bottom; cols dark -> light or f(row) -> cols."""
    top = base - len(rows) + 1
    for j, half in enumerate(rows):
        pal = cols(j) if callable(cols) else cols
        for x in range(math.ceil(cx - half), math.floor(cx + half) + 1):
            nx = (x - cx) / max(half, 0.5)
            c.px(x, top + j, pal[max(0, min(len(pal) - 1, int((0.74 - 0.42 * nx - (0.12 if nx < -0.8 else 0)) * len(pal))))])
    if rim:
        c.ellipse(cx, top, rows[0], max(1, rows[0] * 0.28), rim[0]); c.ellipse(cx, top, max(0.6, rows[0] - 1.4), max(0.6, rows[0] * 0.28 - 0.8), rim[1])


def _blend(rows, n):
    """Stretch a short list of half widths to n rows."""
    out = []
    for i in range(n):
        k = i / max(1, n - 1) * (len(rows) - 1)
        a = min(len(rows) - 2, int(k))
        u = k - a
        u = u * u * (3 - 2 * u)
        out.append(rows[a] * (1 - u) + rows[a + 1] * u)
    return out


def _wheel(c, cx, cy, r, turn, cols, spokes=4, teeth=0):
    """Spoked iron or brass wheel seen from the front."""
    for i in range(teeth):
        a = TAU * (i + turn * teeth) / teeth
        c.rect(round(cx + (r + 0.6) * math.cos(a) - 0.5), round(cy + (r + 0.6) * math.sin(a) - 0.5), 2, 2, cols[1])
    c.ellipse(cx, cy, r, r, lambda nx, ny: cols[max(0, min(len(cols) - 1, int((0.55 - 0.35 * nx - 0.4 * ny) * len(cols))))])
    if r > 4:
        c.ellipse(cx, cy, r - 2, r - 2, "iron0")
        for i in range(spokes):
            a = TAU * (i / spokes + turn)
            c.line(cx, cy, cx + (r - 1.5) * math.cos(a), cy + (r - 1.5) * math.sin(a), cols[-2])
    c.px(cx, cy, cols[-1])


def _cherry(c, x, y):
    x, y = round(x), round(y)
    c.rect(x, y, 3, 3, "red2"); c.px(x, y, "red4"); c.rect(x + 1, y + 2, 2, 1, "red1"); c.px(x + 2, y + 1, "red1")


# --- wind pump ---------------------------------------------------------------

def _sails(c, cx, cy, r, turn):
    """Six cloth jibs on spars, red and natural in turn: the sheet of each is tied to the next spar."""
    s = Canvas(c.w, c.h)
    for i in range(6):
        a = TAU * (i / 6 + turn)
        ca, sa = math.cos(a), math.sin(a)
        b = a + TAU / 6 * 0.74
        clew = (cx + r * 0.80 * math.cos(b), cy + r * 0.80 * math.sin(b))
        tack, head = (cx + 6 * ca, cy + 6 * sa), (cx + (r - 1) * ca, cy + (r - 1) * sa)
        pal = ("red0", "red1", "red2", "red2", "red3") if i % 2 else ("cream0", "cream1", "cream2", "cream3", "cream4")
        lit = -(math.cos((a + b) / 2) * 0.6 + math.sin((a + b) / 2) * 0.8)

        def cloth(x, y):
            across = (-(x - cx) * sa + (y - cy) * ca) / (r * 0.6)  # 0 at the spar, 1 at the clew
            t = 0.60 + 0.16 * lit + (0.2 * math.sin(across * 3.0) if across < 0.75 else -0.12)
            return pal[max(1, min(4, int(t * 5)))]
        one = Canvas(c.w, c.h)
        _poly(one, [tack, head, clew], cloth)
        s.blit(one.outline())
    for i in range(6):
        a = TAU * (i / 6 + turn)
        ca, sa = math.cos(a), math.sin(a)
        s.line(cx, cy, cx + (r + 1) * ca, cy + (r + 1) * sa, "wood1"); s.line(cx - 0.6, cy - 0.6, cx + r * ca - 0.6, cy + r * sa - 0.6, "wood4")
    c.blit(s)
    h = Canvas(c.w, c.h)
    h.ellipse(cx, cy, 4, 4, lambda nx, ny: BRASS[max(0, min(5, int((0.6 - 0.4 * nx - 0.4 * ny) * 6)))])
    c.blit(h.outline()); c.rect(cx - 1, cy - 1, 2, 2, "gold0")


def windpump():
    frames = []
    for f in range(8):
        turn, a = f / 8 / 3, TAU * f / 8  # the small crank wheel turns three times as fast as the sails
        c = Canvas(64, 112)
        _shadow(c, 32, 106, 25, 4)
        back = Canvas(64, 112)
        for x in (18, 46):
            _tube(back, [(32 + (x - 32) * 0.12, 34), (x, 100)], 1, TIMBER[:3])
        c.blit(back.outline())
        b = Canvas(64, 112)
        for y, w in ((58, 10), (78, 15)):
            b.rect(32 - w, y, 2 * w, 3, "wood3"); b.rect(32 - w, y, 2 * w, 1, "wood5"); b.rect(32 - w, y + 2, 2 * w, 1, "wood1")
        for side in (-1, 1):
            _tube(b, [(32 + side * 3, 30), (32 + side * 20, 105)], 2.1, TIMBER)
        c.blit(b.outline())
        # stone cap over the bore hole
        s = Canvas(64, 112)
        s.rect(20, 101, 24, 6, "stone3"); s.rect(20, 101, 24, 2, "stone5")
        for i in range(3):
            s.rect(26 + i * 7, 103, 1, 4, "stone1")
        c.blit(s.outline())
        # drive belt from the sail shaft to the crank wheel
        for y in range(34, 67):
            for x, up in ((28, 1), (36, -1)):
                c.px(x, y, "wood5" if (y + up * f) % 4 < 2 else "wood2"); c.px(x + (1 if x < 32 else -1), y, "ink")
        # crank, connecting rod, pump rod, cylinder
        px_, py_ = 32 + 3.6 * math.cos(a), 67 + 3.6 * math.sin(a)
        head = 85 + 3.6 * math.sin(a)
        w = Canvas(64, 112)
        _wheel(w, 32, 67, 7, f / 8, IRON, 4)
        c.blit(w.outline())
        p = Canvas(64, 112)
        p.rect(31, round(head), 2, 95 - round(head), "metal4"); p.rect(32, round(head), 1, 95 - round(head), "metal2")
        c.blit(p.outline())
        p = Canvas(64, 112)
        for d in range(2):
            p.line(px_ + d, py_, 31.5 + d, head, ("metal4", "metal2")[d])
        p.rect(29, round(head) - 1, 6, 3, "gold2"); p.rect(29, round(head) - 1, 6, 1, "gold3")
        p.rect(round(px_) - 1, round(py_) - 1, 3, 3, "gold2"); p.px(px_ - 1, py_ - 1, "gold3")
        c.blit(p.outline())
        y = Canvas(64, 112)
        _tube(y, [(33, 98), (54, 98), (56, 100), (56, 105)], 2.1, COPPER)
        y.rect(53, 104, 7, 3, "amber1"); y.rect(53, 104, 7, 1, "amber3")
        for j in range(91, 102):
            for x in range(26, 38):
                y.px(x, j, COPPER[max(0, min(5, 5 - (x - 26) // 2))] if j not in (93, 99) else ("amber5" if x < 29 else "amber3" if x < 34 else "amber1"))
        y.rect(25, 90, 14, 2, "gold1"); y.rect(25, 90, 14, 1, "gold3")
        c.blit(y.outline())
        # sight glass: the water jumps on with each stroke
        c.rect(43, 96, 8, 5, "ink"); c.rect(44, 97, 6, 3, "water3"); c.rect(44, 97, 6, 1, "water4")
        c.rect(44 + (f * 3 // 4) % 6, 98, 2, 1, "water5"); c.px(44 + (f * 3 // 4 + 3) % 6, 99, "water5")
        _sails(c, 32, 29, 27, turn)
        frames.append(c)
    return {"turn": (11, frames)}


# --- sprinkler -----------------------------------------------------------------

def _petals(c, cx, cy, r, turn, cols=(("gold3", "gold2", "gold1"), ("amber4", "amber3", "amber2"))):
    for i in range(6):
        a = TAU * (i / 6 + turn)
        x, y = cx + r * 0.68 * math.cos(a), cy + r * 0.68 * math.sin(a)
        c.ellipse(x, y, r * 0.42, r * 0.42, lambda nx, ny: cols[i % 2][0 if nx + ny < -0.3 else 1 if nx + ny < 0.8 else 2])
    c.ellipse(cx, cy, r * 0.36, r * 0.36, "teal2"); c.px(cx - 0.5, cy - 0.5, "teal4")


def _sprinkler(turn, drops=None):
    c = Canvas(28, 40)
    _shadow(c, 14, 36, 8, 2.4)
    if drops is not None:
        for side, reach, high, off in ((-1, 12, 8, 0), (1, 10, 8, .5), (-1, 8, 11, .3), (1, 6, 11, .8)):
            for i in range(4):
                k = (drops + off + i / 4) % 1
                x, y = 14.5 + side * (3 + reach * k), 12 - high * 4 * k * (1 - k) * 0.95 + 22 * k * k
                c.px(x, y, "ffffff"); c.px(x, y + 1, "water5"); c.px(x + side, y + 1, "water3")
                c.px(x - side, y, "water5", 170)
                if k > 0.88:
                    c.px(x - 2, y + 1, "water5", 190); c.px(x + 2, y + 1, "water5", 190)
    b = Canvas(28, 40)
    _tube(b, [(14, 35), (14, 30), (11, 27), (7, 23), (5, 18), (6, 13), (10, 10), (15, 11)], 1.4, COPPER)
    b.rect(9, 34, 11, 3, "amber2"); b.rect(9, 34, 11, 1, "amber5"); b.rect(9, 36, 11, 1, "amber1")
    b.rect(12, 28, 5, 2, "gold2"); b.rect(12, 28, 2, 2, "gold3"); b.rect(16, 28, 1, 2, "gold0")
    c.blit(b.outline())
    v = Canvas(28, 40)
    v.rect(18, 27, 3, 4, "red2"); v.rect(18, 27, 3, 1, "red4"); v.rect(17, 28, 1, 2, "iron3")
    c.blit(v.outline())
    h = Canvas(28, 40)
    _petals(h, 16, 12, 6, turn)
    c.blit(h.outline())
    return c


def sprinkler():
    return {"idle": (1, [_sprinkler(0.02)]), "spray": (12, [_sprinkler(0.02 + f / 18, f / 6 / 4) for f in range(6)])}


# --- rake beetle -----------------------------------------------------------------

def _beetle(f):
    c = Canvas(32, 26)
    _shadow(c, 17, 23, 13, 2)
    a = TAU * f / 8
    bob = 1 if f % 4 in (1, 2) else 0
    # rake on a drawbar behind
    r = Canvas(32, 26)
    r.line(11, 16 + bob, 4, 18, "wood4"); r.line(11, 17 + bob, 4, 19, "wood2")
    r.rect(1, 18, 5, 2, "wood3"); r.rect(1, 18, 5, 1, "wood5")
    for x in (1, 3, 5):
        r.rect(x, 20, 1, 3, "metal3")
    c.blit(r.outline())
    # legs: tripod gait
    for i, x in enumerate((13, 18, 23)):
        for back in (True, False):
            ph = a + math.pi * ((i + back) % 2)
            dx, up = 1.8 * math.cos(ph), max(0, math.sin(ph)) * 2
            if back:
                c.line(x + 1, 17, x + 1 + dx, 22 - up, "iron0")
            else:
                l = Canvas(32, 26)
                l.line(x, 17, x + dx * 0.4 - 1, 19, "gold1"); l.line(x + dx * 0.4 - 1, 19, x + dx, 23 - up, "gold2")
                c.blit(l)
                c.px(x + dx + 1, 23 - up, "ink")
    # winding key, turning on its stem
    k = Canvas(32, 26)
    w = 5.4 * abs(math.cos(math.pi * f / 8))
    k.rect(17, 7 + bob, 2, 4, "iron3")
    if w > 1.2:
        for side in (-1, 1):
            k.ellipse(17.5 + side * w * 0.62, 4 + bob, max(1, w * 0.5), 2.7, "red3" if side < 0 else "red2")
    else:
        k.rect(17, 2 + bob, 2, 5, "red2")
    k.rect(17, 3 + bob, 2, 3, "red1")
    c.blit(k.outline())
    if w > 3:
        for side in (-1, 1):
            c.rect(round(17.5 + side * w * 0.62) - (side < 0), 3 + bob, 2, 2, "ink")
        c.px(17 - w, 3 + bob, "red4")
    # shell and head
    b = Canvas(32, 26)
    b.ellipse(26, 15 + bob, 3.4, 3.6, lambda nx, ny: BRASS[max(1, min(5, int((0.5 - 0.3 * nx - 0.4 * ny) * 6)))])
    c.blit(b.outline())
    b = Canvas(32, 26)
    for y in range(9, 19):
        for x in range(9, 26):
            nx, ny = (x - 17) / 8.4, (y - 18) / 9
            if nx * nx + ny * ny <= 1:
                b.px(x, y + bob, BRASS[max(0, min(5, int((0.44 - 0.4 * nx - 0.52 * ny - (0.25 if y > 16 else 0)) * 6)))])
    c.blit(b.outline())
    for y in range(11, 19):
        c.px(17 + (18 - y) * 0.15, y + bob, "gold0")
    c.rect(10, 17 + bob, 15, 1, "gold0")
    for x in (12, 21):
        c.rect(x, 14 + bob, 2, 2, "teal2"); c.px(x, 14 + bob, "teal4")
    c.rect(12, 11 + bob, 2, 1, "fff6c2")
    c.rect(26, 13 + bob, 3, 3, "ink"); c.rect(27, 14 + bob, 1, 1, "ffffff")
    c.line(27, 11 + bob, 30, 8 + bob + (f // 4), "ink"); c.px(30, 7 + bob + (f // 4), "gold2")
    if f % 4 in (0, 1):
        c.px(0, 22 - f % 4, "dirt5", 200); c.px(3, 23, "dirt5", 150)
    return c


def rake_beetle():
    return {"walk": (10, [_beetle(f) for f in range(8)])}


# --- bucket ladder -----------------------------------------------------------------

def _chain_point(s, low, top, r):
    """Point and heading on the loop around two sprockets: up the left side, over the top, down the right."""
    dx, dy = top[0] - low[0], top[1] - low[1]
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    nx, ny = uy, -ux  # outward on the way up
    whole = 2 * n + TAU * r
    s = s % whole
    if s < n:
        return low[0] + nx * r + ux * s, low[1] + ny * r + uy * s, math.atan2(uy, ux)
    s -= n
    a0 = math.atan2(ny, nx)
    if s < math.pi * r:
        a = a0 + s / r
        return top[0] + r * math.cos(a), top[1] + r * math.sin(a), a + math.pi / 2
    s -= math.pi * r
    if s < n:
        return top[0] - nx * r - ux * s, top[1] - ny * r - uy * s, math.atan2(-uy, -ux)
    a = a0 + math.pi + (s - n) / r
    return low[0] + r * math.cos(a), low[1] + r * math.sin(a), a + math.pi / 2


def _bucket(c, x, y, heading, full):
    """Enamel bucket riding on the outside of the chain, open towards where it is going."""
    b = Canvas(c.w, c.h)
    u, v = (math.cos(heading), math.sin(heading)), (math.sin(heading), -math.cos(heading))
    at = lambda p, q: (x + u[0] * p + v[0] * q, y + u[1] * p + v[1] * q)
    if full:
        for p, q in ((3.2, 2), (3.2, 5), (4.4, 3.6)):
            i, j = at(p, q); b.rect(round(i) - 1, round(j) - 1, 2, 2, "red2"); b.px(i - 1, j - 1, "red4")
    _poly(b, [at(-3, 1), at(-3, 5.4), at(2.6, 7.4), at(2.6, 0)], lambda i, j: "teal4" if (i - x) * LIGHT[0] + (j - y) * LIGHT[1] > 4 else "teal3" if (i - x) * LIGHT[0] + (j - y) * LIGHT[1] > 0.5 else "teal2")
    i0, j0 = at(2.6, 0.4); i1, j1 = at(2.6, 7)
    b.line(i0, j0, i1, j1, "gold2")
    c.blit(b.outline())


def bucket_ladder():
    frames = []
    low, top, r = (15, 56), (28, 15), 4
    n = math.hypot(top[0] - low[0], top[1] - low[1])
    whole = 2 * n + TAU * r
    for f in range(8):
        c = Canvas(48, 76)
        _shadow(c, 24, 71, 21, 3.4)
        b = Canvas(48, 76)
        # post, foot and stay that carry the upper sprocket
        b.rect(29, 14, 4, 58, "wood3"); b.rect(29, 14, 1, 58, "wood5"); b.rect(32, 14, 1, 58, "wood1")
        b.rect(24, 70, 20, 3, "wood3"); b.rect(24, 70, 20, 1, "wood5")
        _tube(b, [(41, 69), (33, 54)], 1.2, TIMBER)
        c.blit(b.outline())
        # tin chute that hands the cherries over to the hopper
        k = Canvas(48, 76)
        _poly(k, [(33, 18), (47.5, 22), (47.5, 26), (33, 22)], "metal3"); k.line(34, 18, 47, 22, "metal5"); k.line(34, 21, 47, 25, "metal2")
        c.blit(k.outline()); c.rect(47, 21, 1, 5, "metal3")
        # drive shaft coming over from the mill
        d = Canvas(48, 76)
        d.rect(16, 55, 32, 3, "iron3"); d.rect(16, 55, 32, 1, "iron4")
        d.outline(); d.a[55:58, 47] = d.a[55:58, 46]
        c.blit(d)
        for x in range(18, 48):
            if (x + f) % 8 == 0:
                c.rect(x, 55, 1, 3, "iron1")
        # boom between the sprockets, chain, sprockets
        m = Canvas(48, 76)
        _tube(m, [low, top], 1.4, TIMBER)
        c.blit(m.outline())
        for i in range(int(whole)):
            x, y, _ = _chain_point(i + f * whole / 7 / 8, low, top, r)
            c.px(x, y, "iron4" if i % 3 else "ink")
        for (x, y) in (low, top):
            g = Canvas(48, 76); _wheel(g, x, y, 3.4, 0, BRASS); c.blit(g.outline())
            a = TAU * f / 8
            c.px(x + 2 * math.cos(a), y + 2 * math.sin(a), "gold0"); c.px(x - 2 * math.cos(a), y - 2 * math.sin(a), "gold0")
        up = n + math.pi * r * 0.62
        for i in range(7):
            s = ((i + f / 8) / 7 * whole) % whole
            _bucket(c, *_chain_point(s, low, top, r), s < up)
        # cherries tumbling from the bucket at the top and down the chute
        for i in range(5):
            k = (f / 8 + i / 5) % 1
            if k < 0.4:
                x, y = 36 + 5 * k / 0.4, 9 + 9 * (k / 0.4) ** 2
            else:
                x, y = 39 + 8 * (k - 0.4) / 0.6, 18 + 3 * (k - 0.4) / 0.6
            _cherry(c, x - 1, y - 1)
        # crate of cherries, in front of the lower sprocket
        q = Canvas(48, 76)
        for i in range(17):
            _cherry(q, 3 + (i * 7) % 20, 58 + (i * 3) % 4 - (1 if 3 < i % 9 < 7 else 0))
        q.rect(2, 62, 24, 11, "wood3")
        for y in (62, 66, 70):
            q.rect(2, y, 24, 1, "wood5" if y == 62 else "wood4"); q.rect(2, y + 3, 24, 1, "wood1")
        q.rect(2, 62, 3, 11, "wood2"); q.rect(23, 62, 3, 11, "wood2"); q.rect(2, 62, 1, 11, "wood4")
        c.blit(q.outline())
        frames.append(c)
    return {"climb": (10, frames)}


# --- balloon damper -----------------------------------------------------------------

def _envelope(c, cx, cy, rx, ry, pals=(("red1", "red2", "red3", "red4"), ("cream1", "cream2", "cream3", "cream4"))):
    """Striped balloon, widest above the middle, drawn in at the mouth."""
    b = Canvas(c.w, c.h)
    for y in range(int(cy - ry), int(cy + ry * 1.45) + 1):
        ny = (y - cy) / ry
        half = rx * math.sqrt(max(0, 1 - ny * ny)) if ny < 0.35 else rx * (0.937 - 0.70 * ((ny - 0.35) / 1.1) ** 1.05)
        for x in range(math.ceil(cx - half), math.floor(cx + half) + 1):
            nx = (x - cx) / max(half, 1)
            gore = int((math.asin(max(-1, min(1, nx))) / math.pi + 0.5) * 6.999)
            t = 0.66 - 0.42 * nx - 0.30 * ny
            b.px(x, y, pals[gore % 2][max(0, min(3, int(t * 4)))])
    c.blit(b.outline())


def balloon():
    frames = []
    for f in range(8):
        a = TAU * f / 8
        lift = 0.5 - 0.5 * math.cos(a)  # 0 low and vent open, 1 high and vent shut
        dy, sway = round(4 * (1 - lift)), round(0.9 * math.sin(a + 0.6))
        c = Canvas(40, 84)
        # vent collar that sits on the roaster's flue
        v = Canvas(40, 84)
        for x in range(12, 22):
            v.rect(x, 74, 1, 10, IRON[max(0, 4 - (x - 11) // 2)] if x > 12 else "iron3")
        v.rect(11, 76, 12, 2, "gold1"); v.rect(11, 76, 12, 1, "gold3")
        v.rect(21, 70, 3, 7, "gold1"); v.rect(21, 70, 1, 7, "gold3")
        c.blit(v.outline()); c.rect(12, 74, 10, 1, "ink")
        # heat escaping while the flap stands open
        for i in range(6):
            k = (f / 8 + i / 6) % 1
            if lift < 0.8:
                x, y = 14 - 4 * k + 2 * math.sin(k * 7 + i), 72 - 20 * k
                for d in range(3 if k < 0.6 else 2):
                    c.px(x + d, y, "fffaea", int((1 - lift * 0.8) * 250 * (1 - k * 0.5))); c.px(x + d - 1, y + 1, "e6dcd8", int((1 - lift * 0.8) * 220 * (1 - k * 0.5)))
        # lever: the balloon lifts the right end, the flap on the left end drops onto the vent
        tilt = math.radians(-14 + 26 * (1 - lift))
        ca, sa = math.cos(tilt), math.sin(tilt)
        l = Canvas(40, 84)
        piv = (22.5, 71.5)
        _tube(l, [(piv[0] - 3 * ca, piv[1] - 3 * sa), (piv[0] + 12 * ca, piv[1] + 12 * sa)], 1, BRASS)
        flap = math.radians(4 + 38 * (1 - lift))
        _tube(l, [piv, (piv[0] - 11.5 * math.cos(flap), piv[1] + 1 - 11.5 * math.sin(flap))], 1.1, ("red1", "red2", "red3"))
        c.blit(l.outline())
        c.rect(22, 71, 2, 2, "gold3"); c.px(23, 72, "gold0")
        # chain
        x0, y0 = piv[0] + 12 * ca, piv[1] + 12 * sa - 1
        x1, y1 = 21 + sway, 49 + dy
        slack = 3.5 * (1 - lift)
        m = int(math.hypot(x1 - x0, y1 - y0) * 1.2)
        for i in range(m + 1):
            k = i / m
            x, y = x0 + (x1 - x0) * k + slack * math.sin(math.pi * k), y0 + (y1 - y0) * k + slack * 0.4 * math.sin(math.pi * k)
            c.px(x, y, "iron0"); c.px(x + 1, y, "metal4" if i % 3 else "metal1")
        # envelope, ropes and a copper pan with ballast
        _envelope(c, 20 + sway, 17 + dy, 14.4, 14.4)
        for d in (-3, 3):
            c.line(20 + sway + d, 38 + dy, 20 + sway + d, 43 + dy, "ink")
        g = Canvas(40, 84)
        x = 20 + sway
        g.rect(x - 5, 43 + dy, 11, 6, "amber2"); g.rect(x - 5, 43 + dy, 11, 1, "amber5"); g.rect(x - 5, 44 + dy, 2, 5, "amber3"); g.rect(x + 3, 44 + dy, 3, 5, "amber1"); g.rect(x - 3, 49 + dy, 7, 1, "amber1")
        c.blit(g.outline())
        for d in (-6, 6):
            s = Canvas(40, 84); s.rect(x + d - 1 + (d < 0), 45 + dy, 2, 3, "dirt4"); s.px(x + d + (d < 0), 47 + dy, "dirt2"); c.blit(s.outline())
        c.rect(x - 1, 40 + dy + f % 2, 3, 3 - f % 2, "fire1"); c.rect(x, 40 + dy, 1, 2, "fire3")
        frames.append(c)
    return {"hover": (7, frames)}


# --- 18 gram scale -----------------------------------------------------------------

def _scale(tilt, grounds, brake=False):
    """tilt > 0: the pan on the left sinks, and the red shoe swings against the grinder on the left."""
    c = Canvas(30, 34)
    t = math.radians(tilt)
    turn = lambda x, y: (16 + x * math.cos(t) + y * math.sin(t), 13 - x * math.sin(t) + y * math.cos(t))
    b = Canvas(30, 34)
    b.rect(8, 29, 17, 4, "wood2"); b.rect(8, 29, 17, 1, "wood4"); b.rect(8, 32, 17, 1, "wood1")
    b.rect(13, 27, 7, 2, "gold1"); b.rect(13, 27, 3, 1, "gold3")
    for y in range(13, 27):
        b.rect(15, y, 3, 1, "gold2"); b.px(15, y, "gold3"); b.px(17, y, "gold0")
    c.blit(b.outline())
    # brake arm, rigid with the beam
    s = Canvas(30, 34)
    _tube(s, [turn(0, 0), turn(-3, -7), turn(-9, -10)], 1, ("metal1", "metal3", "metal4"))
    x, y = turn(-11.5, -9.5)
    s.rect(round(x) - 1, round(y) - 2, 3, 6, "red2"); s.rect(round(x) - 1, round(y) - 2, 1, 6, "red4")
    c.blit(s.outline())
    # beam and sliding counterweight
    m = Canvas(30, 34)
    _tube(m, [turn(-9, 0), turn(11, 0)], 1.1, BRASS)
    c.blit(m.outline())
    x, y = turn(9, 1)
    w = Canvas(30, 34)
    w.ellipse(x, y + 1, 3.3, 3.6, lambda nx, ny: IRON[max(1, min(4, int((0.6 - 0.35 * nx - 0.45 * ny) * 5)))])
    c.blit(w.outline()); c.rect(round(x) - 1, round(y) - 2, 2, 1, "gold2")
    p = Canvas(30, 34); p.ellipse(16, 13, 2.2, 2.2, "gold2"); c.blit(p.outline()); c.px(15, 12, "gold3"); c.px(16, 13, "gold0")
    # pan on two chains with the ground coffee
    x, y = turn(-8, 0)
    x, y = round(x), round(y)
    for d in (-4, 4):
        c.line(x, y + 1, x + d, y + 8, "gold0")
    if grounds:
        g = Canvas(30, 34)
        for j in range(grounds):
            half = 4 - j * 1.2
            g.rect(round(x - half), y + 7 - j, round(half * 2) + 1, 1, "coffee2" if j else "coffee1")
        g.px(x - 1, y + 8 - grounds, "coffee4")
        c.blit(g.outline())
    q = Canvas(30, 34)
    q.rect(x - 5, y + 8, 11, 1, "gold3"); q.rect(x - 4, y + 9, 9, 1, "gold2"); q.rect(x - 2, y + 10, 5, 1, "gold0")
    c.blit(q.outline())
    if brake:
        for i, j in ((0, 0), (1, 11), (0, 5)):
            c.px(i, j + 1, "fire2")
    return c


def scale():
    return {"idle": (1, [_scale(-9, 0)]), "tip": (6, [_scale(-6, 1), _scale(2, 2), _scale(12, 3, True), _scale(9, 3)])}


# --- icons ------------------------------------------------------------------------

def gadget_icons():
    out = {}

    def shrink(src, x, y, w, h):
        """Cut a window out of a full-size sprite."""
        c = Canvas(32, 32)
        c.a[:h, :w] = src.a[y:y + h, x:x + w]
        return c

    # watering can with three spouts
    c = Canvas(32, 32)
    for y in (3, 11, 19):
        b = Canvas(32, 32)
        _tube(b, [(15, 21), (10, y + 4), (6, y + 2)], 0.9, COPPER)
        _poly(b, [(6, y - 1), (6, y + 4), (3, y + 6), (2, y + 1)], "gold2"); b.line(3, y + 1, 6, y - 1, "gold3")
        c.blit(b.outline())
    b = Canvas(32, 32)
    _tube(b, [(27, 24), (30, 19), (29, 12), (24, 9), (18, 10)], 1, COPPER)
    c.blit(b.outline())
    b = Canvas(32, 32)
    _turned(b, 20, 28, _blend([6, 6.4, 7, 7.4, 7.4], 15), ("teal1", "teal2", "teal2", "teal3", "teal4"))
    c.blit(b.outline())
    c.rect(13, 18, 14, 1, "gold2"); c.rect(13, 18, 5, 1, "gold3"); c.rect(14, 13, 12, 2, "teal0"); c.rect(16, 14, 8, 1, "water3")
    for x, y in ((1, 9), (3, 11), (0, 12), (1, 18), (3, 19), (1, 26), (4, 28), (0, 29)):
        c.px(x, y, "water5"); c.px(x, y + 1, "water3")
    out["wide_can"] = c

    # an oval looking glass with a star in it
    c = Canvas(32, 32)
    b = Canvas(32, 32)
    b.rect(9, 27, 14, 3, "gold1"); b.rect(9, 27, 14, 1, "gold3"); b.ellipse(16, 14.5, 10.4, 12.8, lambda nx, ny: "gold3" if nx + ny < -0.6 else "gold2" if nx + ny < 0.6 else "gold1")
    c.blit(b.outline())
    c.ellipse(16, 14.5, 7.6, 10, lambda nx, ny: "water5" if abs(nx + ny + 0.5) < 0.18 else "water4" if ny < 0.2 else "water3")
    for r in range(4):
        for x, y in ((r, 0), (-r, 0), (0, r), (0, -r)):
            c.px(18 + x, 15 + y, "ffffff" if r < 3 else "gold3")
    out["mirror"] = c

    # the balance with a grinder burr in front
    c = Canvas(32, 32)
    c.blit(_scale(10, 3), 0, -2)
    b = Canvas(32, 32)
    for i in range(10):
        a = TAU * i / 10
        b.rect(round(24 + 5.2 * math.cos(a)) - 1, round(24 + 5.2 * math.sin(a)) - 1, 2, 2, "metal3")
    b.ellipse(24, 24, 5.4, 5.4, lambda nx, ny: "metal5" if nx + ny < -0.7 else "metal4" if nx + ny < 0.3 else "metal3")
    c.blit(b.outline())
    for i in range(6):
        a = TAU * i / 6
        c.line(24 + 2 * math.cos(a), 24 + 2 * math.sin(a), 24 + 4.4 * math.cos(a + 0.6), 24 + 4.4 * math.sin(a + 0.6), "metal1")
    c.ellipse(24, 24, 1.6, 1.6, "ink")
    out["precise_grinder"] = c

    # drying bed in the sun
    c = Canvas(32, 32)
    b = Canvas(32, 32)
    for i in range(8):
        a = TAU * i / 8 + 0.2
        b.line(23 + 5.8 * math.cos(a), 8 + 5.8 * math.sin(a), 23 + 7 * math.cos(a), 8 + 7 * math.sin(a), "gold2")
    b.ellipse(23, 8, 4.2, 4.2, lambda nx, ny: "fire3" if nx + ny < -0.4 else "gold3" if nx + ny < 0.5 else "gold2")
    c.blit(b.outline())
    b = Canvas(32, 32)
    for x in (3, 26):
        b.rect(x, 23, 3, 7, "wood2"); b.rect(x, 23, 1, 7, "wood4")
    _poly(b, [(5, 14), (27, 14), (31, 24), (1, 24)], "wood3"); b.rect(1, 23, 30, 3, "wood3"); b.rect(1, 23, 30, 1, "wood5"); b.rect(1, 25, 30, 1, "wood1"); b.rect(5, 14, 22, 1, "wood5")
    c.blit(b.outline())
    _poly(c, [(7, 16), (25, 16), (28, 22), (4, 22)], "cream2")
    rnd = random.Random(4)
    for y in (16, 18, 20):
        for x in range(8 - (y - 16) // 2, 24 + (y - 16) // 2, 3):
            i = x + rnd.randrange(2); c.rect(i, y, 2, 2, rnd.choice(("red2", "amber3", "red2"))); c.px(i, y, "amber5")
    out["second_bed"] = c

    # freshly dug row, seedling and spade
    c = Canvas(32, 32)
    b = Canvas(32, 32)
    b.ellipse(15, 25, 14, 5, "dirt0"); b.ellipse(15, 23, 13, 4, "wood2")
    for i in range(5):
        b.ellipse(5 + i * 5, 23 - i % 2, 3, 2.6, lambda nx, ny: "dirt2" if ny + nx < -0.4 else "dirt0" if ny < 0.4 else "wood1")
    c.blit(b.outline())
    s = Canvas(32, 32)
    s.line(10, 21, 10, 12, "leaf3"); s.line(11, 21, 11, 13, "leaf2")
    s.ellipse(6, 10, 3.6, 2.4, lambda nx, ny: "leaf5" if ny < -0.1 else "leaf4"); s.ellipse(15, 9, 3.8, 2.6, lambda nx, ny: "leaf4" if ny < 0.1 else "leaf3"); s.ellipse(10, 6, 2, 3, "leaf5")
    c.blit(s.outline())
    s = Canvas(32, 32)
    _tube(s, [(28, 5), (24, 17)], 1.1, TIMBER); _tube(s, [(25, 3), (31, 5)], 1.1, ("red1", "red2", "red3"))
    _poly(s, [(20, 16), (28, 18), (26, 25), (22, 28), (19, 23)], lambda x, y: "metal5" if x < 21 else "metal4" if x < 24 else "metal2")
    c.blit(s.outline())
    c.ellipse(21, 27, 4, 1.8, "dirt1"); c.rect(19, 26, 2, 1, "dirt3")
    out["field_row"] = c

    c = Canvas(32, 32)
    s = _sprinkler(0.02, 0.1)
    c.blit(shrink(s, 0, 2, 28, 32), 2, -1); c.a[27:] = 0
    b = Canvas(32, 32); b.ellipse(16, 27, 9, 3, "leaf3"); b.ellipse(15, 26, 7, 1.8, "leaf4")
    c2 = Canvas(32, 32); c2.blit(b.outline()); c2.blit(c)
    out["sprinkler"] = c2

    c = Canvas(32, 32)
    b = Canvas(32, 32)
    b.rect(1, 25, 30, 4, "wood3"); b.rect(1, 25, 30, 1, "cream2"); b.rect(1, 28, 30, 1, "wood1")
    c.blit(b.outline())
    s = _beetle(0); s.a[:, :, 3] = (s.a[:, :, 3] == 255) * 255
    c.blit(s, 0, 1)
    for x in range(2, 30, 4):
        c.px(x, 26, "amber3")
    out["auto_rake"] = c

    # bucket ladder: up from the crate, over the wheel, out at the top right
    c = Canvas(32, 32)
    b = Canvas(32, 32); b.rect(20, 9, 3, 21, "wood3"); b.rect(20, 9, 1, 21, "wood5"); b.rect(17, 29, 10, 2, "wood3"); b.rect(17, 29, 10, 1, "wood5"); _tube(b, [(8, 28), (21, 9)], 1.1, TIMBER); c.blit(b.outline())
    b = Canvas(32, 32); _poly(b, [(23, 14), (32, 17), (32, 21), (23, 18)], "metal3"); b.line(23, 14, 31, 17, "metal5"); c.blit(b.outline())
    b = Canvas(32, 32); _wheel(b, 21, 9, 3.2, 0, BRASS); c.blit(b.outline())
    h = math.atan2(-19, 13)
    _bucket(c, 7, 22, h, True); _bucket(c, 14, 11, h, True); _bucket(c, 24, 6, 0.5, False)
    for x, y in ((28, 7), (28, 13), (24, 13)):
        b = Canvas(32, 32); _cherry(b, x, y); c.blit(b.outline())
    b = Canvas(32, 32)
    for i in range(6):
        _cherry(b, 2 + i * 2, 23 - i % 2)
    b.rect(1, 25, 15, 6, "wood3"); b.rect(1, 25, 15, 1, "wood5"); b.rect(1, 28, 15, 1, "wood1")
    c.blit(b.outline())
    out["auto_mill"] = c

    # balloon over a lever and vent
    c = Canvas(32, 32)
    _envelope(c, 13, 9, 7.6, 7.6)
    b = Canvas(32, 32); b.rect(10, 20, 7, 3, "amber2"); b.rect(10, 20, 7, 1, "amber5"); c.blit(b.outline())
    for i in range(12):
        c.px(17 + i * 0.95, 21 + i * 0.35, "metal5" if i % 2 else "metal1"); c.px(17 + i * 0.95, 22 + i * 0.35, "ink")
    b = Canvas(32, 32); b.rect(4, 28, 9, 4, "iron2"); b.rect(4, 28, 2, 4, "iron4"); b.rect(3, 29, 11, 1, "gold2"); c.blit(b.outline())
    b = Canvas(32, 32); _tube(b, [(16, 27), (28, 25)], 0.9, BRASS); _tube(b, [(3, 24), (15, 27)], 0.9, ("red1", "red2", "red3")); c.blit(b.outline())
    c.rect(15, 26, 2, 2, "gold3")
    out["auto_roaster"] = c
    from bench import bench_icons
    out |= bench_icons()
    return {k: (1, [v]) for k, v in out.items()}


# --- wares ------------------------------------------------------------------------

GLAZES = {  # dark -> light
    0: {0: ("6e3b28", "96573a", "b9754a", "d69a68", "ecbd8c"), 1: ("a04a6a", "c9678a", "e58aa6", "f3abbd", "fbd0d6"), 2: ("2f5f8f", "4583b4", "69a8d0", "93c8e4", "c4e6f2"), 3: ("b8741f", "dd9c2b", "f2be3e", "fbd860", "fff0a0")},
    1: {0: ("a9b0c4", "cdd3de", "eceef0", "ffffff", "ffffff"), 1: ("c9678a", "ec92ac", "f5adc0", "fac6d2", "fde4ea"), 2: ("5d9cc8", "80bbe2", "9ed2f0", "bce3f8", "ddf3fd"), 3: ("e0a52e", "f6c93c", "ffdb5a", "ffe985", "fff6c0")},
}


def wares():
    out = []
    shapes = ([4.5, 4.4, 4.1, 3.8, 3.6, 3.3, 2.8, 2.2, 2.6], [4.2] * 10 + [3.6], [6.3, 6.3, 6.1, 5.7, 5.0, 4.0, 2.8, 3.0])
    for shape, rows in enumerate(shapes):
        for body in range(2):
            for glaze in range(4):
                bare, coat = GLAZES[body][0], GLAZES[body][glaze]
                cx = (7.5, 6.5, 7.5)[shape]
                b = Canvas(16, 16)
                base = 14
                top = base - len(rows) + 1
                if shape == 1:  # handle
                    for x, y in ((11, top + 2), (12, top + 2), (13, top + 3), (13, top + 4), (13, top + 5), (12, top + 6), (11, top + 7)):
                        b.px(x, y, coat[2] if y < top + 4 else coat[1])
                foot = len(rows) - 2

                def cols(j):
                    return bare if j >= foot else coat
                _turned(b, cx, base, rows, cols)
                half = rows[0]
                # mouth: pale inside, dark towards the lit side
                b.ellipse(cx, top, half, 1.7 if shape != 2 else 2.2, bare[3] if body == 0 else "ffffff")
                b.ellipse(cx, top + 0.2, half - 1.1, 1.0 if shape != 2 else 1.4, bare[0] if body == 0 else "cdd3de" if glaze == 0 else coat[1])
                b.outline("ink" if body == 0 else "4a4560")
                if glaze and body == 0:  # runs of glaze over the raw clay
                    for x, d in ((cx - 2, 1), (cx + 1, 1)):
                        b.px(x, top + foot, coat[1 if x > cx else 2])
                if glaze == 0 and body == 0:  # throwing lines
                    for x in range(int(cx - rows[4]) + 1, int(cx + rows[4])):
                        b.px(x, top + 4, "ecd0a8")
                if glaze == 0 and body == 1:  # thin blue line under the lip
                    for x in range(int(cx - rows[3]) + 1, int(cx + rows[3]) + 1):
                        b.px(x, top + 3, "8cb8e4")
                hx = math.ceil(cx - rows[3]) + 1
                if body == 1:
                    b.rect(hx, top + 3, 1, 3, "ffffff"); b.px(hx + 1, top + 3, "ffffff")
                    b.px(cx + rows[4] - 1, top + 5 - (shape == 2), "ffffff")
                else:
                    b.px(hx, top + 3, coat[4]); b.px(hx, top + 4 - (shape == 2) * 0, coat[4])
                out.append(b)
    return {"wares": (1, out)}


def sky_lantern():
    frames = []
    for f in range(6):
        a = TAU * f / 6
        c = Canvas(18, 26)
        s = 0.7 * math.sin(a)
        glow = 0.5 + 0.5 * math.sin(a * 2 + 1)
        for y in range(26):
            for x in range(18):
                d = math.hypot(x - 8.5, (y - 14) * 0.8) / 10
                if d < 1:
                    c.px(x, y, "ffb84a", int((1 - d) * (90 + 30 * glow) // 18 * 18))
        b = Canvas(18, 26)
        for y in range(3, 20):
            k = (y - 3) / 16
            half = 6.3 * math.sin(min(1, k * 2.4 + 0.24) * math.pi / 2) - 2.4 * max(0, k - 0.4) / 0.6
            for x in range(math.ceil(8.5 - half), math.floor(8.5 + half) + 1):
                heat = math.hypot((x - 8.5 - s) / 5.5, (y - 18) / (11 + 2 * glow))
                col = "fff6c2" if heat < 0.45 else "ffe08a" if heat < 0.75 else "fbb84e" if heat < 1.05 else "ee8a3a" if heat < 1.35 else "d9632f"
                if x == math.ceil(8.5 - half) and y > 4:
                    col = "ffd98a"
                b.px(x + round(s * (1 - k) * 0.8), y, col)
        for y in range(5, 19):  # bamboo ribs behind the paper
            for d in (-3, 3):
                x = round(8.5 + d * (1 - 0.35 * max(0, y - 9) / 10) - (d > 0) * 0.5 + s * (1 - (y - 3) / 16) * 0.8)
                if b.a[y, x, 3] and y % 3:
                    b.px(x, y, "f2a04a" if y < 12 else "fbc866")
        c.blit(b.outline("7a2f2a"))
        c.rect(4, 20, 10, 1, "7a2f2a"); c.rect(5, 20, 8, 1, "c4804a")
        c.rect(8, 20, 2, 2, "ffd34d"); c.px(8 + (f % 2), 19, "ffffff"); c.px(8, 22, "f58a25"); c.px(9, 22, "f58a25")
        c.px(8 + round(s), 24, "ffd34d", 150)
        frames.append(c)
    return {"glow": (6, frames)}


# --- close-up of the potter's wheel ------------------------------------------------------

BRICK = ("2a1a24", "3b2129", "502c30", "6b3a36", "8a4a3c", "a85f48", "c47c5a")
DARKWOOD = ("22151d", "321d23", RAMPS["wood"][0], "553026", RAMPS["wood"][1], "82492f", RAMPS["wood"][2], "ae6c41", RAMPS["wood"][3], "d39657", RAMPS["wood"][4])


def _pick(cols, t):
    return cols[max(0, min(len(cols) - 1, int(t * len(cols))))]


def _wall_light(x, y):
    """Window on the left, oil lamp on the right, a quiet dark niche in the middle."""
    left = max(0, 1 - math.hypot(x - 72, (y - 78) * 0.9) / 190)
    lamp = max(0, 1 - math.hypot(x - 418, (y - 62) * 1.1) / 130)
    calm = max(0, 1 - ((x - 240) / 112) ** 4) if abs(x - 240) < 112 else 0
    return max(0.06, (0.18 + 0.55 * left + 0.55 * lamp) * (1 - 0.72 * calm))


def _bricks(c, x0, y0, x1, y1, light):
    rnd = random.Random(12)
    for row, y in enumerate(range(y0, y1, 11)):
        for x in range(x0 - 24 + (row % 2) * 12, x1, 24):
            t = light(x + 12, y + 5) + rnd.uniform(-0.05, 0.05)
            for j in range(11):
                for i in range(24):
                    if not (x0 <= x + i < x1 and y + j < y1):
                        continue
                    d = -0.17 if j == 10 or i == 23 else 0.10 if j == 0 or i == 0 else -0.06 if j >= 8 else 0
                    if d == -0.17:
                        c.px(x + i, y + j, _pick(BRICK, max(0, t * 0.55)))
                    else:
                        c.px(x + i, y + j, _pick(BRICK, t + d * (0.4 + t)))
            if rnd.random() < 0.5:
                c.rect(max(x0, x + 4 + rnd.randrange(10)), min(y1 - 1, y + 3 + rnd.randrange(4)), 4, 1, _pick(BRICK, t - 0.1)) if x > x0 and x + 20 < x1 else None


def _timber(c, x, y, w, h, t, vertical, seed=1):
    rnd = random.Random(seed)
    for j in range(h):
        for i in range(w):
            across, k = (i, w) if vertical else (j, h)
            d = 0.22 if across == 0 else 0.1 if across < 3 else -0.22 if across >= k - 2 else -0.08 if across > k * 0.7 else 0
            c.px(x + i, y + j, _pick(DARKWOOD, t(x + i, y + j) + d))
    for _ in range((w * h) // 90):
        i, j, n = rnd.randrange(2, max(3, w - 3)), rnd.randrange(2, max(3, h - 3)), rnd.randrange(5, 16)
        for q in range(n):
            a, b = (i, j + q) if vertical else (i + q, j)
            if a < w - 2 and b < h - 1:
                c.px(x + a, y + b, _pick(DARKWOOD, t(x + a, y + b) - 0.12))
    if vertical:
        c.rect(x - 1, y, 1, h, "ink"); c.rect(x + w, y, 1, h, "ink")
    else:
        c.rect(x, y - 1, w, 1, "ink"); c.rect(x, y + h, w, 1, "ink")


POTS = {  # half widths, top to bottom
    "vase": [5, 3.4, 4, 8, 10, 9, 6, 5], "jug": [6, 5, 7, 9, 9, 7, 6], "bowl": [13, 13, 11.5, 8, 5, 5.5], "jar": [7, 6, 9, 10, 10, 9, 7],
    "bottle": [2.6, 2.4, 2.4, 6, 8, 8, 7, 6], "cup": [5.5, 5.5, 5.5, 5, 4],
}
SLIPS = {
    "clay": ("7a4b35", "9c6643", "b98253", "cf9d68", "efcf9f"), "teal": ("173a45", "1f5a60", "2f8580", "5eb59a", "b0e2c0"), "rose": ("6b2f52", "a04a72", "d2749a", "f0a3bb", "fbd0d6"),
    "sky": ("26345c", "3d5a94", "6b94c9", "9fc0e0", "dfe8ee"), "sun": ("8a4a26", "c07f2e", "efb845", "ffe58a", "fff6c2"), "white": ("8a7f92", "b9b2bc", "e0dcd8", "f6f0e6", "ffffff"),
}


def _shelf_pot(c, x, base, kind, h, slip, foot=True):
    b = Canvas(c.w, c.h)
    rows = _blend(POTS[kind], h)
    raw = SLIPS["clay"]
    _turned(b, x, base, rows, lambda j: raw if foot and slip != "clay" and j > h - max(3, h // 5) + (1 if (j * 7) % 3 else 0) else SLIPS[slip], (SLIPS[slip][3], "ink"))
    g = Canvas(c.w, c.h)  # keep the outline pass cheap
    x0, x1, y0, y1 = max(0, int(x - 18)), min(c.w, int(x + 19)), max(0, base - h - 6), min(c.h, base + 4)
    g = Canvas(x1 - x0, y1 - y0); g.a = b.a[y0:y1, x0:x1].copy()
    c.blit(g.outline(), x0, y0)
    k = int(h * 0.45)
    c.rect(int(x - rows[k] * 0.62), base - h + 1 + k, 2, max(2, h // 6), SLIPS[slip][4])


def wheel_scene():
    c = Canvas(480, 270)
    _bricks(c, 0, 14, 480, 182, _wall_light)
    wood = lambda x, y: 0.12 + 0.9 * _wall_light(x, y)
    # window with an evening garden
    c.rect(20, 28, 104, 88, "ink"); _timber(c, 22, 30, 100, 84, lambda x, y: 0.72, True, 3)
    c.rect(29, 37, 86, 70, "ink")
    for y in range(38, 106):
        for x in range(30, 114):
            k = (y - 38) / 68
            c.px(x, y, _pick(("ffe9a8", "ffdf94", "fdd07f", "f9bd70", "f3a868"), k + ((x + y) % 2) * 0.03))
    for i, (x, y, r, col) in enumerate(((36, 102, 17, "8fae5c"), (62, 108, 20, "7a9f55"), (96, 100, 20, "8fae5c"), (112, 106, 15, "6a9150"), (48, 110, 14, "5a8249"), (84, 112, 14, "5a8249"))):
        for j in range(-r, r):
            for q in range(-r, r):
                if q * q + j * j * 1.4 < r * r - (q * 7 + j * 5) % 11 * 3 and 30 <= x + q < 114 and 38 <= y + j < 106:
                    c.px(x + q, y + j, col)
    c.ellipse(50, 56, 9, 9, "fff6c2")
    c.rect(70, 37, 4, 70, "wood2"); c.rect(70, 37, 1, 70, "wood4"); c.rect(29, 70, 86, 4, "wood2"); c.rect(29, 70, 86, 1, "wood4")
    for i in range(24):
        c.px(33 + i, 66 - i, "fff6c2"); c.px(34 + i, 66 - i, "fff6c2"); c.px(78 + i, 66 - i, "fff6c2")
    _timber(c, 14, 114, 118, 8, lambda x, y: 0.82, False, 4)
    _shelf_pot(c, 34, 113, "cup", 14, "teal"); _shelf_pot(c, 108, 113, "jug", 22, "sun")
    for x, y, col in ((30, 96, "leaf3"), (34, 92, "leaf4"), (38, 95, "leaf3"), (33, 98, "leaf4"), (37, 99, "leaf2")):
        c.ellipse(x, y, 3.4, 2.6, "leaf0"); c.ellipse(x, y, 2.6, 1.8, col)
    # posts and lintel around the dark niche
    _timber(c, 0, 0, 480, 15, wood, False, 5)
    _timber(c, 140, 14, 13, 166, wood, True, 6); _timber(c, 327, 14, 13, 166, wood, True, 7)
    for side in (0, 1):
        for i in range(24):
            for j in range(7):
                x = 153 + i if side == 0 else 326 - i
                y = 38 - i + j
                if y > 14:
                    c.px(x, y, _pick(DARKWOOD, wood(x, y) + (0.2 if j == 0 else -0.15 if j == 6 else 0)))
    # shelves with finished pots
    for y in (78, 136):
        c.rect(346, y + 9, 126, 4, "2a1a24")
        for x in (358, 454):
            for i in range(9):
                c.rect(x, y + 8 + i, max(1, 7 - i), 1, _pick(DARKWOOD, wood(x, y) - 0.1))
        _timber(c, 344, y, 132, 8, lambda x, y: wood(x, y) + 0.12, False, y)
    for x, kind, h, slip in ((358, "vase", 34, "teal"), (384, "jug", 24, "clay"), (446, "jar", 28, "rose"), (467, "cup", 14, "white")):
        _shelf_pot(c, x, 77, kind, h, slip)
    for x, kind, h, slip in ((363, "bowl", 15, "sky"), (389, "bottle", 32, "white"), (410, "cup", 13, "clay"), (425, "cup", 13, "sun"), (450, "bowl", 13, "clay"), (450, "bowl", 13, "teal")):
        _shelf_pot(c, x, 135 - (12 if slip == "teal" and kind == "bowl" else 0), kind, h, slip)
    # oil lamp
    l = Canvas(40, 50)
    l.rect(12, 38, 16, 5, "gold1"); l.rect(12, 38, 16, 1, "gold3"); l.rect(15, 34, 10, 4, "gold2"); l.rect(16, 6, 8, 3, "gold1")
    l.ellipse(19.5, 23, 8, 11, lambda nx, ny: "fff6c2" if nx * nx + (ny - 0.2) ** 2 < 0.35 else "ffe58a" if nx * nx + (ny - 0.2) ** 2 < 0.75 else "f7c65c")
    c.blit(l.outline(), 398, 34)
    c.rect(416, 54, 3, 8, "ffffff"); c.rect(417, 51, 1, 3, "ffffff"); c.rect(411, 50, 1, 8, "ffffff")
    # bench top, planks closer together at the back
    def table(x, y):
        left = max(0, 1 - math.hypot(x - 60, (y - 170) * 1.2) / 260)
        right = max(0, 1 - math.hypot(x - 430, (y - 180) * 1.2) / 200)
        mid = max(0, 1 - ((x - 240) / 150) ** 2 - ((y - 205) / 50) ** 2)
        return 0.36 + 0.36 * left + 0.26 * right - 0.16 * mid
    rnd = random.Random(8)
    edges = [180, 191, 205, 222, 243, 270]
    c.rect(0, 178, 480, 2, "ink")
    for a, b in zip(edges, edges[1:]):
        joints = sorted(rnd.randrange(480) for _ in range(2))
        tone = rnd.uniform(-0.04, 0.04)
        for y in range(a, b):
            for x in range(480):
                c.px(x, y, _pick(DARKWOOD, table(x // 6 * 6, y) + tone + (0.13 if y == a else 0) - (0.3 if y == b - 1 and b < 270 else 0) - (0.2 if x in joints else 0)))
        for _ in range(16):
            x, y, n = rnd.randrange(470), rnd.randrange(a + 2, b - 1), rnd.randrange(14, 60)
            for i in range(n):
                if x + i < 480:
                    c.px(x + i, y + round(math.sin(i * 0.12)) * (b - a > 16), _pick(DARKWOOD, table(x + i, y) + tone - 0.09))
    # splash pan
    s = Canvas(480, 270)
    s.ellipse(240, 222, 104, 31, "teal1"); s.ellipse(240, 217, 104, 31, lambda nx, ny: "teal3" if nx < -0.3 else "teal2")
    s.ellipse(240, 217, 99, 28.4, "ink"); s.ellipse(240, 218, 98, 27.4, lambda nx, ny: "teal0" if ny < -0.35 else "teal1")
    s.outline(); c.blit(s)
    for x, y, rx, ry in ((172, 224, 11, 3), (198, 236, 16, 3), (282, 238, 18, 3), (312, 226, 9, 2.6), (240, 241, 12, 2)):
        c.ellipse(x, y, rx, ry, "dirt0"); c.ellipse(x - 1, y - 0.6, rx - 3, max(1, ry - 1.4), "dirt1")
    # stone wheel head
    c.ellipse(240, 226, 62, 12, "101820")
    w = Canvas(480, 270)
    w.rect(230, 216, 20, 16, "iron2")
    for j in range(10, -1, -1):
        w.ellipse(240, 205 + j, 65, 16.5, lambda nx, ny: "stone4" if nx < -0.72 and j < 9 else "stone3" if nx < -0.35 and j < 9 else "stone2" if nx < 0.45 and j < 9 else "stone1")
    w.ellipse(240, 205, 65, 16.5, lambda nx, ny: "stone5" if nx * nx + ny * ny > 0.94 and ny + nx < 0 else "stone3" if nx * nx + ny * ny > 0.94 else "stone4" if nx * 0.8 + ny * 0.4 < -0.45 else "stone3")
    c.blit(w.outline())
    for q in (0.86, 0.62, 0.38):
        for d in range(0, 720):
            a = math.radians(d / 2)
            c.px(240 + 65 * q * math.cos(a), 205 + 16.5 * q * math.sin(a), "stone2" if math.sin(a) + math.cos(a) < 0.4 else "stone4")
    for d in range(100, 200):  # a smear of slip
        a = math.radians(d)
        for q in range(4):
            c.px(240 + (49 + q) * math.cos(a), 205 + (12.4 + q * 0.3) * math.sin(a), "dirt3" if q < 3 else "dirt2")
    _bench_props(c)
    return {"scene": (1, [c])}


def _bench_props(c):
    def layer(draw, x, y, w, h):
        l = Canvas(w, h); draw(l); c.blit(l.outline(), x, y)

    def drop(x, y, rx, ry):
        s = Canvas(480, 270); s.ellipse(x, y, rx, ry, "1a1020"); s.a[s.a[:, :, 3] > 0, 3] = 110; c.blit(s)
    # water bowl
    drop(82, 243, 46, 11)

    def bowl(l):
        rows = _blend([40, 39, 35, 28, 20, 18], 32)
        _turned(l, 44, 48, rows, lambda j: SLIPS["clay"] if j > 26 else SLIPS["sky"])
        l.ellipse(44, 16, 41, 11, "9fc0e0"); l.ellipse(44, 16.6, 37.5, 9, "26345c"); l.ellipse(44, 18.6, 34, 7, lambda nx, ny: "water4" if ny > 0.35 and nx < 0.3 else "water3" if nx - ny < 0.3 else "water2")
    layer(bowl, 32, 194, 90, 52)
    c.rect(52, 211, 16, 1, "water5"); c.rect(58, 213, 9, 1, "water5"); c.rect(86, 216, 12, 1, "water5"); c.rect(48, 220, 3, 7, "ffffff"); c.rect(53, 226, 2, 5, "ffffff")
    # sponge
    drop(140, 259, 26, 6)

    def sponge(l):
        _poly(l, [(4, 9), (12, 3), (42, 2), (47, 8), (46, 19), (38, 24), (7, 23), (3, 17)], lambda x, y: "gold3" if y < 11 - x * 0.03 else "gold2" if y < 18 else "gold1")
        rnd = random.Random(5)
        for _ in range(26):
            x, y = rnd.randrange(6, 43), rnd.randrange(4, 22)
            l.rect(x, y, 2, 1, "gold1" if y < 17 else "gold0")
    layer(sponge, 116, 236, 52, 28)
    # jar of tools
    drop(428, 218, 26, 7)

    def tools(l):
        _tube(l, [(24, 44), (12, 6)], 1.6, TIMBER); l.ellipse(11, 5, 4, 5, "metal4"); l.ellipse(11, 5, 2, 3, "ink")
        _tube(l, [(28, 44), (27, 10)], 1.6, ("red1", "red2", "red3")); _poly(l, [(23, 11), (31, 11), (29, 0), (25, 0)], "wood5"); l.rect(24, 9, 6, 3, "metal3")
        _tube(l, [(32, 44), (43, 9)], 2, TIMBER); _poly(l, [(39, 12), (46, 14), (49, 2), (44, 1)], "wood4")
        _tube(l, [(35, 44), (50, 20)], 1.2, ("metal1", "metal3", "metal4"))
    layer(tools, 398, 148, 54, 48)

    def jar(l):
        _turned(l, 20, 40, _blend([17, 16, 18, 19, 18, 16], 32), lambda j: SLIPS["clay"] if j > 24 + (j % 2) else SLIPS["rose"], ("f0a3bb", "ink"))
    layer(jar, 408, 180, 40, 44)
    c.rect(414, 194, 3, 10, "fbd0d6")
    # cutting wire, wooden rib, needle
    drop(385, 249, 40, 7)
    for i in range(70):
        c.px(352 + i, 240 + 7 * math.sin(i / 70 * math.pi * 1.5), "metal4"); c.px(352 + i, 241 + 7 * math.sin(i / 70 * math.pi * 1.5), "iron0")
    for x, y in ((347, 234), (420, 228)):
        layer(lambda l: _tube(l, [(4, 4), (6, 16)], 2.6, TIMBER), x, y, 12, 21)

    def rib(l):
        _poly(l, [(2, 14), (8, 4), (22, 1), (38, 4), (44, 13), (40, 17), (22, 19), (6, 18)], lambda x, y: "wood5" if y < 8 else "wood4" if y < 14 else "wood3")
        l.ellipse(34, 9, 2.4, 2.4, "ink")
    layer(rib, 366, 246, 48, 22)
    # lump of clay under a cloth
    drop(458, 258, 30, 8)

    def lump(l):
        l.ellipse(26, 22, 24, 18, lambda nx, ny: _pick(SLIPS["clay"], 0.62 - 0.35 * nx - 0.4 * ny))
        l.rect(0, 34, 56, 8, "ink"); l.a[34:] = 0
    layer(lump, 434, 224, 56, 44)


# --- close-up of the carpenter's bench ------------------------------------------------------

def _shaving(c, x, y, r, turn):
    """A curl of planed wood: a ribbon wound into two or three loose loops."""
    s = Canvas(int(r * 5) + 8, int(r * 5) + 8)
    m = s.w / 2
    loops = 2 + int(turn * 10) % 2 * 0.6
    ca, sa = math.cos(turn), math.sin(turn) * 0.6
    n = int(60 * loops)
    for front in (False, True):
        for i in range(n):
            k = i / n
            a = k * loops * TAU
            if (math.sin(a) > -0.15) != front:
                continue
            q = r * (0.62 + 0.3 * k)
            along = (k - 0.5) * r * 2.6
            px_, py_ = m + along * ca - q * math.cos(a) * sa * 0.9 + q * math.sin(a) * 0.25, m + along * sa + q * math.cos(a) * 0.8
            for d in range(3):
                lit = math.cos(a) < 0.2
                s.px(px_ + d * ca, py_ + d * sa * 0.8, ("cream4" if lit and d == 0 else "cream3" if lit else "wood5") if front else ("wood3" if d else "wood4"))
    c.blit(s.outline("wood1"), round(x - m), round(y - m))


def bench_scene():
    c = Canvas(480, 270)
    # wall with a tool rack
    for x in range(480):
        plank = x // 40
        t = 0.24 + 0.16 * max(0, 1 - abs(x - 110) / 220) + (plank * 7 % 3) * 0.025
        for y in range(46):
            c.px(x, y, _pick(DARKWOOD, t - (0.16 if x % 40 == 39 else 0) + (0.07 if x % 40 == 0 else 0) - 0.1 * (y > 36)))
    _timber(c, 0, 8, 480, 7, lambda x, y: 0.55 - 0.0004 * x, False, 2)

    def layer(draw, x, y, w, h, ink="ink"):
        l = Canvas(w, h); draw(l); c.blit(l.outline(ink), x, y)

    def drop(pts, alpha=90):
        s = Canvas(480, 270); _poly(s, pts, "1a1020"); s.a[s.a[:, :, 3] > 0, 3] = alpha; c.blit(s)

    def saw(l):
        _poly(l, [(2, 3), (74, 9), (74, 15), (2, 21)], lambda x, y: "metal4" if y < 9 else "metal3" if y < 14 else "metal2")
        for i in range(2, 74, 3):
            l.px(i, 21 - i * 0.08, "metal4")
        _poly(l, [(70, 4), (92, 2), (96, 12), (88, 23), (72, 20)], lambda x, y: "wood4" if x + y < 90 else "wood3"); l.ellipse(82, 12, 5, 4, "ink")
    layer(saw, 34, 13, 100, 27)
    for i, (x, h, pal) in enumerate(((166, 16, ("red1", "red2", "red3")), (182, 18, TIMBER), (198, 15, ("teal1", "teal2", "teal3")), (214, 19, TIMBER))):
        layer(lambda l: (_tube(l, [(6, 3), (6, 11)], 2.6, pal), l.rect(5, 13, 3, h - 6, "metal4"), l.rect(7, 13, 1, h - 6, "metal2")), x, 9, 13, 34)

    def square(l):
        l.rect(2, 2, 5, 22, "wood3"); l.rect(2, 2, 1, 22, "wood5"); l.rect(7, 3, 34, 5, "metal3"); l.rect(7, 3, 34, 1, "metal5")
        for i in range(10, 40, 4):
            l.rect(i, 5, 1, 2, "metal1")
    layer(square, 262, 12, 44, 28)
    layer(lambda l: (l.ellipse(13, 13, 11, 11, "gold1"), l.ellipse(13, 12, 10.4, 10, "gold2"), l.ellipse(13, 13, 5, 5, "ink"), l.rect(4, 9, 3, 3, "gold3")), 336, 10, 28, 28)
    layer(lambda l: (_tube(l, [(3, 6), (40, 9), (54, 6)], 1.6, ("metal1", "metal3", "metal4")), _tube(l, [(54, 6), (62, 12)], 3, TIMBER)), 392, 14, 68, 20)
    # bench top
    def light(x, y):
        return 0.60 + 0.16 * max(0, 1 - math.hypot(x - 90, y - 70) / 300) - 0.10 * max(0, (x - 260) / 220) - 0.07 * max(0, (y - 190) / 80)
    rnd = random.Random(21)
    edges = [44, 72, 104, 140, 180, 224, 270]
    for a, b in zip(edges, edges[1:]):
        tone = rnd.uniform(-0.035, 0.035)
        joint = rnd.randrange(60, 420)
        for y in range(a, b):
            for x in range(480):
                c.px(x, y, _pick(DARKWOOD, light(x // 8 * 8, y) + tone + (0.09 if y == a else 0) - (0.34 if y == b - 1 else 0.06 if y == b - 2 else 0) - (0.22 if x == joint else 0)))
        for _ in range(20):
            x, y, n, w = rnd.randrange(-20, 470), rnd.randrange(a + 3, b - 3), rnd.randrange(24, 90), rnd.uniform(0, 6)
            for i in range(n):
                if 0 <= x + i < 480:
                    c.px(x + i, y + round(1.2 * math.sin(i * 0.06 + w)), _pick(DARKWOOD, light(x + i, y) + tone - 0.10))
    c.rect(0, 43, 480, 1, "ink"); c.rect(0, 44, 480, 2, "wood5")
    # the board to nail
    drop([(66, 128), (430, 128), (430, 180), (66, 180)])
    b = Canvas(480, 270)
    b.rect(60, 120, 360, 46, "wood5"); b.rect(60, 120, 360, 2, "cream3"); b.rect(60, 164, 360, 2, "wood4"); b.rect(60, 166, 360, 7, "wood3"); b.rect(60, 166, 360, 1, "wood4"); b.rect(60, 172, 360, 1, "wood2")
    rnd = random.Random(4)
    for _ in range(26):
        x, y, n, w = rnd.randrange(62, 400), rnd.randrange(125, 162), rnd.randrange(30, 110), rnd.uniform(0, 6)
        for i in range(n):
            if x + i < 419:
                b.px(x + i, y + round(1.4 * math.sin(i * 0.05 + w)), "ecc583" if y % 2 else "fbe3ae")
    for x, y in ((148, 134), (331, 152)):
        for q, col in ((7, "ecc583"), (4.6, "f6d596"), (3.2, "e3ab68"), (1.5, "c4804a")):
            b.ellipse(x, y, q * 1.6, q * 0.7, col)
    b.rect(419, 121, 1, 45, "wood4")
    c.blit(b.outline())
    # clamps at both ends
    for x in (62, 396):
        drop([(x + 6, 112), (x + 24, 112), (x + 24, 192), (x + 6, 192)], 70)

        def clamp(l):
            l.rect(3, 6, 16, 9, "iron3"); l.rect(3, 6, 16, 2, "iron4"); l.rect(3, 13, 16, 2, "iron1")
            l.rect(7, 13, 8, 46, "iron2"); l.rect(7, 13, 2, 46, "iron4"); l.rect(13, 13, 2, 46, "iron1")
            l.rect(2, 56, 18, 8, "iron3"); l.rect(2, 56, 18, 2, "iron4"); l.rect(2, 62, 18, 2, "iron1")
            for i in range(4):
                l.rect(9, 64 + i * 3, 4, 2, "metal4"); l.rect(9, 66 + i * 3, 4, 1, "metal1")
            _tube(l, [(2, 78), (20, 78)], 2.6, ("red1", "red2", "red3"))
        layer(clamp, x, 104, 24, 84)
    # plane, top right
    drop([(338, 92), (452, 92), (448, 106), (344, 106)])

    def plane(l):
        _poly(l, [(2, 30), (6, 18), (96, 16), (106, 20), (106, 32), (4, 34)], lambda x, y: "wood4" if y < 22 else "wood3" if y < 29 else "wood2")
        l.rect(4, 33, 102, 2, "metal3")
        _poly(l, [(42, 20), (56, 2), (62, 4), (54, 22)], lambda x, y: "metal4" if x < 54 else "metal2")
        l.ellipse(88, 12, 5, 6, lambda nx, ny: _pick(TIMBER, 0.6 - 0.4 * nx - 0.4 * ny)); _tube(l, [(26, 20), (22, 9), (17, 6)], 3.6, TIMBER)
        l.rect(44, 20, 14, 2, "ink")
    layer(plane, 340, 62, 110, 40)
    _shaving(c, 398, 66, 8, 0.5); _shaving(c, 330, 104, 7, 2.2)
    # try square lying top left is replaced by offcuts
    drop([(36, 84), (100, 84), (100, 102), (40, 102)], 70)
    layer(lambda l: (_poly(l, [(2, 6), (56, 2), (58, 14), (4, 18)], "wood5"), _poly(l, [(4, 17), (58, 13), (58, 18), (4, 23)], "wood3"), l.line(6, 9, 52, 6, "e3ab68"), l.line(8, 14, 50, 11, "e3ab68")), 34, 72, 62, 28)
    layer(lambda l: (_poly(l, [(2, 3), (26, 9), (22, 20), (0, 14)], "wood4"), _poly(l, [(0, 14), (22, 20), (22, 24), (0, 18)], "wood2")), 104, 78, 30, 28)
    # plan of a chair on blue paper
    drop([(26, 204), (176, 196), (186, 264), (34, 270)], 80)

    def plan(l):
        paper = lambda x, y: "34508a" if (x + y * 3) % 97 < 2 else "3d5a94"
        _poly(l, [(4, 8), (146, 2), (154, 66), (10, 72)], paper)
        g = Canvas(160, 76)
        for i in range(12, 150, 12):
            g.line(i, 2, i + 7, 74, "4b6ba6")
        for j in range(16, 76, 11):
            g.line(2, j, 156, j - 6, "4b6ba6")
        g.a[l.a[:, :, 3] == 0] = 0
        l.blit(g)
        w = "dfe8ee"
        for x0, y0, x1, y1 in ((30, 16, 34, 62), (56, 15, 60, 40), (30, 16, 56, 15), (31, 24, 57, 23), (32, 41, 60, 40), (33, 46, 60, 45), (60, 40, 62, 61), (60, 40, 72, 47), (72, 47, 73, 65), (32, 41, 44, 48), (44, 48, 72, 47), (44, 48, 45, 66), (44, 52, 72, 51)):
            l.line(x0, y0, x1, y1, w)
        l.line(22, 17, 25, 62, "ffe58a"); l.line(20, 17, 25, 17, "ffe58a"); l.line(23, 62, 28, 62, "ffe58a")
        for x0, y0, x1, y1 in ((96, 16, 134, 14), (134, 14, 136, 36), (136, 36, 98, 38), (98, 38, 96, 16), (102, 20, 104, 34), (110, 20, 111, 33), (118, 19, 120, 33), (126, 19, 128, 32)):
            l.line(x0, y0, x1, y1, w)
        for j, n in enumerate((38, 30, 34)):
            l.line(98, 46 + j * 5, 98 + n, 45 + j * 5, "9fc0e0")
        _poly(l, [(140, 60), (154, 58), (155, 67), (146, 68)], "8cb0e0")
    layer(plan, 24, 194, 160, 76)
    # pencil and folding rule
    drop([(202, 196), (270, 212), (268, 216), (202, 202)], 80)

    def pencil(l):
        _tube(l, [(4, 5), (56, 18)], 2.3, ("gold1", "gold2", "gold3")); _tube(l, [(3, 4.6), (7, 5.7)], 2.3, ("red1", "red2", "red4")); _tube(l, [(8, 6), (11, 6.8)], 2.3, ("metal2", "metal3", "metal5"))
        _poly(l, [(56, 15), (66, 21), (55, 21)], "cream2"); l.rect(64, 19, 2, 2, "ink")
    layer(pencil, 198, 186, 70, 26)
    pts = [(232, 222), (318, 236), (240, 250), (334, 258)]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        drop([(x0 + 4, y0 + 4), (x1 + 4, y1 + 4), (x1 + 4, y1 + 9), (x0 + 4, y0 + 9)], 80)
    for i, ((x0, y0), (x1, y1)) in reversed(list(enumerate(zip(pts, pts[1:])))):
        l = Canvas(480, 270)
        for d in range(9):
            l.line(x0, y0 - 4 + d, x1, y1 - 4 + d, "ffe58a" if d == 0 else "gold2" if d < 7 else "gold1")
        c.blit(l.outline())
        n = 22
        for k in range(1, n):
            x, y = x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n
            c.rect(round(x), round(y) - 3, 1, 5 if k % 5 == 0 else 3, "ink" if k % 5 else "red1")
    for x, y in pts:
        c.ellipse(x, y, 4, 4, "ink"); c.ellipse(x, y, 3, 3, "gold1"); c.rect(x - 1, y - 2, 2, 2, "gold3")
    # tin of nails and a mug of coffee
    drop([(384, 226), (454, 222), (456, 250), (390, 254)], 80)

    def tin(l):
        _turned(l, 32, 40, [28] * 22, ("metal1", "metal2", "metal3", "metal4", "metal3"), ("metal4", "iron0"))
        rnd = random.Random(3)
        for _ in range(17):
            x, y, a = rnd.randrange(14, 48), rnd.randrange(14, 23), rnd.uniform(-0.6, 0.6)
            l.line(x, y, x + 9 * math.cos(a), y - 4 * math.sin(a), rnd.choice(("metal3", "metal4", "metal2"))); l.rect(round(x), round(y) - 1, 2, 3, "metal5")
        l.rect(4, 27, 56, 8, "teal2"); l.rect(4, 27, 56, 1, "teal3"); l.rect(22, 30, 20, 2, "cream3")
    layer(tin, 382, 200, 64, 46)
    for x, y, a in ((352, 206, 0.3), (362, 226, -0.4), (346, 226, 2.4)):
        l = Canvas(480, 270); ca, sa = math.cos(a), math.sin(a)
        l.line(x, y, x + 13 * ca, y + 13 * sa, "metal4"); l.line(x - 1.6 * sa, y + 1.6 * ca, x + 1.6 * sa, y - 1.6 * ca, "metal5"); c.blit(l.outline())
    for x, y, r, a in ((292, 204, 8, 1.0), (318, 198, 6, 3.0), (206, 250, 9, 0.2), (222, 262, 6, 2.0), (460, 196, 8, 4.0), (36, 184, 7, 0.4), (14, 214, 8, 2.6), (350, 240, 6, 1.0), (148, 104, 7, 5.0), (470, 116, 7, 1.4), (22, 126, 8, 3.8), (14, 60, 6, 1.0)):
        _shaving(c, x, y, r, a)
    rnd = random.Random(17)
    for _ in range(150):
        x, y = rnd.randrange(480), rnd.choice((rnd.randrange(176, 268), rnd.randrange(48, 116)))
        if tuple(c.a[y, x, :3]) in {tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) for h in DARKWOOD}:
            c.rect(x, y, rnd.randrange(1, 4), 1, rnd.choice(("wood5", "cream2", "wood4")))
    return {"scene": (1, [c])}


# --- hammer and nail ------------------------------------------------------------------

def _hammer(tilt, reach):
    """Hammer with its striking face at the bottom centre; tilt turns it about that face."""
    c = Canvas(72, 64)
    b = Canvas(72, 64)
    t = math.radians(tilt)
    ca, sa = math.cos(t), math.sin(t)
    fx, fy = 35.5, 62
    for y in range(64):
        for x in range(72):
            # local: u to the right along the handle, v up from the face
            dx, dy = x - fx, y - fy
            u, v = dx * ca + dy * sa, dx * sa - dy * ca
            col = None
            if -0.5 <= v < 6 and abs(u) <= 7:  # face
                col = "metal5" if u < -4 else "metal4" if u < 0 else "metal3" if u < 4 else "metal2"
                if v < 1.2:
                    col = "metal2" if u > -4 else "metal3"
            elif 6 <= v < 11 and abs(u) <= 4.4:  # neck
                col = "metal4" if u < -2 else "metal3" if u < 1.5 else "metal1"
            elif 11 <= v < 25 and abs(u) <= 6.4 - max(0, v - 22) * 0.5:  # eye
                col = "metal5" if u < -4.6 else "metal4" if u < -1 else "metal3" if u < 3 else "metal2"
                if v < 12.4:
                    col = "metal2"
            elif 25 <= v < 46:  # claw, sweeping back over the handle
                k = (v - 25) / 21
                mid, half = -0.6 - 1.5 * math.sin(k * 2.2) + 13 * k ** 2.2, 5.6 * (1 - k) ** 0.75 + 0.7
                if abs(u - mid) <= half:
                    e = (u - mid) / half
                    col = "metal5" if e < -0.55 else "metal4" if e < 0.0 else "metal2" if e < 0.62 else "metal1"
            if col is None and 6 < u < reach and abs(v - 18) <= 3.2 + 0.9 * max(0, (u - 20) / 15) + (0.5 * math.sin(u * 0.35)):  # handle
                e = (v - 18) / 4
                grip = u > 20
                col = (("red3" if e > 0.45 else "red2" if e > -0.4 else "red1") if grip else ("wood5" if e > 0.45 else "wood4" if e > -0.2 else "wood2"))
                if grip and int(u) % 4 == 0:
                    col = "red1" if e < 0.45 else "red2"
                if 19 < u <= 20.5:
                    col = "gold2"
            if col:
                b.px(x, y, col)
    return c.blit(b.outline())


def hammer():
    return {"up": (1, [_hammer(18, 29)]), "hit": (1, [_hammer(0, 34)])}


def nail():
    out = []
    for stick, bent in ((28, 0), (15, 0), (1, 0), (13, 1)):
        c = Canvas(14, 34)
        s = Canvas(14, 34); s.ellipse(7.5, 32, 4.5 if stick > 2 else 5.4, 1.4, "3f2229"); s.a[s.a[:, :, 3] > 0, 3] = 120; c.blit(s)
        b = Canvas(14, 34)
        top = 32 - stick
        if bent:
            _tube(b, [(6.5, 34), (6.5, 25), (8.5, 19)], 0.95, ("metal2", "metal4"))
            _tube(b, [(5.4, 16.4), (11.6, 19.2)], 1.1, ("metal2", "metal3", "metal5"))
        else:
            b.rect(6, top, 2, 34 - top, "metal4"); b.rect(7, top, 1, 34 - top, "metal2")
            b.rect(3, top - 1, 8, 2, "metal3"); b.rect(3, top - 1, 8, 1, "metal5"); b.rect(9, top, 2, 1, "metal1")
        b.outline(); c.blit(b)
        if stick <= 2:
            c.rect(2, 33, 10, 1, "wood2")
        out.append(c)
    return {"nail": (1, out)}


GADGETS = {
    "windpump": windpump, "sprinkler": sprinkler, "rake_beetle": rake_beetle, "bucket_ladder": bucket_ladder, "balloon": balloon, "scale": scale, "gadget_icons": gadget_icons,
    "wares": wares, "sky_lantern": sky_lantern, "wheel_scene": wheel_scene, "bench_scene": bench_scene, "hammer": hammer, "nail": nail,
}
