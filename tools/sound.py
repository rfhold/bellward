# /// script
# requires-python = ">=3.13"
# dependencies = ["numpy==2.5.5", "scipy==1.18.1", "espeakng-loader==0.2.4"]
# ///
"""Regenerate and check Bellward audio: uv run --no-project tools/sound.py

Append --extra to generate only the additional combat, terrain and co-op cues.
Append --impacts to generate only the slasher, movement and destruction cues.
Append --rain to generate the storm ambience.

Requires ffmpeg with libvorbis. No sample libraries. Speech uses the eSpeak NG
formant synthesizer (GPL-3.0-or-later, https://github.com/espeak-ng/espeak-ng)
offline; only rendered speech of the game's own lines goes into the game.
"""

import argparse
import ctypes as c
import subprocess
from pathlib import Path

import espeakng_loader as loader
import numpy as np
from scipy import signal

SR = 44100
OUT = Path("assets/sound")
rng = np.random.default_rng(1682)
rand = rng.uniform


def time(seconds):
    return np.arange(round(seconds * SR)) / SR


def hz(key):
    return 440 * 2 ** ((key - 69) / 12)


def sine(phase):
    return np.sin(2 * np.pi * phase)


def unit(x):
    return x / np.max(np.abs(x))


def edge(t, attack=0.003, release=0.02):
    return np.minimum(1, t / attack) * np.minimum(1, (t[-1] - t) / release)


def band(x, low, high):
    return signal.sosfilt(signal.butter(2, [low, high], "band", fs=SR, output="sos"), x)


def air(t, low, high):
    return unit(band(rng.standard_normal(len(t)), low, high))


def mix(buf, start, x):
    # Wrap tails into the following downbeat.
    i = round(start * SR) % len(buf)
    n = min(len(buf) - i, len(x))
    buf[i : i + n] += x[:n]
    buf[: len(x) - n] += x[n:]


def hall(x, amount, length=1.7, loop=False):
    t = time(length)
    ir = air(t, 160, 5500) * np.exp(-6 * t / length) * edge(t, 0.035)
    ir[:900] = 0
    ir /= np.linalg.norm(ir)
    wet = signal.fftconvolve(x, ir)
    if loop:
        wet[: len(ir) - 1] += wet[len(x) :]
    return x + amount * wet[: len(x)]


def ffmpeg(args, data=None):
    return subprocess.run(
        ["ffmpeg", "-v", "error", "-nostdin", *args],
        input=data,
        stdout=subprocess.PIPE,
        check=True,
    ).stdout


def save(name, x, peak=0.42, rms=0.075, loop=False):
    x = np.asarray(x, dtype=float)
    if not loop:
        x *= edge(time(len(x) / SR), 0.001, min(0.09, len(x) / SR / 5))
    x = np.tanh(unit(x) * 1.45)
    x *= min(peak / np.max(abs(x)), rms / np.sqrt(np.mean(x * x)))
    channels = 1 if x.ndim == 1 else 2
    path = str(OUT / (name + ".ogg"))
    ffmpeg(
        [
            "-y",
            "-f",
            "f32le",
            "-ar",
            str(SR),
            "-ac",
            str(channels),
            "-i",
            "-",
            "-c:a",
            "libvorbis",
            "-q:a",
            "5",
            "-fflags",
            "+bitexact",
            path,
        ],
        x.astype("<f4").tobytes(),
    )
    y = np.frombuffer(ffmpeg(["-i", path, "-f", "f32le", "-"]), "<f4").reshape(
        -1, channels
    )
    level = np.sqrt(np.mean(y * y))
    top = np.max(abs(y))
    print(
        f"{name:10s} {len(y) / SR:6.3f}s  peak {20 * np.log10(top):5.1f}  RMS {20 * np.log10(level):5.1f} dBFS",
        flush=True,
    )
    assert 0.003 < level < 0.18 and level < top < 0.85 and abs(len(x) - len(y)) <= 1024
    if loop:
        step = abs(y[-1] - y[0])
        print("  seam step", step, "samples", len(y))
        assert len(y) == len(x) and max(step) < 0.018


class Event(c.Structure):
    _fields_ = [
        (key, c.c_int) for key in ("type", "id", "pos", "length", "ms", "sample")
    ]
    _fields_ += [("user", c.c_void_p), ("payload", c.c_uint64)]


