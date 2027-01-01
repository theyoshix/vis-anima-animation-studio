"""Brings a new picture of small Lunaris in. Every new picture goes through here, never through dots.py or anything written for the occasion.

    python bring.py picture.jpg out.png [finished.png]

`finished.png` is the 200 px picture it was made from: one from `art/Lunaris Pixel/Outfits`. Leave it out only for a pose that's really new.
If a finished one of the same pose exists already, use that instead of bringing anything in.

What it does, in order:
 1. Under 4K it becomes 4K with nearest neighbor. It is always read as 200 dots, the sleeping ones too.
 2. The middle of each dot is read, and the flat green is cut away.
 3. Outline dots that the green got into get the outline color of her skin.
 4. Her colors are matched to the finished picture.
 5. Every dot that hasn't really changed comes from the finished picture. It says so if the whole picture sits a dot or more to the side.
 6. Specks that hang together with nothing are cleared.
 7. `out 4096.png` is the large cutout: every dot 20 by 20 pixels, nothing smoothed, see-through around her, like all of hers.
It saves `out look.png` too, large, with the finished one, the new one and what changed (pink). Look at it before using anything.

Stage outfits have 256 dots, not 200, and go through app/scripts/idol.py."""
import sys
from outfit import *
from dots import settled

LINE = (83, 41, 46)


def bring(path, base=None):
    a = source(path); says = [f'{Image.open(path).width} px wide']
    c = rgb(a); rim = on(a) & beside(~on(a)); tint = rim & (c[..., 1] > c[..., 2] + 14) & (c.sum(2) < 330); a[tint, :3] = LINE
    says.append(f'{int(tint.sum())} outline dots had green in them')
    if base is not None:
        fits = lambda j, i: ((np.abs(np.roll(rgb(a), (j, i), (0, 1)) - rgb(base)).max(2) < 30) & np.roll(on(a), (j, i), (0, 1)) & on(base)).sum()
        best = max((fits(j, i), -abs(j) - abs(i), j, i) for j in range(-4, 5) for i in range(-4, 5))
        if best[2:] != (0, 0): says.append(f'NOT LINED UP: it fits better moved {best[2]} down and {best[3]} to the right')
        d = np.abs(rgb(a) - rgb(base)).max(2); same = on(a) & on(base) & (d < 40) & ~rim
        if same.sum() > 2000:
            full = np.dstack([rgb(a), np.ones(on(a).shape)]).astype(float); fit = np.linalg.lstsq(full[same], rgb(base)[same].astype(float), rcond=None)[0]
            q = a.copy(); q[on(a), :3] = np.clip(full @ fit, 0, 255).round()[on(a)]
            if np.abs(rgb(q) - rgb(base)).max(2)[same].mean() < d[same].mean(): a = q; a[tint, :3] = LINE; says.append('colors matched')
        else: says.append('WRONG FINISHED PICTURE? Hardly anything in it is the same')
        a = settled(a, base); says.append(f'{int((a != base).any(2).sum())} of {int(on(base).sum())} dots are different from the finished one')
    was = np.zeros(on(a).shape, bool) if base is None else on(base); specks = [p for p in pieces(on(a)) if len(p) < 12 and not was[tuple(np.array(p).T)].any()]
    for p in specks: a[tuple(np.array(p).T)] = 0
    if specks: says.append(f'{len(specks)} specks cleared')
    return a, says


if __name__ == '__main__':
    if len(sys.argv) not in (3, 4): raise SystemExit(__doc__)
    base = load(sys.argv[3]) if len(sys.argv) == 4 else None
    if base is not None and base.shape != (200, 200, 4): raise SystemExit('The finished picture has to be the 200 px one')
    a, says = bring(sys.argv[1], base); out = Path(sys.argv[2]); Image.fromarray(a).save(out); L4 = Image.new('RGBA', (4096, 4096)); L4.paste(Image.fromarray(a).resize((4000, 4000), 0), (48, 48)); L4.save(out.with_name(out.stem + ' 4096.png')); print('\n'.join(says))
    row = [a] if base is None else [base, a]; W = Image.new('RGB', (1000 * (len(row) + (base is not None)), 1000))
    for i, q in enumerate(row): W.paste(show(q, 5), (i * 1000, 0))
    if base is not None: q = a.copy(); q[(a != base).any(2)] = (255, 60, 190, 255); W.paste(show(q, 5), (2000, 0))
    W.save(out.with_name(out.stem + ' look.png')); print('Look at', out.with_name(out.stem + ' look.png'))
