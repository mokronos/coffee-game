"""Signal helpers. Everything is float64 at 44.1 kHz. Loops are rings: whatever runs over the end lands on the start."""
import zlib

import numpy as np

SR = 44100
TAU = 2 * np.pi


def rng(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def samples(seconds):
    return int(round(seconds * SR))


def smooth(n):
    """The next length made of 2, 3 and 5 only. Other lengths can make a Fourier transform ten times slower."""
    while True:
        rest = n
        for prime in (2, 3, 5):
            while rest % prime == 0:
                rest //= prime
        if rest == 1:
            return n
        n += 1


def ring_length(n):
    """A length near `n` that the encoder splits into whole blocks, so that a loop meets itself exactly."""
    blocks = round(n / 1024)
    return 1024 * (blocks if blocks < 200 else smooth(blocks))


def clock(seconds):
    return np.arange(samples(seconds)) / SR


def db(value):
    return 10 ** (value / 20)


def hz(midi):
    return 440 * 2 ** ((np.asarray(midi, float) - 69) / 12)


def shape(x, gain):
    """Multiplies the spectrum by gain(frequency), circularly. Pad first if the ends matter."""
    return np.fft.irfft(np.fft.rfft(x, axis=-1) * gain(np.fft.rfftfreq(x.shape[-1], 1 / SR)), x.shape[-1], axis=-1)


def low(cut, order=2):
    return lambda f: 1 / np.sqrt(1 + (f / cut) ** (2 * order))


def high(cut, order=2):
    return lambda f: (f / cut) ** order / np.sqrt(1 + (f / cut) ** (2 * order))


def band(lo, hi, order=2):
    return lambda f: low(hi, order)(f) * high(lo, order)(f)


def soften(x, cut, order=2):
    """Low-pass for one-shots, with room for the filter to ring."""
    return padded(x, low(cut, order))


def padded(x, gain):
    """Like shape, but with silence around the sound so that nothing wraps."""
    pad = samples(0.03)
    return shape(np.pad(x, (pad, smooth(len(x) + 2 * pad) - len(x) - pad)), gain)[pad:pad + len(x)]


def noise(r, seconds, lo, hi, order=2):
    """Band noise with an rms of one. It is periodic, so it loops as it is."""
    n = samples(seconds)
    x = r.standard_normal(n if n > SR else smooth(n))
    x = shape(x, band(lo, hi, order))[:n]
    return x / np.sqrt(np.mean(x ** 2))


def drift(r, seconds, rate, low_value=0.0, high_value=1.0):
    """A slow random curve that joins its own start, moving about `rate` times a second."""
    n = samples(seconds)
    count = max(int(rate * seconds), 2)
    spectrum = np.zeros(n // 2 + 1, complex)
    k = np.arange(1, count + 1)
    spectrum[1:count + 1] = (r.standard_normal(count) + 1j * r.standard_normal(count)) / np.sqrt(k)
    x = np.fft.irfft(spectrum, n)
    return low_value + (high_value - low_value) * (x - x.min()) / (np.ptp(x) + 1e-12)


def sweep(r, centre, width=0.6):
    """Noise whose colour follows `centre` (Hz per sample), `width` octaves wide."""
    n = len(centre)
    path = np.log2(centre)
    marks = np.arange(path.min() - width, path.max() + width, width * 0.7)
    out = np.zeros(n)
    for mark in marks:
        weight = np.exp(-0.5 * ((path - mark) / (width * 0.6)) ** 2)
        out += weight * noise(r, n / SR, 2 ** (mark - width / 2), 2 ** (mark + width / 2))
    return out


def env(n, attack, decay, curve=1.0):
    """Rounded attack, then exponential decay with time constant `decay`."""
    t = np.arange(n) / SR
    rise = 0.5 - 0.5 * np.cos(np.pi * np.clip(t / attack, 0, 1))
    return rise * np.exp(-(np.maximum(t - attack, 0) / decay) ** curve)


def bump(n, peak=0.5, power=1.0):
    """Zero at both ends with its top at `peak` of the way."""
    x = np.linspace(0, 1, n)
    x = np.where(x < peak, x / peak / 2, 0.5 + (x - peak) / (1 - peak) / 2)
    return np.sin(np.pi * x) ** (2 * power)


def glide(points, seconds):
    """A smooth curve through (time, value) points."""
    t = clock(seconds)
    times, values = zip(*points)
    k = np.clip(np.searchsorted(times, t, side="right") - 1, 0, len(times) - 2)
    times, values = np.array(times, float), np.array(values, float)
    x = np.clip((t - times[k]) / (times[k + 1] - times[k]), 0, 1)
    x = x * x * (3 - 2 * x)
    return values[k] * (1 - x) + values[k + 1] * x


def tone(freq, seconds=None, phase=0.0):
    """A sine of constant frequency, or one that follows a curve."""
    if np.ndim(freq):
        return np.sin(TAU * np.cumsum(freq) / SR + phase)
    return np.sin(TAU * freq * clock(seconds) + phase)


def partials(n, freqs, amps, lives=np.inf, phases=0.0):
    """A sum of damped sines, as one matrix product: far quicker than one sine at a time."""
    freqs, amps, lives, phases = np.broadcast_arrays(*(np.atleast_1d(np.asarray(x, float)) for x in (freqs, amps, lives, phases)))
    step = (-1 / lives + 1j * TAU * freqs) / SR
    size = 512
    coarse = np.exp(np.outer(np.arange(-(-n // size)) * size, step) + 1j * phases) * amps
    fine = np.exp(np.outer(step, np.arange(size)))
    return (coarse.real @ fine.imag + coarse.imag @ fine.real).ravel()[:n]


def modes(r, seconds, freqs, amps, decays, attack=0.0015):
    """A struck object: damped resonances with slightly scattered phases."""
    n = samples(seconds)
    return partials(n, freqs, amps, decays, r.uniform(0, 0.6, len(freqs))) * np.minimum(np.arange(n) / SR / attack, 1) ** 2


def bubble(f, seconds=None, rise=0.12):
    """One drop: a sine that rises as the bubble closes."""
    damp = 0.13 * f / 3.26 + 0.0072 * (f / 3.26) ** 1.5
    seconds = seconds or min(6 / damp, 0.25)
    t = clock(seconds)
    freq = f * (1 + rise * damp * t)
    return tone(freq) * np.exp(-damp * t) * np.minimum(t / 0.001, 1)


def bubbles(r, seconds, rate, lo, hi, ring=True, level=None):
    """Many drops at random moments. `level` maps 0..1 through the time to a loudness."""
    tail = 0 if ring else 0.25
    out = np.zeros(samples(seconds + tail))
    for _ in range(int(rate * seconds)):
        at = r.uniform(0, seconds)
        f = lo * (hi / lo) ** r.beta(1.6, 1.8)
        gain = r.uniform(0.15, 1) ** 2 * (lo / f) ** 0.4 * (level(at / seconds) if level else 1)
        add(out, at, bubble(f, rise=r.uniform(0.05, 0.25)) * gain, ring)
    return out


def add(out, at, sound, ring=False):
    start = int(round(at * SR))
    if ring:
        n = out.shape[-1]
        start %= n
        while sound.shape[-1] > 0:
            part = min(n - start, sound.shape[-1])
            out[..., start:start + part] += sound[..., :part]
            sound, start = sound[..., part:], 0
        return
    end = min(start + sound.shape[-1], out.shape[-1])
    if end > start >= 0:
        out[..., start:end] += sound[..., :end - start]


def sequence(seconds, *parts):
    """Places (time, sound) or (time, sound, gain) on an empty tape."""
    out = np.zeros(samples(seconds))
    for at, sound, *gain in parts:
        add(out, at, sound * (gain[0] if gain else 1))
    return out


def echo(r, seconds, bright=4500, early=0.012):
    """A stereo room as an impulse response: noise that dies away, the highs first."""
    t = np.arange(smooth(samples(seconds * 1.3))) / SR
    out = np.zeros((2, len(t)))
    edges = [90, 300, 900, 2200, bright]
    for i, (lo, hi) in enumerate(zip(edges, edges[1:])):
        life = seconds / 6.9 * (1.0, 0.95, 0.7, 0.42)[i]
        for side in out:
            side += noise(r, len(t) / SR, lo, hi) * np.exp(-t / life) * (1.0, 0.9, 0.62, 0.35)[i]
    out *= 1 - np.exp(-t / early)
    return out / np.sqrt(np.sum(out ** 2, axis=-1, keepdims=True))


def convolve(x, response, ring=False):
    n = x.shape[-1] if ring else x.shape[-1] + response.shape[-1]
    size = n if ring else smooth(n)
    if ring and response.shape[-1] > n:
        response = response[..., :n]
    return np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(response, size), size)[..., :n]


def room(r, x, seconds=0.5, mix=0.2, bright=3500, tail=None):
    """A little air around a one-shot."""
    wet = convolve(x, echo(r, seconds, bright)[0])[:len(x) + samples(tail if tail is not None else seconds * 0.7)]
    dry = np.zeros(len(wet))
    dry[:len(x)] = x
    return dry + wet * mix


def loudness(x):
    """Integrated loudness in LUFS (ITU-R BS.1770, gated)."""
    x = np.atleast_2d(x)
    hop = samples(0.1)
    x = np.pad(x, ((0, 0), (0, max(-x.shape[-1] % hop, 4 * hop - x.shape[-1]))))
    z = np.exp(-1j * TAU * np.arange(hop // 2 + 1) / hop)
    shelf = (1.53512485958697 - 2.69169618940638 * z + 1.19839281085285 * z ** 2) / (1 - 1.69065929318241 * z + 0.73248077421585 * z ** 2)
    rumble = (1 - z) ** 2 / (1 - 1.99004745483398 * z + 0.99007225036621 * z ** 2)
    # Weighting the spectrum of each tenth of a second is much quicker than filtering the whole.
    slices = np.abs(np.fft.rfft(x.reshape(len(x), -1, hop)) * shelf * rumble) ** 2
    power = 2 * np.sum(slices, axis=(0, 2)) / hop ** 2
    means = np.convolve(power, np.full(4, 0.25), "valid") + 1e-12
    level = -0.691 + 10 * np.log10(means)
    kept = means[level > -70]
    if len(kept) == 0:
        return -70.0
    gate = -0.691 + 10 * np.log10(np.mean(kept)) - 10
    return -0.691 + 10 * np.log10(np.mean(means[(level > -70) & (level > gate)]))
