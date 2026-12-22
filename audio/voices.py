"""Instruments. Each returns one mono note: (midi, seconds held, velocity 0..1, random source)."""
import numpy as np

from dsp import SR, TAU, add, bump, clock, env, hz, low, noise, padded, partials, samples, smooth


def release(x, held, tail):
    """Damps a note after it is let go."""
    t = np.arange(len(x)) / SR
    return x * np.exp(-np.maximum(t - held, 0) / tail)


def close(x, seconds=0.02):
    n = min(samples(seconds), len(x))
    x[-n:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, n))
    return x


def piano(midi, held, vel, r):
    """Felt piano: a soft hammer, few highs, two strings slightly apart."""
    f = hz(midi)
    t = clock(min(held + 0.9, 7))
    life = 3.2 * (220 / f) ** 0.45
    n = np.arange(1, 11)
    n = n[f * n * np.sqrt(1 + 0.0004 * n * n) < 5000]
    fn = f * n * np.sqrt(1 + 0.0004 * n * n)
    amp = n ** -0.6 * np.exp(-fn / (620 + 900 * vel)) * np.array([1.0, 0.9, 0.75])[n % 3]
    fast, slow = life / (0.6 + 0.4 * n), 2.2 * life / n ** 0.5
    strings = []
    for cents, share in ((-0.7, 0.55), (0.8, 0.45)):
        phase = r.uniform(0, TAU, len(n))
        for part, lives in ((0.75, fast), (0.25, slow)):
            strings.append((fn * 2 ** (cents / 1200), amp * share * part, lives, phase))
    out = partials(len(t), *(np.concatenate(column) for column in zip(*strings)))
    out *= 1 - np.exp(-t / 0.004)
    felt = noise(r, 0.06, 90, 500) * env(samples(0.06), 0.004, 0.012) * 0.05
    add(out, 0, felt)
    return close(release(out, held, 0.14)) * vel


def kalimba(midi, held, vel, r):
    f = hz(midi)
    t = clock(2.2)
    life = 0.75 * (440 / f) ** 0.5
    out = partials(len(t), [f, 2 * f, min(5.4 * f, 5200)], [1, 0.16, 0.13 * vel], [life, life * 0.4, 0.045], [0, 0.3, 0])
    out *= 1 - np.exp(-t / 0.0016)
    add(out, 0, noise(r, 0.03, 300, 1500) * env(samples(0.03), 0.002, 0.006) * 0.09)
    return close(out, 0.1) * vel


def epiano(midi, held, vel, r):
    """Tine and tone bar: soft phase modulation that mellows as it rings."""
    f = hz(midi)
    t = clock(min(held + 0.5, 6))
    life = 1.9 * (220 / f) ** 0.4
    bite = (0.25 + 1.1 * vel) * np.exp(-t / 0.35) * min(1, (500 / f) ** 0.5)
    out = np.sin(TAU * f * t + bite * np.sin(TAU * f * t))
    out += 0.05 * vel * np.sin(TAU * min(7.1 * f, 4200) * t) * np.exp(-t / 0.06)
    out *= np.exp(-t / life) * (1 - np.exp(-t / 0.003))
    return close(release(out, held, 0.09)) * vel


def pluck(f, seconds, bright, life, r, place=0.18):
    """Karplus-Strong string, solved in the frequency domain so that it is exactly in tune."""
    n = smooth(samples(seconds * 1.6))
    w = np.fft.rfftfreq(n) * TAU
    period = SR / f
    burst = np.zeros(n)
    width = int(period)
    burst[:width] = r.uniform(-1, 1, width)
    burst[:width] -= burst[:width].mean()
    mix = 0.5 * bright
    loop = (1 - mix) + mix * np.exp(-1j * w)
    delay = np.angle(loop)
    gain = 10 ** (-3 / (life * f))
    string = 1 / (1 - gain * loop * np.exp(-1j * (w * period + delay)))
    finger = low(3200, 1)(w * SR / TAU) * (1 - 0.85 * np.exp(-1j * w * period * place))
    out = np.fft.irfft(np.fft.rfft(burst) * finger * string, n)[:samples(seconds)]
    return out / np.max(np.abs(out))


def nylon(midi, held, vel, r):
    f = hz(midi)
    seconds = min(held + 0.35, 4.5)
    out = pluck(f, seconds, 0.8, 3.0 * (196 / f) ** 0.4, r)
    out = padded(out, lambda x: low(1300 + 1900 * vel, 1)(x) * (1 + 0.5 * np.exp(-((x - 210) / 90) ** 2)))
    out *= 1 - np.exp(-np.arange(len(out)) / SR / 0.0018)
    return close(release(out, held, 0.07)) * vel * 0.9


def bass(midi, held, vel, r):
    """Upright: a round body, a finger, a short bloom."""
    f = hz(midi)
    seconds = min(held + 0.25, 3.5)
    t = clock(seconds)
    string = pluck(f, seconds, 1.0, 2.0, r, place=0.27)
    string = padded(string, lambda x: low(650, 1)(x))
    body = np.sin(TAU * f * t + 0.5 * np.exp(-t / 0.15) * np.sin(TAU * f * t)) * np.exp(-t / 0.9)
    out = 0.55 * string + 0.6 * body + 0.18 * np.sin(TAU * 2 * f * t) * np.exp(-t / 0.4)
    out *= 1 - np.exp(-t / 0.006)
    return close(release(out, held, 0.06)) * vel


