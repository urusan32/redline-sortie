#!/usr/bin/env python3
"""Synthesises the PLACEHOLDER sound effects and music stems as WAV files.

Any file can be replaced by one of the same name. The four music stems are the
same length and loop together, so the game can fade between them in time.

    python3 tools/gen_audio.py                  # everything
    python3 tools/gen_audio.py missile_alert    # just one sound
"""
import sys
import wave
from pathlib import Path

import numpy as np

SR = 22050
OUT = Path(__file__).resolve().parent.parent / "assets/audio"
rng = np.random.RandomState(7)


def t(sec):
    return np.arange(int(SR * sec)) / SR


def noise(sec):
    return rng.uniform(-1, 1, int(SR * sec))


def low(x, hz):
    """One-pole low-pass; hz may be an array for a sweep."""
    k = 1 - np.exp(-2 * np.pi * np.broadcast_to(hz, x.shape) / SR)
    y, v = np.empty_like(x), 0.0
    for i in range(len(x)):
        v += k[i] * (x[i] - v)
        y[i] = v
    return y


def osc(freq, sec, kind="sin"):
    f = np.broadcast_to(freq, t(sec).shape)
    p = np.cumsum(f) / SR
    return {"sin": np.sin(2 * np.pi * p), "sq": np.sign(np.sin(2 * np.pi * p)) * .6,
            "saw": 2 * (p % 1) - 1, "tri": 2 * np.abs(2 * (p % 1) - 1) - 1}[kind]


def decay(sec, k):
    return np.exp(-t(sec) * k)


def save(name, x, peak=.8):
    if sys.argv[1:] and name not in sys.argv[1:]:
        return
    x = x / max(np.abs(x).max(), 1e-9) * peak
    OUT.mkdir(parents=True, exist_ok=True)
    with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(SR)
        w.writeframes((x * 32767).astype("<i2").tobytes())


def faded(x, ms=5):
    n = int(SR * ms / 1000)
    x = x.copy()
    x[:n] *= np.linspace(0, 1, n)
    x[-n:] *= np.linspace(1, 0, n)
    return x


def loopable(x, sec):
    """Crossfade the tail into the head so noise beds loop without a click."""
    n = int(SR * sec)
    out = x[:-n].copy()
    k = np.linspace(0, 1, n)
    out[:n] = out[:n] * np.sqrt(k) + x[-n:] * np.sqrt(1 - k)
    return out


