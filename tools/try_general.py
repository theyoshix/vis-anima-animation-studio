"""Tries general.py on frames that are known: dresses them in a color, saves them as a model would (larger, as a JPG, a little off in color), and counts dots that come back wrong.

    python -B try_general.py <folder with finished frames> [colors, such as red brown]"""
import io, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image
import general as g

COLORS = {'red': (176, 36, 46), 'brown': (120, 72, 48), 'white': (236, 234, 240), 'black': (34, 32, 42), 'blue': (52, 92, 190), 'pink': (238, 140, 170), 'green': (52, 120, 70), 'tan': (221, 150, 110)}


def one(x):
    f, c = x; base = g.load(f); n = len(base); ys, xs = np.nonzero(g.on(base)); rng = np.random.default_rng(1); yy = np.mgrid[:n, :n][0]
    # A shirt: everything in the middle of the character, with the shading that's there.
    top, high = ys.min(), np.ptp(ys); m = g.on(base) & (yy > top + high * .45) & (yy < top + high * .8); inner = m & ~g.beside(~g.on(base)); want = base.copy(); light = g.rgb(base).max(2)
    shade = np.where(light > 150, 1, np.where(light > 70, .85, .7)); want[inner, :3] = np.clip(np.array(COLORS[c]) * shade[inner][:, None], 0, 255)
    p = np.zeros((n, n, 3), np.uint8); p[:] = (0, 255, 0); p[g.on(want)] = want[g.on(want)][:, :3]; im = np.asarray(Image.fromarray(p).resize((1024, 1024), 0)).astype(float)
    im = np.clip(im * np.array([.98, 1, 1.02]) + np.array([3, -2, 2]) + rng.normal(0, 3, im.shape), 0, 255).astype(np.uint8); b = io.BytesIO(); Image.fromarray(im).save(b, 'JPEG', quality=92); b.seek(0)
    a, _ = g.read(Image.open(b).convert('RGBA'), n); _, _, j, i = g.lined_up(a, base); z, own = g.spliced(g.fitted(g.shifted(a, j, i), base), base)
    kept = g.on(base) & ~m; lost = int((z != base).any(2)[kept].sum()); shape = int((g.on(z) != g.on(want)).sum()); changed = inner & (np.abs(g.rgb(base) - g.rgb(want)).max(2) > 60); bare = int((z == base).all(2)[changed].sum())
    return f.stem, c, lost, int(kept.sum()), shape, bare, int(changed.sum()), (j, i)


if __name__ == '__main__':
    fs = sorted(Path(sys.argv[1]).glob('*.png')); cs = sys.argv[2:] or list(COLORS)
    with ProcessPoolExecutor(8) as t: r = list(t.map(one, [(f, c) for f in fs for c in cs]))
    bad = [x for x in r if x[2] > x[3] * .01 or x[4] > 12 or x[5] > x[6] * .01 or x[7] != (0, 0)]
    for x in bad: print('{:22} {:6} {} of {} of the character lost, {} dots of outline, {} of {} dots of cloth missing, moved {}'.format(*x))
    print(f'{len(r) - len(bad)} of {len(r)} are fine. At most {max(x[2] for x in r)} dots lost, {max(x[4] for x in r)} of outline, {max(x[5] for x in r)} of cloth')
