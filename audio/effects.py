"""One-shots and short loops. Each function takes its own random source and returns mono samples."""
import numpy as np

from dsp import (SR, TAU, add, bubble, bubbles, bump, clock, drift, env, glide, hz, low, modes, noise, room,
                 samples, sequence, soften, sweep, tone)
from recordings import clip, faded, ring, sparser
from voices import kalimba, musicbox, nylon, pad


def burst(r, seconds, lo, hi, attack, decay, gain=1.0, order=2):
    n = samples(seconds)
    return noise(r, n / SR, lo, hi, order) * env(n, attack, decay) * gain


def knock(r, base=190, life=0.05, weight=1.0, seconds=0.3):
    """Wood: a few resonances and a low push."""
    ratios = np.array([1, 1.62, 2.41, 3.55, 5.1]) * r.uniform(0.985, 1.015, 5)
    wood = modes(r, seconds, base * ratios, [1, 0.7, 0.42, 0.22, 0.1], life * np.array([1, 0.8, 0.6, 0.42, 0.3]))
    return wood + 0.75 * weight * thud(r, base * 0.72, seconds=seconds)


def thud(r, f=80, life=0.045, seconds=0.3):
    t = clock(seconds)
    return np.sin(TAU * np.cumsum(f * (1 + 0.7 * np.exp(-t / 0.012))) / SR) * env(len(t), 0.004, life)


def ceramic(r, f, seconds=0.4, life=0.09):
    ratios = [1, 1.51, 2.36, 3.17]
    return modes(r, seconds, [f * x for x in ratios], [1, 0.5, 0.28, 0.12], [life, life * 0.7, life * 0.45, life * 0.3])


def grains(r, seconds, rate, make, level=lambda x: 1.0, ring=False):
    """Scatters little sounds over time."""
    out = np.zeros(samples(seconds))
    for _ in range(int(rate * seconds)):
        at = r.uniform(0, 1)
        add(out, at * seconds, make() * level(at) * r.uniform(0.2, 1) ** 1.5, ring)
    return out


def bean(r, lo=700, hi=1900):
    f = r.uniform(lo, hi)
    return modes(r, 0.05, [f, f * 1.7], [1, 0.4], [0.008, 0.004], 0.0008)


def step_grass(r):
    out = sequence(0.24, (0, burst(r, 0.2, 700, 2600, 0.02, 0.035)), (0.05, burst(r, 0.17, 500, 2000, 0.03, 0.03), 0.7),
                   (0, thud(r, 75, 0.03, 0.2), 0.9))
    return out


def step_stone(r):
    return sequence(0.2, (0, modes(r, 0.15, [520, 940, 1480, 2150], [1, 0.8, 0.4, 0.15], [0.016, 0.012, 0.009, 0.006])),
                    (0, thud(r, 105, 0.025, 0.2), 1.1), (0.012, burst(r, 0.12, 700, 2400, 0.004, 0.018), 0.16))


def step_wood(r):
    return sequence(0.26, (0, knock(r, 165, 0.035, 1.0, 0.24)), (0.045, knock(r, 230, 0.02, 0.2, 0.2), 0.28))


def step_dirt(r):
    crumbs = grains(r, 0.14, 160, lambda: burst(r, 0.02, 400, 1800, 0.001, 0.004), lambda x: 1 - x)
    return sequence(0.22, (0, burst(r, 0.2, 180, 1100, 0.01, 0.035), 0.8), (0.01, crumbs, 0.7), (0, thud(r, 70, 0.035, 0.2), 1.1))


def dash(r):
    path = glide([(0, 350), (0.12, 1300), (0.34, 380)], 0.34)
    return sweep(r, path) * bump(len(path), 0.35, 1.1)


def water_pour(r):
    drops = bubbles(r, 0.85, 170, 420, 1700, ring=False, level=lambda x: np.sin(np.pi * x) ** 0.5)
    spray = noise(r, 1.1, 900, 3200, 1) * bump(samples(1.1), 0.35, 0.7) * 0.05
    return sequence(1.1, (0, drops, 0.5), (0, spray))


def plant(r):
    pat = lambda f: thud(r, f, 0.04) + burst(r, 0.3, 150, 900, 0.008, 0.03, 0.35)
    leaf = burst(r, 0.22, 1100, 3000, 0.05, 0.05, 0.12)
    return sequence(0.5, (0, pat(95)), (0.14, pat(80), 0.75), (0.2, leaf))


def dig(r):
    path = glide([(0, 1500), (0.1, 900), (0.32, 320)], 0.32)
    scrape = sweep(r, path, 0.9) * bump(len(path), 0.2, 0.8)
    crumbs = grains(r, 0.25, 90, lambda: burst(r, 0.025, 350, 1500, 0.001, 0.005), lambda x: 1 - x)
    blade = modes(r, 0.2, [1130, 1890], [1, 0.4], [0.03, 0.02])
    return sequence(0.5, (0, scrape, 0.55), (0, blade, 0.05), (0.06, thud(r, 72, 0.06), 1.2), (0.2, crumbs, 0.4))


def pickup(r):
    return sequence(0.5, (0, kalimba(74, 0, 0.6, r)[:samples(0.4)] * env(samples(0.4), 0.001, 0.09)),
                    (0.055, kalimba(81, 0, 0.7, r)[:samples(0.42)] * env(samples(0.42), 0.001, 0.12)))