def voices():
    synth = loader.load_library()
    rate = synth.espeak_Initialize(2, 50, loader.get_data_path().encode(), 0)
    assert rate == 22050
    chunks, words = [], []

    @c.CFUNCTYPE(c.c_int, c.POINTER(c.c_short), c.c_int, c.POINTER(Event))
    def collect(pcm, count, events):
        if count:
            chunks.append(np.ctypeslib.as_array(pcm, (count,)).copy())
        i = 0
        while events[i].type:
            e = events[i]
            if e.type == 1:
                words.append((text[e.pos - 1 : e.pos - 1 + e.length].decode(), e.ms))
            i += 1
        return 0

    synth.espeak_SetSynthCallback(collect)
    if synth.espeak_SetVoiceByName(b"en-us+m3"):
        raise RuntimeError("eSpeak voice unavailable")
    lines = [
        (
            "Stone remembers every hand that built it. I remember how they died.",
            154,
            5.55,
        ),
        ("Your bell grows quiet. Your walls grow thin.", 131, 4.30),
        ("The last light fades. Open the gate.", 121, 4.15),
    ]
    for i, (line, speed, duration) in enumerate(lines, 1):
        text = line.encode()
        chunks.clear()
        words.clear()
        for param, val in [(1, speed), (3, 34), (4, 42)]:
            synth.espeak_SetParameter(param, val, 0)
        if synth.espeak_Synth(text, len(text) + 1, 0, 1, 0, 1, None, None):
            raise RuntimeError("synthesis failed")
        dry = np.concatenate(chunks).astype(float)
        dry = dry[: np.flatnonzero(dry)[-1] + 1]
        assert "".join(w for w, ms in words) == line.replace(" ", "").replace(".", "")
        print(
            "  word starts",
            [
                (w, round(0.1 + ms * 0.001 * rate * duration / len(dry), 2))
                for w, ms in words
            ],
        )
        voice = signal.resample(dry, round(duration * SR))
        voice = unit(band(voice, 60, 9500))
        voice = np.tanh(2.6 * (voice + 0.55 * band(voice, 1600, 5800)))
        t = time(duration)
        # Subharmonic shadow and two slightly late detuned doubles.
        x = np.zeros(round((duration + 0.88) * SR))
        mix(x, 0.10, voice)
        mix(x, 0.12, 0.24 * band(voice, 75, 540) * sine((29 + i) * t))
        mix(x, 0.14, 0.22 * signal.resample(voice, round(len(t) * 1.014)))
        mix(x, 0.19, 0.15 * signal.resample(voice, round(len(t) * 0.987)))
        mix(x, 0.03, 0.11 * air(t, 65, 210) * edge(t, 0.6, 0.7))
        save(f"voice{i}", hall(x, 0.22, 2.2), 0.61, 0.139)
    synth.espeak_Terminate()


def ring(f, length):
    t = time(length)
    x = 0.18 * air(t, 300, 3500) * np.exp(-55 * t)
    for ratio, gain, decay in [
        (0.5, 0.48, 1.52),
        (1, 1, 1.2),
        (1.195, 0.36, 0.97),
        (1.505, 0.25, 0.83),
        (2.012, 0.43, 0.69),
        (2.74, 0.19, 0.43),
        (4.17, 0.16, 0.22),
        (5.43, 0.11, 0.09),
    ]:
        phase = f * ratio * t
        x += gain * (sine(phase) + 0.36 * sine(phase + 1.28 * t)) * np.exp(-t / decay)
    return x * edge(t, 0.002, 0.22)


def tone(f, length, attack=0.002, drop=0, decay=5):
    t = time(length)
    return (
        sine(f * t + drop * (1 - np.exp(-26 * t)))
        * edge(t, attack)
        * np.exp(-decay * t / length)
    )


def noise(length, low, high, attack=0.002, decay=5):
    t = time(length)
    return air(t, low, high) * edge(t, attack) * np.exp(-decay * t / length)


def cue(name, length, parts, peak=0.39, wet=0.1):
    x = np.zeros(round(length * SR))
    for at, gain, sample in parts:
        assert round(at * SR) + len(sample) <= len(x), name
        mix(x, at, gain * sample)
    save(name, hall(x, wet, 0.72), peak, peak * 0.18)


def grit(at, span, count, low, high):
    return [
        (
            at + rand() ** 2 * span,
            rand(0.25, 0.96),
            noise(rand(0.016, 0.086), low, high),
        )
        for _ in range(count)
    ]


