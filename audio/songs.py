"""More pieces, so that the same hour does not always sound the same: a second one for each time of day, the woods, and three kinds of weather."""
from music import ANSWER, THEME, Band, arpeggio, chords, lead, near, strum
from voices import bass, brush_swish, brush_tap, clap, epiano, flute, kalimba, musicbox, nylon, pad, piano, reed, shaker, thump


def music_dew():
    """Morning: a slow waltz for a guitar and somebody who whistles."""
    b = Band("music_dew", 84, 3, 36, loose=0.012)
    first = "Emaj9 | Amaj7 | Emaj9 | B7sus | C#m9 | Amaj7 | F#m9 | B7sus"
    turn = "Amaj7 | G#m7 | F#m9 | B13 | Amaj7 | G#m7 | F#m9 B13 | Emaj9"
    plan = lead(chords(" | ".join(["Emaj9 | Amaj7 | Emaj9 | B7sus", first, turn, first, "Amaj7 | Am6 | Emaj9 | B7sus | Amaj7 | Am6 | Emaj9 | Emaj9"]).replace("G#", "Ab"), 3), 52, 73, 62)
    arpeggio(b, 0, plan[:-1], (0, 2, 4, 3, 4, 2), nylon, vel=0.42, gain=0.8, under=42)
    strum(b, 105, plan[-1][3], 3, 0.36, 0.7, voice=nylon, spread=0.05)
    b.pads(12, [(s - 36, h, r, n) for s, h, r, n in plan if 36 <= s < 60], vel=0.24, gain=0.4)
    air = [[(76, 1), (80, 1), (83, 1)], [(85, 2), (83, 1)], [(80, 1.5), (78, .5), (76, 1)], [(78, 2), (None, 1)],
           [(76, 1), (80, 1), (87, 1)], [(85, 1.5), (83, .5), (80, 1)], [(81, 1), (80, 1), (78, 1)], [(78, 2), (None, 1)]]
    hill = [[(88, 1.5), (85, .5), (83, 1)], [(83, 2), (80, 1)], [(81, 1), (80, .5), (78, .5), (81, 1)], [(80, 2), (78, 1)],
            [(88, 1.5), (90, .5), (88, 1)], [(87, 1), (83, 1), (80, 1)], [(81, 1), (78, 1), (75, 1)], [(76, 2), (None, 1)]]
    b.tune(flute, 4, air, vel=0.46, gain=0.5, pan=0.1, wet=0.55)
    b.tune(kalimba, 12, hill, vel=0.44, gain=0.62, pan=0.25, wet=0.6)
    b.tune(flute, 20, air, vel=0.5, gain=0.5, pan=0.1, wet=0.55)
    b.tune(kalimba, 20, air, shift=12 - 24, vel=0.3, gain=0.5, pan=0.35, wet=0.6)
    b.tune(kalimba, 28, [[(85, 1.5), (83, .5), (80, 1)], [(84, 1.5), (83, .5), (81, 1)], [(80, 3)], [(None, 3)],
                         [(85, 1.5), (83, .5), (80, 1)], [(84, 1.5), (81, .5), (78, 1)], [(76, 3)]], vel=0.42, gain=0.6, pan=0.25, wet=0.65)
    return b.master(2.8, 0.55)