def pop(r):
    n = samples(0.09)
    blip = tone(glide([(0, 330), (0.045, 760), (0.09, 820)], 0.09)) * env(n, 0.004, 0.022)
    snap = burst(r, 0.04, 800, 2600, 0.001, 0.005, 0.12)
    return sequence(0.18, (0, snap), (0.004, blip), (0.004, thud(r, 120, 0.02, 0.12), 0.3))


def pick_bad(r):
    n = samples(0.2)
    slump = tone(glide([(0, 190), (0.2, 118)], 0.2)) * env(n, 0.006, 0.05)
    return sequence(0.28, (0, slump), (0, burst(r, 0.2, 150, 650, 0.006, 0.035, 0.3)))


def wash_bean(r):
    drops = bubbles(r, 0.25, 45, 450, 1300, ring=False)
    return sequence(0.5, (0, drops, 0.7), (0.02, bean(r), 0.25), (0.09, bean(r), 0.18), (0.0, burst(r, 0.3, 500, 1800, 0.05, 0.05, 0.07)))


def crack(r):
    shell = burst(r, 0.05, 900, 3800, 0.0008, 0.005, 0.5)
    body = modes(r, 0.12, [430, 980, 1650, 2500], [0.8, 1, 0.5, 0.2], [0.02, 0.014, 0.009, 0.006], 0.0008)
    return soften(sequence(0.2, (0.002, shell), (0.002, body), (0.016, bean(r), 0.25)), 5200)


def grind(r):
    """Four turns of a hand mill: beans that break, a scrape per half turn, and the wooden box now and then."""
    turn, turns = 0.667, 4
    seconds = turn * turns
    t = clock(seconds)
    push = 0.25 + 0.75 * np.sin(np.pi * t / turn) ** 2
    crunch = grains(r, seconds, 150, lambda: bean(r, 500, 1900) if r.uniform(0, 1) < 0.8 else burst(r, 0.03, 700, 2800, 0.001, 0.006, 0.7), ring=True)
    out = 0.9 * crunch * push + 0.05 * noise(r, seconds, 500, 1900) * push ** 2
    for i in range(turns):
        add(out, (i + 0.5) * turn + r.normal(0, 0.02), knock(r, 260 * r.uniform(0.94, 1.06), 0.03, 0.2, 0.2) * r.uniform(0.1, 0.2), ring=True)
    return out


def tamp(r):
    press = burst(r, 0.25, 250, 1200, 0.09, 0.05, 0.16)
    return sequence(0.45, (0, press), (0.1, knock(r, 150, 0.035, 1.2)), (0.1, ceramic(r, 740, 0.2, 0.03), 0.12), (0.235, knock(r, 200, 0.02, 0.2), 0.22))


def brew(r):
    seconds = 2.0
    return 0.7 * bubbles(r, seconds, 65, 520, 1800) + 0.05 * noise(r, seconds, 300, 1100) * drift(r, seconds, 3, 0.6, 1)


def milk(r):
    seconds = 1.5
    stream = noise(r, seconds, 260, 900) * drift(r, seconds, 4, 0.7, 1)
    return 0.09 * stream + 0.6 * bubbles(r, seconds, 95, 330, 950) + 0.012 * noise(r, seconds, 1200, 3000, 1)


def recorded(name, start, seconds, lo, hi, order=3):
    """A stretch of a recording in mono."""
    return clip(name, start, seconds, lo, hi, order).mean(axis=0)


def roast_fire(r):
    return ring(sparser(recorded("campfire", 0, 14, 900, 3400), 40), 12)


def mill_wheel(r):
    """Water running off the paddles, and the soft knock of one of them now and then."""
    seconds = 9
    water = sum(ring(sparser(recorded("stream", start, 11, 500, 3500), 20), seconds) for start in (0, 60))
    water /= np.max(np.abs(water))
    for i in range(6):
        add(water, i * 1.5 + r.normal(0, 0.03), knock(r, 150 * r.uniform(0.95, 1.06), 0.05, 0.5, 0.4) * r.uniform(0.08, 0.16), ring=True)
    return water


def kettle_pour(r):
    return ring(recorded("pour", 0.3, 3.8, 600, 4200), 3)


def pull_pour(r):
    return ring(recorded("tub", 0, 6, 300, 1700, 2), 5) * drift(r, 5, 2, 0.6, 1)


def boil(r):
    return ring(recorded("bubbling", 1, 7, 250, 2200), 6) + 0.6 * ring(recorded("bubbling", 6, 7, 250, 2200), 6)


def steam_wand(r):
    seconds = 3.0
    hiss = noise(r, seconds, 800, 2200) * drift(r, seconds, 5, 0.6, 1)
    return 0.14 * hiss + 0.35 * bubbles(r, seconds, 45, 500, 1500) + 0.1 * noise(r, seconds, 350, 900) * drift(r, seconds, 7, 0.2, 1)


def rake(r):
    n = samples(0.55)
    teeth = 0.55 + 0.45 * tone(glide([(0, 26), (0.3, 44), (0.55, 30)], 0.55))
    drag = noise(r, n / SR, 500, 1900) * bump(n, 0.4, 0.8) * teeth
    return sequence(0.62, (0, drag, 0.3), (0.03, grains(r, 0.5, 90, lambda: bean(r), lambda x: np.sin(np.pi * x)), 0.6))