def chips(span, count, low, high):
    return [
        (
            rand() ** 2 * span,
            rand(0.08, 0.38),
            tone(rand(low, high), rand(0.07, 0.36), 0.001),
        )
        for _ in range(count)
    ]


def sweep(length, low, high):
    t = time(length)
    return air(t, low, high) * np.sin(np.pi * (t / length) ** 1.7) ** 2


def effects():
    cue("bell", 5, [(0, 1, ring(hz(62), 4.9))], 0.53, 0.29)
    cue(
        "shatter",
        2,
        [
            (0, 2, tone(49, 1.1, drop=7)),
            (0, 2, noise(0.7, 140, 6300)),
            *chips(1.28, 103, 800, 7050),
            *grit(0, 0.7, 42, 600, 9800),
        ],
        0.55,
        0.27,
    )
    cue(
        "restore",
        4,
        [
            (0, 0.45, ring(hz(62), 2)[::-1]),
            (1.76, 0.6, ring(440, 2.21)),
            *[
                (0.15 * i, 0.36, tone(hz(k), 1.94, 0.09))
                for i, k in enumerate([50, 57, 62, 69, 74, 76, 81, 86, 88, 93])
            ],
        ],
        0.5,
        0.38,
    )
    cue(
        "sword",
        0.4,
        [
            (0, 1, sweep(0.21, 350, 4900)),
            (0.02, 0.5, sweep(0.21, 110, 470)),
            (0.092, 0.09, tone(1340, 0.28, 0.02, -3)),
        ],
    )
    cue(
        "heavy",
        0.68,
        [
            (0, 1, sweep(0.38, 100, 1700)),
            (0.205, 0.53, tone(62, 0.41, drop=5)),
            (0.22, 0.5, noise(0.32, 210, 3600)),
        ],
        0.46,
    )
    cue(
        "bow",
        0.5,
        [
            (0, 1, noise(0.135, 560, 5100)),
            (0.005, 0.39, tone(156, 0.34, drop=3)),
            (0.004, 0.18, tone(467, 0.21, drop=6)),
            (0.02, 0.39, sweep(0.29, 810, 5500)),
        ],
    )
    cue(
        "bolt",
        0.61,
        [
            (0, 0.74, noise(0.29, 420, 6200)),
            (0, 0.28, tone(410, 0.47, drop=35)),
            (0.017, 0.21, tone(615, 0.54, drop=47)),
        ],
        wet=0.28,
    )
    cue(
        "block",
        0.82,
        [
            (0, 1, noise(0.12, 240, 8500)),
            (0, 0.5, tone(165, 0.24, drop=2)),
            *[(0, 0.18, tone(f, 0.74)) for f in (685, 1093, 1765, 2350, 3084)],
        ],
        0.44,
    )
    cue(
        "dodge",
        0.44,
        [(0, 1, sweep(0.29, 100, 1480)), (0.14, 0.4, sweep(0.24, 630, 3100))],
        0.28,
    )
    cue(
        "hit",
        0.28,
        [
            (0, 1, noise(0.14, 180, 5100)),
            (0, 0.74, tone(95, 0.21, drop=6)),
            *grit(0.01, 0.06, 5, 640, 1900),
        ],
        0.34,
    )
    cue(
        "hurt",
        0.56,
        [
            (0, 1, noise(0.31, 170, 820)),
            (0, 0.49, tone(72, 0.5, drop=5)),
            (0.014, 0.36, tone(126, 0.39, drop=4)),
            (0.06, 0.56, noise(0.39, 810, 1900)),
        ],
        0.47,
    )
    cue(
        "kill",
        0.62,
        [
            (0, 1, noise(0.32, 170, 3500)),
            (0, 0.6, tone(66, 0.53, drop=3)),
            *chips(0.15, 7, 395, 1050),
        ],
        0.34,
    )
    cue(
        "gate",
        1.34,
        [
            (0, 1, tone(48, 1.05, drop=6)),
            (0.034, 0.54, tone(112, 0.55)),
            (0, 2, noise(0.6, 100, 650)),
            *grit(0.02, 0.82, 44, 350, 4100),
        ],
        0.56,
        0.24,
    )
    cue(
        "fire",
        1.24,
        [
            (0, 1, sweep(0.63, 70, 530)),
            (0.21, 0.62, noise(0.99, 140, 1700)),
            *grit(0.23, 0.78, 26, 2100, 6300),
        ],
    )
    t = time(0.44)
    cue(
        "shock",
        0.81,
        [
            (0, 1, noise(0.38, 500, 6600)),
            (
                0,
                0.26,
                np.tanh(4 * sine(93 * t + 4 * sine(29 * t))) * edge(t) * np.exp(-8 * t),
            ),
            *grit(0, 0.45, 18, 850, 5300),
        ],
        0.42,
    )
    cue(
        "chest",
        0.72,
        [
            (0, 1, noise(0.19, 350, 3100)),
            (0, 0.55, tone(166, 0.21, drop=1)),
            (0.143, 1, noise(0.32, 90, 880)),
            (0.17, 0.28, tone(112, 0.4)),
            *[(0.22 + a, 0.3 * g, x) for a, g, x in chips(0.13, 8, 1350, 2800)],
        ],
    )
    cue(
        "pot",
        0.75,
        [
            (0, 1, noise(0.21, 320, 2400)),
            (0, 0.54, tone(345, 0.26)),
            *chips(0.38, 19, 650, 2450),
            *grit(0.09, 0.43, 11, 570, 4400),
        ],
        0.36,
    )
    cue(
        "foot",
        0.23,
        [
            (0, 1, noise(0.19, 71, 285)),
            (0.022, 0.4, noise(0.15, 460, 2840)),
            *grit(0.02, 0.085, 3, 490, 1420),
        ],
        0.12,
    )
    cue(
        "splash",
        0.52,
        [
            (0, 1, noise(0.44, 240, 2200)),
            *grit(0.02, 0.21, 16, 850, 5400),
            *[
                (rand(0, 0.26), 0.12, tone(rand(500, 950), 0.16, drop=-2))
                for _ in range(8)
            ],
        ],
        0.21,
    )
    t = time(1.85)
    p = 47 * t + 16 * (1 - np.exp(-6 * t)) + 0.16 * sine(23 * t) + 0.08 * air(t, 20, 90)
    throat = sum(sine(p * j) / j**0.52 for j in range(1, 26))
    roar = band(np.tanh(2 * throat), 150, 1150) + 0.7 * air(t, 120, 950)
    cue("roar", 2.2, [(0, 1, roar * edge(t, 0.25, 0.88))], 0.5, 0.32)
    for name, keys, delay, length, peak in [
        ("heal", [62, 69, 74, 78], 0.09, 0.91, 0.32),
        ("rune", [57, 64, 65, 76], 0.07, 0.75, 0.31),
        ("prayer", [50, 57, 62, 65, 69, 76], 0.17, 1.95, 0.4),
        ("coin", [88, 95], 0.047, 0.24, 0.23),
        ("buy", [81, 86, 90], 0.061, 0.37, 0.27),
        ("skill", [69, 74, 81, 86], 0.099, 0.68, 0.33),
        ("defeat", [62, 60, 57, 53, 50, 45, 38], 0.39, 3.6, 0.48),
    ]:
        parts = []
        for i, key in enumerate(keys):
            f = hz(key)
            note = (
                ring(f, length)
                if name == "defeat"
                else (
                    tone(f, length, 0.01)
                    + 0.23 * tone(2.006 * f, length, 0.008)
                    + 0.12 * tone(3.04 * f, length, 0.004)
                )
            )
            parts.append((delay * i, 1, note))
        cue(name, length + len(keys) * delay + 0.22, parts, peak, 0.26)