def music_errand():
    """Day: off to the market with a basket, not in a hurry."""
    b = Band("music_errand", 104, 4, 36, swing=0.12)
    walk = "Cmaj7 | Am7 | Dm9 | G13 | Cmaj7 | E7b9 | Am9 | D7 G7sus"
    lane = "Fmaj7 | Fm6 | Em7 | A7b9 | Dm9 | G13 | Cmaj9 | G7sus"
    plan = lead(chords(" | ".join(["Cmaj7 | Am7 | Dm9 | G7sus", walk, walk, lane, "Fmaj7 | G13 | Em7 | Am9 | Dm9 | G13 | Cmaj9 | Cmaj9"])), 53, 74, 63)
    for start, held, root, notes in plan[:-1]:
        for at in range(held):
            strum(b, start + at, notes, 0.45 if at % 2 else 0.8, 0.34 if at % 2 == 0 else 0.46, 0.62)
        deep = near(root, 40)
        walk_up = [deep, deep + 4 if deep < 40 else deep - 3, deep + 7 if deep < 38 else deep - 5, deep + (2 if deep < 41 else -2)]
        for at in range(held):
            b.note(bass, start + at, walk_up[at] if held == 4 else (deep, walk_up[2])[at], 0.85, 0.56, 0.72, wet=0.05)
    strum(b, 140, plan[-1][3], 4, 0.4, 0.8)
    b.note(bass, 140, 36, 3, 0.55, 0.7, wet=0.05)
    song = [[(76, .5), (79, .5), (None, .5), (76, .5), (79, 1), (81, 1)], [(79, .5), (76, .5), (74, .5), (72, 1), (None, 1.5)],
            [(74, .5), (77, .5), (None, .5), (74, .5), (77, 1), (81, 1)], [(79, .5), (76, .5), (74, 1.5), (None, 1.5)],
            [(76, .5), (79, .5), (None, .5), (76, .5), (79, 1), (83, 1)], [(83, .5), (80, .5), (77, .5), (74, 1), (None, 1.5)],
            [(72, .5), (76, .5), (79, .5), (83, .5), (81, 1), (79, 1)], [(78, .5), (76, .5), (74, 1), (72, 1), (74, 1)]]
    bridge = [[(81, 1.5), (79, .5), (77, 1), (76, 1)], [(80, 1.5), (77, .5), (74, 1), (None, 1)], [(79, 1.5), (76, .5), (74, 1), (71, 1)], [(73, 1), (76, 1), (79, 1), (None, 1)],
              [(77, 1.5), (76, .5), (74, 1), (72, 1)], [(76, 1), (74, .5), (71, .5), (69, 1), (71, 1)], [(72, 1), (76, 1), (79, 2)], [(None, 4)]]
    b.tune(kalimba, 4, song, vel=0.55, gain=0.78, pan=0.2, wet=0.4)
    b.tune(flute, 12, song, vel=0.44, gain=0.42, pan=0.1, wet=0.4)
    b.tune(kalimba, 12, song, shift=-12, vel=0.4, gain=0.7, pan=0.3, wet=0.4)
    b.tune(epiano, 20, bridge, vel=0.52, gain=0.66, pan=0.1, wet=0.35)
    b.tune(kalimba, 28, [[(81, 1), (77, .5), (76, .5), (74, 1), (72, 1)], [(74, 1), (76, .5), (77, .5), (79, 2)], [(79, 1), (76, .5), (74, .5), (71, 1), (74, 1)], [(76, 2), (72, 2)],
                         [(74, 1), (77, .5), (81, .5), (79, 1), (77, 1)], [(76, 1), (74, 1), (71, 2)], [(72, 3), (None, 1)]], vel=0.52, gain=0.75, pan=0.2, wet=0.45)
    for bar in range(4, 34):
        for k in range(8):
            b.hit(shaker(b.r, (0.45, 0.3, 0.7, 0.35)[k % 4]), bar * 4 + k / 2, 0.6, pan=0.35)
        for beat in (1, 3):
            b.hit(brush_tap(b.r, 0.55), bar * 4 + beat, 0.8, pan=-0.2)
        b.hit(thump(b.r, 0.45), bar * 4, 0.3, wet=0)
        b.hit(thump(b.r, 0.35), bar * 4 + 2, 0.26, wet=0)
    return b.master(1.4, 0.4, bright=7000)


