"""The splice at full size, the way small Lunaris was first made, with every step kept as a picture of its own:

    1 As painted     the picture as it came, usually 1K
    2 Enlarged       4096 by 4096, nearest neighbor. Never anything smooth
    3 Spliced        her own face, hair, skin, hands, feet and tail over it, at the exact edges of the dots
    4 Cut out        the green is gone, and a dot is there or it isn't
    5 Dots           200 by 200, finished

What's hers is a dot of the finished picture that is the same as in the frame it was made from. Where the finishing repaired something, step 3 has the repaired dot.
Everything else in steps 3 and 4 is what was painted. Step 5 also has the clothes' colors evened out."""
import numpy as np
from PIL import Image
from colors import hers as skin

N, P, RIM = 200, 4096 / 200, 5
AT = np.array([round(v * P) for v in range(N + 1)])
DOT = np.repeat(np.arange(N), np.diff(AT))                      # which dot each of the 4096 pixels is in
FIRST = np.arange(4096) - AT[DOT] < RIM; LAST = AT[DOT + 1] - np.arange(4096) <= RIM
NAMES = ['1 As painted', '2 Enlarged', '3 Spliced', '4 Cut out', '5 Dots']
GREEN = (0, 255, 0)


def large(a): return a[DOT][:, DOT]


def enlarged(pic, trimmed, move):
    """On green, 4096 wide, and moved by as many dots as the reading was."""
    p = pic.convert('RGBA'); p = p.crop((12, 12, 1012, 1012)) if trimmed else p; g = Image.new('RGBA', p.size, (*GREEN, 255)); g.alpha_composite(p)
    a = np.asarray(g.convert('RGB').resize((4096, 4096), Image.NEAREST)); j, i = (round(v * P) for v in move)
    if not (i or j): return a
    o = np.empty_like(a); o[:] = GREEN; h = w = 4096
    o[max(0, j):h + min(0, j), max(0, i):w + min(0, i)] = a[max(0, -j):h + min(0, -j), max(0, -i):w + min(0, -i)]; return o


def spliced(big, read, new, base, same=False):
    """`big` is step 2, `read` its dots, `new` the finished ones, `base` the frame it was made from. With `same`, her usual clothes stay as they were painted."""
    on = new[..., 3] > 0; far = np.abs(read[..., :3].astype(int) - new[..., :3]).max(2)
    hers = np.zeros((N, N), bool)
    # A few dots of her hands get Nocturne's own color afterwards, so those aren't quite the frame's.
    if base is not None: hers = on & ((new == base).all(2) | (skin(new) & skin(base) & (np.abs(new[..., :3].astype(int) - base[..., :3]).max(2) < 60)))
    if same: hers &= ~cloth(base)
    kept = on & ~hers & (read[..., 3] > 0) & (far <= 40)
    # The first few pixels of a dot still hold some of what was next to it. If that isn't there anymore, they get the dot's own color.
    other = np.pad(~kept, 1, constant_values=True); rim = np.zeros((4096, 4096), bool)
    for j, y in ((-1, FIRST), (0, None), (1, LAST)):
        for i, x in ((-1, FIRST), (0, None), (1, LAST)):
            if not (i or j): continue
            m = large(other[1 + j:N + 1 + j, 1 + i:N + 1 + i])
            if y is not None: m &= y[:, None]
            if x is not None: m &= x[None]
            rim |= m
    flat = np.where(kept[..., None], read[..., :3], new[..., :3]); flat[~on] = GREEN
    out = large(flat.astype(np.uint8)); m = large(kept) & ~rim; out[m] = big[m]
    return out, hers, kept


def cut(full, new):
    a = large(new[..., 3]); o = np.dstack([full, a]); o[a == 0] = 0; return o


def cloth(base):
    """Her usual clothes in a frame: what's nearly black, not her skin, hair or tail."""
    c = base[..., :3].astype(int); return (base[..., 3] > 0) & (c.max(2) - c.min(2) < 16) & (c.max(2) < 110)


def again(read, base):
    """Whether it's the same frame painted again, with nothing changed: her usual clothes are still there, and nothing covers her."""
    d = np.abs(read[..., :3].astype(int) - base[..., :3]).max(2); on = read[..., 3] > 0; m = cloth(base); there = m & on; own = skin(base) & on
    # Boots that stand next to her may be missing: Google's first pictures of taking them off didn't have those.
    if there.sum() < 300 or there.sum() < m.sum() * .75 or (d < 40)[there].mean() < .9 or (d < 45)[own].mean() < .93: return False
    # Other clothes can be nearly as dark. Then they're off by about the same everywhere.
    off = np.median(read[there][:, :3].astype(int) - base[there][:, :3], 0); return bool(np.abs(off - off.mean()).max() < 5 and abs(off.mean()) < 12)


def same_frame(b, read, base):
    """That frame, finished: her outline and everything that's hers are the frame's. Clothes are only taken from the painting where they're really different."""
    s = b.settled(read, base); d = (s != base).any(2); m = d & cloth(base) & (s[..., 3] > 0); o = base.copy(); o[m] = s[m]; return o, int(d.sum()), int(m.sum())


def save(folder, name, pic, trimmed, move, read, new, base, same=False, tone=False):
    """All five. Returns where the large ones are, and anything that isn't right. With `tone`, what was painted gets the colors of the finished dots in step 3."""
    big = enlarged(pic, trimmed, move); like = big
    if tone:
        both = (read[..., 3] > 0) & (new[..., 3] > 0); d = np.where(both[..., None], new[..., :3].astype(np.int16) - read[..., :3], 0).astype(np.int16)
        like = np.clip(big + large(d), 0, 255).astype(np.uint8); read = np.where(both[..., None], new, read)
    full, hers, kept = spliced(like, read, new, base, same); out = cut(full, new)
    # Read back the way every picture is, it has to have the same dots, and hers exactly.
    c = np.array([round((v + .5) * P) for v in range(N)]); back = out[np.ix_(c, c)]
    wrong = [] if ((back[..., 3] > 0) == (new[..., 3] > 0)).all() and (back[hers] == new[hers]).all() else ['The full size picture doesn’t have the same dots']
    p = pic if pic.mode in ('RGB', 'RGBA') else pic.convert('RGBA')
    for n, im in zip(NAMES, (p, Image.fromarray(big), Image.fromarray(full), Image.fromarray(out), Image.fromarray(new))):
        (folder / n).mkdir(parents=True, exist_ok=True); im.save(folder / n / f'{name}.png', compress_level=4)
    return {'spliced': f'{folder.name}/{NAMES[2]}/{name}.png', 'cut': f'{folder.name}/{NAMES[3]}/{name}.png'}, wrong, int(hers.sum()), int(kept.sum())