def pad(midi, held, vel, r):
    """Slow strings: detuned partials, a soft top, a breath of movement."""
    f = hz(midi)
    t = clock(held + 1.8)
    n = np.tile(np.arange(1, 8), 3)
    fn = f * n * 2 ** ((np.repeat([-6, 0.5, 7], 7) + r.normal(0, 0.6, 21)) / 1200)
    amp = np.repeat([0.7, 1.4, 0.7], 7) * n ** -1.3 * np.exp(-fn / 1100)
    out = partials(len(t), fn, amp, phases=r.uniform(0, TAU, 21))
    rise = min(1.1, held * 0.45)
    shape_ = np.sin(np.pi / 2 * np.clip(t / rise, 0, 1)) ** 2 * np.cos(np.pi / 2 * np.clip((t - held) / 1.8, 0, 1)) ** 2
    return out * shape_ * vel * 0.4 * (1 + 0.1 * np.sin(TAU * r.uniform(0.15, 0.3) * t + r.uniform(0, TAU)))


def flute(midi, held, vel, r):
    """Something between an ocarina and a low wooden flute."""
    f = hz(midi)
    t = clock(held + 0.16)
    shake = 0.0045 * np.clip((t - 0.28) / 0.5, 0, 1) * np.sin(TAU * 4.7 * t + r.uniform(0, TAU))
    scoop = -0.012 * np.exp(-t / 0.045)
    phase = TAU * f * np.cumsum(1 + shake + scoop) / SR
    out = np.sin(phase) + 0.16 * np.sin(2 * phase + 0.4) + 0.07 * np.sin(3 * phase + 1)
    out += 0.05 * noise(r, len(t) / SR, f * 0.9, f * 2.2)
    swell = (1 - np.exp(-t / 0.05)) * (0.8 + 0.2 * np.sin(np.pi * np.clip(t / held, 0, 1)))
    out *= swell * np.cos(np.pi / 2 * np.clip((t - held) / 0.16, 0, 1)) ** 2
    return out * vel * 0.8


def musicbox(midi, held, vel, r):
    f = hz(midi)
    t = clock(3.2)
    life = 1.1 * (880 / f) ** 0.5
    out = partials(len(t), [f, 2.005 * f, min(4.1 * f, 5600)], [1, 0.22, 0.1 * vel], [life, life * 0.45, 0.08])
    out *= 1 - np.exp(-t / 0.0012)
    return close(out, 0.2) * vel


def reed(midi, held, vel, r):
    """A small accordion: two reeds beating gently, bellows behind them."""
    f = hz(midi)
    t = clock(held + 0.07)
    n = np.arange(1, 13)
    n = n[f * n < 6000]
    colour = 0.5 * n ** -0.85 / (1 + (f * n / 1900) ** 2.4) * np.where(n % 2, 1.25, 0.8)
    out = sum(partials(len(t), f * n * 2 ** (cents / 1200), colour, phases=r.uniform(0, 0.5) * n) for cents in (-5.5, 5.5))
    swell = np.clip(t / 0.045, 0, 1) ** 1.5 * (0.82 + 0.18 * np.sin(np.pi * np.clip(t / max(held, 0.1), 0, 1)))
    return out * swell * np.cos(np.pi / 2 * np.clip((t - held) / 0.07, 0, 1)) ** 2 * vel * 0.6


def clap(r, vel):
    """A few people, never quite together."""
    out = np.zeros(samples(0.3))
    for _ in range(5):
        lo = r.uniform(650, 950)
        add(out, abs(r.normal(0.012, 0.008)), noise(r, 0.2, lo, lo * 2.1) * env(samples(0.2), 0.001, 0.022) * r.uniform(0.5, 1))
    return close(out, 0.05) * vel * 0.16


def shaker(r, vel, long=False):
    n = samples(0.16 if long else 0.09)
    return noise(r, n / SR, 2600, 6200) * bump(n, 0.35, 1.2) * vel * 0.1


def brush_tap(r, vel):
    n = samples(0.22)
    tap = noise(r, 0.22, 500, 3200) * env(n, 0.003, 0.035) + 0.5 * noise(r, 0.22, 140, 330) * env(n, 0.002, 0.04)
    return close(tap, 0.05) * vel * 0.13


def brush_swish(r, seconds, vel):
    n = samples(seconds)
    return noise(r, n / SR, 900, 4200, 1) * bump(n, 0.6, 1.0) * vel * 0.05


def thump(r, vel):
    """A foot on a wooden floor, or a very soft kick."""
    t = clock(0.3)
    drop = 52 + 45 * np.exp(-t / 0.025)
    return close(np.sin(TAU * np.cumsum(drop) / SR) * env(len(t), 0.004, 0.075) + noise(r, 0.3, 90, 400) * env(len(t), 0.002, 0.012) * 0.12) * vel
