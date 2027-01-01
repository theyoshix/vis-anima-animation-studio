"""Turns paintings of any character into dots, at any number of dots. The studio starts this by itself.

    python -B general.py poses <character's folder> <list.json> <to> <dots>    clothes on frames that exist. The list has {"name", "picture", "from"} for each
    python -B general.py frames <character's folder> <list.json> <to> <dots>   new poses made from a frame
    python -B general.py own <character's folder> <list.json> <to> <dots>      the character's own frames. Finished ones come in dot for dot

Small Lunaris isn't finished here: she has scripts of her own in characters/Lunaris/tools, and nothing here is shared with them.
The idea is the same, but nothing here knows anybody's colors, hands or hair:
  1. The middle of each dot is read, and the flat color around the character goes, whichever color that is
  2. The picture is lined up with the frame it was made from, and its colors are fitted to that
  3. Whatever is the same as in the frame is the frame's, dot for dot. Everything else is as painted
  4. What was painted gets the same few colors in every picture of the outfit
  5. Every step is saved at full size too
A character can have a `script.py` in its folder, with `after(new, painted, frame, name)`. It gets the finished dots and returns them, for what only that character needs."""
import importlib.util, json, os, shutil, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image

PINK, FULL = (255, 60, 190, 255), 4096
STEPS = ['1 As painted', '2 Enlarged', '3 Spliced', '4 Cut out', '5 Dots']


def on(a): return a[..., 3] > 0
def rgb(a): return a[..., :3].astype(int)
def far(a, b): return np.where(on(a) & on(b), np.abs(rgb(a) - rgb(b)).max(2), 999)


def box(m, r=1):
    """How many of the dots around each one, itself included, are in `m`."""
    p = np.pad(m.astype(int), r); return np.lib.stride_tricks.sliding_window_view(p, (2 * r + 1, 2 * r + 1)).sum((2, 3))


def beside(m): p = np.pad(m, 1); return p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]


def pieces(m):
    left = m.copy(); out = []; H, W = m.shape
    for y, x in zip(*np.nonzero(m)):
        if not left[y, x]: continue
        left[y, x] = False; l = [(y, x)]
        for j, i in l:
            for v in range(max(0, j - 1), min(H, j + 2)):
                for u in range(max(0, i - 1), min(W, i + 2)):
                    if left[v, u]: left[v, u] = False; l.append((v, u))
        out.append(tuple(np.array(l).T))
    return out


def load(f): return np.array(Image.open(f).convert('RGBA'))


def finished(f, n):
    """A finished frame: as many pixels as it has dots, and each is there or isn't."""
    a = load(f)
    if a.shape[:2] != (n, n): raise SystemExit(f'{Path(f).name} isn’t a finished frame of {n} by {n}')
    return a


def backdrop(q):
    """The flat color around the character, from the edge of the picture. None if it's see-through."""
    e = np.concatenate([q[0], q[-1], q[:, 0], q[:, -1]])
    if (e[:, 3] < 128).mean() > .5: return None
    c = np.median(e[:, :3], 0)
    if (np.abs(e[:, :3] - c).max(1) < 40).mean() < .6: raise SystemExit('The background isn’t one flat color, and it isn’t see-through either')
    return c


