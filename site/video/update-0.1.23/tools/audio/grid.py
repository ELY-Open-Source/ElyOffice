"""The grid: tempo, chords per bar, sections, the mix bus."""
import numpy as np

from dsp import N, SR, ns, pan, rng

SEED = 1018
TAIL = 3 * SR
BEAT = 0.5
BAR = 2.0
BARS_TOTAL = 30

PC = {"C": 0, "C#": 1, "Db": 1, "D": 2, "Eb": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "Ab": 8, "A": 9, "Bb": 10,
      "B": 11}
QUALITY = {"maj7": (0, 4, 7, 11), "maj9": (0, 4, 7, 11, 14), "m7": (0, 3, 7, 10), "m9": (0, 3, 7, 10, 14),
           "m11": (0, 3, 7, 10, 14, 17), "7": (0, 4, 7, 10), "9sus": (0, 5, 7, 10, 14), "6/9": (0, 4, 7, 9, 14),
           "add9": (0, 4, 7, 14), "sus2": (0, 2, 7), "unison": (0,)}

# one chord per bar; "X|Y" changes at beat 3
CHART = ["D:unison", "D:unison", "C:add9/E",                          # c01  0-6
         "F:maj9", "A:m7", "Bb:maj9|C:9sus",                           # c02  6-12
         "D:m9", "Bb:maj9", "G:m9|C:9sus",                             # c03 12-18
         "F:maj9", "A:m7", "Bb:maj9|C:9sus",                           # c04 18-24
         "F:maj9", "D:m9", "A:m7|D:7",                                 # c05 24-30
         "G:maj9", "B:m7", "C:maj9|D:9sus",                            # c06 30-36
         "G:maj9", "E:m9", "C:maj9|D:9sus",                            # c07 36-42
         "E:m9", "C:maj9", "G:add9/B", "A:m9|D:9sus",                  # c08 42-50
         "C:maj9", "D:9sus|D:7", "G:maj9",                             # c09 50-56
         "G:6/9", "G:6/9"]                                             # held to the lift
assert len(CHART) == BARS_TOTAL

# texture by first bar of each stretch
SECTIONS = [(0, "touch"), (3, "theme"), (6, "idle"), (9, "full"), (12, "guides"), (15, "launch"), (18, "full"),
            (21, "lift"), (25, "pull"), (27, "tutti"), (28, "hold")]

# storyboard hits; strong ones get the band
HITS = (4.0, 6.0, 7.75, 8.0, 8.75, 9.5, 10.5, 12.0, 14.5, 16.0, 18.0, 19.25, 21.125, 22.0, 23.0, 24.0, 25.25,
        26.75, 27.375, 28.0, 30.0, 32.0, 34.0, 36.0, 38.0, 40.25, 42.0, 44.0, 46.0, 48.0, 50.0, 55.0, 57.0, 58.5)
STRONG = (6.0, 12.0, 18.0, 24.0, 28.0, 30.0, 32.0, 36.0, 42.0, 55.0)
CHAPTERS = (0.0, 6.0, 12.0, 18.0, 24.0, 30.0, 36.0, 42.0, 50.0, 60.0)
PULL = 25
HOLD = 56.0
LIFT = 58.5

GAINS = {"piano": 0.3, "keys": 0.75, "harp": 0.17, "pizz": 0.33, "bowed": 0.29, "cello": 0.3, "marimba": 0.19,
         "sub": 0.18, "kick": 0.32, "brush": 0.42, "fx": 0.4, "glint": 0.2}


def _parse(name):
    head, _, bass = name.rpartition("/")
    if bass not in PC:
        head, bass = name, ""
    root, q = head.split(":")
    return PC[root], QUALITY[q], PC[bass] if bass else PC[root]


def chord(t):
    """(root pc, intervals, bass pc) sounding at film time t."""
    bar = int(np.clip(t // BAR, 0, BARS_TOTAL - 1))
    parts = CHART[bar].split("|")
    late = len(parts) > 1 and t - BAR * bar >= 1.0 - 1e-6
    return _parse(parts[1] if late else parts[0])


def pcs(t):
    r, q, b = chord(t)
    return sorted({(r + i) % 12 for i in q} | {b})


def bass_note(t, low=29):
    """Bass pitch class placed in F1..E2."""
    _, _, b = chord(t)
    return low + (b - low) % 12


def chord_tones(t, lo, hi):
    keep = set(pcs(t))
    return [m for m in range(lo, hi + 1) if m % 12 in keep]


def voicing(t, top=72, spread=4):
    """Close upper voicing under top: third, seventh, colour."""
    r, q, _ = chord(t)
    colour = [i for i in q if i not in (0, 7)] or [0]
    notes = sorted({top - (top - (r + i)) % 12 for i in colour})
    while len(notes) < spread:
        notes.append(notes[0] - 12 + (7 if len(notes) % 2 else 0))
        notes = sorted(set(notes))
    return notes[-spread:]


def section(t):
    bar = int(t / BAR + 1e-9)
    name = SECTIONS[0][1]
    for b, s in SECTIONS:
        if b > bar:
            break
        name = s
    return name


def at(bar, beat):
    return bar * BAR + beat * BEAT


def human(t, ms=5.0):
    return t + rng().normal(0, ms / 1000)


def vary(v, amount=0.1):
    return float(np.clip(v * (1 + rng().uniform(-amount, amount)), 0.02, 1.0))


def blank():
    return np.zeros((N + TAIL, 2))


class Mix:
    def __init__(self):
        self.stems, self.kicks = {}, []
        self.sends = {k: blank() for k in ("room", "hall", "plate")}

    def add(self, stem, sig, t, gain=1.0, p=0.0, **sends):
        sig = pan(sig, p) if sig.ndim == 1 else sig
        i = ns(t)
        if i < 0:
            sig, i = sig[-i:], 0
        bus = self.stems.setdefault(stem, blank())
        n = min(len(sig), len(bus) - i)
        if n <= 0:
            return
        part = sig[:n] * gain * GAINS[stem]
        bus[i:i + n] += part
        for name, amount in sends.items():
            self.sends[name][i:i + n] += part * amount