def spread(r):
    fall = grains(r, 0.75, 190, lambda: bean(r, 550, 1700), lambda x: (1 - x) ** 1.3)
    slide = noise(r, 0.7, 450, 1700) * bump(samples(0.7), 0.2) * 0.12
    return sequence(0.85, (0.01, fall, 0.7), (0, slide))


def star(midi, extra=0):
    def make(r):
        seconds = 1.1 + 0.5 * (extra > 0)
        out = np.zeros(samples(seconds))
        add(out, 0, kalimba(midi, 0, 0.8, r))
        add(out, 0.004, musicbox(midi, 0, 0.35, r))
        add(out, 0, kalimba(midi - 12, 0, 0.3, r))
        for i in range(extra):
            add(out, 0.07 + 0.07 * i, musicbox(midi + (4, 7, 12)[i], 0, 0.3 - 0.05 * i, r))
        return room(r, out * env(len(out), 0.001, seconds * 0.45), 0.7, 0.25, tail=0.1)
    return make


def melody(r, voice, notes, seconds, gain=0.8, decay=0.6):
    out = np.zeros(samples(seconds))
    for at, midi in notes:
        add(out, at, voice(midi, 0.8, gain, r))
    return out * np.minimum(1, (seconds - clock(seconds)) / decay)


def success(r):
    tune = [(0, 69), (0.11, 74), (0.22, 76), (0.34, 78), (0.56, 81)]
    out = melody(r, kalimba, tune, 1.6) + 0.45 * melody(r, nylon, [(0, 50), (0.34, 57), (0.35, 62), (0.56, 66)], 1.6)
    return room(r, out, 0.8, 0.22, tail=0.2)


def dull(r):
    notes = [(0, 62), (0.19, 60)]
    out = melody(r, lambda m, h, v, q: nylon(m, 0.14, v, q), notes, 0.65, decay=0.2)
    return out + sequence(0.65, (0, knock(r, 180, 0.02, 0), 0.1), (0.19, knock(r, 160, 0.02, 0), 0.1))


def coin(r):
    ting = lambda f: modes(r, 0.5, [f, f * 1.52, f * 2.27, f * 2.9], [1, 0.6, 0.25, 0.08], [0.11, 0.08, 0.05, 0.03])
    return room(r, sequence(0.6, (0, ting(1180), 0.7), (0.075, ting(1490)), (0.02, thud(r, 160, 0.02), 0.2)), 0.35, 0.12, tail=0.1)


def doorbell(r):
    ding = lambda f, g: g * modes(r, 1.3, [f * x for x in (0.5, 1, 1.19, 2.02, 2.76)], [0.35, 1, 0.45, 0.3, 0.1], [0.4, 0.42, 0.3, 0.16, 0.08])
    rings = [(0, ding(988, 1.0)), (0.13, ding(988, 0.5)), (0.26, ding(1319, 0.7)), (0.43, ding(988, 0.35)), (0.62, ding(1319, 0.2))]
    out = sequence(1.6, *rings, (0, knock(r, 210, 0.03, 0.4), 0.25))
    return room(r, soften(out, 4200) * np.minimum(1, (1.6 - clock(1.6)) / 0.4), 0.6, 0.2, tail=0.1)


def sip(r):
    path = glide([(0, 480), (0.24, 1250), (0.32, 1500)], 0.32)
    slurp = sweep(r, path, 0.5) * bump(len(path), 0.6) * (0.7 + 0.3 * tone(glide([(0, 24), (0.32, 38)], 0.32)))
    gulp = tone(glide([(0, 260), (0.05, 180), (0.09, 330)], 0.09)) * bump(samples(0.09))
    return sequence(0.62, (0, slurp, 0.45), (0.05, bubbles(r, 0.2, 40, 600, 1500, ring=False), 0.35), (0.44, gulp, 0.3))


def formants(f, peaks):
    return sum(g * np.exp(-((f - c) / w) ** 2) for c, w, g in peaks)


def voice(r, pitch, peaks, breath=0.02):
    """A hummed vowel along a pitch curve."""
    phase = TAU * np.cumsum(pitch) / SR
    middle = np.mean(pitch)
    out = np.zeros(len(pitch))
    for n in range(1, int(4200 / middle)):
        out += np.sin(n * phase + 0.4 * n) * n ** -0.7 * formants(n * middle, peaks)
    return out + breath * noise(r, len(pitch) / SR, 500, 2200)


def talk(f, scale):
    def make(r):
        pitch = glide([(0, f * 0.96), (0.03, f * 1.04), (0.085, f * 0.97)], 0.085)
        peaks = [(480 * scale, 260 * scale, 1), (980 * scale, 260 * scale, 0.5), (2300 * scale, 500, 0.07), (f, f * 0.6, 0.5)]
        return voice(r, pitch, peaks) * bump(len(pitch), 0.3, 0.8)
    return make


def purr(r):
    seconds = 2.2
    t = clock(seconds)
    rate = 24 + 3 * np.sin(TAU * t / 1.1)
    pulse = np.maximum(tone(rate), 0) ** 2
    breath = 0.45 + 0.55 * np.sin(np.pi * np.clip(t / 1.1 % 1, 0, 1)) ** 0.7
    chest = noise(r, seconds, 70, 330) + 0.35 * noise(r, seconds, 330, 900)
    return chest * pulse * breath * bump(len(t), 0.4, 0.35)


