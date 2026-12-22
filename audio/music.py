"""The score. The theme is written once, in D, and turns up in every piece in another key and another coat."""
from itertools import product

import numpy as np

from dsp import SR, TAU, add, convolve, drift, echo, high, low, ring_length, rng, samples, shape
from voices import (bass, brush_swish, brush_tap, clap, epiano, flute, kalimba, musicbox, nylon, pad, piano, reed, shaker,
                    thump)

NOTES = {"C": 0, "Db": 1, "D": 2, "Eb": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "Ab": 8, "A": 9, "Bb": 10, "B": 11, "C#": 1}
# Four notes of each chord, without the root where the bass has it.
COLOURS = {
    "": (0, 4, 7), "m": (0, 3, 7), "maj7": (0, 4, 7, 11), "maj9": (4, 7, 11, 2), "m7": (0, 3, 7, 10), "m9": (3, 7, 10, 2),
    "m6": (0, 3, 7, 9), "7": (0, 4, 7, 10), "13": (4, 9, 10, 2), "7b9": (4, 7, 10, 1), "7sus": (5, 7, 10, 2),
    "dim7": (0, 3, 6, 9), "add9": (2, 4, 7),
}

# Melodies are bars of (note, beats); None rests.
THEME = [
    [(69, .5), (74, .5), (76, .5), (78, 1.5), (81, 1)],
    [(78, 1.5), (76, .5), (74, 2)],
    [(71, .5), (74, .5), (76, .5), (78, 1.5), (83, 1)],
    [(81, 1.5), (78, .5), (76, 2)],
    [(73, .5), (76, .5), (78, .5), (81, 1.5), (85, 1)],
    [(83, 1.5), (81, .5), (78, 2)],
    [(79, 1), (78, .5), (76, 1.5), (74, 1)],
    [(76, 3), (None, 1)],
]
THEME_CHORDS = "Dmaj9 | Bm7 | Gmaj7 | A7sus | F#m7 | Bm9 | Em9 | A7sus A7"
ANSWER = [
    THEME[0],
    [(78, 1), (81, .5), (78, .5), (76, .5), (74, 1.5)],
    THEME[2],
    [(82, 1.5), (81, .5), (79, 2)],
    [(81, 1.5), (78, .5), (76, 2)],
    [(78, 1), (76, .5), (74, 1.5), (73, 1)],
    [(79, 1), (78, .5), (76, 1), (73, .5), (76, 1)],
    [(74, 3), (None, 1)],
]
ANSWER_CHORDS = "Dmaj9 | Bm7 | Gmaj7 | Gm6 | F#m7 | Bm9 | Em9 A13 | Dmaj9"
BRIDGE = [
    [(74, .5), (83, 2), (81, .5), (78, 1)],
    [(76, .5), (81, 2), (79, .5), (76, 1)],
    [(73, .5), (81, 2), (76, .5), (78, 1)],
    [(74, 3), (None, 1)],
    [(71, .5), (79, 2), (78, .5), (74, 1)],
    [(73, .5), (76, 1), (78, .5), (79, 1), (81, 1)],
    [(78, 3), (76, 1)],
    [(76, 2.5), (None, 1.5)],
]
BRIDGE_CHORDS = "Gmaj7 | A7/G | F#m7 | Bm9 | Em9 | A13 | Dmaj9 | A7sus"


def chords(text, beats=4, shift=0):
    """Reads "Dmaj9 | Em9 A13" into (start beat, beats, bass pitch class, pitch classes)."""
    out = []
    for i, bar in enumerate(text.split("|")):
        names = bar.split()
        long = beats if len(names) == 1 else beats // 2
        for k, name in enumerate(names):
            name, _, under = name.partition("/")
            root = name[:2] if name[:2] in NOTES else name[:1]
            pcs = [(NOTES[root] + shift + x) % 12 for x in COLOURS[name[len(root):]]]
            held = long if k < len(names) - 1 else beats - long * k
            out.append((i * beats + k * long, held, (NOTES[under or root] + shift) % 12, pcs))
    return out


