"""The film's music, made here from nothing: highlife guitar (plucked strings by Karplus-Strong), bass, shaker, drum and organ. 100 beats a minute."""
import numpy as np
from scipy.io import wavfile
from scipy.signal import lfilter, butter, sosfilt, fftconvolve
SR, BEAT, END = 48000, .6, 30.0
rng = np.random.default_rng(3)
out = {k: np.zeros((int(SR * (END + 3)), 2)) for k in ('gtr', 'bass', 'perc', 'organ')}
hz = lambda n: 440 * 2 ** ((n - 69) / 12)

def put(track, t, s, vol, pan=0.0):
    i = int(t * SR); s = s[:len(out[track]) - i]
    out[track][i:i + len(s)] += np.stack([s * np.cos((pan + 1) * np.pi / 4), s * np.sin((pan + 1) * np.pi / 4)], 1) * vol

def string(note, dur, bright=.5, damp=.996):
    f = hz(note); n = int(dur * SR); d = SR / f - .5; N = int(d); fr = d - N
    x = np.zeros(n); burst = rng.uniform(-1, 1, N); burst = lfilter([bright], [1, bright - 1], burst)
    burst -= np.roll(burst, int(N * .18)) * .8; x[:N] = burst          # plucked near the bridge
    b = np.zeros(N + 3); b[N] = (1 - fr) * .5; b[N + 1] = .5; b[N + 2] = fr * .5
    a = np.concatenate([[1], -damp * b[1:]])
    y = lfilter([1], a, x); y /= np.abs(y).max() + 1e-9
    return y * np.minimum(1, np.linspace(n / 900, 0, n))

def organ(notes, dur, attack=.5):
    t = np.arange(int(dur * SR)) / SR
    s = sum(np.sin(2 * np.pi * hz(n) * h * t + n * h) * v for n in notes for h, v in ((1, 1), (2, .42), (3, .16), (4, .1)))
    return s * np.minimum(1, t / attack) * np.minimum(1, (dur - t) / .5) * (1 + .1 * np.sin(2 * np.pi * 5.6 * t)) / len(notes)

hp = butter(2, 5200, 'hp', fs=SR, output='sos')
def shaker(v): n = int(.075 * SR); return sosfilt(hp, rng.standard_normal(n)) * np.sin(np.linspace(0, np.pi, n)) ** 2 * v
def kick(): t = np.arange(int(.28 * SR)) / SR; return np.sin(2 * np.pi * (48 * t + 5.5 * (1 - np.exp(-t * 32)))) * np.exp(-t * 13)
def rim(): t = np.arange(int(.05 * SR)) / SR; return (np.sin(2 * np.pi * 1750 * t) + .5 * np.sin(2 * np.pi * 2630 * t)) * np.exp(-t * 110)

CH = {'C': (48, 60, 64, 67, 72, 76), 'F': (41, 60, 65, 69, 72, 77), 'G': (43, 59, 62, 67, 71, 74), 'Am': (45, 60, 64, 69, 72, 76)}
def bar(t, ch, lead=True, band=True, vol=1.0, beats=4):
    """One bar of highlife: a rolling pick in eighths and sixteenths, an answer in thirds, bass on 1, 2-and, 4."""
    root, *n = CH[ch]
    for step, i in ((0, 0), (1, 2), (2, 3), (3, 2), (4, 1), (6, 3), (7, 2), (8, 0), (9, 2), (10, 4), (11, 3), (12, 2), (14, 3), (15, 1)):
        if step < beats * 4: put('gtr', t + step * BEAT / 4 + rng.uniform(0, .007), string(n[i], 1.1, .62), .2 * vol * (1.25 if step % 4 == 0 else .85), -.42)
    if lead:
        for step, i, d in ((2, 4, .5), (4, 3, .4), (6, 4, .3), (7, 3, .3), (10, 4, .5), (12, 3, .8)):
            if step < beats * 4:
                for k, off in ((n[i], 0), (n[i - 1], .004)): put('gtr', t + step * BEAT / 4 + off, string(k + (12 if k < 66 else 0), 1.3, .8), .17 * vol, .45)
    if band:
        for b, nn, d in ((0, root, .9), (1.5, root + 7, .45), (2, root + 12, .45), (3, root + 7, .5)):
            if b < beats: put('bass', t + b * BEAT, string(nn - (12 if nn > 50 else 0), d, .16, .998), .62 * vol)
        for b in range(beats): put('perc', t + b * BEAT, kick(), .5 * vol * (1 if b % 2 == 0 else .55))
        for b in (1, 1.75, 3): put('perc', t + b * BEAT, rim(), .055 * vol, .2) if b < beats else None
        for s in range(beats * 4): put('perc', t + s * BEAT / 4 + (.012 if s % 2 else 0), shaker(1), .085 * vol * (1 if s % 4 == 2 else .5), -.15)