def chicken(r):
    peaks = [(850, 420, 1), (1700, 500, 0.35), (420, 200, 0.5)]
    bok = lambda f, s: voice(r, glide([(0, f * 0.8), (s * 0.3, f * 1.15), (s, f * 0.75)], s), peaks, 0.05) * bump(samples(s), 0.25)
    tail = voice(r, glide([(0, 380), (0.12, 640), (0.24, 560), (0.36, 400)], 0.36), peaks, 0.05) * bump(samples(0.36), 0.35)
    return room(r, sequence(1.05, (0, bok(400, 0.1), 0.7), (0.19, bok(430, 0.09), 0.6), (0.36, bok(410, 0.1), 0.75), (0.56, tail)), 0.25, 0.1, tail=0.1)


def bird_flap(r):
    out = np.zeros(samples(0.95))
    at = 0.0
    for i in range(9):
        n = samples(0.075)
        flap = noise(r, n / SR, 260, 1300) * bump(n, 0.4, 1.2) + 0.7 * thud(r, 110, 0.02, 0.075)[:n] * bump(n)
        add(out, at, flap * (1 - i / 10) ** 1.2)
        at += 0.075 + 0.005 * i
    return out


def ui_move(r):
    return sequence(0.07, (0, knock(r, 520, 0.01, 0, 0.06)))


def ui_yes(r):
    return melody(r, kalimba, [(0, 74), (0.075, 81)], 0.45, 0.7, 0.35)


def ui_no(r):
    return melody(r, kalimba, [(0, 69), (0.085, 64)], 0.4, 0.7, 0.32)


def page(r):
    path = glide([(0, 700), (0.16, 1650), (0.4, 850)], 0.4)
    paper = sweep(r, path, 0.9) * bump(len(path), 0.45, 0.9) * drift(r, 0.4, 45, 0.25, 1)
    return sequence(0.5, (0, paper, 0.5), (0.33, burst(r, 0.12, 300, 1500, 0.004, 0.015), 0.35), (0.33, thud(r, 130, 0.02, 0.12), 0.25))


def wheel_spin(r):
    """Wet clay under the hands, once a turn."""
    seconds = 4.0
    turn = 0.5 + 0.5 * np.sin(TAU * 1.5 * clock(seconds))
    clay = noise(r, seconds, 350, 1300) * (0.08 + 0.92 * turn ** 3) * drift(r, seconds, 3, 0.4, 1)
    return 0.15 * clay + 0.2 * bubbles(r, seconds, 9, 380, 900)


def kiln_light(r):
    strike = sweep(r, glide([(0, 1500), (0.2, 2600)], 0.2), 0.8) * bump(samples(0.2), 0.7) * drift(r, 0.2, 60, 0.4, 1)
    catch = sweep(r, glide([(0, 130), (0.18, 420), (0.9, 150)], 0.9), 0.9) * bump(samples(0.9), 0.22, 0.8)
    spit = grains(r, 0.7, 24, lambda: burst(r, 0.03, 700, 2800, 0.0008, 0.004), lambda x: 1 - x)
    return sequence(1.3, (0, strike, 0.22), (0.2, catch, 0.8), (0.4, spit, 0.3))


def kiln_open(r):
    iron = lambda f, g: g * modes(r, 0.6, [f, f * 1.71, f * 2.62, f * 3.4], [1, 0.6, 0.3, 0.1], [0.12, 0.08, 0.05, 0.03])
    squeal = voice(r, glide([(0, 170), (0.25, 235), (0.5, 205)], 0.5), [(700, 350, 1), (1400, 400, 0.4)], 0.05) * bump(samples(0.5), 0.5)
    warm = sweep(r, glide([(0, 200), (0.3, 520), (0.8, 220)], 0.8), 0.9) * bump(samples(0.8), 0.3)
    return room(r, sequence(1.3, (0, iron(410, 1.0)), (0, thud(r, 90, 0.05), 0.8), (0.09, iron(520, 0.4)), (0.18, squeal, 0.16), (0.4, warm, 0.45)), 0.4, 0.15, tail=0.1)


def saw(r):
    def stroke(seconds, top):
        n = samples(seconds)
        teeth = 0.45 + 0.55 * np.maximum(tone(glide([(0, 55), (seconds / 2, 105), (seconds, 60)], seconds)), 0)
        return sweep(r, glide([(0, top * 0.7), (seconds / 2, top), (seconds, top * 0.75)], seconds), 1.0) * teeth * bump(n, 0.5, 0.7)
    return sequence(0.82, (0, stroke(0.34, 1500)), (0.42, stroke(0.36, 1050), 0.8))


def hammer_good(r):
    nail = modes(r, 0.35, [1240, 2070, 2960], [1, 0.45, 0.15], [0.06, 0.04, 0.02])
    return sequence(0.45, (0, knock(r, 235, 0.045, 1.0)), (0, nail, 0.35))


def hammer_bad(r):
    buzz = modes(r, 0.25, [310, 327, 690], [1, 0.9, 0.3], [0.05, 0.05, 0.02])
    return sequence(0.35, (0, knock(r, 118, 0.025, 1.3)), (0.018, buzz, 0.3), (0.05, knock(r, 140, 0.02, 0.3), 0.3))


def place(r):
    return sequence(0.45, (0, knock(r, 128, 0.045, 1.3)), (0.065, knock(r, 150, 0.035, 0.6), 0.5), (0.0, burst(r, 0.2, 200, 900, 0.01, 0.04), 0.12))