def lead(harmony, lowest=52, highest=74, centre=62):
    """Voices each chord so that the hands move as little as possible."""
    before, out = None, []
    for start, held, root, pcs in harmony:
        places = [[m for m in range(lowest, highest + 1) if m % 12 == pc] for pc in pcs]

        def cost(notes):
            steps = np.diff(notes)
            crowded = 6 * np.sum(steps < 2) + 3 * (steps[0] < 3) + 2 * np.sum(steps > 9)
            move = 1.2 * abs(np.mean(notes) - centre) if before is None else np.sum(np.abs(np.array(notes) - before[:len(notes)])) if len(before) == len(notes) else 2 * abs(np.mean(notes) - np.mean(before))
            return crowded + move + 0.35 * abs(np.mean(notes) - centre)

        before = np.array(min((tuple(sorted(c)) for c in product(*places)), key=cost))
        out.append((start, held, root, [int(m) for m in before]))
    return out


def near(pc, centre):
    return centre + (pc - centre + 6) % 12 - 6


class Band:
    """A tape that ends where it begins."""

    def __init__(self, name, tempo, beats, bars, swing=0.0, loose=0.007):
        self.r = rng(name)
        self.beats, self.bars = beats, bars
        length = ring_length(samples(bars * beats * 60 / tempo))
        self.beat = length / SR / (bars * beats)
        self.swing, self.loose = swing, loose
        self.dry = np.zeros((2, length))
        self.wet = np.zeros_like(self.dry)
        self.cache = {}

    def time(self, beat):
        off = beat % 1
        return 0.05 + (beat + (self.swing * (1 - abs(off * 2 - 1)))) * self.beat

    def lay(self, at, sound, gain, pan, wet):
        angle = (pan + 1) * np.pi / 4
        for side, share in enumerate((np.cos(angle), np.sin(angle))):
            part = sound * (gain * 1.414 * share)
            add(self.dry[side], at, part, ring=True)
            add(self.wet[side], at, part * wet, ring=True)

    def note(self, voice, beat, midi, held, vel, gain=1.0, pan=0.0, wet=0.3, late=0.0):
        vel = float(np.clip(vel * self.r.normal(1, 0.07), 0.08, 1))
        # A few velocity layers carry the colour; the exact loudness is only a gain.
        layer = max(round(vel * 5), 1) / 5
        key = (voice, midi, max(round(held * 2) / 2, 0.25), layer)
        if key not in self.cache:
            self.cache[key] = voice(midi, key[2] * self.beat, layer, self.r)
        gain *= vel / layer
        at = max(self.time(beat) + self.r.normal(0, self.loose) + late, 0.005)
        self.lay(at, self.cache[key], gain, pan, wet)

    def hit(self, sound, beat, gain=1.0, pan=0.0, wet=0.15):
        self.lay(max(self.time(beat) + self.r.normal(0, self.loose * 0.7), 0.005), sound, gain, pan, wet)

    def tune(self, voice, bar, bars, shift=0, vel=0.6, stretch=1, push=0.0, **how):
        beat = bar * self.beats
        for notes in bars:
            for i, (midi, held) in enumerate(notes):
                if midi is not None:
                    early = push if held >= 1 and beat % 1 == 0 and beat % self.beats else 0
                    accent = 1.1 if beat % self.beats == 0 else 1.0 if held >= 1 else 0.86
                    arch = 1 + 0.012 * (midi - 76)
                    self.note(voice, beat - early, midi + shift, held * stretch + early, vel * accent * arch, **how)
                beat += held * stretch

    def pads(self, bar, harmony, vel=0.3, gain=0.5, wet=0.6, top=4):
        for start, held, _, notes in harmony:
            for i, midi in enumerate(notes[:top]):
                self.note(pad, bar * self.beats + start, midi, held, vel, gain, pan=(-0.6, 0.45, -0.25, 0.65)[i % 4], wet=wet)

    def master(self, seconds, amount, bright=9000, wow=0.0):
        room = echo(self.r, seconds, 4200, 0.02)
        send = shape(self.wet, high(180, 1))
        send = send * 0.75 + send[::-1] * 0.25
        out = self.dry + amount * convolve(send, room, ring=True)
        out = shape(out, lambda f: high(32)(f) * low(bright, 1)(f) * (1 - 0.2 * np.exp(-((np.log2(f + 1) - np.log2(320)) / 0.7) ** 2)))
        if wow:
            n = out.shape[1]
            place = np.arange(n) + wow * SR * (drift(self.r, n / SR, 0.8, -1, 1) + 0.25 * np.sin(TAU * round(n / SR * 4.1) * np.arange(n) / n))
            wide = np.pad(out, ((0, 0), (samples(0.1), samples(0.1))), mode="wrap")
            out = np.stack([np.interp(place + samples(0.1), np.arange(wide.shape[1]), side) for side in wide])
        return out


