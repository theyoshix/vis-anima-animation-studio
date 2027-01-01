"""Finishes a picture that shows her in a pose of its own, such as the next frame of an animation.

place.py knows where her hands and feet are, and puts them back there. In a new pose that would give her the old ones as well, so nothing is assumed here:
  1. The painting's colors are fitted to those of the finished frame it was made from, over the dots that are the same in both
  2. What's the same as in that frame is the frame's, dot for dot. Her head may have moved a little: then it's the frame's head, in its new place
  3. Everything else is as painted, in the exact colors that her skin, hair and clothes have in the frame
Without a frame there's nothing to compare it with, so it stays as painted."""
import numpy as np
from colors import hers, moved



def on(a): return a[..., 3] > 0
def rgb(a): return a[..., :3].astype(int)
def far(a, base): return np.where(on(a) & on(base), np.abs(rgb(a) - rgb(base)).max(2), 999)


def fit(c, to):
    """Colors to colors, with one shift and one mix for all of them."""
    f = np.dstack([c[None], np.ones((1, len(c), 1))])[0].astype(float); return np.linalg.lstsq(f, to.astype(float), rcond=None)[0]


def through(c, m): return np.clip(np.concatenate([c, np.ones((len(c), 1))], 1) @ m, 0, 255).round().astype(int)
def nearest(c, P, hue=0): d = ((c[:, None].astype(int) - P[None]) ** 2).sum(2) + hue * (red(c.astype(int))[:, None] - red(P)[None]) ** 2; return np.argmin(d, 1), np.sqrt(d.min(1))


def red(c): return c[..., 0] - c[..., 1]


def close(a, base):
    """The same color, as well as a painting can tell. Dark ones have to be closer, and as red: black boots and brown stockings are only 25 apart."""
    most = np.maximum(rgb(a).max(2), rgb(base).max(2)); return (far(a, base) < 11 + .11 * most) & ((most >= 112) | (np.abs(red(rgb(a)) - red(rgb(base))) < 9))


def bright(a): return rgb(a).max(2) >= 112


def common(c, least=3):
    q, n = np.unique(c // 6, axis=0, return_counts=True); return q[n >= least] * 6 + 3


def tones(b, a, base):
    """The painting in the colors of the frame. Skin is fitted apart from everything dark, since a model changes those in different ways.
    Also says which bright dots are skin: only colors that her skin has in this painting, because red and pink cloth is a lot like it."""
    o = a.copy(); same = far(a, base) < 45; own = hers(base) & bright(base); skin = np.zeros((200, 200), bool); m = same & own & bright(a); P = common(rgb(a)[m]) if m.sum() >= 200 else []
    if len(P):
        at = on(a) & bright(a) & hers(a); i, d = nearest(rgb(a)[at], P); skin[at] = d < 16
        # A shade as red as a blush only counts among real skin. Otherwise it's red cloth.
        warm = skin & (rgb(a)[..., 1] > rgb(a)[..., 0] * .42); skin &= warm | (b.box(warm, 2) >= 12)
        o[skin, :3] = through(rgb(a)[skin], fit(rgb(a)[m], rgb(base)[m]))
    dark = on(a) & ~bright(a); m = same & dark & ~bright(base)
    # Not where black cloth is now what was brown, or the other way around.
    m &= np.abs(red(rgb(a)) - red(rgb(base))) < 14
    if m.sum() >= 300: o[dark, :3] = through(rgb(a)[dark], fit(rgb(a)[m], rgb(base)[m]))
    return o, skin


def place_of(a, base, zone, reach):
    """How far a part of the frame has moved, and how much of it is there."""
    best = (0, 0, 0, 0)
    for j in range(-reach, reach + 1):
        for i in range(-reach, reach + 1):
            z = moved(zone[..., None].astype(np.uint8), j, i)[..., 0] > 0; best = max(best, (int(close(a, moved(base, j, i))[z].sum()), -abs(j) - abs(i), j, i))
    return best[2], best[3], best[0] / max(1, int(zone.sum()))


def head_of(b, base):
    """Roughly her head: hair, ears and face at the top of her, wherever that is. Lying down there's no telling, so then it's nothing."""
    ys, _ = np.nonzero(on(base)); top, high = ys.min(), np.ptp(ys)
    if high < 100: return np.zeros((200, 200), bool)
    # With the outlines, the whites of her eyes and the shine in her hair. Those have none of her own colors.
    m = hers(base) & (b.yy < top + 50); return on(base) & (b.yy < top + 50) & (b.box(m, 2) >= 5)


def finish(b, a, base):
    """`a` has been lined up with `base`. Returns the finished dots, which of them are the frame's, what to say, and what's wrong."""
    if base is None: return a, np.zeros((200, 200), bool), ['No frame was chosen, so nothing was spliced and the colors are as painted'], []
    says, wrong = [], []; o, skin = tones(b, a, base); own = np.zeros((200, 200), bool)
    head = head_of(b, base); parts = [(base, np.ones((200, 200), bool))]; still = 0
    if head.sum() > 300:
        still = close(o, base)[head].mean(); j, i, there = place_of(o, base, head, 6); f, zone = base, head
        if (j or i) and there > max(.75, still + .08):
            f, zone = moved(base, j, i), moved(head[..., None].astype(np.uint8), j, i)[..., 0] > 0; parts.insert(0, (f, zone)); says.append(f"Her head moved {abs(j)} {'down' if j > 0 else 'up'} and {abs(i)} {'right' if i > 0 else 'left'}, and is the frame's")
        still = (far(o, f) < 45)[zone].mean()
        if still < .93: says.append(f'Only {round(still * 100)}% of her head is as it was, so look at her face and hair')
    for f, zone in parts:
        # A head that hasn't changed is the frame's with its outlines, which a painting gets a little wrong.
        same = close(o, f); same |= (zone & on(f) if len(parts) > 1 and f is not base else head) & (far(o, f) < 45) & (still >= .85)
        m = same & zone & ~own; m &= b.box(m) >= 5; o[m] = f[m]; own |= m
    part = own.sum() / max(1, on(o).sum()); says.insert(0, f'A new frame: {int(own.sum())} dots are from the one it was made from, and {int((on(o) & ~own).sum())} are as painted, in her colors')
    if part < .3: wrong.append('Hardly anything is the same as in the frame it was made from. Is it the right one?')
    new = on(o) & ~own; c = rgb(o); most = np.maximum(c[..., 0], c[..., 2])
    # Outlines the green got into.
    rim = on(o) & b.beside(~on(o)); green = new & (c[..., 1] > most + 3) & (rim | (b.box(rim) > 0)) & (c.sum(2) < 420); o[green, 1] = (most * .9)[green]
    # Exactly her colors, wherever they're close to one. Anything else, like something new she holds, keeps its own.
    dark = ~bright(o); lit = hers(base) & bright(base)
    for m, w, reach in ((new & skin, lit, 34), (new & dark, on(base) & ~bright(base), 18), (new & ~skin & ~dark, on(base) & bright(base) & ~lit, 18)):
        if not m.any() or not w.any(): continue
        Q, n = np.unique(rgb(base)[w], axis=0, return_counts=True); Q = Q[n >= 3] if (n >= 3).any() else Q; i, d = nearest(rgb(o)[m], Q, 3 * (reach == 18)); q = o[m]; q[d < reach, :3] = Q[i[d < reach]]; o[m] = q
    for g in b.pieces(on(o)):
        q = tuple(np.array(g).T)
        if len(g) < 12 and not own[q].any(): o[q] = 0
    return o, own & on(o), says, wrong