def lift(r):
    rise = sweep(r, glide([(0, 260), (0.24, 820)], 0.24), 0.7) * bump(samples(0.24), 0.55)
    creak = voice(r, glide([(0, 120), (0.16, 165)], 0.16), [(520, 260, 1), (1100, 300, 0.4)], 0.02) * bump(samples(0.16))
    return sequence(0.36, (0, knock(r, 210, 0.025, 0.4), 0.5), (0.02, creak, 0.14), (0.04, rise, 0.45))


def sign_flip(r):
    link = lambda: modes(r, 0.08, [r.uniform(1300, 2300)], [1], [0.02])
    chain = grains(r, 0.4, 22, link, lambda x: 1 - x)
    swing = sweep(r, glide([(0, 400), (0.1, 900), (0.2, 450)], 0.2)) * bump(samples(0.2))
    return sequence(0.62, (0, chain, 0.13), (0, swing, 0.25), (0.17, knock(r, 260, 0.03, 0.4)), (0.27, knock(r, 285, 0.025, 0.2), 0.45), (0.37, knock(r, 270, 0.02, 0.1), 0.2))


def sleep(r):
    out = melody(r, musicbox, [(0, 78), (0.36, 76), (0.74, 74), (1.2, 69)], 3.0, 0.55, 1.2)
    for midi in (50, 57, 61, 64):
        add(out, 0, pad(midi, 1.4, 0.25, r))
    return room(r, out, 1.4, 0.35, tail=0.3)


def rooster(r):
    peaks = [(950, 420, 1), (1900, 500, 0.4), (600, 200, 0.5)]
    curve = [(0, 480), (0.09, 640), (0.16, 560), (0.2, 700), (0.36, 760), (0.42, 640), (0.55, 880), (0.95, 850), (1.35, 520)]
    call = voice(r, glide(curve, 1.35), peaks, 0.04)
    loud = glide([(0, 0), (0.05, 0.8), (0.17, 0.25), (0.22, 0.9), (0.38, 0.3), (0.5, 1), (0.95, 0.8), (1.35, 0)], 1.35)
    return call * loud


def wake(r):
    far = soften(room(r, rooster(r), 1.6, 0.9, 1800, tail=0.9), 1500, 1)
    chime = melody(r, kalimba, [(0, 69), (0.2, 74), (0.4, 76), (0.62, 78), (1.0, 81)], 2.4, 0.5, 1.0)
    chime += 0.6 * melody(r, musicbox, [(0.62, 78), (1.0, 81)], 2.4, 0.4, 1.0)
    return sequence(3.9, (0, far / np.max(np.abs(far)), 0.3), (1.35, room(r, chime, 1.2, 0.3, tail=0.1)))


def quest(r):
    out = melody(r, kalimba, [(0, 69), (0.14, 74), (0.28, 76), (0.42, 78), (0.72, 81), (1.02, 86)], 2.6, 0.75, 1.1)
    out += 0.5 * melody(r, nylon, [(0, 50), (0.14, 57), (0.42, 62), (0.72, 66), (1.02, 69)], 2.6, 0.7, 1.1)
    out += 0.35 * melody(r, musicbox, [(0.72, 81), (1.02, 90), (1.14, 93)], 2.6, 0.5, 1.1)
    for midi in (57, 61, 66):
        add(out, 0.6, pad(midi, 0.9, 0.16, r))
    return room(r, out * np.minimum(1, (2.6 - clock(2.6)) / 0.5), 1.2, 0.28, tail=0.2)


def wish(r):
    seconds = 3.0
    t = clock(seconds)
    out = np.zeros(len(t))
    for i, midi in enumerate((50, 57, 62, 66, 69, 73, 76)):
        f = hz(midi)
        swell = bump(len(t), 0.45 + 0.02 * i, 1.0)
        out += 0.17 * swell * sum(np.sin(TAU * f * c * t + r.uniform(0, TAU)) for c in (0.998, 1.0025)) * (0.9 + 0.1 * np.sin(TAU * (3 + i * 0.4) * t))
    for i, midi in enumerate((69, 74, 76, 78, 81, 83, 86, 88, 90)):
        add(out, 0.35 + 0.13 * i + r.normal(0, 0.008), musicbox(midi, 0, 0.32 - 0.018 * i, r))
    add(out, 0.1, sweep(r, glide([(0, 500), (1.4, 2400)], 1.4), 0.5) * bump(samples(1.4), 0.7, 1.5) * 0.05)
    return room(r, out * np.minimum(1, (seconds - t) / 1.1), 1.8, 0.4, tail=0.2)


def sit(r):
    cloth = noise(r, 0.26, 350, 1500, 1) * bump(samples(0.26), 0.4) * drift(r, 0.26, 30, 0.4, 1)
    creak = voice(r, glide([(0, 150), (0.14, 118)], 0.14), [(480, 240, 1), (1000, 300, 0.4)], 0.02) * bump(samples(0.14))
    return sequence(0.45, (0, cloth, 0.22), (0.08, knock(r, 120, 0.03, 1.2), 0.8), (0.17, creak, 0.12))


def splash(r):
    slap = sweep(r, glide([(0, 1500), (0.12, 900), (0.5, 420)], 0.5), 1.1) * env(samples(0.5), 0.012, 0.09)
    drops = bubbles(r, 0.65, 110, 320, 1500, ring=False, level=lambda x: (1 - x) ** 1.5)
    return sequence(0.95, (0, slap, 0.4), (0.03, drops, 0.9), (0, thud(r, 85, 0.05), 0.5))