def arpeggio(band, bar, harmony, pattern, voice=piano, vel=0.32, gain=0.7, wet=0.35, step=0.5, under=43):
    """Broken chords. The pattern counts voices from the bottom; 0 is the bass note."""
    for start, held, root, notes in harmony:
        steps = int(held / step)
        for k in range(steps):
            which = pattern[k % len(pattern)]
            if which is None:
                continue
            midi = near(root, under) if which == 0 else notes[min(which, len(notes)) - 1]
            rest = min(held - k * step, 2.0 if which else held)
            strong = 1.15 if k == 0 else 1.0 if k % 2 == 0 else 0.85
            band.note(voice, bar * band.beats + start + k * step, midi, rest, vel * strong, gain, pan=(midi - 60) / 60, wet=wet)


def strum(band, beat, notes, held, vel, gain=0.55, pan=-0.3, wet=0.25, voice=nylon, spread=0.014):
    for i, midi in enumerate(notes):
        band.note(voice, beat, midi, held, vel * (0.9 + 0.05 * i), gain, pan, wet, late=i * spread)


def music_title():
    b = Band("music_title", 84, 4, 28)
    intro = "Dmaj9 | Gmaj7/D | Dmaj9 | A7sus"
    plan = lead(chords(" | ".join([intro, THEME_CHORDS, ANSWER_CHORDS, BRIDGE_CHORDS])))
    rolling = (0, 1, 2, 3, 4, 3, 2, 3)
    arpeggio(b, 0, plan, rolling, vel=0.3, gain=0.62)
    b.pads(0, plan, vel=0.3, gain=0.42)
    for start, held, root, _ in plan:
        if start >= 16:
            low_note = near(root, 38)
            b.note(bass, start, low_note, min(held, 2.5), 0.5, 0.75, wet=0.08)
            if held == 4 and start >= 48:
                b.note(bass, start + 3, low_note + 7, 0.8, 0.34, 0.7, wet=0.08)
    hint = [[(None, 1.5), (74, .5), (76, .5), (78, 1.5)], [(None, 2), (74, 2)], [(None, 1.5), (74, .5), (76, .5), (81, 1.5)], [(76, 4)]]
    b.tune(kalimba, 0, hint, vel=0.4, gain=0.55, pan=0.3, wet=0.6)
    b.tune(piano, 4, THEME, vel=0.66, gain=1.05, wet=0.35)
    b.tune(flute, 12, ANSWER, vel=0.5, gain=0.6, pan=0.12, wet=0.55)
    b.tune(piano, 12, ANSWER, shift=-12, vel=0.38, gain=0.75, pan=-0.1)
    b.tune(kalimba, 15, [[(None, 2.5), (82, .5), (86, .5), (91, .5)]], vel=0.3, gain=0.4, pan=0.4, wet=0.7)
    b.tune(flute, 20, BRIDGE, vel=0.54, gain=0.62, pan=0.12, wet=0.55)
    b.tune(kalimba, 20, BRIDGE, vel=0.36, gain=0.5, pan=0.35, wet=0.6)
    b.tune(piano, 27, [[(None, 2), (69, .5), (71, .5), (73, 1)]], vel=0.4, gain=0.8)
    for bar in range(12, 28):
        for beat in range(4):
            b.hit(shaker(b.r, 0.55 if beat % 2 else 0.35), bar * 4 + beat + 0.5, 0.5, pan=0.35)
        b.hit(brush_tap(b.r, 0.5), bar * 4 + 2, 0.6, pan=-0.15)
    return b.master(2.6, 0.55)


