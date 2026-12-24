"""Seamless beds of field recordings, about 45 seconds each. Mostly quiet, with something small to hear now and then."""
import numpy as np

from dsp import add, convolve, drift, echo, samples, shape
from recordings import clip, faded, hush, placed, ring


def far(r, x, wet, seconds=1.6, bright=3000):
    """Puts a sound at a distance."""
    return np.stack([(1 - wet) * side + wet * convolve(side, tail, ring=True) for side, tail in zip(x, echo(r, seconds, bright))])


def scattered(seconds, x, parts, into=0.5, out=0.5):
    """Puts stretches of a recording on an empty ring: (time, start in the recording, length, loudness, pan)."""
    tape = np.zeros((2, samples(seconds)))
    for at, start, length, loud, pan in parts:
        add(tape, at, loud * placed(faded(x[:, samples(start):samples(start + length)], into, out), pan), ring=True)
    return tape


def amb_meadow(r):
    seconds = 50
    near = hush(clip("songbird", 0, 50, 1400, 6500), -34)
    wren = hush(clip("garden", 0, 49, 2500, 5000), -26)
    return (0.5 * far(r, scattered(seconds, near, [(0, 4, 45, 1, -0.4)]), 0.35)
            + 0.22 * far(r, scattered(seconds, wren, [(14, 0.5, 34.5, 1, 0.5)]), 0.5))


def amb_forest(r):
    seconds = 52
    songs = scattered(seconds, clip("blackbird", 0, 33.5, 1300, 5000), [
        (3, 5, 4, 1, -0.5), (16, 23.5, 4, 0.6, 0.5), (27, 28.5, 4.5, 1, -0.5), (42, 10.8, 3.2, 0.5, 0.4)])
    leaves = scattered(seconds, clip("leaves", 0, 5.5, 900, 3500), [(11, 0.1, 1.4, 1, 0.6), (36, 4.1, 1.4, 0.7, 0.3)])
    return 0.45 * far(r, songs, 0.6, 2.4, 2600) + 0.05 * leaves


def amb_river(r):
    seconds = 46
    one, other = (ring(clip("stream", start, 50, 420, 4500), seconds) for start in (0, 49))
    # Something far away hoots on these two notes.
    hoots = lambda f: 1 - 0.95 * np.exp(-((f - 489) / 14) ** 2) - 0.95 * np.exp(-((f - 987) / 18) ** 2)
    return shape(one + 0.7 * other[::-1], hoots)


def amb_village(r):
    seconds = 45
    bird = scattered(seconds, clip("blackcap", 0, 34.8, 1300, 6000), [(5, 1.5, 8, 1, 0.4), (27, 24.5, 10, 0.8, 0.4)])
    fountain = ring(clip("fountain", 0.4, 49.5, 450, 3500), seconds)
    return 0.4 * far(r, bird, 0.6) + 0.05 * fountain


def amb_night(r):
    seconds = 52
    song = ring(clip("cricket", 0, 56.5, 2800, 5500), seconds)
    near = placed(song * drift(r, seconds, 0.12), -0.5)
    other = placed(np.roll(song, samples(19.3), axis=-1) * drift(r, seconds, 0.12), 0.6)
    owl = scattered(seconds, clip("owl", 0, 12.5, 300, 1800), [(14, 0, 12.4, 1, 0.4)])
    return 0.16 * far(r, near, 0.4) + 0.07 * far(r, other, 0.7) + 0.35 * far(r, owl, 0.5, 2.4, 1500)


def amb_cafe(r):
    seconds = 48
    cups = clip("cups", 0, 4.6, 400, 4000)
    dishes = clip("dishes", 0, 21.4, 900, 4500)
    table = (scattered(seconds, cups, [(2, 0.4, 0.7, 0.4, -0.5), (17, 3.8, 0.7, 1, 0.6), (31, 2.1, 0.9, 0.3, 0.2)], 0.02, 0.2)
             + scattered(seconds, dishes, [(9.5, 19.4, 1.7, 0.7, 0.4), (24, 12.2, 0.8, 0.5, -0.3), (39, 9.6, 1.3, 0.5, -0.6)], 0.03, 0.3))
    bird = scattered(seconds, clip("blackbird", 0, 33.5, 1000, 2600), [(12, 5, 4, 1, 0.7), (34, 28.5, 4.5, 1, 0.7)])
    return 0.5 * far(r, table, 0.5, 0.8) + 0.05 * far(r, bird, 0.7)


def amb_rain(r):
    """The splashing of a fountain, spread out until no single jet is left, and drops on leaves close by."""
    seconds = 40
    near, wide = (ring(clip("fountain", start, 44, 500, 3600), seconds) for start in (0.4, 5))
    hiss = near + 0.8 * wide[::-1] + 0.6 * np.roll(near, samples(17.3), axis=-1)
    drops = scattered(seconds, clip("leaves", 0, 5.5, 1200, 4000), [(i * 5.1, (i % 3) * 1.6, 1.6, 0.5, (-1) ** i * 0.5) for i in range(7)])
    return hiss + 0.25 * drops


def amb_downpour(r):
    """Rain that means it, on a roof and on leaves."""
    seconds = 46
    return ring(clip("downpour", 0.5, 54, 160, 4500), seconds) + 0.5 * ring(clip("downpour", 3, 54, 700, 5500), seconds)[::-1]


def amb_wind(r):
    """Tall trees that lean and come back. The gusts are those of the recording."""
    seconds = 58
    return ring(clip("wind_trees", 0.5, 67, 140, 3400), seconds)


def amb_heat(r):
    """Cicadas in a pine, a few trees away."""
    seconds = 38
    song = ring(clip("cicadas", 16, 45, 1800, 5200), seconds)
    return 0.5 * far(r, song * drift(r, seconds, 0.1), 0.6, 1.2, 3400)


AMBIENCE = {f.__name__: f for f in (amb_meadow, amb_forest, amb_river, amb_village, amb_night, amb_cafe, amb_rain, amb_downpour, amb_wind, amb_heat)}