def machine(r):
    out = np.zeros(samples(1.5))
    for i in range(18):
        at = 0.06 + i * 0.07 + r.normal(0, 0.002)
        f = 900 if i % 2 else 720
        add(out, at, modes(r, 0.08, [f, f * 1.63, f * 2.3], [1, 0.5, 0.2], [0.012, 0.009, 0.006]) * (0.35 + 0.25 * np.sin(np.pi * i / 17)))
    n = samples(1.4)
    pitch = glide([(0, 90), (0.35, 175), (1.1, 170), (1.4, 105)], 1.4)
    whirr = sum(a * tone(pitch * k) for k, a in ((1, 1), (2, 0.6), (3, 0.3), (5, 0.12))) * bump(n, 0.4, 0.6)
    ping = modes(r, 0.5, [1175, 1960, 2890], [1, 0.3, 0.12], [0.13, 0.08, 0.04])
    return room(r, sequence(1.7, (0, out), (0, whirr, 0.13), (1.18, ping, 0.28)), 0.3, 0.1, tail=0.05)


def drip(r):
    return sequence(0.3, (0, bubble(980, rise=0.18)), (0.075, bubble(1420, rise=0.15), 0.3))


def foam_rise(r):
    seconds = 1.1
    fizz = sweep(r, glide([(0, 500), (0.8, 1900), (seconds, 1500)], seconds), 0.9) * bump(samples(seconds), 0.7)
    small = bubbles(r, 0.85, 130, 600, 2000, ring=False, level=lambda x: x)
    return sequence(1.3, (0, fizz, 0.25), (0.1, small, 0.5))


def boil_over(r):
    seconds = 1.3
    hiss = sweep(r, glide([(0, 2600), (0.3, 1900), (seconds, 1200)], seconds), 1.0) * env(samples(seconds), 0.03, 0.32) * drift(r, seconds, 40, 0.5, 1)
    spit = grains(r, 1.1, 45, lambda: burst(r, 0.03, 700, 2800, 0.0008, 0.004), lambda x: (1 - x) ** 1.5)
    return soften(sequence(1.4, (0, hiss, 0.5), (0.02, spit, 0.45), (0, bubbles(r, 0.4, 40, 350, 1100, ring=False), 0.4)), 4000)


def lever(r):
    iron = lambda f, g: g * modes(r, 0.4, [f, f * 1.71, f * 2.62], [1, 0.5, 0.2], [0.06, 0.04, 0.025])
    creak = voice(r, glide([(0, 150), (0.16, 215), (0.34, 180)], 0.34), [(650, 320, 1), (1350, 400, 0.35)], 0.03) * bump(samples(0.34), 0.5)
    return sequence(0.75, (0, iron(690, 0.2)), (0.02, creak, 0.14), (0.36, iron(430, 0.6)), (0.36, knock(r, 140, 0.035, 1.1), 0.7), (0.42, iron(560, 0.15)))


def ice(r):
    cube = lambda f: modes(r, 0.35, [f, f * 1.47, f * 2.1, f * 2.9], [1, 0.6, 0.3, 0.12], [0.07, 0.045, 0.03, 0.02], 0.001)
    drops = [(at, cube(f), gain) for at, f, gain in ((0, 1240, 0.8), (0.09, 1480, 0.5), (0.2, 1130, 0.9), (0.27, 1660, 0.35), (0.41, 1370, 0.6), (0.52, 1560, 0.25))]
    bumps = [(at, knock(r, 330, 0.015, 0.2, 0.12), 0.25) for at in (0, 0.2, 0.41)]
    return room(r, sequence(0.95, *drops, *bumps), 0.3, 0.12, tail=0.05)


def sugar(r):
    grain = lambda: burst(r, 0.012, 1300, 3600, 0.0006, 0.002)
    fall = grains(r, 0.4, 420, grain, lambda x: np.sin(np.pi * x) ** 0.7)
    slide = noise(r, 0.42, 1200, 3200) * bump(samples(0.42), 0.35) * 0.07
    return soften(sequence(0.65, (0, fall, 0.35), (0, slide), (0.44, ceramic(r, 1330, 0.2, 0.04), 0.25)), 3600)


def spice(r):
    tick = lambda f: modes(r, 0.1, [f, f * 1.6, f * 2.3], [1, 0.5, 0.2], [0.014, 0.01, 0.006])
    return sequence(0.45, (0, tick(860), 0.8), (0, ceramic(r, 1180, 0.3, 0.05), 0.35), (0.085, tick(1010), 0.45), (0.15, tick(930), 0.25), (0.15, ceramic(r, 1190, 0.25, 0.04), 0.12))


def squirt(r):
    seconds = 0.6
    path = glide([(0, 300), (0.15, 620), (0.45, 430), (seconds, 260)], seconds)
    wet = sweep(r, path, 0.7) * bump(len(path), 0.35, 0.8) * (0.65 + 0.35 * tone(glide([(0, 34), (seconds, 21)], seconds)))
    return sequence(0.8, (0, wet, 0.4), (0.04, bubbles(r, 0.5, 40, 260, 700, ring=False), 0.45), (0.56, bubble(420, rise=0.1), 0.4))


