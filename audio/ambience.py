"""Seamless beds, 20 seconds and more. Everything is laid on a ring."""
import numpy as np

from dsp import add, bubble, bubbles, bump, convolve, drift, echo, glide, noise, samples, tone
from effects import ceramic, voice


def far(r, sound, seconds, wet, bright=3000):
    """Puts a ring of sounds at a distance."""
    return sound * (1 - wet * 0.6) + wet * convolve(sound, echo(r, seconds, bright)[0], ring=True)


def wind(r, seconds, lo, hi, gusts=0.35, calm=0.25):
    out = np.zeros(samples(seconds))
    edges = np.geomspace(lo, hi, 5)
    for i, (a, b) in enumerate(zip(edges, edges[1:])):
        out += noise(r, seconds, a, b) * drift(r, seconds, gusts, calm, 1) ** 1.3 * 0.72 ** i
    return out


def tit(r, f):
    """Two notes, back and forth."""
    pair = [tone(glide([(0, f * k * 1.03), (0.11, f * k)], 0.11)) * bump(samples(0.11), 0.35) for k in (1.0, 0.8)]
    out = np.zeros(samples(1.1))
    for i in range(r.integers(2, 4)):
        add(out, i * 0.3, pair[0])
        add(out, i * 0.3 + 0.14, pair[1] * 0.8)
    return out


def finch(r, f):
    """A falling run that ends in a flourish."""
    out, at = np.zeros(samples(1.6)), 0.0
    count = r.integers(6, 10)
    for i in range(count):
        n = 0.075 - 0.003 * i
        g = f * (1.15 - 0.045 * i)
        add(out, at, tone(glide([(0, g * 1.12), (n * 0.6, g * 0.92), (n, g)], n)) * bump(samples(n), 0.4) * (0.5 + 0.5 * i / count))
        at += n + 0.035
    add(out, at, tone(glide([(0, f * 0.75), (0.09, f * 1.1), (0.2, f * 0.85)], 0.2)) * bump(samples(0.2), 0.4))
    return out


def thrush(r, f):
    """Slow flute-like whistles."""
    out, at = np.zeros(samples(2.2)), 0.0
    for step in r.permutation([1.0, 1.125, 1.333, 1.5])[:3]:
        n = r.uniform(0.22, 0.42)
        curve = glide([(0, f * step * 0.985), (n * 0.4, f * step), (n, f * step * r.choice([0.97, 1.03]))], n)
        add(out, at, tone(curve) * bump(samples(n), 0.35, 0.8))
        at += n + r.uniform(0.05, 0.16)
    return out


def birds(r, seconds, singers, gap):
    """Each singer keeps its own pitch and distance and rests between songs."""
    out = np.zeros(samples(seconds))
    for song, f, loud in singers:
        at = r.uniform(0, gap)
        while at < seconds - gap * 0.4:
            add(out, at, song(r, f) * loud * r.uniform(0.6, 1), ring=True)
            at += r.uniform(0.7, 1.5) * gap
    return out


def murmur(r, seconds, people, rate=4.2):
    """Voices from another table: the tune of speech without the words."""
    out = np.zeros(samples(seconds))
    for person in range(people):
        base = r.choice([112, 128, 185, 205, 225]) * r.uniform(0.95, 1.05)
        loud, at = r.uniform(0.45, 1), r.uniform(0, 3)
        while at < seconds - 1:
            for i in range(r.integers(4, 11)):
                n = r.uniform(0.11, 0.24)
                f = base * (1.12 - 0.025 * i) * r.uniform(0.92, 1.1)
                first, second = r.uniform(330, 620), r.uniform(850, 1500)
                sound = voice(r, glide([(0, f), (n, f * r.uniform(0.93, 1.05))], n), [(first, 180, 1), (second, 250, 0.3), (base, 90, 0.5)], 0.03)
                add(out, at, sound * bump(samples(n), 0.4, 0.7) * loud * r.uniform(0.5, 1), ring=True)
                at += n * 0.9 + r.uniform(0, 0.4 / rate)
            at += r.uniform(0.7, 3.0)
    return out


def amb_meadow(r):
    seconds = 24
    air = 0.05 * wind(r, seconds, 160, 1100) + 0.007 * noise(r, seconds, 1500, 4000, 1) * drift(r, seconds, 0.4, 0.2, 1)
    song = birds(r, seconds, [(tit, 3300, 0.6), (finch, 3000, 0.45), (thrush, 2100, 0.4), (finch, 3500, 0.2), (tit, 2900, 0.18)], 6.5)
    return air + 0.16 * far(r, song, 1.6, 0.5, 4200)


