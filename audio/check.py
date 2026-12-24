"""Measures the finished files. Usage: check.py [--pictures folder] [start of a name ...]"""
import argparse
import re
import subprocess
from pathlib import Path

import numpy as np

from dsp import SR, db, loudness

FOLDER = Path(__file__).resolve().parent.parent / "assets" / "sounds"
LOOPS = {"grind", "brew", "milk", "roast_fire", "mill_wheel", "wheel_spin", "kettle_pour", "pull_pour", "boil", "steam_wand", "waterfall"}
# These are heard while walking about, so they must not drone.
AFAR = {"roast_fire", "mill_wheel", "wheel_spin", "waterfall"}
# Loudness units that the ambience stays below the music at the default settings.
UNDER_MUSIC = 12
# These end, and it is quiet for a while.
RESTS = {f.stem for f in FOLDER.glob("music_*.ogg")} - {"music_title", "music_festival"}


def mix():
    """Decibels that the table and the default settings in the game add to a file."""
    code = (FOLDER.parent.parent / "src" / "sound.rs").read_text()
    table = {name: float(gain) for name, gain in re.findall(r'\("(\w+)", ([\d.]+)\)', code)}
    levels = {kind: float(re.search(rf"Self \{{.*{kind}: ([\d.]+)", code)[1]) for kind in ("music", "ambience")}
    return {name: 20 * np.log10(gain * levels["ambience" if name.startswith("amb_") else "music"]) for name, gain in table.items()}


def decode(path):
    probe = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", str(path)], capture_output=True, text=True, check=True)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").astype(float).reshape(-1, int(probe.stdout)).T


def pages(path):
    data, at, count = path.read_bytes(), 0, 0
    while at < len(data):
        segments = data[at + 26]
        at += 27 + segments + sum(data[at + 27:at + 27 + segments])
        count += 1
    return count


def decibels(x):
    return 20 * np.log10(np.sqrt(np.mean(x ** 2)) + 1e-9)


def spectrum(x, size=1024):
    return np.abs(np.fft.rfft(x * np.hanning(size))) + 1e-6


def seam(x):
    """How the loop point compares with other places in the file, in percent: the sharpest bend of the wave there against the
    bends just around it (a click stands out), and the change of colour from the moment before to the moment after.
    Also the size of that bend, since one far below hearing does not matter."""
    size = 1024
    ring = np.concatenate([x[-size:], x[:size]])

    def bend(part):
        curve = np.abs(np.diff(part, 2))
        return curve[size - 3:size + 2].max() / (np.sqrt(np.mean(curve ** 2)) + 1e-9)

    colour = lambda part: np.mean(np.abs(np.log(spectrum(part[:size]) / spectrum(part[size:]))))
    inside = [x[p - size:p + size] for p in np.linspace(size, len(x) - size, 300).astype(int)]
    ranks = [100 * np.mean([measure(part) < measure(ring) for part in inside]) for measure in (bend, colour)]
    return *ranks, np.abs(np.diff(ring, 2))[size - 3:size + 2].max()


def picture(name, x, folder):
    """Low notes at the bottom, one pixel row per quarter tone, 60 dB from black to white."""
    from PIL import Image
    size, width = 8192, 1500
    rows = 55 * 2 ** (np.arange(180) / 24)
    starts = np.linspace(0, len(x) - size, width).astype(int)
    window = np.hanning(size)
    image = np.array([np.interp(rows, np.fft.rfftfreq(size, 1 / SR), np.abs(np.fft.rfft(x[s:s + size] * window))) for s in starts]).T
    level = 20 * np.log10(image / image.max() + 1e-9)
    grey = (np.clip(1 + level / 60, 0, 1) * 255).astype(np.uint8)[::-1]
    Image.fromarray(grey).resize((width, 540), Image.NEAREST).save(folder / f"{name}.png")


def check(path, folder):
    name, x = path.stem, decode(path)
    mono = x.mean(axis=0)
    power = np.abs(np.fft.rfft(mono)) ** 2
    freq = np.fft.rfftfreq(len(mono), 1 / SR)
    centre = np.sum(power * freq) / np.sum(power)
    harsh = 10 * np.log10(np.sum(power[freq > 5000]) / np.sum(power) + 1e-12)
    rings = name in LOOPS or name.startswith(("amb_", "music_"))
    peak = 20 * np.log10(np.abs(x).max())
    faults = []
    if abs(np.mean(mono)) > 0.002:
        faults.append("DC")
    if peak > -0.5:
        faults.append("HOT")
    if harsh > -14:
        faults.append("HARSH")
    line = f"{name:15}{len(mono) / SR:7.2f}s peak {peak:6.1f} rms {decibels(x):6.1f} lufs {loudness(x):6.1f} dc {np.mean(mono):8.5f} centre {centre:5.0f} >5k {harsh:6.1f}"
    if rings:
        step, colour, size = seam(mono)
        line += f" seam {step:3.0f}% {colour:3.0f}% {size:.4f} pages {pages(path)}"
        if pages(path) < 5:
            faults.append("PAGES")
        if (step > 99 and size > 0.002) or colour > 99:
            faults.append("SEAM")
        if name.startswith("amb_") or name in AFAR:
            if name.startswith("amb_"):
                under = MUSIC - loudness(x) - MIX[name]
                line += f" under music {under:.1f}"
                if under < UNDER_MUSIC:
                    faults.append("LOUD")
            rumble = np.sum(power[freq < 250]) / np.sum(power)
            line += f" <250 {100 * rumble:.0f}%"
            if rumble > 0.3:
                faults.append("RUMBLE")
        body = mono[SR // 2:len(mono) - (6 * SR if name in RESTS else 0)]
        windows = body[:len(body) // 2205 * 2205].reshape(-1, 2205)
        if not name.startswith("amb_") and np.min(np.sqrt(np.mean(windows ** 2, axis=1))) < db(-65):
            faults.append("GAP")
    else:
        edge = max(np.abs(x[:, :3]).max(), np.abs(x[:, -8:]).max())
        line += f" edge {edge:.4f}"
        if edge > 0.01:
            faults.append("CLICK")
    if name in RESTS:
        line += f" end {decibels(x[:, -SR // 4:]):.0f} dB"
    print(line, *faults, flush=True)
    if folder and name.startswith(("music_", "amb_")):
        picture(name, mono, folder)


MIX = mix()
# Every piece of music is made this loud.
MUSIC = MIX["music_day"] - 18


if __name__ == "__main__":
    options = argparse.ArgumentParser()
    options.add_argument("--pictures", type=Path)
    options.add_argument("names", nargs="*")
    options = options.parse_args()
    files = sorted(FOLDER.glob("*.ogg"))
    for file in files:
        if not options.names or file.stem.startswith(tuple(options.names)):
            check(file, options.pictures)
    print(f"{len(files)} files, {sum(f.stat().st_size for f in files) / 1e6:.1f} MB")