def dial(r):
    return sequence(0.12, (0, modes(r, 0.08, [1150, 1870, 2760], [1, 0.5, 0.2], [0.009, 0.006, 0.004])), (0, knock(r, 300, 0.012, 0.3, 0.1), 0.5),
                    (0.028, modes(r, 0.06, [1380, 2210], [1, 0.4], [0.006, 0.004]), 0.35))


def cup_down(r):
    return faded(recorded("cups", 0.55, 0.5, 130, 4500), 0.004, 0.3)


def pour_out(r):
    stream = faded(recorded("pour", 0.6, 1.05, 400, 3200), 0.12, 0.3)
    return sequence(1.3, (0, stream), (1.02, bubble(760, rise=0.15), 0.25), (1.14, bubble(910, rise=0.15), 0.14))


def sink(r):
    fall = recorded("tub", 1, 1.0, 300, 2600)
    gurgle = bubbles(r, 0.75, 40, 230, 620, ring=False, level=lambda x: np.sin(np.pi * x))
    return sequence(1.6, (0, fall * env(len(fall), 0.03, 0.4)), (0.6, gurgle, 0.5))


def rustle(r):
    return faded(recorded("leaves", 0.15, 1.05, 500, 4000), 0.08, 0.4)


def paper_found(r):
    out = np.zeros(samples(1.9))
    add(out, 0, 0.5 * faded(recorded("paper", 0.5, 1.1, 450, 4000), 0.05, 0.25))
    for i, midi in enumerate((81, 86, 90)):
        add(out, 0.85 + 0.09 * i, musicbox(midi, 0, 0.3 - 0.04 * i, r))
    return room(r, out * np.minimum(1, (1.9 - clock(1.9)) / 0.5), 0.8, 0.25, tail=0.2)


def discover(r):
    seconds = 2.1
    out = melody(r, kalimba, [(0, 74), (0.1, 78), (0.2, 81), (0.36, 79), (0.46, 81), (0.6, 86)], seconds, 0.75, 0.9)
    out += 0.5 * melody(r, nylon, [(0, 50), (0.2, 57), (0.36, 55), (0.6, 62), (0.61, 66)], seconds, 0.7, 0.9)
    out += 0.35 * melody(r, musicbox, [(0.6, 90), (0.7, 93), (0.8, 98)], seconds, 0.5, 0.9)
    for midi in (57, 62, 66):
        add(out, 0.45, pad(midi, 0.7, 0.15, r)[:len(out) - samples(0.45)])
    return room(r, out * np.minimum(1, (seconds - clock(seconds)) / 0.6), 1.0, 0.26, tail=0.2)


def axe_hit(r):
    chips = grains(r, 0.12, 90, lambda: bean(r, 500, 1500), lambda x: 1 - x)
    return sequence(0.4, (0, knock(r, 145, 0.045, 1.5)), (0, burst(r, 0.06, 500, 2600, 0.001, 0.009, 0.5)), (0.03, chips, 0.3))


def pick_hit(r):
    steel = modes(r, 0.4, [1480, 2310, 3370], [1, 0.5, 0.2], [0.07, 0.045, 0.025])
    grit = grains(r, 0.2, 120, lambda: bean(r, 700, 2400), lambda x: 1 - x)
    return sequence(0.45, (0, thud(r, 120, 0.03), 1.0), (0, steel, 0.3), (0, burst(r, 0.05, 700, 3400, 0.001, 0.008, 0.5)), (0.04, grit, 0.35))


def glint(r):
    return room(r, sequence(0.5, (0, musicbox(93, 0, 0.5, r)[:samples(0.5)]), (0.03, musicbox(100, 0, 0.3, r)[:samples(0.45)])) * env(samples(0.5), 0.001, 0.14), 0.4, 0.2, tail=0.1)


def tree_creak(r):
    fibres = grains(r, 1.2, 38, lambda: knock(r, r.uniform(210, 420), 0.012, 0.3, 0.08), lambda x: 0.15 + x ** 1.5)
    return sequence(1.35, (0, fibres), (1.0, knock(r, 120, 0.04, 1.2), 0.9))


def tree_fall(r):
    leaves = faded(recorded("leaves", 0.15, 1.2, 350, 3600), 0.02, 0.8)
    twigs = grains(r, 0.7, 40, lambda: bean(r, 500, 1600), lambda x: (1 - x) ** 2)
    return sequence(1.4, (0.02, thud(r, 58, 0.11, 0.6), 1.5), (0.02, knock(r, 95, 0.06, 1.2), 0.6), (0, leaves, 1.0), (0.05, twigs, 0.4), (0.24, thud(r, 66, 0.07, 0.4), 0.6))


def rock_break(r):
    rubble = grains(r, 0.8, 55, lambda: knock(r, r.uniform(170, 520), 0.014, 0.6, 0.1), lambda x: (1 - x) ** 1.5)
    return sequence(1.0, (0, thud(r, 74, 0.07, 0.4), 1.4), (0, burst(r, 0.3, 300, 2400, 0.002, 0.05, 0.7)), (0.03, rubble, 0.7))


def bounce(r):
    """A blade that finds nothing to bite."""
    steel = modes(r, 0.7, [2080, 2870, 4120, 1310], [1, 0.6, 0.25, 0.5], [0.16, 0.1, 0.05, 0.08])
    return sequence(0.8, (0, knock(r, 300, 0.02, 0.8), 0.7), (0, steel, 0.5), (0.05, modes(r, 0.4, [2110, 2900], [1, 0.5], [0.08, 0.05]), 0.18))