def music_morning():
    b = Band("music_morning", 66, 4, 20, loose=0.012)
    text = ("Gmaj9 | Cmaj9 | Gmaj9 | D7sus | Gmaj9 | Em9 | Cmaj7 | D7sus | Bm7 | Em9 | Am9 | D13 |"
            "Gmaj9 | Em7 | Cmaj7 | Cm6 | Bm7 | Am9 D13 | Gmaj9 | Gmaj9")
    plan = lead(chords(text), 50, 72, 60)
    b.pads(0, plan[:-1], vel=0.32, gain=0.55)
    for start, held, root, notes in plan[:-2]:
        b.note(piano, start, near(root, 43), min(held, 3.5), 0.36, 0.8, -0.15, 0.4)
        b.note(piano, start + 1, near(root, 43) + 7, held - 1, 0.26, 0.7, -0.1, 0.4)
        if held == 4 and start >= 16:
            b.note(piano, start + 2.5, notes[-1], 1.5, 0.24, 0.7, 0.1, 0.45)
    strum(b, 72, [43, 50, *plan[-2][3]], 6, 0.33, 0.65, 0, 0.45, piano, 0.05)
    # The first two bars only breathe; then a kalimba asks and the piano answers.
    asks = {2: [(None, 1), (74, .5), (79, .5), (81, 2)], 4: [(None, 1), (74, .5), (79, .5), (81, .5), (83, 1.5)],
            6: [(None, 1), (76, .5), (79, .5), (83, .5), (86, 1.5)], 8: [(None, 1), (78, .5), (81, .5), (86, 2)],
            10: [(None, 1), (76, .5), (79, .5), (84, .5), (83, 1.5)]}
    answers = {3: [(None, 2), (69, 1), (67, 1)], 5: [(None, 1.5), (78, .5), (76, .5), (74, 1.5)], 7: [(None, 1.5), (79, .5), (76, .5), (74, 1.5)],
               9: [(None, 1.5), (83, .5), (79, .5), (78, 1.5)], 11: [(None, 1.5), (76, .5), (74, .5), (71, 1.5)]}
    for bar, notes in asks.items():
        b.tune(kalimba, bar, [notes], vel=0.55, gain=0.8, pan=0.25, wet=0.6)
    for bar, notes in answers.items():
        b.tune(piano, bar, [notes], vel=0.46, gain=0.9, pan=-0.05, wet=0.45)
    b.tune(kalimba, 12, ANSWER[:4], shift=5, vel=0.55, gain=0.75, pan=0.2, wet=0.6)
    b.tune(piano, 12, ANSWER[:4], shift=-7, vel=0.4, gain=0.8, wet=0.45)
    b.tune(piano, 16, ANSWER[4:5] + ANSWER[6:8], shift=-7, vel=0.46, gain=0.9, wet=0.45)
    b.tune(kalimba, 18, [[(None, 1.5), (86, .5), (88, .5), (90, 1.5)]], vel=0.3, gain=0.6, pan=0.3, wet=0.8)
    return b.master(3.0, 0.6)