def strings(key, length):
    t = time(length)
    x = np.zeros_like(t)
    for cents in [-7, 0, 6]:
        phase = (
            hz(key) * 2 ** (cents / 1200) * t
            + rand()
            + 0.017 * sine(rand(4, 5.5) * t + rand())
        )
        x += (
            sine(phase)
            + 0.41 * sine(2 * phase)
            + 0.26 * sine(3 * phase)
            + 0.095 * sine(5 * phase)
        )
    return x * edge(t, 0.53, 0.74) * (0.79 + 0.2 * sine(0.4 * t + rand())) / 2


def pipe(key, length):
    t = time(length)
    vibrato = 0.024 * sine(4.7 * t) * np.minimum(1, 2 * t)
    p = hz(key) * t + vibrato + 0.18 * np.exp(-25 * t)
    return (
        sine(p) + 0.14 * sine(2 * p) + 0.095 * sine(3 * p) + 0.16 * air(t, 850, 5200)
    ) * edge(t, 0.089, 0.18)


def harp(key, length):
    t = time(length)
    f = hz(key)
    x = sum(
        sine(f * ratio * t) * weight * np.exp(-t * ratio * 3 / length)
        for ratio, weight in [
            (1, 1),
            (2.002, 0.54),
            (3.006, 0.32),
            (4.015, 0.11),
            (6.04, 0.08),
        ]
    )
    return (x + 0.38 * air(t, 420, 6100) * np.exp(-98 * t)) * edge(t, 0.005, 0.097)