def boing(r):
    """Somebody lands on a mattress full of water."""
    seconds = 0.7
    t = clock(seconds)
    pitch = glide([(0, 92), (0.05, 74), (0.16, 128), (0.3, 104), (0.46, 122), (seconds, 112)], seconds)
    skin = tone(pitch) * env(len(t), 0.006, 0.17) + 0.3 * tone(2 * pitch) * env(len(t), 0.006, 0.09)
    slosh = noise(r, seconds, 220, 900) * bump(len(t), 0.35, 1.4)
    return sequence(0.9, (0, skin), (0, thud(r, 66, 0.05, 0.3), 0.6), (0.05, slosh, 0.1), (0.1, bubbles(r, 0.6, 16, 260, 620), 0.35))


def yawn(r):
    peaks = [(620, 260, 1), (1150, 300, 0.45), (2600, 500, 0.05), (300, 180, 0.4)]
    pitch = glide([(0, 250), (0.25, 330), (0.6, 345), (1.2, 235), (1.5, 205)], 1.5)
    loud = glide([(0, 0), (0.12, 0.35), (0.45, 1), (0.9, 0.75), (1.5, 0)], 1.5)
    return room(r, voice(r, pitch, peaks, 0.05) * loud, 0.3, 0.12, tail=0.1)


def door(r):
    """The latch, and a door that is heavier than it looks."""
    latch = modes(r, 0.12, [1450, 2300, 980], [0.6, 0.3, 0.5], [0.018, 0.01, 0.025])
    wood = noise(r, 0.32, 160, 700) * bump(samples(0.32), 0.4, 1.2)
    return sequence(0.75, (0, latch, 0.45), (0.05, wood, 0.22), (0.3, knock(r, 120, 0.05, 1.1), 0.7), (0.34, latch, 0.2))


def anvil(r):
    ring = modes(r, 0.8, [940, 1720, 2650, 3480], [1, 0.55, 0.3, 0.12], [0.16, 0.11, 0.06, 0.03])
    return sequence(0.9, (0, thud(r, 105, 0.04), 1.0), (0, ring, 0.32), (0, knock(r, 190, 0.03, 0.8), 0.6), (0.11, modes(r, 0.4, [960, 1750], [1, 0.4], [0.08, 0.05]), 0.07))


def anvil_cold(r):
    ring = modes(r, 1.2, [1480, 2230, 3310, 4400], [1, 0.7, 0.4, 0.2], [0.34, 0.24, 0.12, 0.05])
    return sequence(1.3, (0, knock(r, 260, 0.02, 0.8), 0.6), (0, ring, 0.5), (0.0, burst(r, 0.03, 1500, 4500, 0.0005, 0.005), 0.4))


def quench(r):
    hiss = sweep(r, glide([(0, 1900), (0.4, 1500), (1.6, 700)], 1.6), 0.8) * bump(samples(1.6), 0.08, 0.6)
    boiling = grains(r, 1.4, 45, lambda: burst(r, 0.03, 400, 1500, 0.002, 0.008), lambda x: (1 - x) ** 1.4)
    return sequence(1.8, (0, thud(r, 130, 0.05), 0.7), (0.03, hiss, 0.8), (0.05, boiling, 0.35))


def thunder(name, start, seconds, bright):
    return lambda r: faded(clip(name, start, seconds, 28, bright, 2).mean(axis=0), 0.01, 3.0)


def waterfall(r):
    """Two takes of the stream over each other, and the pool that takes the blow."""
    seconds = 9
    water = sum(ring(sparser(recorded("stream", start, 11, 300, 3200), 6), seconds) for start in (12, 70))
    pool = noise(r, seconds, 90, 420) * drift(r, seconds, 3, 0.85, 1)
    return water / np.std(water) + 0.55 * pool / np.std(pool)


EFFECTS = {f.__name__: f for f in (
    step_grass, step_stone, step_wood, step_dirt, dash, water_pour, plant, dig, pickup, pop, pick_bad, wash_bean, crack, tamp,
    rake, spread, success, dull, coin, doorbell, sip, purr, chicken, bird_flap, ui_move, ui_yes, ui_no, page, kiln_light,
    kiln_open, boing, yawn, door, saw, hammer_good, hammer_bad, place, lift, sign_flip, sleep, wake, quest, wish, sit, splash, machine,
    drip, foam_rise, boil_over, lever, ice, sugar, spice, squirt, dial, cup_down, pour_out, sink, rustle, paper_found, discover,
    axe_hit, pick_hit, glint, tree_creak, tree_fall, rock_break, bounce, anvil, anvil_cold, quench)}
EFFECTS |= {f"star{i + 1}": star(midi, 3 if i == 4 else 0) for i, midi in enumerate((74, 76, 78, 81, 86))}
EFFECTS |= {"talk_low": talk(155, 0.9), "talk_mid": talk(235, 1.05), "talk_high": talk(345, 1.2)}
EFFECTS |= {"thunder_near": thunder("thunder_near", 2.7, 10.5, 3200), "thunder_crack": thunder("thunder_crack", 0.7, 10.5, 3600), "thunder_far": thunder("thunder_far", 2.0, 11.0, 700)}
LOOPS = {f.__name__: f for f in (grind, brew, milk, roast_fire, mill_wheel, wheel_spin, kettle_pour, pull_pour, boil, steam_wand, waterfall)}