def read(pic, n):
    """The middle of every dot. Returns the dots, and the color that was behind them."""
    q = np.asarray(pic).astype(np.int16); w = q.shape[0]; k = w / n
    if q.shape[0] != q.shape[1]: raise SystemExit(f'The picture is {q.shape[1]} by {q.shape[0]}, but it has to be square')
    if w < n: raise SystemExit(f'The picture is smaller than {n} dots')
    back = backdrop(q)
    # The same few places in each dot, away from its edges, where it runs into the next one.
    at = np.clip(np.floor((np.arange(n)[:, None] + np.array([.36, .5, .64])) * k).astype(int), 0, w - 1)
    a = np.median(np.stack([q[np.ix_(at[:, j], at[:, i])] for j in range(3) for i in range(3)]), 0)
    there = a[..., 3] > 127 if back is None else (a[..., 3] > 127) & (np.abs(a[..., :3] - back).max(2) > 70)
    if back is not None and np.ptp(back) > 90:
        # The same color, only darker or lighter, such as a shadow on it. Not if it's a whole area: then it's cloth.
        b = back - back.mean(); c = a[..., :3] - a[..., :3].mean(2, keepdims=True); like = (c @ b) / (np.linalg.norm(c, axis=2) * np.linalg.norm(b) + 1e-6)
        mixed = there & (like > .97) & (np.linalg.norm(c, axis=2) > 55) & beside(~there); there &= ~(mixed & (box(there & (like > .97)) < 6))
        # What's left of it in the outline.
        if np.argmax(back) == 1:
            most = np.maximum(a[..., 0], a[..., 2]); rim = there & beside(~there) & (a[..., 1] > most + 4) & (box(there & (a[..., 1] > most + 4) & ~beside(~there), 2) < 3); a[rim, 1] = most[rim]
    o = np.zeros((n, n, 4), np.uint8); o[there] = np.dstack([a[..., :3].round(), np.full((n, n), 255)]).astype(np.uint8)[there]
    if not there.any(): raise SystemExit('There’s nothing in the picture')
    return o, back


def shifted(a, j, i):
    o = np.zeros_like(a); h, w = a.shape[:2]; o[max(0, j):h + min(0, j), max(0, i):w + min(0, i)] = a[max(0, -j):h + min(0, -j), max(0, -i):w + min(0, -i)]; return o


def lined_up(a, base):
    fits = lambda j, i: int((far(shifted(a, j, i), base) < 40).sum())
    return max((fits(j, i), -abs(j) - abs(i), j, i) for j in range(-5, 6) for i in range(-5, 6))


def fitted(a, base):
    """In the colors of the frame, if that brings what's the same closer."""
    both = on(a) & on(base); m = both & (far(a, base) < 40)
    if m.sum() < 300: return a
    full = np.dstack([rgb(a), np.ones(a.shape[:2])]).astype(float); o = a
    for _ in range(2):
        f = np.linalg.lstsq(full[m], rgb(base)[m].astype(float), rcond=None)[0]; q = a.copy(); q[on(a), :3] = np.clip(full @ f, 0, 255).round()[on(a)]
        if np.abs(rgb(q) - rgb(base)).max(2)[m].mean() >= np.abs(rgb(o) - rgb(base)).max(2)[m].mean(): break
        o = q; m = both & (far(q, base) < 24)
        if m.sum() < 300: break
    return o


def spliced(a, base):
    """The picture with everything that's still the same from the frame, and which dots those are."""
    d = far(a, base); most = np.maximum(rgb(a).max(2), rgb(base).max(2)); sure = d < 12 + .1 * most
    # A dot that's a bit off is the same if most of what's around it is. That's the outline and the shading, which a painting never gets quite right.
    same = sure & (box(sure) >= 4); there = np.maximum(box(on(a) | on(base)), 1)
    for _ in range(3): same |= (d < 45) & (box(same) >= .5 * there)
    o = a.copy(); o[same] = base[same]
    # Nor is a single dot of outline more or less a change.
    odd = (on(a) != on(base)) & (box(same) >= .5 * there) & (box(on(a) != on(base)) < 3); o[odd] = base[odd]
    return o, same | (odd & on(base))


def few(c, n=48):
    """The colors of what was painted. Something small in a color of its own gets its own too."""
    w = int(np.ceil(np.sqrt(len(c)))); im = np.resize(c.astype(np.uint8), (w, w, 3)); P = np.array(Image.fromarray(im).quantize(n, Image.Quantize.MEDIANCUT, kmeans=3, dither=Image.Dither.NONE).getpalette()[:n * 3]).reshape(-1, 3)
    for _ in range(16):
        d = np.sqrt(((c[:, None] - P) ** 2).sum(2)).min(1); m = d > 16
        if m.sum() < 6: break
        s = c[m]; q = s[np.argmax([(np.abs(s - v).max(1) < 14).sum() for v in s[:400]])]; P = np.vstack([P, s[np.abs(s - q).max(1) < 14].mean(0).round().astype(int)])
    return P


# ---- Full size

def edges(n): return np.array([round(v * FULL / n) for v in range(n + 1)])