def music_porch():
    """Evening: the theme at half its speed, for the hour when the lamps are lit."""
    b = Band("music_porch", 72, 4, 24, swing=0.06, loose=0.012)
    text = "Gmaj9 | Em9 | Cmaj7 | D7sus | Gmaj9 | Em7 | Cmaj7 | D7sus | Bm7 | Em9 | Am9 | D7sus D7 | Gmaj9 | Em7 | Cmaj7 | Cm6 | Bm7 | Em9 | Am9 D13 | Gmaj9 | Cmaj7 | Cm6 | Gmaj9 | Gmaj9"
    plan = lead(chords(text), 52, 73, 61)
    arpeggio(b, 0, plan[:-1], (0, 1, 2, 3, 4, 3, 2, 1), nylon, vel=0.4, gain=0.8, under=43)
    strum(b, 92, plan[-1][3], 4, 0.36, 0.75, spread=0.06)
    for start, held, root, _ in plan[4:-1]:
        b.note(bass, start, near(root, 39), min(held, 3), 0.5, 0.72, wet=0.06)
        if held == 4:
            b.note(bass, start + 3, near(root, 39) + (7 if near(root, 39) < 38 else -5), 0.8, 0.36, 0.7, wet=0.06)
    b.tune(epiano, 4, THEME, shift=-7, vel=0.5, gain=0.78, pan=0.1, wet=0.45)
    b.tune(flute, 12, ANSWER, shift=-7, vel=0.46, gain=0.52, pan=0.05, wet=0.55)
    b.tune(epiano, 12, ANSWER, shift=-19, vel=0.34, gain=0.6, pan=-0.2, wet=0.4)
    b.tune(epiano, 20, [[(79, 2), (76, 1), (74, 1)], [(75, 2), (74, 1), (72, 1)], [(71, 4)]], vel=0.42, gain=0.72, pan=0.1, wet=0.5)
    b.pads(12, [(s - 48, h, r, n) for s, h, r, n in plan if 48 <= s < 80], vel=0.24, gain=0.42)
    for bar in range(4, 22):
        b.hit(brush_swish(b.r, 1.6 * b.beat, 0.7), bar * 4 + 0.9, 1.1, pan=0.2)
        b.hit(brush_tap(b.r, 0.45), bar * 4 + 1, 0.75, pan=0.2)
        b.hit(brush_tap(b.r, 0.5), bar * 4 + 3, 0.75, pan=0.2)
    return b.master(2.4, 0.5, bright=6200)


def music_stars():
    """Night: one line, handed from hand to hand, and a lot of sky."""
    b = Band("music_stars", 60, 3, 28, loose=0.015)
    text = "Fmaj9 | Cmaj9 | Bbmaj7 | Fmaj9 | Dm9 | Am7 | Bbmaj7 | C7sus | Fmaj9 | Cmaj9 | Bbmaj7 | Bbm6 | Am7 | Dm9 | Gm9 | C7sus | Bbmaj7 | Am7 | Gm9 | Fmaj9 | Bbmaj7 | Bbm6 | Fmaj9 | C7sus | Bbmaj7 | Bbm6 | Fmaj9 | Fmaj9"
    plan = lead(chords(text, 3), 50, 71, 60)
    b.pads(0, plan[:-1], vel=0.32, gain=0.7, wet=0.7)
    for start, held, root, notes in plan[:-1]:
        b.note(piano, start, near(root, 41), 3, 0.28, 0.75, -0.1, 0.5)
        if start >= 24:
            for i, midi in enumerate(notes[1:3]):
                b.note(piano, start + 1 + i, midi, 1.5, 0.2, 0.65, 0.1, 0.5)
    line = [[(81, 1), (84, 2)], [(83, 1), (79, 2)], [(82, 1), (77, 1), (74, 1)], [(76, 3)], [(77, 1), (81, 2)], [(79, 1), (76, 2)], [(74, 1), (77, 1), (82, 1)], [(79, 3)]]
    b.tune(musicbox, 2, line, vel=0.48, gain=0.56, pan=0.15, wet=0.7)
    b.tune(flute, 12, [[(76, 1.5), (79, .5), (84, 1)], [(81, 3)], [(82, 1), (81, 1), (77, 1)], [(79, 3)]], vel=0.36, gain=0.42, pan=0, wet=0.65)
    b.tune(musicbox, 16, [[(86, 1), (89, 2)], [(88, 1), (84, 2)], [(82, 1), (86, 1), (81, 1)], [(84, 3)], [(86, 1), (82, 2)], [(85, 1), (82, 2)], [(81, 3)], [(None, 3)], [(77, 1), (82, 1), (86, 1)], [(85, 2), (82, 1)], [(81, 3)]],
           vel=0.44, gain=0.55, pan=0.15, wet=0.75)
    return b.master(4.2, 0.72, bright=6300)