def score(siege):
    beat = 0.375
    # Root, open fifth, third, colour. The bass stays in D for the opening.
    chords = {
        "d": (38, 45, 53, 64),
        "s": (38, 45, 55, 60),
        "b": (34, 41, 50, 57),
        "f": (41, 48, 57, 67),
        "g": (43, 50, 58, 65),
        "a": (33, 40, 48, 55),
        "c": (36, 43, 52, 62),
        "G": (43, 50, 59, 64),
        "A": (33, 40, 49, 58),
    }
    harmony = "dsbfcGdadbfcgsadbfGcdgbAdfcgbcad"
    # Each pair of bars has twelve eighths. A zero is a breath.
    melody = [
        [(0, 2), (69, 1), (74, 4), (76, 1), (77, 2), (76, 2)],
        [(74, 4), (69, 2), (72, 3), (69, 3)],
        [(67, 2), (69, 1), (72, 3), (71, 4), (69, 2)],
        [(65, 3), (64, 2), (62, 1), (64, 4), (0, 2)],
        [(69, 3), (74, 3), (77, 4), (79, 1), (81, 1)],
        [(79, 2), (77, 1), (76, 2), (77, 1), (76, 3), (72, 3)],
        [(70, 3), (67, 2), (65, 1), (62, 4), (64, 2)],
        [(60, 3), (64, 2), (65, 1), (62, 5), (0, 1)],
        [(0, 4), (65, 1), (69, 1), (72, 4), (69, 2)],
        [(67, 5), (71, 1), (72, 3), (76, 3)],
        [(77, 4), (76, 2), (74, 3), (70, 2), (67, 1)],
        [(65, 3), (62, 3), (61, 5), (0, 1)],
        [(62, 3), (65, 1), (69, 2), (72, 3), (69, 2), (65, 1)],
        [(64, 2), (67, 1), (72, 3), (70, 2), (69, 1), (67, 3)],
        [(65, 4), (69, 2), (67, 3), (64, 3)],
        [(60, 2), (64, 1), (69, 3), (62, 5), (0, 1)],
    ]
    stereo = np.zeros((2, 72 * SR))

    def play(at, x, gain, pan=0):
        for channel, side in zip(stereo, (-1, 1)):
            mix(channel, at * beat, x * (gain * np.sqrt(1 + pan * side)))

    for bar, ch in enumerate(harmony):
        start = 6 * bar
        root, fifth, third, colour = chords[ch]
        for key, gain, pan in [
            (root, 0.43, 0),
            (fifth, 0.23, -0.4),
            (third, 0.26, 0.54),
            (colour, 0.14, -0.61),
        ]:
            play(start - 0.55, strings(key, 3.24), gain, pan)
        if siege:
            for i, key in enumerate([root, fifth, root + 12, root, fifth, third]):
                play(
                    start + i,
                    harp(key, 0.55),
                    [0.69, 0.24, 0.35, 0.47, 0.2, 0.28][i],
                    0.26,
                )
            for t in [0, 2.5, 3, 5] if bar % 4 == 3 else [0, 3, 4.5]:
                drum = tone(61, 0.93, drop=3)
                drum += 0.64 * noise(0.93, 110, 1800) + 0.23 * tone(
                    104, 0.93, drop=2, decay=11
                )
                play(start + t, drum, 1.22 if t == 0 else 0.71 if t == 3 else 0.44)
            for t in [1, 2, 4, 5]:
                play(start + t, noise(0.18, 2600, 8600), rand(0.11, 0.22), -0.5)
            if bar % 4 == 3:
                play(start + 2, noise(1.5, 630, 7800)[::-1], 0.45, 0.5)
        else:
            notes = [root + 12, fifth + 12, third + 12, colour, third + 12, fifth + 12]
            for i in [0, 1, 2, 4] if bar % 2 == 0 else [0, 2, 3, 5]:
                play(
                    start + i + rand(0, 0.038),
                    harp(notes[i], 1.76),
                    0.49 if i == 0 else rand(0.24, 0.38),
                    0.42 if i % 2 else -0.43,
                )
            if bar % 8 == 0:
                play(start, ring(hz(root + 24), 4.2), 0.16, -0.35)

    at = 0
    for phrase in melody:
        for key, n in phrase:
            if key:
                if siege:
                    if n >= 2:
                        play(at, strings(key - 12, n * beat + 0.6), 0.55, 0.14)
                    play(at, harp(key - 12, 1.2), 0.32, -0.35)
                else:
                    play(
                        at + 0.025, pipe(key, n * beat + 0.084), rand(0.34, 0.45), -0.16
                    )
            at += n
    assert at * beat == 72
    for channel in stereo:
        channel[:] = hall(channel, 0.24 if siege else 0.36, 2.65, loop=True)
    save("siege" if siege else "calm", stereo.T, 0.37, 0.071, loop=True)