def sfx():
    save("cannon", low(noise(.09), 5200) * decay(.09, 55) + .8 * osc(210 * decay(.09, 18), .09, "sq") * decay(.09, 45), .55)
    save("enemy_gun", low(noise(.1), 2600) * decay(.1, 45) + .5 * osc(140, .1, "sq") * decay(.1, 40), .45)
    s = 1.0
    save("missile", low(noise(s), 900 + 4200 * decay(s, 3)) * decay(s, 3.2) + .2 * osc(500 + 500 * t(s), s, "saw") * decay(s, 5), .65)
    save("lock_whine", faded(osc(500 + 900 * t(.6) / .6, .6, "tri")), .3)
    save("lock_chirp", faded(np.concatenate([osc(1500, .05, "sq"), osc(2000, .09, "sq")])), .4)
    s = 1.3
    save("bomb", low(noise(s), 200 + 3000 * decay(s, 14)) * decay(s, 5) + 1.2 * osc(38 + 80 * decay(s, 12), s) * decay(s, 3.2), .9)
    s = .7
    save("explosion", low(noise(s), 300 + 5000 * decay(s, 9)) * decay(s, 6) + .6 * osc(50 + 110 * decay(s, 14), s) * decay(s, 6), .75)
    s = 3.0
    debris = low(noise(s) * (rng.rand(int(SR * s)) > .985), 3500) * np.clip(t(s) - .4, 0, 1) * decay(s, 1.2) * 14
    save("site_destroyed", low(noise(s), 150 + 5000 * decay(s, 4)) * decay(s, 2.2) + 1.5 * osc(30 + 90 * decay(s, 7), s) * decay(s, 1.5) + debris, .95)
    s = .5
    crackle = low(noise(s) * (rng.rand(int(SR * s)) > .9), 6000) * decay(s, 9) * 2
    save("flak", 1.3 * osc(62 + 60 * decay(s, 20), s) * decay(s, 12) + crackle, .8)
    save("hit", low(noise(.16), 1800) * decay(.16, 24) + .6 * osc(170 * decay(.16, 9), .16, "sq") * decay(.16, 20), .7)
    save("low_fuel", faded(osc(740, .16, "sq") * .6 + osc(745, .16) * .4), .35)
    save("refill", faded(osc(420 + 500 * t(.05) / .05, .05, "tri")), .4)
    save("resupplied", faded(np.concatenate([osc(f, .08, "tri") for f in (523, 659, 784, 1047)])), .45)
    save("missile_alert", faded(np.concatenate([osc(980, .06, "sq"), osc(1310, .06, "sq")])), .4)
    save("click", low(noise(.03), 3000) * decay(.03, 160), .4)
    save("landed", low(noise(.4), 1200) * decay(.4, 10) + osc(80, .4) * decay(.4, 12), .6)
    s = .9
    save("takeoff", low(noise(s), 500 + 2500 * t(s)) * np.sin(np.pi * t(s) / s), .5)
    save("ui_move", faded(osc(520, .04, "sq")), .25)
    save("ui_ok", faded(np.concatenate([osc(520, .05, "sq"), osc(780, .09, "sq")])), .3)
    save("radio_open", low(noise(.12), 4500) * decay(.12, 18), .4)
    save("tally", faded(osc(1180, .03, "tri")), .25)
    save("stamp", low(noise(.5), 900) * decay(.5, 16) + 1.6 * osc(70 * decay(.5, 3), .5) * decay(.5, 9), .95)
    s = 1.4
    creak = osc(95 + 45 * np.sin(4 * t(s)) + 20 * np.sin(31 * t(s)), s, "saw")
    save("creak", low(creak, 900) * np.sin(np.pi * t(s) / s) ** 2 * (.6 + .4 * np.sin(2 * np.pi * 17 * t(s))), .22)
    s = .5
    save("siren", faded(osc(np.where(t(s) < .25, 620, 470), s, "saw"), 12), .45)

    save("hiss", loopable(noise(2.6) - low(noise(2.6), 1800), .6), .35)
    n = 10.0
    w = low(noise(n), 260) * 3 + low(noise(n), 700)
    gust = .55 + .3 * np.sin(2 * np.pi * t(n) / 9) + .15 * np.sin(2 * np.pi * t(n) / 3 + 1)
    save("wind", loopable(w * gust + .12 * osc(55, n), 1.0), .6)
    save("engine", loopable(low(noise(2.4), 420) + .25 * low(osc(58, 2.4, "saw"), 300), .4), .5)
    save("burner", loopable(low(noise(2.4), 1500) + .8 * low(noise(2.4), 180) * 2, .4), .6)


BPM, BARS = 140, 8
BEAT = 60 / BPM
LEN = int(SR * BEAT * 4 * BARS)


class Stem:
    """A loop buffer; notes that ring past the end wrap round to the start."""

    def __init__(self):
        self.x = np.zeros(LEN)

    def add(self, beat, y, gain=1.0):
        i = (int(beat * BEAT * SR) + np.arange(len(y))) % LEN
        np.add.at(self.x, i, y * gain)


def hz(semis):
    return 110.0 * 2 ** (semis / 12)          # 0 = A2


def kick():
    return osc(45 + 140 * decay(.22, 28), .22) * decay(.22, 14)


def snare():
    return low(noise(.18), 6000) * decay(.18, 20) + .5 * osc(190, .18) * decay(.18, 26)


def hat(k=70):
    x = noise(.08)
    return (x - low(x, 5000)) * decay(.08, k)