def enlarged(pic, back, move, n):
    b = tuple(int(v) for v in ((0, 255, 0) if back is None else back)); g = Image.new('RGBA', pic.size, (*b, 255)); g.alpha_composite(pic)
    a = np.asarray(g.convert('RGB').resize((FULL, FULL), Image.NEAREST)); j, i = (round(v * FULL / n) for v in move)
    if not (j or i): return a
    o = np.empty_like(a); o[:] = b; o[max(0, j):FULL + min(0, j), max(0, i):FULL + min(0, i)] = a[max(0, -j):FULL + min(0, -j), max(0, -i):FULL + min(0, -i)]; return o


def whole(folder, name, pic, back, move, painted, new, own):
    """Every step at 4096. What's the character's own is the frame's at the exact edges of the dots, and the rest is the painting itself."""
    n = len(new); at = edges(n); dot = np.repeat(np.arange(n), np.diff(at)); large = lambda a: a[dot][:, dot]; px = np.arange(FULL)
    big = enlarged(pic, back, move, n); there = on(new); keep = there & ~own & (far(painted, new) <= 40)
    # The edge of a dot holds some of what was next to it. Where that isn't there anymore, it gets the dot's own color.
    rim = max(1, round(FULL / n / 4)); first, last = px - at[dot] < rim, at[dot + 1] - px <= rim; other = np.pad(~keep, 1, constant_values=True); edge = np.zeros((FULL, FULL), bool)
    for j, y in ((-1, first), (0, None), (1, last)):
        for i, x in ((-1, first), (0, None), (1, last)):
            if not (i or j): continue
            m = large(other[1 + j:n + 1 + j, 1 + i:n + 1 + i])
            if y is not None: m &= y[:, None]
            if x is not None: m &= x[None]
            edge |= m
    flat = np.where(keep[..., None], painted[..., :3], new[..., :3]).astype(np.uint8); flat[~there] = (0, 255, 0); out = large(flat); m = large(keep) & ~edge; out[m] = big[m]
    cut = np.dstack([out, large(new[..., 3])]); cut[cut[..., 3] == 0] = 0
    for s, im in zip(STEPS, (pic, Image.fromarray(big), Image.fromarray(out), Image.fromarray(cut), Image.fromarray(new))): save(folder / s / f'{name}.png', im, 4)
    return {'spliced': f'{folder.name}/{STEPS[2]}/{name}.png', 'cut': f'{folder.name}/{STEPS[3]}/{name}.png'}


def save(f, a, level=6): f.parent.mkdir(parents=True, exist_ok=True); (a if isinstance(a, Image.Image) else Image.fromarray(a)).save(f, compress_level=level)


# ---- All of it

def script(folder):
    f = Path(folder) / 'script.py'
    if not f.exists(): return None
    s = importlib.util.spec_from_file_location('character_script', f); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return getattr(m, 'after', None)


def start(i, n, kind):
    """One picture, read and spliced. What's wrong with it is said, and doesn't stop the others."""
    p = {'name': i['name'], 'dots': 0, 'broke': [], 'notes': [], 'only': True}
    try:
        base = finished(i['from'], n) if i.get('from') else None; pic = Image.open(i['picture']).convert('RGBA'); whole_ = False; move = (0, 0)
        if pic.size == (n, n) and set(np.unique(np.asarray(pic)[..., 3])) == {0, 255}: a, back, whole_ = np.array(pic), None, True; a[a[..., 3] == 0] = 0
        else:
            a, back = read(pic, n)
            # Our own pictures from ComfyUI have an edge of 12 pixels, with 200 dots of 5 in between.
            if n == 200 and pic.size == (1024, 1024) and base is not None:
                q = pic.crop((12, 12, 1012, 1012)); b2, k2 = read(q, n)
                if lined_up(b2, base)[0] > lined_up(a, base)[0]: a, back, pic = b2, k2, q; p['notes'].append('The edge was trimmed')
        painted = a
        if base is not None:
            _, _, j, x = lined_up(a, base)
            if j or x: a = shifted(a, j, x); move = (j, x); p['notes'].append(f"Moved to line up with the frame: {abs(j)} {'down' if j > 0 else 'up'}, {abs(x)} {'right' if x > 0 else 'left'}")
            painted = a; a = a if whole_ else fitted(a, base); z, own = spliced(a, base); part = own.sum() / max(1, on(base).sum())
            p['notes'].append(f'{round(part * 100)}% of the frame is as it was, dot for dot')
            if part < (.1 if kind == 'poses' else .05): p['broke'].append('Hardly anything is the same as in the frame it was made from. Is it the right one?')
        else: z, own = a.copy(), np.zeros((n, n), bool); p['notes'].append('Finished already, so it stays dot for dot' if whole_ else 'No frame was chosen, so everything is as painted')
        if whole_ and base is None: own = on(z)
        return p, dict(pic=pic, back=back, move=move, base=base, painted=painted, z=z, own=own, ready=whole_)
    except (SystemExit, Exception) as e: p['broke'].append(str(e) or type(e).__name__); return p, None