def extra():
    # Keep the stream independent of the number of draws in the original score.
    rng.bit_generator.state = np.random.default_rng(1683).bit_generator.state
    cue(
        "vault",
        0.48,
        [
            (0, 0.63, noise(0.17, 85, 360)),
            (0, 1, sweep(0.24, 210, 1200)),
            (0.05, 0.58, sweep(0.33, 1000, 5900)),
            (0.02, 0.14, tone(370, 0.38, 0.1, -10, 2)),
        ],
        0.29,
    )
    cue(
        "landing",
        0.58,
        [
            (0, 0.96, tone(65, 0.44, drop=5)),
            (0, 1.5, noise(0.36, 80, 640)),
            (0.043, 0.53, tone(103, 0.31, drop=3)),
            *grit(0.008, 0.25, 17, 420, 3900),
        ],
        0.41,
    )
    cue(
        "blink",
        0.65,
        [
            (0, 1, noise(0.106, 370, 6400)[::-1]),
            (0, 0.46, tone(294, 0.108, drop=38, decay=2)[::-1]),
            (0.137, 0.72, tone(90, 0.29, drop=9)),
            (0.14, 0.27, ring(hz(81), 0.46)),
            (0.16, 0.48, noise(0.32, 1800, 7400)),
        ],
        0.35,
        0.31,
    )
    t = time(0.84)
    phase = hz(50) * (t + t**2 / 1.6)
    pulse = 0.75 + 0.25 * sine(4 * t + 11 * t**2)
    hum = (sine(phase) + 0.48 * sine(1.5 * phase)) * pulse * edge(t, 0.76, 0.065)
    cue(
        "charge",
        0.88,
        [
            (0, 0.38, hum),
            (0, 0.56, sweep(0.84, 180, 1700)),
            (0.41, 0.54, noise(0.38, 1200, 6200, decay=2)[::-1]),
            (0.745, 0.22, tone(hz(74), 0.13)),
        ],
        0.28,
    )
    # Overlapping jets: equal-power fades at a 230 ms cadence.
    t = time(0.35)
    jet = air(t, 95, 850) + 0.58 * air(t, 1600, 7600)
    jet *= np.sin(np.pi / 2 * edge(t, 0.12, 0.12))
    cue(
        "spray",
        0.35,
        [(0, 1, jet), *grit(0.07, 0.19, 6, 1000, 5400)],
        0.24,
        0.04,
    )
    cue(
        "nova",
        1.18,
        [
            (0, 1.4, tone(55, 0.88, drop=13)),
            (0, 2, noise(0.52, 170, 7000)),
            (0.035, 0.94, sweep(0.42, 120, 850)),
            (0.01, 0.41, ring(hz(62), 1.08)),
            *chips(0.57, 24, 1300, 4400),
        ],
        0.49,
        0.32,
    )
    cue(
        "blast",
        1.46,
        [
            (0, 2.4, noise(0.18, 580, 8400)),
            (0.005, 1.48, tone(46, 0.99, drop=10)),
            (0.009, 3.2, noise(1.35, 50, 420, decay=4)),
            (0.077, 1.92, noise(0.74, 260, 1700)),
            *grit(0.12, 1.12, 41, 420, 4400),
        ],
        0.53,
        0.24,
    )
    rubble = [(0, 1, noise(0.21, 480, 3800)), (0, 2, sweep(1.2, 52, 290))]
    for at, gain in [(0, 0.6), (0.22, 0.8), (0.48, 1), (0.79, 0.94), (1.1, 0.48)]:
        rubble.extend([
            (at, gain, tone(rand(58, 106), 0.48, drop=3)),
            (at, gain * 1.8, noise(0.54, 130, 820)),
            *grit(at, 0.44, 12, 320, 3200),
        ])
    cue("collapse", 1.83, rubble, 0.48, 0.21)
    taps = []
    for at, key in [(0, 57), (0.132, 62)]:
        taps.extend([
            (at, 1, noise(0.084, 740, 6800)),
            (at, 0.61, tone(hz(key) / 2, 0.19, drop=2)),
            (at, 0.31, tone(hz(key) * 4, 0.3)),
            (at, 0.14, tone(hz(key) * 7.31, 0.22)),
        ])
    cue("mend", 0.52, taps, 0.32)

    for name, keys in [("down", (62, 57, 50)), ("revive", (62, 69, 74))]:
        parts = [(0, 0.64, tone(74, 0.59, drop=4))]
        for i, key in enumerate(keys):
            at = i * 0.166
            parts.append((at, 0.45, ring(hz(key), 0.85 + 0.12 * i)))
            parts.append((at, 0.28, harp(key, 0.59)))
        cue(name, 1.54, parts, 0.43, 0.27)

    arcs = []
    t = time(0.18)
    for at, f in [(0, 160), (0.063, 235), (0.16, 348)]:
        buzz = np.tanh(3 * sine(f * t + 2.3 * sine(64 * t) + 0.28 * air(t, 60, 610)))
        arcs.extend([
            (at, 0.47, buzz * np.exp(-24 * t) * edge(t)),
            (at, 0.91, noise(0.073, 1800, 8100)),
            (at, 0.28, tone(2 * f, 0.26, drop=19)),
        ])
    cue("chain", 0.55, arcs, 0.36, 0.2)