def music_day():
    b = Band("music_day", 92, 4, 32, swing=0.05)
    first = "Fmaj9 | D7b9 | Gm9 | C13 | Am7 | D7b9 | Gm9 | C7sus"
    second = "Fmaj9 | D7b9 | Gm9 | C13 | Am7 | Dm9 | Gm9 C13 | Fmaj9"
    quote = "Fmaj9 | Dm7 | Bbmaj7 | C7sus | Am7 | Dm9 | Gm9 | C7sus C13"
    text = " | ".join(["Fmaj9 | Dm9 | Gm9 | C13", first, second, quote, "Bbmaj7 | Bbm6 C13 | Fmaj9 | Fmaj9"])
    plan = lead(chords(text), 53, 74, 63)
    last = 120
    for start, held, root, notes in plan[:-1]:
        hits = ((0, 1.2), (1.5, 1.2), (3, 0.9)) if (start // 4) % 2 == 0 else ((0.5, 1.2), (2, 1.0), (3.5, 0.5))
        if held < 4:
            hits = ((0, 1.2), (1.5, 0.5))
        if start >= last:
            hits = ((0, 5),)
        for at, long in hits:
            strum(b, start + at, notes, long, 0.4 if at else 0.46, 0.85)
        deep = near(root, 40)
        fifth = deep + 7 if deep < 38 else deep - 5
        if start >= last:
            b.note(bass, start, deep, 3, 0.55, 0.7, wet=0.05)
            continue
        steps = ((0, 1.4, deep), (1.5, 0.45, deep), (2, 1.4, fifth), (3.5, 0.45, fifth)) if held == 4 else ((0, 1.4, deep), (1.5, 0.45, fifth))
        for at, long, midi in steps:
            b.note(bass, start + at, midi, long, 0.64 if at % 2 == 0 else 0.46, 0.8, wet=0.05)
    tune = [
        [(None, .5), (72, .5), (76, 1), (74, .5), (72, 1.5)], [(69, 1), (72, .5), (74, 1), (None, 1.5)],
        [(None, .5), (70, .5), (74, 1), (72, .5), (70, 1.5)], [(69, 1), (67, .5), (69, 1), (None, 1.5)],
        [(None, .5), (72, .5), (76, 1), (79, .5), (76, 1.5)], [(75, 1), (74, .5), (72, 1), (None, 1.5)],
        [(70, .5), (74, .5), (77, 1), (76, .5), (74, 1.5)], [(72, 2.5), (None, 1.5)]]
    again = tune[:4] + [
        [(None, .5), (72, .5), (76, 1), (79, .5), (81, 1.5)], [(79, 1), (77, .5), (76, 1), (None, 1.5)],
        [(74, .5), (77, 1), (74, .5), (76, 1), (74, 1)], [(69, .5), (72, .5), (76, 2), (None, 1)]]
    b.tune(epiano, 4, tune, vel=0.55, gain=0.62, pan=0.15, wet=0.35)
    b.tune(epiano, 12, again, vel=0.6, gain=0.62, pan=0.15, wet=0.35)
    b.tune(kalimba, 19, [[(None, 2), (81, .5), (79, .5), (76, 1)]], vel=0.4, gain=0.5, pan=0.4, wet=0.6)
    b.tune(nylon, 20, THEME, shift=3, vel=0.72, push=0.5, gain=1.7, pan=0.05, wet=0.35)
    b.tune(kalimba, 20, THEME, shift=3, vel=0.34, push=0.5, gain=0.6, pan=0.4, wet=0.6)
    b.tune(epiano, 28, [[(77, 1.5), (74, .5), (72, 2)], [(73, 1.5), (72, .5), (69, 2)], [(67, .5), (69, .5), (72, 3)]],
           vel=0.5, gain=0.7, pan=0.15, wet=0.4)
    for start, held, _, notes in plan[:-1]:
        if start >= 80:
            for midi in notes[1:]:
                b.note(epiano, start, midi, held - 0.3, 0.24, 0.45, pan=-0.2, wet=0.4)
    for bar in range(2, 30):
        for k in range(8):
            b.hit(shaker(b.r, (0.75, 0.4, 0.55, 0.45, 0.75, 0.4, 0.6, 0.5)[k]), bar * 4 + k / 2, 0.75, pan=0.3)
        for at in ((1, 2.5) if bar % 2 else (0, 1.5, 3)):
            b.hit(brush_tap(b.r, 0.6), bar * 4 + at, 0.75, pan=-0.3)
        b.hit(thump(b.r, 0.5), bar * 4, 0.32, wet=0)
        b.hit(thump(b.r, 0.4), bar * 4 + 2, 0.26, wet=0)
    return b.master(1.6, 0.42, bright=6500, wow=0.0006)


def music_evening():
    b = Band("music_evening", 78, 3, 32, swing=0.1, loose=0.011)
    text = ("Bbmaj9 | Gm9 | Cm9 | F13 | Bbmaj9 | Gm9 | Cm9 | F13 | Dm7 | G7b9 | Cm9 | F7b9 |"
            "Ebmaj9 | Ebm6 | Dm7 | Dbdim7 | Cm9 | F13 | Bbmaj9 | F7sus |"
            "Bbmaj9 | Gm9 | Ebmaj7 | Ebm6 | Dm7 | G7b9 | Cm9 F13 | Bbmaj9 | Ebmaj9 | Ebm6 | Bbmaj9 | Bbmaj9")
    plan = lead(chords(text, 3), 51, 73, 61)
    for i, (start, held, root, notes) in enumerate(plan[:-1]):
        deep = near(root, 39)
        if start >= 90:
            strum(b, start, notes, 5, 0.34, 0.6, -0.1, 0.4, epiano, 0.03)
            b.note(bass, start, deep, 3, 0.5, 0.9, wet=0.06)
            continue
        b.note(bass, start, deep, min(held, 2.2), 0.6, 0.85, wet=0.06)
        if held == 3 and i % 2:
            following = near(plan[i + 1][2], 39)
            b.note(bass, start + 2, following + (1 if following < deep else -1), 0.8, 0.42, 0.85, wet=0.06)
        for at, long in ((1, 0.8), (2, 0.7)) if held == 3 else ((0.5, 0.5),):
            for midi in notes:
                b.note(epiano, start + at + (0.5 if at == 2 and i % 4 == 3 else 0), midi, long, 0.27, 0.5, pan=-0.25, wet=0.35)
    song = [[(74, 2), (77, 1)], [(81, 1.5), (79, .5), (77, 1)], [(75, 2), (74, 1)], [(74, 1), (72, 1), (69, 1)],
            [(72, 2), (77, 1)], [(80, 1.5), (79, .5), (77, 1)], [(75, 1), (74, 1), (79, 1)], [(78, 1), (77, 1), (75, 1)],
            [(74, 2), (70, 1)], [(72, 2), (70, 1)], [(69, 1), (72, 1), (77, 1)], [(76, 2), (73, 1)],
            [(74, 1), (75, 1), (79, 1)], [(81, 1.5), (79, .5), (74, 1)], [(77, 3)], [(75, 2), (None, 1)]]
    waltz = [[(69, .5), (74, .5), (76, .5), (78, 1.5)], [(81, 1), (78, 1), (74, 1)], [(71, .5), (74, .5), (76, .5), (78, 1.5)],
             [(82, 1.5), (81, .5), (79, 1)], [(81, 1.5), (78, .5), (76, 1)], [(78, 1), (75, 1), (71, 1)],
             [(79, 1), (78, .5), (76, .5), (73, 1)], [(74, 3)]]
    b.tune(epiano, 2, [[(None, 1), (79, 1), (77, 1)], [(74, 2), (None, 1)]], vel=0.4, gain=0.75, pan=0.15, wet=0.45)
    b.tune(epiano, 4, song, vel=0.58, gain=0.85, pan=0.12, wet=0.4)
    b.tune(flute, 20, waltz, shift=-4, vel=0.46, gain=0.55, pan=0.05, wet=0.55)
    b.tune(epiano, 20, waltz, shift=-4, vel=0.42, gain=0.65, pan=0.15, wet=0.4)
    b.tune(epiano, 28, [[(77, 2), (74, 1)], [(78, 1.5), (77, .5), (75, 1)], [(74, 3)]], vel=0.42, gain=0.75, pan=0.12, wet=0.5)
    for start, held, _, notes in plan:
        if 36 <= start < 90:
            for i, midi in enumerate(notes[1:]):
                b.note(pad, start, midi, held, 0.22, 0.4, pan=(-0.5, 0.5, 0.1)[i % 3], wet=0.6)
    for bar in range(4, 30):
        b.hit(brush_swish(b.r, 1.3 * b.beat, 0.8), bar * 3 - 0.1, 1.3, pan=0.2)
        b.hit(brush_tap(b.r, 0.6), bar * 3 + 1, 0.85, pan=0.25)
        b.hit(brush_tap(b.r, 0.45), bar * 3 + 2, 0.85, pan=0.25)
        if bar % 4 == 3:
            b.hit(brush_tap(b.r, 0.35), bar * 3 + 2.5, 0.6, pan=0.25)
    return b.master(2.0, 0.5, bright=6000)


def music_night():
    b = Band("music_night", 56, 4, 16, loose=0.014)
    text = ("Amaj9 | F#m9 | Dmaj9 | Dm6 | Amaj9 | C#m7 | Bm9 | E7sus | Dmaj9 | C#m7 | Bm9 | E7sus | Amaj9 | Dm6 | Amaj9 | Amaj9")
    plan = lead(chords(text), 49, 71, 59)
    b.pads(0, plan[:-1], vel=0.34, gain=0.75, wet=0.7)
    for start, held, root, _ in plan[:-1]:
        b.note(piano, start, near(root, 40), 4, 0.28, 0.75, -0.1, 0.5)
    lines = {0: [[(76, 1), (81, 1), (83, 1), (85, 1)], [(85, 2), (88, 2)], [(78, 1), (81, 1), (83, 1), (85, 1)], [(None, 1), (86, 3)]],
             5: [[(None, 2), (88, 1), (85, 1)], [(81, 3), (None, 1)]],
             8: [[(81, 1), (90, 2), (88, 1)], [(85, 4)], [(78, 1), (86, 2), (85, 1)], [(81, 4)]],
             12: [[(76, 1), (81, 1), (83, 1), (85, 1)], [(86, 1.5), (84, .5), (81, 2)], [(81, 1), (None, 1), (88, 2)]]}
    for bar, notes in lines.items():
        b.tune(musicbox, bar, notes, vel=0.5, gain=0.58, pan=0.15, wet=0.7)
    for beat, midi in ((18.5, 73), (30, 66), (31, 69), (38, 76), (46.5, 73)):
        b.note(piano, beat, midi, 2, 0.26, 0.8, -0.3, 0.6)
    return b.master(4.0, 0.7, bright=6500)


def music_festival():
    b = Band("music_festival", 116, 4, 36)
    verse = "D | Bm7 | G | A | D | Bm7 | Em7 A7 | D"
    refrain = "G | D/F# | Em7 | A7 | G | A | Bm7 | A7sus"
    plan = lead(chords(" | ".join(["D | G | D | A7", verse, verse, refrain, verse]), shift=5), 55, 76, 65)
    reel = [[(69, .5), (74, .5), (76, .5), (78, .5), (81, 1), (78, 1)], [(76, .5), (78, .5), (76, .5), (74, .5), (71, 1), (74, 1)],
            [(71, .5), (74, .5), (76, .5), (78, .5), (83, 1), (81, 1)], [(78, .5), (81, .5), (78, .5), (76, .5), (76, 1.5), (None, .5)],
            [(69, .5), (74, .5), (76, .5), (78, .5), (81, 1), (83, 1)], [(81, .5), (78, .5), (76, .5), (74, .5), (76, 1), (78, 1)],
            [(79, .5), (78, .5), (76, .5), (74, .5), (73, .5), (74, .5), (76, 1)], [(74, 1), (74, .5), (76, .5), (74, 1.5), (None, .5)]]
    turn = [[(83, 1), (81, .5), (78, .5), (79, 1), (74, 1)], [(81, 1), (78, .5), (74, .5), (76, 1), (74, 1)],
            [(79, .5), (78, .5), (76, .5), (74, .5), (71, 1), (74, 1)], [(73, .5), (74, .5), (76, .5), (79, .5), (76, 1.5), (None, .5)],
            [(83, 1), (81, .5), (78, .5), (79, 1), (83, 1)], [(81, .5), (79, .5), (78, .5), (76, .5), (73, 1), (76, 1)],
            [(78, .5), (76, .5), (74, .5), (73, .5), (74, 1), (78, 1)], [(76, 2), (69, 1), (None, 1)]]
    scale = [m for m in range(40, 100) if m % 12 in (2, 4, 6, 7, 9, 11, 1)]
    under = lambda bars: [[(m and scale[scale.index(m) - 2], held) for m, held in bar] for bar in bars]
    for start, held, root, notes in plan:
        deep = near(root, 41)
        for k in range(int(held)):
            if k % 2 == 0:
                b.note(bass, start + k, deep if k == 0 else (deep + 7 if deep < 40 else deep - 5), 0.7, 0.66, 0.65, wet=0.08)
            else:
                strum(b, start + k, notes, 0.4, 0.5, 0.65, -0.35, 0.25)
                strum(b, start + k + 0.5, notes[1:], 0.3, 0.32, 0.55, -0.35, 0.25, spread=0.008)
        for i, midi in enumerate(notes[:3]):
            b.note(reed, start, midi - 12, held - 0.1, 0.2, 0.3, pan=0.3, wet=0.4)
    b.tune(reed, 4, reel, shift=-7, vel=0.62, gain=0.6, pan=0.15)
    b.tune(reed, 12, reel, shift=-7, vel=0.6, gain=0.55, pan=0.15)
    b.tune(flute, 12, under(reel), shift=5, vel=0.46, gain=0.4, pan=-0.25, wet=0.4)
    b.tune(flute, 20, turn, shift=5, vel=0.52, gain=0.48, pan=-0.15, wet=0.45)
    b.tune(reed, 20, under(turn), shift=-7, vel=0.46, gain=0.45, pan=0.25)
    b.tune(reed, 28, reel, shift=-7, vel=0.66, gain=0.6, pan=0.15)
    b.tune(kalimba, 28, reel, shift=5, vel=0.45, gain=0.45, pan=0.4)
    b.tune(flute, 28, reel, shift=5, vel=0.42, gain=0.34, pan=-0.25, wet=0.45)
    b.tune(kalimba, 0, [[(None, 3), (86, .5), (88, .5)], [(90, 1), (None, 3)], [(None, 3), (81, .5), (83, .5)], [(85, 1), (None, 3)]],
           vel=0.45, gain=0.5, pan=0.35)
    for bar in range(36):
        b.hit(thump(b.r, 0.8), bar * 4, 0.45, wet=0.05)
        b.hit(thump(b.r, 0.7), bar * 4 + 2, 0.4, wet=0.05)
        for beat in (1, 3):
            b.hit(clap(b.r, 0.8), bar * 4 + beat, 1.3, pan=0.1, wet=0.4)
        if bar % 4 == 3:
            b.hit(clap(b.r, 0.55), bar * 4 + 3.5, 0.9, pan=-0.2, wet=0.4)
        for k in range(8):
            b.hit(shaker(b.r, 0.7 if k % 2 else 0.45), bar * 4 + k / 2, 0.5, pan=-0.3)
    return b.master(1.3, 0.4, bright=7500)


MUSIC = {f.__name__: f for f in (music_title, music_morning, music_day, music_evening, music_night, music_festival)}
