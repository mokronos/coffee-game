"""Cuts the trailer: art/.venv/bin/python trailer/cut.py <folder of film.sh> <trailer.mp4>. Shots start on beats of score.py."""
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from score import BAR, BARS, LEAD_IN, score
from dsp import SR, db, loudness

ROOT = Path(__file__).parents[1]
RATE, SIZE = 60, (1920, 1080)
CREAM, INK = (255, 250, 234), (43, 26, 36)
FONT_UNIT = 56 / 3

# Bar, take, second of the take, speed.
SHOTS = [
    (0, "pans/pan_mill", 1.6, 1), (2, "farm/pick", 1.3, 1), (3, "wash/wash", 10.6, 1),
    (4, "dry/rake", 1.5, 1), (5, "roast/roast", 16.4, 1), (6, "roast/roast", 25.0, 1),
    (7, "bench/grind", 2.9, 1), (7.5, "bench/lever", 1.08, 1), (8, "bench/lever", 5.2, 1), (8.5, "bench/steam", 1.4, 1),
    (9, "bench/pour", 5.3, 1), (11, "cafe/serve_1", 0.2, 1),
    (12, "wild/fell", 3.16, 1), (13.5, "wild/mine", 1.76, 1), (14.5, "wild/mine_sky", 10.82, 1), (15, "pack/gather", 0.1, 1),
    (16, "water/wade", 0.4, 1), (17, "water/bridge", 0.2, 1), (18, "rain/rain_walk", 1.7, 1), (19, "day/day", 4.4, 1.15),
    (20, "fire/spread", 8.6, 2), (21, "brick/brick", 1.45, 1), (22, "melt/melt", 1.58, 1),
    (24, "forge/forge", 8.2, 0.81), (25, "pottery/throw", 5.2, 1), (25.5, "belts/belt_run", 2.0, 1),
    (26, "sand/sand", 8.55, 1), (26.5, "toss/toss", 0.9, 1), (27, "skills/skill_take", 1.2, 1), (27.5, "skills/skill_small", 5.12, 2.304),
    (28, "skills/skill_zoom", 0.1, 1), (29, "pans/pan_moor", 4.0, 1), (29.5, "pans/pan_forest", 1.0, 1),
    (30, "pans/pan_market", 4.0, 1), (30.5, "pans/pan_quarry", 3.0, 1), (31, "cafe/cat", 0.02, 1), (31.5, "rest/spring", 1.0, 1),
    (32, "festival/lanterns", 4.5, 1), (34, "title/pull_back", 0.3, 1),
]
# First bar, last bar, words.
CAPTIONS = [(2.25, 3.75, "From the cherry"), (11.0, 11.9, "to the cup."), (20.15, 20.95, "Wood burns."), (21.15, 21.95, "Clay bakes."), (22.25, 23.4, "Metal melts.")]
TITLE = (36, "The Last Stop", "A coffee shop at the end of the line")

MUSIC_LEVEL, FINAL_LEVEL, CEILING = -18, -14, -1.5
KINDS = {"once": 1.5, "loop": 1.4, "air": 0.6}
# Chimes in other keys than the music.
CHIMES = re.compile("star|success|doorbell")
SAME_AGAIN = 0.035
TAIL = 0.5


def second(bar):
    return LEAD_IN + bar * BAR


def frame(bar):
    return 0 if bar == 0 else round(second(bar) * RATE)


END = frame(BARS)


def shots():
    for i, (bar, take, start, speed) in enumerate(SHOTS):
        yield frame(bar), frame(SHOTS[i + 1][0]) if i + 1 < len(SHOTS) else END, take, start, speed


