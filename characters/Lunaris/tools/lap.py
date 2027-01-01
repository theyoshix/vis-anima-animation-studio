"""26 No umbrella: her usual way to sit once the umbrella is put away, with that hand on her lap. Everything Nocturne plays without the umbrella starts from it.

    python -B lap.py <folder>       makes its parts, for the folder `body` and `masters` next to the outfit scripts

The original is `Umbrella closed` in `art/Lunaris Pixel`. Nocturne cut its arm out of that and put it on her usual legs, so nothing is drawn here either: it's 01,
and wherever Nocturne's own frame without the umbrella is different, it's that one. The outfit scripts only know 16 poses and stay as they are: `know` tells them about
this one while they run."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

K, NAME, LIKE = '26', '26 No umbrella', '01'
SAID = 'she sits with both legs hanging down, one hand resting on her lap and the other on the ground behind her. There is no umbrella'
HANDS = [(65, 126, 78, 136), (126, 140, 140, 146)]


def know(*scripts):
    """Adds it to scripts that are already loaded. `from outfit import *` shares the same lists, so once for each of the two is enough."""
    for s in scripts:
        s.POSES[NAME] = SAID; s.NAME[K] = NAME; s.HANDS[K] = HANDS
        # locked.py has a list of its own, with the 9 of boots and socks.
        if hasattr(s, 'ALL'): s.ALL[K] = NAME



def put_away(b, k, a, base, said):
    """Takes the closed umbrella out of a picture of this pose: it often stands next to her, and the frame is without it. It's always the same one in the same place."""
    if k != K: return
    # From a pose with both arms up, where nothing is in front of it.
    s = b.load(b.BODY / 'usual' / '13 Stretch 2.png'); m = (b.xx >= 133) & (b.yy >= 121) | (b.xx >= 118) & (b.yy >= 152); c = b.rgb(s)
    m &= b.on(s) & ~((c[..., 0] > c[..., 1] + 14) & (c[..., 0] > c[..., 2])); free = m & ~b.on(base)
    if (b.on(a) & (np.abs(b.rgb(a) - c).max(2) < 45))[free].mean() < .8: return
    a[(b.box(m) > 0) & (b.box(b.on(base)) == 0)] = 0; a[free] = 0; said.append('The closed umbrella next to her was left out')


def parts(scripts):
    """Every part the scripts look for, as {where: picture}."""
    import colors as c
    at = Path(scripts); load = lambda d: np.asarray(Image.open(at / d / '01 Umbrella.png').convert('RGBA')); out = {}
    def app(s, part): return c.frame([(s, 2, 0), (s, 5, 0), (s, part, 0), (s, 10, 0)])
    def made(d, s):
        o = c.even(LIKE, load(d)).copy(); up, down = app(s, 8), app(s, 9); m = (up != down).any(2); o[m] = down[m]; return o
    out['body/barefoot'], out['body/usual'] = bare, usual = made('body/barefoot', 'sitting barefoot'), made('body/usual', 'sitting socks')
    yy, xx = np.mgrid[:200, :200]; hand = np.zeros((200, 200), bool)
    for x0, y0, x1, y1 in HANDS: hand |= (xx >= x0) & (xx <= x1) & (yy >= y0) & (yy <= y1)
    r = c.rgb(usual); skin = c.on(usual) & (r[..., 0] > r[..., 1] + 26) & hand
    def only(a, m): o = np.zeros_like(a); o[m] = a[m]; return o
    # Her legs are the ones of 01, apart from where the hand lies on them.
    was = np.asarray(Image.open(at / 'body/legs/01 Umbrella.png')); l = was.copy(); l[~c.on(bare) | skin] = 0; out['body/legs'] = l
    out['masters/hands'] = only(usual, skin)
    for n, a in (('bare', bare), ('stockings', usual)):
        m = c.on(load(f'masters/{n}')) & c.on(a) & ~skin
        # Where the other arm was, her thigh shows now, and the other way around.
        q = c.rgb(a); leg = (q[..., 0] > q[..., 1] + 20) if n == 'bare' else (q[..., 0] - q[..., 1] >= 7) & (a[..., :3].max(2) >= 44)
        cloth = (c.far(a, c.even(LIKE, load(f'body/{"barefoot" if n == "bare" else "usual"}'))) > 0) & ~leg; out[f'masters/{n}'] = only(a, m & ~cloth)
    out['masters/boots'] = load('masters/boots'); return out


if __name__ == '__main__':
    if len(sys.argv) != 2: raise SystemExit(__doc__)
    import recipe
    R = recipe.read(); to = Path(sys.argv[1])
    new = {to / d / f'{NAME}.png': a for d, a in parts(R['finish']).items()}
    if there := [f for f in new if f.exists()]: raise SystemExit(f'{there[0]} is there already')
    for f, a in new.items(): f.parent.mkdir(parents=True, exist_ok=True); Image.fromarray(a).save(f); print(f)