def run(kind, folder, items, part, n):
    after = script(folder)
    with ThreadPoolExecutor(4) as t: all_ = list(t.map(lambda i: start(i, n, kind), items))
    done = [(p, s) for p, s in all_ if s]; new = [(s, on(s['z']) & ~s['own']) for _, s in done if not s['ready']]; c = [rgb(s['z'])[m] for s, m in new if m.any()]
    if c and sum(map(len, c)) > 100:
        P = few(np.concatenate(c), 48 if kind == 'poses' else 96)
        for s, m in new:
            if m.any(): s['z'][m, :3] = P[np.argmin(((rgb(s['z'])[m][:, None] - P) ** 2).sum(2), 1)]
    def end(x):
        p, s = x; z, base, name = s['z'], s['base'], p['name']
        try:
            if not s['ready']:
                for q in pieces(on(z)):
                    if len(q[0]) < 12 and not (base is not None and on(base)[q].any()): z[q] = 0
            if after:
                z = np.asarray(after(z.copy(), s['painted'].copy(), None if base is None else base.copy(), name))
                if z.shape != (n, n, 4) or z.dtype != np.uint8: raise SystemExit('script.py has to return the same kind of picture that it gets')
                p['notes'].append('Went through script.py')
            own = s['own'] & on(z) & ((z == base).all(2) if base is not None else True); f = f'{name}.png'; save(part / 'New way' / f, z); p['new'] = f'New way/{f}'
            g = np.empty((n, n, 3), np.uint8); g[:] = (0, 255, 0); g[on(s['painted'])] = s['painted'][on(s['painted'])][:, :3]; save(part / 'Paintings' / f, Image.fromarray(g).resize((n * 5, n * 5), 0)); p['painting'] = f'Paintings/{f}'
            if base is not None: d = (z != base).any(2); q = z.copy(); q[d] = PINK; save(part / 'Made from' / f, base); save(part / 'Difference' / f, q); p |= {'old': f'Made from/{f}', 'difference': f'Difference/{f}', 'dots': int(d.sum())}
            # The test only looks at the dots.
            if not os.environ.get('STUDIO_DOTS_ONLY'): p |= whole(part / 'Full size', name, s['pic'], s['back'], s['move'], s['painted'], z, own)
        except (SystemExit, Exception) as e: p['broke'].append(str(e) or type(e).__name__)
    with ThreadPoolExecutor(4) as t: list(t.map(end, done))
    return {'kind': 'outfit', 'of': '', 'missing': [], 'poses': sorted((p for p, _ in all_), key=lambda p: p['name'])}


if __name__ == '__main__':
    if len(sys.argv) != 6 or sys.argv[1] not in ('poses', 'frames', 'own'): raise SystemExit(__doc__)
    kind, folder, what, to, n = sys.argv[1:]; to = Path(to); part = to.with_name(f'~{to.name}')
    if to.exists(): raise SystemExit(f'{to.name} is there already')
    part.mkdir(parents=True)
    try:
        r = run(kind, folder, json.loads(Path(what).read_text('utf-8')), part, int(n)); r['of'] = to.name.rsplit(' ', 1)[0]
        (part / 'result.json').write_text(json.dumps(r, indent=1, ensure_ascii=False), 'utf-8')
        # A virus scanner, or anything that watches the folder, can hold on to it for a moment.
        for k in range(40):
            try: os.rename(part, to); break
            except PermissionError:
                if k == 39: raise
                time.sleep(.5)
    except BaseException: shutil.rmtree(part, ignore_errors=True); raise