def impacts():
    rng.bit_generator.state = np.random.default_rng(1684).bit_generator.state
    cue(
        "pyre",
        0.63,
        [
            (0, 1.2, noise(0.08, 700, 7100)),
            (0, 0.53, tone(82, 0.37, drop=8)),
            (0, 1.7, noise(0.54, 95, 710, 0.036, 3)),
            (0.03, 0.87, sweep(0.32, 460, 2800)),
            *grit(0.054, 0.42, 15, 1900, 7500),
        ],
        0.41,
    )
    # A falling arc over a sustained, beating fifth.
    t = time(0.37)
    p = hz(50) * t + 0.16 * sine(33 * t) + 0.085 * air(t, 50, 930)
    arc = sine(p) + 0.6 * sine(1.503 * p) + 0.5 * air(t, 1150, 6900)
    cue(
        "ray",
        0.37,
        [
            (0, 0.44, arc * np.sin(np.pi / 2 * edge(t, 0.065, 0.09))),
            (0, 0.88, noise(0.132, 900, 5300)),
            (0, 0.49, tone(294, 0.17, drop=41)),
            (0.009, 0.33, tone(442, 0.18, drop=62)),
        ],
        0.25,
        0.06,
    )
    cue(
        "detonate",
        1.19,
        [
            (0, 2.1, noise(0.135, 450, 8100)),
            (0, 1.24, tone(51, 0.77, drop=12)),
            (0.008, 2.9, noise(1.07, 48, 350, decay=4)),
            (0.033, 1.72, noise(0.64, 180, 2300, 0.02, 3)),
            (0.102, 1.06, sweep(0.43, 65, 495)),
            *grit(0.063, 0.92, 34, 1900, 7500),
        ],
        0.51,
        0.23,
    )
    cue(
        "launch",
        0.47,
        [
            (0, 1.2, noise(0.13, 78, 720)),
            (0, 1.5, sweep(0.19, 100, 1100)),
            (0.044, 0.8, sweep(0.26, 900, 5500)),
            (0.025, 0.21, tone(515, 0.36, 0.09, -16, 2)),
            *grit(0, 0.065, 4, 360, 2900),
        ],
        0.32,
    )
    cue(
        "dive",
        0.97,
        [
            (0, 1.95, noise(0.15, 170, 5200)),
            (0, 1.14, tone(56, 0.7, drop=9)),
            (0.019, 0.78, tone(95, 0.38, drop=4)),
            (0.026, 2.2, noise(0.71, 71, 740)),
            *[(0, 0.17, tone(f, 0.69)) for f in (685, 1093, 1765)],
            *grit(0.047, 0.58, 25, 390, 3700),
            *chips(0.52, 10, 510, 1890),
        ],
        0.5,
        0.2,
    )
    cue(
        "skid",
        0.31,
        [
            (0, 1, noise(0.18, 70, 340)),
            (0, 0.84, noise(0.25, 480, 3750, 0.046, 2)),
            (0.122, 0.77, noise(0.16, 88, 460)),
            *grit(0.012, 0.19, 12, 680, 2650),
        ],
        0.18,
        0.04,
    )
    wood = [(0, 1.35, noise(0.32, 120, 810)), (0.11, 0.66, tone(83, 0.41, drop=3))]
    for at, f in [(0, 295), (0.021, 404), (0.059, 243), (0.109, 174), (0.24, 126)]:
        wood.extend([
            (at, 0.67, tone(f, 0.125, 0.001, 2)),
            (at, 0.31, tone(2.76 * f, 0.083)),
            (at, 1.1, noise(0.068, 710, 4800)),
            *grit(at, 0.16, 5, 570, 2800),
        ])
    cue("wood", 0.61, wood, 0.37)
    cue(
        "stone",
        0.85,
        [
            (0, 1.8, noise(0.117, 860, 7300)),
            (0, 0.95, tone(79, 0.34, drop=4)),
            (0.013, 1.94, noise(0.53, 96, 830)),
            *grit(0.026, 0.62, 28, 370, 4300),
            *chips(0.46, 23, 640, 2950),
        ],
        0.4,
        0.15,
    )
    cue(
        "split",
        0.32,
        [
            (0, 1.53, noise(0.071, 630, 7500)),
            (0, 0.92, tone(86, 0.26, drop=6)),
            (0.013, 1.36, noise(0.18, 125, 960)),
            *grit(0.007, 0.14, 12, 490, 3100),
            *[
                (rand(0.022, 0.124), 0.22, tone(rand(390, 980), 0.084, drop=-8))
                for _ in range(7)
            ],
        ],
        0.39,
        0.06,
    )
    cue(
        "cut",
        0.29,
        [
            (0, 1, sweep(0.112, 670, 6150)),
            (0, 0.87, sweep(0.14, 120, 740)),
            (0.069, 0.62, noise(0.16, 470, 3200)),
            (0.051, 0.17, tone(685, 0.21, 0.024, 7)),
            (0.051, 0.09, tone(1765, 0.2, 0.015, 12)),
        ],
        0.35,
    )