def music_forest():
    """Among tall trees: a few notes, and what the trees make of them."""
    b = Band("music_forest", 58, 4, 18, loose=0.016)
    text = "Bm9 | Gmaj7 | Em9 | F#m7 | Bm9 | Gmaj7 | Dmaj9 | A7sus | Em9 | Bm9 | Gmaj7 | F#m7 | Bm9 | Gmaj7 | Em9 | F#m7 | Gmaj7 | Bm9"
    plan = lead(chords(text), 49, 71, 59)
    b.pads(0, plan, vel=0.34, gain=0.75, wet=0.75)
    for start, held, root, notes in plan:
        b.note(piano, start, near(root, 38), 4, 0.32, 0.8, -0.15, 0.55)
        b.note(piano, start + 2, near(root, 38) + 7, 2, 0.22, 0.7, -0.1, 0.55)
    calls = {1: [(None, 1), (78, .5), (83, .5), (81, 2)], 3: [(None, 1), (76, .5), (78, .5), (73, 2)], 5: [(None, 1), (78, .5), (83, .5), (86, 2)], 7: [(None, 1), (83, 1), (81, 2)],
             12: [(None, 1), (78, .5), (83, .5), (81, 2)], 14: [(None, 1), (79, .5), (78, .5), (74, 2)], 16: [(None, 1), (78, 1), (74, 2)]}
    for bar, notes in calls.items():
        b.tune(kalimba, bar, [notes], vel=0.44, gain=0.75, pan=0.3, wet=0.85)
        b.tune(kalimba, bar, [[(None, 1.5), *notes[1:-1], (notes[-1][0], notes[-1][1] - 0.5)]], vel=0.2, gain=0.6, pan=-0.6, wet=1.0)
    b.tune(flute, 8, [[(79, 1.5), (78, .5), (74, 2)], [(78, 1.5), (76, .5), (73, 1), (74, 1)], [(71, 1), (74, 1), (79, 2)], [(76, 1), (73, 3)]], vel=0.42, gain=0.5, pan=0.05, wet=0.8)
    return b.master(4.6, 0.8, bright=5800)


def music_rain():
    """Rain on the roof: soft keys, and nobody has to go anywhere."""
    b = Band("music_rain", 74, 4, 28, swing=0.14, loose=0.012)
    loop = "Ebmaj9 | Cm9 | Fm9 | Bb13 | Gm7 | C7b9 | Fm9 | Bb7sus"
    text = " | ".join(["Ebmaj9 | Cm9 | Fm9 | Bb13", loop, loop, "Abmaj7 | Abm6 | Gm7 | C7b9 | Fm9 | Bb13 | Ebmaj9 | Ebmaj9"])
    plan = lead(chords(text), 51, 72, 61)
    for i, (start, held, root, notes) in enumerate(plan[:-1]):
        for at, long, vel in ((0, 1.3, 0.34), (1.5, 0.9, 0.24), (3, 0.8, 0.27) if i % 2 else (2.5, 1.2, 0.27)):
            for k, midi in enumerate(notes):
                b.note(epiano, start + at, midi, long, vel, 0.5, pan=-0.2, wet=0.35, late=k * 0.012)
        deep = near(root, 39)
        b.note(bass, start, deep, 1.4, 0.56, 0.8, wet=0.05)
        b.note(bass, start + 2.5, deep + 7 if deep < 38 else deep - 5, 1.1, 0.42, 0.78, wet=0.05)
    strum(b, 108, plan[-1][3], 4, 0.32, 0.6, -0.1, 0.45, epiano, 0.04)
    b.note(bass, 108, 39, 3, 0.5, 0.75, wet=0.05)
    hum = [[(None, 1), (79, .5), (77, .5), (74, 2)], [(75, 1.5), (74, .5), (70, 2)], [(None, 1), (72, .5), (75, .5), (79, 1), (80, 1)], [(79, 1), (77, .5), (74, 2.5)],
           [(None, 1), (74, .5), (77, .5), (82, 2)], [(79, 1.5), (76, .5), (73, 2)], [(None, 1), (72, .5), (75, .5), (80, 1), (79, 1)], [(77, 3), (None, 1)]]
    b.tune(piano, 4, hum, vel=0.44, gain=0.95, pan=0.1, wet=0.45)
    b.tune(piano, 12, hum, vel=0.48, gain=0.95, pan=0.1, wet=0.45)
    b.tune(musicbox, 12, hum, vel=0.28, gain=0.34, pan=0.4, wet=0.7)
    b.tune(piano, 20, [[(84, 1.5), (82, .5), (79, 1), (75, 1)], [(83, 1.5), (80, .5), (77, 2)], [(82, 1.5), (79, .5), (74, 2)], [(76, 1), (79, 1), (82, 2)],
                       [(80, 1.5), (79, .5), (75, 1), (72, 1)], [(74, 1.5), (77, .5), (79, 2)], [(75, 4)]], vel=0.46, gain=0.95, pan=0.1, wet=0.45)
    for bar in range(2, 27):
        b.hit(thump(b.r, 0.55), bar * 4, 0.4, wet=0)
        b.hit(thump(b.r, 0.45), bar * 4 + 2.5, 0.34, wet=0)
        b.hit(brush_tap(b.r, 0.65), bar * 4 + 1, 0.9, pan=0.1)
        b.hit(brush_tap(b.r, 0.65), bar * 4 + 3, 0.9, pan=0.1)
        for k in range(8):
            b.hit(shaker(b.r, 0.4 if k % 2 else 0.28), bar * 4 + k / 2, 0.45, pan=0.35)
    return b.master(1.9, 0.45, bright=5400, wow=0.0011)