def amb_forest(r):
    seconds = 25
    pines = 0.2 * wind(r, seconds, 70, 700, 0.25, 0.3) + 0.035 * wind(r, seconds, 700, 2600, 0.25, 0.1)
    drips = np.zeros(samples(seconds))
    for _ in range(9):
        at, f = r.uniform(0, seconds), r.uniform(620, 1300)
        add(drips, at, bubble(f, rise=0.1) * r.uniform(0.3, 1), ring=True)
        if r.random() < 0.4:
            add(drips, at + 0.17, bubble(f * 1.2, rise=0.1) * 0.3, ring=True)
    song = birds(r, seconds, [(thrush, 1650, 0.5)], 12)
    return pines + 0.9 * far(r, drips, 2.2, 0.8, 2600) + 0.4 * far(r, song, 2.6, 0.9, 2600)


def amb_river(r):
    seconds = 20
    bed = 0.12 * wind(r, seconds, 180, 1600, 0.6, 0.55) + 0.018 * noise(r, seconds, 1600, 4200, 1) * drift(r, seconds, 0.8, 0.5, 1)
    near = drift(r, seconds, 0.7, 0.3, 1)
    return bed + 0.5 * bubbles(r, seconds, 75, 260, 1300) * near + 0.25 * bubbles(r, seconds, 40, 900, 2200)


def amb_village(r):
    seconds = 24
    fountain = 0.32 * bubbles(r, seconds, 80, 480, 1900) + 0.045 * noise(r, seconds, 500, 2400) * drift(r, seconds, 0.8, 0.7, 1)
    song = birds(r, seconds, [(tit, 3100, 0.4), (finch, 2900, 0.25)], 9)
    people = far(r, murmur(r, seconds, 4), 1.0, 0.8, 1500)
    return 0.8 * far(r, fountain, 0.8, 0.3) + 0.026 * people + 0.3 * far(r, song, 1.6, 0.6, 4000) + 0.02 * wind(r, seconds, 160, 700)


def cricket(r, seconds, f, rate, loud):
    """Chirps of three or four pulses, in a steady rhythm."""
    out = np.zeros(samples(seconds))
    count = int(seconds * rate)
    for i in range(count):
        if r.random() < 0.08:
            continue
        at = (i + 0.4 + r.normal(0, 0.03)) / rate
        for k in range(4):
            n = samples(0.021)
            pulse = tone(f * (1 + 0.004 * k), 0.021)[:n] * bump(n, 0.45)
            add(out, at + k * 0.034, pulse * (0.6 + 0.13 * k), ring=True)
    return out * loud * drift(r, seconds, 0.3, 0.5, 1)


def owl(r, f):
    out = np.zeros(samples(2.6))
    for at, n, step in ((0, 0.32, 1.0), (0.62, 0.16, 0.98), (0.86, 0.16, 1.0), (1.12, 0.75, 1.0)):
        curve = glide([(0, f * step * 0.93), (n * 0.3, f * step), (n, f * step * 0.94)], n)
        add(out, at, (tone(curve) + 0.12 * tone(2 * curve)) * bump(samples(n), 0.35, 0.8))
    return out


def amb_night(r):
    seconds = 25
    out = sum(cricket(r, seconds, f, rate, loud) for f, rate, loud in ((2950, 1.6, 0.5), (3250, 1.24, 0.3), (2700, 1.92, 0.16)))
    out = 0.3 * far(r, out, 1.0, 0.5, 4200) + 0.035 * wind(r, seconds, 110, 500, 0.2, 0.3)
    hoots = np.zeros(samples(seconds))
    add(hoots, 5.0, owl(r, 355), ring=True)
    add(hoots, 17.5, owl(r, 320) * 0.4, ring=True)
    return out + 0.085 * far(r, hoots, 2.4, 0.8, 1500)


def amb_cafe(r):
    seconds = 24
    people = far(r, murmur(r, seconds, 6), 0.7, 0.7, 1800)
    table = np.zeros(samples(seconds))
    for _ in range(11):
        at, f = r.uniform(0, seconds), r.uniform(1050, 1900)
        for k in range(r.integers(1, 4)):
            add(table, at + k * r.uniform(0.09, 0.2), ceramic(r, f * r.uniform(0.97, 1.03), 0.3, 0.05) * r.uniform(0.2, 0.8) * 0.75 ** k, ring=True)
    for at in (6.5, 18.2):
        for k in range(9):
            add(table, at + k * 0.17 + r.normal(0, 0.008), ceramic(r, 1620 + 90 * np.sin(k), 0.15, 0.03) * 0.22, ring=True)
    air = 0.05 * noise(r, seconds, 90, 500) * drift(r, seconds, 0.3, 0.7, 1)
    return 0.2 * people + 0.35 * far(r, table, 0.8, 0.6, 3200) + 0.6 * air


AMBIENCE = {f.__name__: f for f in (amb_meadow, amb_forest, amb_river, amb_village, amb_night, amb_cafe)}