def music():
    roots = [0, 0, -4, -4, 3, 3, -2, -5]       # A A F F C C G E
    thirds = [3, 3, 4, 4, 4, 4, 4, 4]
    beats = BARS * 4

    calm = Stem()
    for b, (r, th) in enumerate(zip(roots, thirds)):
        s = BEAT * 4
        env = np.minimum(1, np.minimum(t(s) * 3, (s - t(s)) * 3))
        for n in (0, th, 7, 12):
            calm.add(b * 4, osc(hz(r + n) * (1 + .002 * np.sin(5 * t(s))), s, "tri") * env, .16)
        for e in (0, 1.5, 3):
            calm.add(b * 4 + e, low(osc(hz(r - 12), .4, "saw"), 420) * decay(.4, 5), .5)
        calm.add(b * 4, kick(), .35)
        calm.add(b * 4 + 2, hat(40), .15)
    save("music_calm", calm.x, .5)

    main = Stem()
    lead = [12, 0, 7, 12, 15, 0, 14, 12, 12, 0, 7, 10, 12, 0, 7, 3]
    for i in range(beats * 2):
        bar = i // 8
        r = roots[bar]
        main.add(i / 2, low(osc(hz(r - 12), .2, "saw"), 700) * decay(.2, 7), .62)
        n = lead[i % 16]
        if n:
            y = low(osc(hz(r + n + 12), .26, "sq"), 3200) * decay(.26, 8)
            main.add(i / 2, y, .3)
            main.add(i / 2 + .75, y, .1)
    for b in range(beats):
        main.add(b, kick(), .8)
        main.add(b + .5, hat(), .28)
        if b % 2:
            main.add(b, snare(), .5)
    save("music_main", main.x, .7)

    combat = Stem()
    for i in range(beats * 4):
        combat.add(i / 4, hat(90), .3 if i % 4 else .45)
        if i % 8 in (3, 6):
            combat.add(i / 4, kick(), .5)
        if i % 32 in (28, 29, 30, 31):
            combat.add(i / 4, snare(), .3 + .1 * (i % 4))
    for b in range(BARS):
        for e, d in ((0, .75), (.75, .75), (1.5, 1), (3, .5), (3.5, .5)):
            s = d * BEAT
            chord = sum(osc(hz(roots[b] + n) * k, s, "saw") for n in (0, 7, 12) for k in (1, 1.006))
            combat.add(b * 4 + e, faded(low(np.tanh(chord), 2400)), .3)
    save("music_combat", combat.x, .6)

    alarm = Stem()
    for b in range(0, beats, 2):
        s = BEAT * .95
        alarm.add(b, faded(low(osc(hz(24), s, "saw"), 2200), 15), .5)
        alarm.add(b + 1, faded(low(osc(hz(18), s, "saw"), 2200), 15), .5)
    save("music_alarm", alarm.x, .35)

    v = np.zeros(int(SR * 3.4))
    for i, (n, at) in enumerate(((12, 0), (12, .16), (12, .32), (16, .48), (19, .8), (24, 1.12))):
        s = 2.0 if i == 5 else .3
        y = sum(low(osc(hz(n + k), s, "sq"), 3000) for k in (0, 4, 7)) * decay(s, 2 if i == 5 else 5)
        a = int(at * SR)
        v[a:a + len(y)] += y
    save("victory", faded(v, 20), .6)


def finale():
    """Kept after the music, so the sounds before it come out as they always have."""
    s = 1.3
    growl = osc(70 + 50 * np.sin(np.pi * t(s) / s) + 9 * np.sin(2 * np.pi * 23 * t(s)), s, "saw")
    save("roar", low(growl + .6 * noise(s), 900) * np.sin(np.pi * t(s) / s) ** .7, .85)
    s = 1.6
    save("charge", faded(osc(180 + 520 * (t(s) / s) ** 2, s, "tri") * (t(s) / s) + .3 * osc(364 + 1040 * (t(s) / s) ** 2, s) * (t(s) / s), 15), .4)
    s = 1.5
    hum = osc(110, s, "saw") + osc(110.8, s, "saw") + osc(165, s, "sq") * .5
    save("beam", faded(low(hum + .8 * noise(s), 2600) * np.minimum(1, (s - t(s)) * 3), 20), .7)
    s = 2.6
    save("gale", faded(low(noise(s), 300 + 1500 * np.sin(np.pi * t(s) / s) ** 2) * np.sin(np.pi * t(s) / s), 30), .85)
    s = 1.8
    chime = sum(osc(f, s) * decay(s, 2 + i) for i, f in enumerate((262, 393, 524, 655)))
    save("bloom", chime * .5 + 1.4 * osc(44 + 70 * decay(s, 9), s) * decay(s, 3) + low(noise(s), 900) * decay(s, 5), .85)
    s = .9
    save("denied", faded(np.concatenate([low(osc(300 - 140 * t(s) / s, s, "sq"), 1400) * decay(s, 1.5), osc(70, .4) * decay(.4, 6)])), .55)
    save("pod", faded(np.concatenate([osc(f, .07, "tri") for f in (660, 880, 1320)])), .4)
    s = 6.0
    build = low(noise(s), 90 + 2600 * decay(s, .9)) * np.minimum(1, t(s) * 6) * decay(s, .5)
    save("antimatter", build * 1.4 + 1.6 * osc(24 + 60 * decay(s, 2), s) * decay(s, .6), .97)


if __name__ == "__main__":
    sfx()
    music()
    finale()
    print(f"wrote {', '.join(sys.argv[1:]) or 'every sound'} to {OUT}")