def music_storm():
    """Thunder over the hills, seen from a warm room."""
    b = Band("music_storm", 88, 4, 28, loose=0.009)
    text = "Gm9 | Ebmaj7 | Cm9 | D7sus | Gm9 | Ebmaj7 | Bbmaj9 | F7sus | Gm9 | Ebmaj7 | Cm9 | D7sus D7 | Ebmaj9 | F7 | Dm7 | Gm9 | Ebmaj9 | F7 | Bbmaj9 | D7sus D7 | Gm9 | Ebmaj7 | Bbmaj9 | F7sus | Cm9 | Cm6 | Gm9 | Gm9"
    plan = lead(chords(text), 50, 72, 60)
    arpeggio(b, 0, plan[:-1], (1, 3, 2, 4, 1, 3, 4, 2), piano, vel=0.3, gain=0.6, under=43)
    b.pads(0, plan, vel=0.32, gain=0.55)
    for start, held, root, _ in plan[:-1]:
        deep = near(root, 36)
        b.note(bass, start, deep, min(held, 3), 0.62, 0.8, wet=0.1)
        if start >= 32 and held == 4:
            b.note(bass, start + 2.5, deep, 0.5, 0.42, 0.78, wet=0.1)
            b.note(bass, start + 3, deep + 7, 0.9, 0.46, 0.78, wet=0.1)
    call = [[(74, 1.5), (77, .5), (82, 2)], [(79, 3), (77, 1)], [(75, 1.5), (74, .5), (72, 2)], [(74, 3), (None, 1)],
            [(74, 1.5), (77, .5), (82, 1), (84, 1)], [(86, 2), (82, 1), (79, 1)], [(77, 1.5), (74, .5), (77, 2)], [(76, 1), (77, 1), (72, 2)]]
    lift = [[(82, 1.5), (86, .5), (87, 1), (86, 1)], [(84, 2), (81, 1), (77, 1)], [(81, 1.5), (77, .5), (74, 2)], [(82, 1), (81, 1), (79, 2)],
            [(82, 1.5), (86, .5), (87, 1), (89, 1)], [(87, 1), (86, 1), (84, 2)], [(86, 2), (82, 1), (77, 1)], [(79, 2), (78, 2)]]
    b.tune(flute, 4, call, vel=0.5, gain=0.5, pan=0.1, wet=0.6)
    b.tune(piano, 12, lift, vel=0.58, gain=0.95, wet=0.4)
    b.tune(flute, 12, lift, shift=-12, vel=0.42, gain=0.42, pan=-0.2, wet=0.55)
    b.tune(flute, 20, [*call[4:7], [(76, 1), (72, 3)], [(75, 1.5), (74, .5), (72, 2)], [(69, 2), (72, 2)], [(74, 4)]], vel=0.44, gain=0.48, pan=0.1, wet=0.65)
    for bar in range(8, 24):
        b.hit(thump(b.r, 0.8), bar * 4, 0.55, wet=0.2)
        b.hit(thump(b.r, 0.5), bar * 4 + 1.5, 0.4, wet=0.2)
        b.hit(thump(b.r, 0.65), bar * 4 + 2.5, 0.45, wet=0.2)
        for k in range(8):
            b.hit(shaker(b.r, 0.5 if k in (2, 6) else 0.3), bar * 4 + k / 2, 0.5, pan=0.3)
    return b.master(3.2, 0.55, bright=7000)


