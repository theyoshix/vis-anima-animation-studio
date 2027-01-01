"""Gives small Lunaris the colors she has in Nocturne: her hair, skin, face, hands and tail, dot for dot.

The 16 poses in `body` were drawn one at a time, and each came out a few shades different. Nocturne evened that out when its frames were made, but the poses
themselves were never changed, so whatever is made from them has their colors. Here every pose is laid over Nocturne's own frame of it:
  1. Her skin and hair are fitted to Nocturne's, the way docs/lunaris.md does it (step 4: `lstsq` over the dots that are the same)
  2. Where Nocturne has the same dot, it's Nocturne's, exactly
Only colors change, never which dots are there. The app's art and the poses are only read."""
import recipe
from functools import cache
from pathlib import Path
import numpy as np
from PIL import Image

R = recipe.read()
S = 'sitting barefoot'
# The parts of each pose in Nocturne, from the back to the front: sheet, part, how much lower.
# Nocturne also lowers her head a dot or two on the way to a pose. The poses don't, so that's left out here.
APP = {'01': [(S, 2, 0), (S, 5, 0), (S, 8, 0), (S, 10, 0)], '02': [(S, 2, 0), (S, 17, 0), (S, 10, 0)], '03': [(S, 2, 0), (S, 18, 0), (S, 10, 0)], '04': [(S, 2, 0), (S, 19, 0), (S, 10, 0)], '05': [(S, 2, 0), (S, 15, 0), (S, 10, 0)],
       '06': [(S, 2, 0), (S, 20, 0), (S, 10, 0)], '07': [(S, 2, 0), (S, 21, 0), (S, 10, 0)], '08': [(S, 2, 0), (S, 22, 0), (S, 10, 0)], '09': [(S, 2, 0), (S, 16, 0), (S, 10, 0)], '10': [('nap', 12, 0), ('nap', 1, 0), ('nap', 13, 0)], '11': [('nap', 12, 0), ('nap', 1, 0), ('nap', 16, 0)],
       '12': [('stretch', 2, 0), ('stretch', 7, 0), ('stretch', 10, 0)], '13': [('stretch', 2, 0), ('stretch', 7, 0), ('stretch', 8, 0)], '14': [('stretch', 2, 0), ('stretch', 7, 0), ('stretch', 12, 0)], '15': [('stretch', 2, 0), ('stretch', 7, 0), ('stretch', 14, 0)], '16': [('change', 2, 0), ('change', 16, 0), ('change', 10, 0)],
       '26': [(S, 2, 0), (S, 5, 0), (S, 9, 0), (S, 10, 0)]}


@cache
def sheet(name): return np.asarray(Image.open(Path(R['root']) / R['sheets'][name]['file']).convert('RGBA'))


def frame(parts):
    """What Nocturne shows, from its own sheets."""
    o = np.zeros((200, 200, 4), np.uint8)
    for name, part, down in parts:
        s = R['sheets'][name]; h = s['high']; p = sheet(name)[part * h:(part + 1) * h]; x, y = s['at']; y += down; p = p[:200 - y]
        m = p[..., 3] > 127; o[y:y + len(p), x:x + p.shape[1]][m] = p[m]
    return o


def on(a): return a[..., 3] > 0
def rgb(a): return a[..., :3].astype(int)
def far(a, b): return np.abs(rgb(a) - rgb(b)).max(2)
def moved(a, j, i):
    o = np.zeros_like(a); h, w = a.shape[:2]; o[max(0, j):h + min(0, j), max(0, i):w + min(0, i)] = a[max(0, -j):h + min(0, -j), max(0, -i):w + min(0, -i)]; return o


def hers(a):
    """Skin, and hair or tail. Not the black of her clothes."""
    c = rgb(a); r, g, b = c[..., 0], c[..., 1], c[..., 2]; return on(a) & (((r > 110) & (r > g + 25) & (r > b + 20)) | ((r > 45) & (r > g + 14) & (b > g - 8)))


@cache
def cached(pose, raw):
    a = np.frombuffer(raw, np.uint8).reshape(200, 200, 4); full = frame(APP[pose])
    # Where most dots fit: the lying poses sit somewhere else in Nocturne.
    def fits(j, i): q = moved(full, j, i); return int(((far(q, a) < 40) & on(q) & on(a)).sum())
    j, i = max((fits(j, i), -abs(j) - abs(i), j, i) for j in range(-6, 7) for i in range(-6, 7))[2:]; app = moved(full, j, i)
    c = np.dstack([rgb(a), np.ones(a.shape[:2])]).astype(float); both = on(a) & on(app) & hers(a) & hers(app); m = both & (far(a, app) < 40)
    # Twice: the second time only with dots that turned out to be the same.
    for _ in range(2):
        fit = np.linalg.lstsq(c[m], rgb(app)[m].astype(float), rcond=None)[0]; new = np.clip(c @ fit, 0, 255).round().astype(int); m = both & (np.abs(new - rgb(app)).max(2) < 14)
    o = a.copy(); mine = hers(a); o[mine, :3] = new[mine]
    exact = on(a) & on(app) & ((np.abs(new - rgb(app)).max(2) < 16) | ((far(a, app) < 16) & ~mine)); o[exact] = app[exact]; o.setflags(write=False); return o, exact, app


def even(pose, a):
    """A pose from `body`, in Nocturne's colors."""
    return cached(pose, a.tobytes())[0]


def evened(pose, a, B):
    """A finished picture made from those poses: each dot that came from one gets what Nocturne has there. New clothes stay as they are. B is the pose's `Body`."""
    o = a.copy(); left = on(a); hand = np.zeros((200, 200), bool)
    for h in B.hands: hand[tuple(np.array(h).T)] = True
    hand[1:-1, 1:-1] |= np.lib.stride_tricks.sliding_window_view(hand, (3, 3)).any((2, 3))
    for n, s in enumerate((B.bare, B.usual)):
        # Her outlines come along from the barefoot one. The other only gives her skin and hair, since the rest of it is boots and socks.
        m = left & on(s) & (a == s).all(2) & (hers(s) | (n == 0)); new, _, app = cached(pose, s.tobytes()); o[m] = new[m]; left &= ~m
        # Its hands were drawn a little differently, so those are Nocturne's own. Stockings are darker than any dot of a hand.
        if n and pose not in ('10', '11'): h = m & hand & (rgb(s)[..., 0] > 90) & on(app) & hers(app) & (rgb(app)[..., 0] > 90); o[h] = app[h]
    return o