def words(text, unit, shadow):
    """The game's letters at a whole number of screen pixels, with its hard shadow."""
    font = ImageFont.truetype(str(ROOT / "assets/fonts/Jersey10.ttf"), FONT_UNIT * unit)
    left, top, right, bottom = font.getbbox(text)
    mask = Image.new("1", (right - left, bottom - top))
    ImageDraw.Draw(mask).text((-left, -top), text, 1, font)
    image = Image.new("RGBA", (mask.width + shadow, mask.height + shadow))
    image.paste((*INK, 255), (shadow, shadow), mask)
    image.paste((*CREAM, 255), (0, 0), mask)
    return np.asarray(image).astype(np.float32)


def ramp(x, start, seconds):
    return float(np.clip((x - start) / seconds, 0, 1))


def darken_below(picture, alpha):
    slope = np.linspace(0, 1, 330)[:, None, None] ** 0.8
    picture[-330:] = (picture[-330:] * (1 - 0.72 * alpha * slope)).astype(np.uint8)


def lay(picture, image, middle, alpha):
    h, w = image.shape[:2]
    x, y = (SIZE[0] - w) // 2, middle - h // 2
    part = picture[y:y + h, x:x + w]
    share = image[..., 3:] / 255 * alpha
    part[:] = (part * (1 - share) + image[..., :3] * share + 0.5).astype(np.uint8)