def rain():
    rng.bit_generator.state = np.random.default_rng(1685).bit_generator.state
    span = 18
    t = time(span)
    gust = 0.79 + 0.13 * sine(t * 3 / span) + 0.08 * sine(t * 7 / span)
    canopy = 0.57 * air(t, 155, 730) + 0.36 * air(t, 44, 235)
    channels = []
    for _ in range(2):
        x = (canopy + 0.43 * air(t, 485, 2650) + 0.17 * air(t, 2450, 8750)) * gust
        for _ in range(1400):
            at = rand(0, span)
            freq = rand(410, 2350)
            u = time(rand(0.018, 0.081))
            drop = sine(freq * u * (1 + u * 3.4)) + air(u, freq, 7300) * 2.4
            mix(x, at, rand(0.015, 0.21) * drop * np.exp(-103 * u) * edge(u, 0.0007, 0.008))
        channels.append(x)
    # Blend the tail into the start before encoding.
    stereo = np.stack(channels, axis=1)
    seam = SR
    w = np.linspace(0, np.pi / 2, seam)[:, None]
    stereo[:seam] = stereo[:seam] * np.sin(w) + stereo[-seam:] * np.cos(w)
    save("rain", stereo[:-seam], 0.28, 0.052, loop=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--extra", action="store_true", help="only extra gameplay cues")
    group.add_argument("--impacts", action="store_true", help="only slasher cues")
    group.add_argument("--rain", action="store_true", help="only storm ambience")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    full = not (args.extra or args.impacts or args.rain)
    if full:
        voices()
        effects()
        score(False)
        score(True)
    if full or args.extra:
        extra()
    if full or args.impacts:
        impacts()
    if full or args.rain:
        rain()
