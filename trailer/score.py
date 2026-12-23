"""The trailer's music: the game's own theme and band, arranged to the bars of the cut."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parents[1] / "audio"))
from dsp import SR
from music import ANSWER, ANSWER_CHORDS, THEME, THEME_CHORDS, Band, arpeggio, chords, lead, near, strum
from voices import (bass, brush_swish, brush_tap, clap, epiano, flute, kalimba, musicbox, nylon, pad, piano, shaker, thump)

TEMPO = 108
BARS = 40
BAR = 4 * 60 / TEMPO
LEAD_IN = 0.05
WAKE, WORK, WILD, HEAT, FULL, HOME, NAME = 0, 4, 12, 20, 24, 32, 36

HEAT_CHORDS = "Bm9 | Gmaj7 | Em9 | A7sus"
HOME_CHORDS = "Gmaj9 | F#m7 | Em9 | A7sus | Dmaj9 | Gmaj9 | Dmaj9 | Dmaj9"


def drums(b, bars, kick, back, shake):
    for bar in bars:
        at = bar * 4
        for beat in (0, 2, 2.5) if bar % 2 else (0, 1.5, 2):
            b.hit(thump(b.r, 0.8), at + beat, kick * (1 if beat in (0, 2) else 0.6), wet=0.04)
        for beat in (1, 3):
            b.hit(clap(b.r, 0.6), at + beat, back, pan=0.08, wet=0.35)
            b.hit(brush_tap(b.r, 0.7), at + beat, back * 0.9, pan=-0.2)
        for k in range(8):
            b.hit(shaker(b.r, 0.75 if k % 2 else 0.45), at + k / 2, shake, pan=0.3)
        if bar % 4 == 3:
            for k in range(4):
                b.hit(brush_tap(b.r, 0.35 + 0.12 * k), at + 3 + k / 4, back, pan=-0.3 + 0.2 * k)


def walk(b, harmony, vel, gain, lively):
    for start, held, root, _ in harmony:
        deep = near(root, 38)
        steps = [(0, 1.4, deep), (1.5, 0.45, deep), (2, 1.4, deep + 7), (3.5, 0.45, deep + 12)] if lively else [(0, 2.8, deep), (3, 0.9, deep + 7)]
        for at, long, midi in steps:
            if at < held:
                b.note(bass, start + at, midi, min(long, held - at), vel if at in (0, 2) else vel * 0.75, gain, wet=0.05)


def score():
    b = Band("trailer", TEMPO, 4, BARS + 5, loose=0.005)
    text = " | ".join(["Dmaj9 | Gmaj7/D | Dmaj9 | A7sus", THEME_CHORDS, ANSWER_CHORDS, HEAT_CHORDS])
    low_half = lead(chords(text))
    high_half = [(start + FULL * 4, *rest) for start, *rest in lead(chords(THEME_CHORDS + " | " + HOME_CHORDS, shift=2), centre=64)]
    plan = low_half + high_half
    part = lambda first, last: [c for c in plan if first * 4 <= c[0] < last * 4]
    rolling = (0, 1, 2, 3, 4, 3, 2, 3)

    b.pads(0, part(0, WILD), vel=0.32, gain=0.45)
    b.pads(0, part(WILD, HEAT), vel=0.3, gain=0.35)
    b.pads(0, part(HEAT, FULL), vel=0.42, gain=0.7)
    b.pads(0, part(FULL, 40), vel=0.34, gain=0.48)

    hint = [[(None, 1.5), (74, .5), (76, .5), (78, 1.5)], [(None, 2), (74, 2)], [(None, 1.5), (74, .5), (76, .5), (81, 1.5)], [(76, 2), (69, .5), (71, .5), (73, 1)]]
    b.tune(kalimba, WAKE, hint, vel=0.5, gain=0.75, pan=0.25, wet=0.6)
    arpeggio(b, 0, part(2, WORK), rolling, vel=0.26, gain=0.55)

    arpeggio(b, 0, part(WORK, WILD), rolling, vel=0.32, gain=0.6)
    walk(b, part(WORK, WILD), 0.52, 0.75, False)
    b.tune(piano, WORK, THEME, vel=0.68, gain=1.05, wet=0.32)
    b.tune(kalimba, WORK + 4, THEME[4:], shift=12, vel=0.3, gain=0.4, pan=0.4, wet=0.6)
    for bar in range(WORK, WILD):
        for k in range(8):
            b.hit(shaker(b.r, 0.6 if k % 2 else 0.35), bar * 4 + k / 2, 0.45, pan=0.3)
        if bar >= WORK + 4:
            b.hit(thump(b.r, 0.6), bar * 4, 0.32, wet=0.04)
            b.hit(thump(b.r, 0.5), bar * 4 + 2, 0.26, wet=0.04)
            b.hit(brush_tap(b.r, 0.6), bar * 4 + 1, 0.7, pan=-0.2)
            b.hit(brush_tap(b.r, 0.6), bar * 4 + 3, 0.7, pan=-0.2)

    walk(b, part(WILD, HEAT), 0.62, 0.8, True)
    b.tune(flute, WILD, ANSWER, vel=0.55, gain=0.62, pan=0.1, wet=0.5)
    b.tune(kalimba, WILD, ANSWER, vel=0.42, gain=0.55, pan=0.35, wet=0.5)
    b.tune(piano, WILD, ANSWER, shift=-12, vel=0.4, gain=0.7, pan=-0.1)
    strums(b, part(WILD, HEAT), 0.44, 0.6)
    drums(b, range(WILD, HEAT), 0.4, 0.75, 0.55)

    for start, held, root, notes in part(HEAT, FULL):
        for k in range(8):
            swell = 0.5 + 0.5 * (start / 4 + k / 8 - HEAT) / 4
            b.note(epiano, start + k / 2, near(root, 43) + (12 if k % 4 == 3 else 0), 0.4, 0.55 * swell, 0.6, pan=-0.15, wet=0.25)
            b.note(piano, start + k / 2, near(root, 31), 0.6, 0.45 * swell, 0.6, wet=0.2)
        b.hit(thump(b.r, 1.0), start, 0.6, wet=0.2)
        b.hit(thump(b.r, 0.8), start + 2.5, 0.35, wet=0.15)
        b.note(piano, start + 2, notes[-1] + 12, 2, 0.4, 0.7, pan=0.2, wet=0.6)
        b.note(piano, start + 3, notes[-2] + 12, 1, 0.32, 0.7, pan=0.2, wet=0.6)
    b.hit(brush_swish(b.r, 2 * b.beat, 0.9), FULL * 4 - 2, 1.6, wet=0.3)
    b.tune(piano, FULL - 1, [[(None, 2), (71, .5), (73, .5), (75, 1)]], vel=0.6, gain=0.9)

    walk(b, part(FULL, HOME), 0.68, 0.85, True)
    arpeggio(b, 0, part(FULL, HOME), rolling, vel=0.34, gain=0.5, step=0.5)
    b.tune(piano, FULL, THEME, shift=2, vel=0.76, gain=1.05, wet=0.3)
    b.tune(flute, FULL, THEME, shift=2, vel=0.56, gain=0.58, pan=0.12, wet=0.5)
    b.tune(kalimba, FULL, THEME, shift=14, vel=0.42, gain=0.42, pan=0.4, wet=0.55)
    strums(b, part(FULL, HOME), 0.52, 0.7)
    drums(b, range(FULL, HOME), 0.5, 1.0, 0.65)

    arpeggio(b, 0, part(HOME, NAME), rolling, vel=0.27, gain=0.6)
    walk(b, part(HOME, NAME + 1), 0.45, 0.75, False)
    ending = [[(83, 2), (81, 1), (78, 1)], [(81, 2.5), (76, 1.5)], ANSWER[6], [(76, 2), (69, .5), (71, .5), (73, 1)], ANSWER[7]]
    b.tune(piano, HOME, ending, shift=2, vel=0.52, gain=1.0, wet=0.45)
    b.tune(flute, HOME, ending[:4], shift=2, vel=0.36, gain=0.4, pan=0.15, wet=0.6)
    strum(b, NAME * 4, [40, 47, *part(NAME, NAME + 1)[0][3]], 7, 0.5, 0.8, 0, 0.5, piano, 0.03)
    b.hit(thump(b.r, 0.8), NAME * 4, 0.45, wet=0.2)
    b.tune(musicbox, NAME, [[(None, 1.5), (76, .5), (78, .5), (80, 1.5)], [(None, 2), (76, 2)], [(None, 1.5), (76, .5), (78, .5), (83, 1.5)]],
           vel=0.4, gain=0.5, pan=0.2, wet=0.8)

    tape = b.master(2.2, 0.48, bright=10000)[:, : int((BARS * BAR + LEAD_IN) * SR)]
    bars = np.arange(tape.shape[1]) / SR / BAR
    tape *= np.interp(bars, (0, 4, 11.8, 12, 23.5, 24, 32, 36), (0.75, 0.8, 0.86, 0.95, 0.95, 1.1, 1.05, 1.0))
    fade = np.clip((BARS * BAR - np.arange(tape.shape[1]) / SR) / (2.2 * BAR), 0, 1)
    return tape * np.sin(fade * np.pi / 2) ** 2


def strums(b, harmony, vel, gain):
    for start, held, _, notes in harmony:
        for at, long in ((0, 0.9), (1, 0.4), (1.5, 0.9), (2.5, 0.4), (3, 0.4), (3.5, 0.4)):
            if at < held:
                strum(b, start + at, notes if at in (0, 1.5) else notes[1:], long, vel if at in (0, 1.5) else vel * 0.7, gain, spread=0.01)