def pictures(folder):
    size = SIZE[0] * SIZE[1] * 3
    for first, last, take, start, speed in shots():
        film = subprocess.Popen(
            ["ffmpeg", "-v", "error", "-ss", f"{start:.4f}", "-i", str(folder / f"{take}.mkv"), "-vf", f"setpts=(PTS-STARTPTS)/{speed},fps={RATE}:round=near",
             "-frames:v", str(last - first), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=subprocess.PIPE)
        for i in range(last - first):
            data = film.stdout.read(size)
            if len(data) < size:
                raise SystemExit(f"{take} is {last - first - i} frames too short")
            yield np.frombuffer(data, np.uint8).reshape(SIZE[1], SIZE[0], 3).copy()
        film.wait()


def film(folder, sound, out):
    captions = [(second(a), second(b), words(text, 5, 5)) for a, b, text in CAPTIONS]
    named, name, line = second(TITLE[0]), words(TITLE[1], 14, 10), words(TITLE[2], 5, 5)
    encoder = subprocess.Popen(
        ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "{}x{}".format(*SIZE), "-r", str(RATE), "-i", "-", "-i", str(sound),
         "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-c:v", "libx264", "-preset", "slow", "-crf", "14", "-maxrate", "40M", "-bufsize", "60M",
         "-g", "120", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart", "-shortest", str(out)],
        stdin=subprocess.PIPE)
    for i, picture in enumerate(pictures(folder)):
        t = i / RATE
        light = ramp(t, 0.05, 0.8) * (1 - ramp(t, END / RATE - 2.6, 2.2)) * (1 - 0.35 * ramp(t, named - 1.2, 1.2))
        if light < 1:
            picture = (picture * light).astype(np.uint8)
        for start, end, image in captions:
            if start <= t < end:
                alpha = min(ramp(t, start, 0.15), 1 - ramp(t, end - 0.15, 0.15))
                darken_below(picture, alpha)
                lay(picture, image, 960, alpha)
        leaving = 1 - ramp(t, END / RATE - 2.0, 1.6)
        if t >= named:
            lay(picture, name, 490, ramp(t, named, 0.25) * leaving)
        if t >= named + BAR / 2:
            lay(picture, line, 640, ramp(t, named + BAR / 2, 0.5) * leaving)
        encoder.stdin.write(picture.tobytes())
    encoder.stdin.close()
    if encoder.wait():
        raise SystemExit("the encoder failed")


GAINS = {name: float(gain) for name, gain in re.findall(r'\("(\w+)", ([\d.]+)\)', (ROOT / "src/sound.rs").read_text())}
CLIPS = {}


def clip(name):
    if name not in CLIPS:
        raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(ROOT / f"assets/sounds/{name}.ogg"), "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], capture_output=True, check=True).stdout
        CLIPS[name] = np.frombuffer(raw, np.float32).reshape(-1, 2).T * GAINS[name]
    return CLIPS[name]


def pitched(sound, pitch):
    places = np.arange(0, sound.shape[1] - 1, pitch)
    return np.stack([np.interp(places, np.arange(sound.shape[1]), side) for side in sound])


def edges(n, seconds):
    k = np.arange(n) / SR / seconds
    return np.clip(np.minimum(k, k[::-1]), 0, 1)


def effects(folder, length):
    tape = np.zeros((2, length))
    for first, last, take, start, speed in shots():
        long = (last - first) / RATE
        at, n = int(first / RATE * SR), int(long * SR)
        held, before = defaultdict(dict), {}
        for row in (folder / f"{take}.tsv").read_text().splitlines():
            when, kind, name, volume, pitch = row.split("\t")
            t = (int(when) / RATE - start) / speed
            if not -0.02 <= t < long - 0.03 or CHIMES.match(name):
                continue
            if kind != "once":
                held[kind, name][t] = float(volume)
            elif t - before.get(name, -1) > SAME_AGAIN:
                before[name] = t
                part = pitched(clip(name), float(pitch))
                where = max(at + int(t * SR), 0)
                part = part[:, : min(int((long - t + TAIL) * SR), length - where)]
                fade = np.clip((part.shape[1] - np.arange(part.shape[1])) / SR / TAIL, 0, 1)
                tape[:, where:where + part.shape[1]] += part * fade * float(volume) * KINDS["once"]
        for (kind, name), volumes in held.items():
            times = np.array(sorted(volumes))
            grid = np.arange(0, long + 0.05, 0.05)
            near = np.abs(grid[:, None] - times[None]).min(1) < 0.05
            level = np.where(near, np.interp(grid, times, [volumes[t] for t in times]), 0)
            curve = np.interp(np.arange(n) / SR, grid, level) * edges(n, 0.06)
            sound = clip(name)
            tape[:, at:at + n] += sound[:, np.arange(at, at + n) % sound.shape[1]] * curve * KINDS[kind]
    return tape


def limited(x):
    """Turns down before every peak and comes back slowly."""
    ceiling, window = db(CEILING), int(0.004 * SR)
    peak = np.abs(x).max(0)
    peak = np.maximum.reduce([np.roll(peak, k) for k in range(-window, window + 1, 8)] + [peak])
    need = np.minimum(1, ceiling / np.maximum(peak, 1e-9))
    back, gain, now = np.exp(-1 / (0.12 * SR)), np.empty_like(need), 1.0
    for i, wish in enumerate(need):
        now = min(wish, 1 - (1 - now) * back)
        gain[i] = now
    smooth = np.convolve(np.pad(gain, window // 2, mode="edge"), np.ones(window) / window, "same")[window // 2:][: len(gain)]
    return np.clip(x * smooth, -ceiling, ceiling)


def sound(folder, out):
    length = int(END / RATE * SR)
    music = score()[:, :length]
    music = np.pad(music, ((0, 0), (0, length - music.shape[1])))
    music *= db(MUSIC_LEVEL - loudness(music))
    noises = effects(folder, length) * np.clip((length - np.arange(length)) / SR / 3, 0, 1)
    print(f"music {loudness(music):.1f} LUFS, effects {loudness(noises):.1f} LUFS")
    mix = music + noises
    for _ in range(3):
        mix = limited(mix * db(FINAL_LEVEL - loudness(mix)))
    print(f"mix {loudness(mix):.1f} LUFS, peak {20 * np.log10(np.abs(mix).max()):.1f} dB")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-i", "-", "-ar", "48000", "-c:a", "pcm_s24le", str(out)], input=mix.T.astype("<f4").tobytes(), check=True)


if __name__ == "__main__":
    folder, out = Path(sys.argv[1]), Path(sys.argv[2])
    tape = out.with_suffix(".wav")
    sound(folder, tape)
    film(folder, tape, out)