f = lambda frame: frame / 30
# 1. The preacher speaks: an organ held low, one string for each thing said.
put('organ', 0, organ((48, 55, 60, 64), 5.0, .9), .2)
for fr, n in ((5, 67), (44, 69), (76, 71), (108, 72)):
    for k, nn in enumerate((n, n - 8 if n != 71 else 62)): put('gtr', f(fr) + k * .02, string(nn, 2.4, .7), .26, -.2 + .4 * k)
# 2. Celer listens: the pick alone, growing.
bar(f(144), 'F', lead=False, band=False, vol=.7); bar(f(216), 'G', lead=False, band=False, vol=.85)
for s in range(8): put('perc', f(252) + s * BEAT / 4, shaker(1), .02 + .008 * s)
# (silence for a breath before the wall lights up)
# 3. The wall: everybody plays.
for i, ch in enumerate(('C', 'F', 'G')): bar(f(324 + 72 * i), ch); put('organ', f(324 + 72 * i), organ([x for x in CH[ch][1:4]], 2.5, .12), .1)
# 4. The internet goes off: two beats, then only the shaker, while somebody types.
bar(f(540), 'Am', beats=2)
for s in range(18): put('perc', f(580) + s * BEAT / 4, shaker(1), .05 if s % 4 == 2 else .024)
put('organ', f(576), organ((45, 52), 3.0, .4), .07)
# ...and nobody noticed: back in as if nothing happened.
bar(f(666), 'F'); bar(f(738), 'G'); put('organ', f(666), organ((60, 65, 69), 2.5, .1), .1); put('organ', f(738), organ((59, 62, 67), 2.5, .1), .1)
# 5. The name: one rolled chord, left to ring.
for k, n in enumerate((36, 48, 55, 60, 64, 67, 72, 76)): put('gtr' if n > 47 else 'bass', f(810) + k * .035, string(n, 3.3, .6 if n > 47 else .2, .9985), .34, (k - 4) / 8)
put('perc', f(810), kick(), .5); put('organ', f(810), organ((48, 60, 64, 67), 3.1, .05), .16)
for fr, n in ((834, 79), (852, 76), (858, 84)): put('gtr', f(fr), string(n, 2.0, .7), .13, .35)

# A small church room around the guitars and the organ.
n = int(1.5 * SR); ir = rng.standard_normal((n, 2)) * np.exp(-np.arange(n) / SR * 4.4)[:, None]; ir = sosfilt(butter(1, [250, 4200], 'bp', fs=SR, output='sos'), ir, axis=0); ir /= np.sqrt((ir ** 2).sum(0))
wet = out['gtr'] + out['organ'] * 1.2 + out['perc'] * .15
mix = out['gtr'] + out['bass'] * .8 + out['perc'] + out['organ'] + .3 * np.stack([fftconvolve(wet[:, c], ir[:, c])[:len(wet)] for c in (0, 1)], 1)
mix = mix[:int(END * SR)]; mix = np.tanh(mix / np.abs(mix).max() * 1.6); k = int(.35 * SR); mix[-k:] *= np.linspace(1, 0, k)[:, None] ** 1.5
wavfile.write('audio/music.wav', SR, (mix * .8 * 32767).astype('int16'))