def music_wind():
    """Washing on the line, hats in the river: a round dance in six."""
    b = Band("music_wind", 138, 6, 28, loose=0.008)
    part = "D | G/D | D | A | Bm | G | D A | D"
    other = "G | D/F# | Em | A7 | G | Bm | G A7 | D"
    plan = lead(chords(" | ".join(["D | D | G/D | A", part, other, part]), 6, shift=0), 55, 76, 65)
    jig = [[(74, 1), (76, 1), (78, 1), (81, 2), (78, 1)], [(79, 2), (76, 1), (74, 3)], [(74, 1), (76, 1), (78, 1), (81, 2), (83, 1)], [(81, 2), (78, 1), (76, 3)],
           [(78, 2), (76, 1), (74, 1), (73, 1), (71, 1)], [(74, 2), (76, 1), (79, 3)], [(78, 1), (76, 1), (74, 1), (76, 2), (73, 1)], [(74, 4), (None, 2)]]
    turn = [[(83, 2), (81, 1), (79, 1), (81, 1), (83, 1)], [(81, 2), (78, 1), (74, 3)], [(79, 2), (78, 1), (76, 1), (78, 1), (79, 1)], [(78, 1), (76, 1), (73, 1), (69, 3)],
            [(83, 2), (81, 1), (79, 1), (81, 1), (83, 1)], [(86, 2), (83, 1), (78, 3)], [(79, 1), (78, 1), (76, 1), (73, 1), (76, 1), (73, 1)], [(74, 4), (None, 2)]]
    for start, held, root, notes in plan:
        deep = near(root, 41)
        for half in range(held // 3):
            b.note(bass, start + 3 * half, deep if half == 0 else (deep + 7 if deep < 40 else deep - 5), 1.8, 0.56, 0.66, wet=0.08)
            strum(b, start + 3 * half, notes, 1.4, 0.4, 0.6, -0.3, 0.3)
            strum(b, start + 3 * half + 2, notes[1:], 0.8, 0.28, 0.55, -0.3, 0.3)
        for midi in notes[:2]:
            b.note(reed, start, midi - 12, held - 0.1, 0.16, 0.28, pan=0.3, wet=0.45)
    b.tune(flute, 4, jig, vel=0.54, gain=0.56, pan=0.1, wet=0.45)
    b.tune(flute, 12, turn, vel=0.54, gain=0.54, pan=0.1, wet=0.45)
    b.tune(kalimba, 12, turn, shift=-12, vel=0.36, gain=0.55, pan=0.35, wet=0.45)
    b.tune(reed, 20, jig, shift=-12, vel=0.48, gain=0.46, pan=-0.15, wet=0.35)
    b.tune(flute, 20, jig, vel=0.56, gain=0.54, pan=0.1, wet=0.45)
    for bar in range(4, 27):
        b.hit(thump(b.r, 0.55), bar * 6, 0.36, wet=0.05)
        b.hit(brush_tap(b.r, 0.55), bar * 6 + 3, 0.8, pan=0.1)
        for k in range(6):
            b.hit(shaker(b.r, 0.6 if k % 3 == 0 else 0.32), bar * 6 + k, 0.55, pan=0.3)
        if bar >= 20:
            b.hit(clap(b.r, 0.5), bar * 6 + 3, 0.8, pan=0.1, wet=0.4)
    return b.master(1.8, 0.42, bright=7800)


SONGS = {f.__name__: f for f in (music_dew, music_errand, music_porch, music_stars, music_forest, music_rain, music_storm, music_wind)}
