"""The trial copy of outfit.py, for trying a better finish without touching the one that works. It only finishes, never paints.

    python outfit_next.py "Gold Coat"          finish it the new way, into Gold Coat/Next
    python compare.py "Gold Coat"              the old and the new next to each other, and what got better or worse

It reads the same paintings and the same outfit.json as outfit.py, and writes nothing outside of the Next folder. When it's better in every pose
of every outfit, it takes outfit.py's place."""
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'app' / 'scripts'))
from dots import dots
BODY = HERE / 'body'
MASTERS = HERE / 'masters'
OUT = (20, 16, 30)
yy, xx = np.mgrid[:200, :200]

POSES = {
    '01 Umbrella': 'she sits with both legs hanging down, holding the open umbrella in one hand and leaning on her other hand, which rests on the ground behind her',
    '02 Hug 1': 'she leans forward with both legs hanging down to the left. Both of her hands show: one arm reaches out to the left with an open hand, and the hand of her other arm, the one nearer to the viewer, rests on top of her knee, in front of her clothes',
    '03 Hug 2': 'her knees are bent and drawn up. Both of her hands show: one arm reaches out over her knees, and the other hand rests on her shin',
    '04 Hug 3': 'she sits hugging her drawn-up knees with both hands on her shins, both feet flat on the floor',
    '05 Hug 4': 'she sits hugging her drawn-up knees with her hands folded together, both feet flat on the floor',
    '06 Kneel 1': 'she sits with her knees together, both lower legs hanging down with the toes pointing down, one hand on her lap and the other on the ground behind her',
    '07 Kneel 2': 'she kneels, sitting on her folded legs, with her lower legs and feet behind her. One hand is held out to the left, and the other rests on the ground behind her',
    '08 Kneel 3': 'she kneels, sitting on her folded legs, with her lower legs and feet behind her. One hand is held out to the left, and the other is over her lap',
    '09 Kneel 4': 'she kneels, sitting on her folded legs, with one foot sticking out behind her on the right, and both hands in her lap',
    '10 Sleep': 'she lies asleep on her side with both legs stretched out to the left, her head on her arm',
    '11 Drowsy': 'she lies on her side propped up on one elbow, with both legs stretched out to the left',
    '12 Stretch 1': 'she sits with both legs hanging down and stretches both arms up, yawning, with the closed umbrella beside her',
    '13 Stretch 2': 'she sits with both legs hanging down and rubs her cheeks with both fists, with the closed umbrella beside her',
    '14 Stretch 3': 'she sits with both legs hanging down, leaning over with both arms stretched up, with the closed umbrella beside her',
    '15 Stretch 4': 'she sits with both legs hanging down and rubs one eye, with the closed umbrella beside her',
    '16 Kick': 'she leans back on her hands with one leg raised straight out to the left. The other foot rests on its heel on the floor, with the toes tipped up and pointing left. The raised leg is the one nearer to the viewer: it passes IN FRONT of the other leg in one unbroken line from her hip. The raised foot wears no shoe',
}
NAME = {k[:2]: k for k in POSES}
MOVES = {'Hug': ['01', '02', '03', '04', '05'], 'Kneel': ['01', '06', '07', '08', '09'], 'Stretch': ['13', '12', '14', '15'], 'Kick': ['01', '16'], 'Lying': ['10', '11']}
UMBRELLA = {k: (xx >= 133) & (yy >= 121) | (xx >= 118) & (yy >= 152) for k in ('12', '13', '14', '15')}
# Where nothing but her tail is.
TAIL = (xx >= 145) & (yy >= 84) & (yy < 118)
# Her bent leg in the kick: the knee that shows above the raised leg, and everything below that leg.
BENT = ((xx >= 70) & (xx < 87) & (yy >= 105) & (yy < 112)) | ((xx >= 58) & (xx < 81) & (yy >= 112) & (yy < 143))
# Her legs are at least this far down.
LEGS_FROM = {'16': 94, '10': 96, '11': 96, '03': 100, '04': 98, '05': 98}
LYING = ('10', '11')
# Her skin, light to dark, as she's drawn and as the model tends to paint it.
SKIN = [(230, 140, 85), (215, 130, 80), (225, 110, 72), (200, 112, 70), (190, 85, 62), (165, 78, 52), (140, 62, 45)]
# Where her hands are: x and y of the first and the last dot.
HANDS = {'01': [(67, 93, 77, 106), (126, 140, 140, 146)], '02': [(53, 120, 67, 130), (78, 126, 93, 137)], '03': [(49, 115, 61, 126), (73, 122, 88, 133)], '04': [(65, 115, 71, 126), (74, 117, 87, 128)],
         '05': [(71, 116, 80, 127)], '06': [(78, 131, 84, 138), (126, 140, 140, 146)], '07': [(58, 124, 69, 134), (126, 140, 140, 146)], '08': [(62, 123, 74, 132), (83, 126, 98, 135)], '09': [(75, 130, 96, 138)],
         '10': [(132, 130, 147, 141)], '11': [(132, 134, 146, 141)], '12': [(50, 42, 66, 57), (139, 46, 156, 61)], '13': [(73, 78, 84, 87), (110, 78, 122, 88)], '14': [(40, 61, 51, 72), (125, 35, 142, 52)],
         '15': [(74, 74, 84, 88), (125, 140, 140, 146)], '16': [(70, 138, 82, 142), (132, 141, 148, 148)]}


# ---- Pictures and masks

def source(path):
    """A finished drawing as dots. dots.py makes it 4K first by itself."""
    return dots(path)


def load(p): return np.asarray(Image.open(p).convert('RGBA')).copy()
def on(a): return a[..., 3] > 0
def rgb(a): return a[..., :3].astype(int)
def bright(a): return a[..., :3].max(2).astype(int)
def dark(a): return on(a) & (bright(a) < 52)
def box(m, r=1):
    """How many dots of the mask are within r of each dot."""
    p = np.pad(np.asarray(m).astype(int), r)
    return sum(np.roll(p, (i, j), (0, 1)) for i in range(-r, r + 1) for j in range(-r, r + 1))[r:-r, r:-r]
def beside(m): p = np.pad(m, 1); return p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
def pieces(m):
    """Every group of dots that touch, as lists of (y, x)."""
    left = m.copy(); found = []
    for y0, x0 in zip(*np.nonzero(m)):
        if not left[y0, x0]: continue
        left[y0, x0] = False; g = [(int(y0), int(x0))]
        for y, x in g:
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    u, w = y + i, x + j
                    if 0 <= u < 200 and 0 <= w < 200 and left[u, w]: left[u, w] = False; g.append((u, w))
        found.append(g)
    return found
def lab(c):
    c = np.asarray(c, float) / 255; c = np.where(c > .04045, ((c + .055) / 1.055) ** 2.4, c / 12.92)
    m = c @ np.array([[.4122, .2119, .0883], [.5363, .6807, .2817], [.0514, .1074, .6300]]); m = np.cbrt(m)
    return m @ np.array([[.2105, 1.9780, .0259], [.7936, -2.4286, .7828], [-.0041, .4506, -.8087]])
def apart(a, b):
    """How different two colors look. Lighter or darker counts for less than another color."""
    d = a - b; return np.sqrt((d[..., 0] * .45) ** 2 + d[..., 1] ** 2 + d[..., 2] ** 2)
def shades(px, n):
    px = px.astype(float); px = px[np.argsort(px.sum(1))][::max(1, len(px) // 9000)]; ce = px[np.linspace(0, len(px) - 1, 2 * n + 1).astype(int)[1::2]]
    for _ in range(25): d = ((px[:, None] - ce) ** 2).sum(2).argmin(1); ce = np.array([px[d == i].mean(0) if (d == i).any() else ce[i] for i in range(n)])
    return ce.round().astype(int)
def B_legs(k): return np.asarray(Image.open(BODY / 'legs' / f'{NAME[k]}.png')).astype(int) // 40 - 1
def show(a, z=3, back=(92, 104, 130, 255)): im = Image.new('RGBA', (200, 200), back); im.alpha_composite(Image.fromarray(a)); return im.convert('RGB').resize((200 * z, 200 * z), 0)


def master(name, k):
    p = MASTERS / name / f'{NAME[k]}.png'; return load(p) if p.exists() else None
def dyed(a, color, base):
    """A master in another color. Its shading and its outline stay."""
    if not color: return a
    o = a.copy(); v = rgb(a) @ np.array([.3, .59, .11]); m = on(a) & (v >= 30); f = (v[m] / base) ** .8
    o[m, :3] = np.clip(np.array(color)[None] * f[:, None], 0, 255); o[on(a) & ~m, :3] = OUT; return o


class Body:
    """What the usual art knows about a pose."""
    def __init__(s, k, raw=False):
        s.usual, s.bare = load(BODY / 'usual' / f'{NAME[k]}.png'), load(BODY / 'barefoot' / f'{NAME[k]}.png')
        s.legs = np.asarray(Image.open(BODY / 'legs' / f'{NAME[k]}.png')).astype(int) // 40 - 1
        if not raw:
            for a, n in ((s.usual, 'hands'), (s.bare, 'hands'), (s.bare, 'bare')):
                m = master(n, k)
                if m is not None: a[on(m)] = m[on(m)]
        b = s.usual; c = rgb(b); r, g, bl = c[..., 0], c[..., 1], c[..., 2]; mx = bright(b)
        # Her usual clothes: black, and the dark brown of her stockings.
        s.clothes = on(b) & ((mx < 62) | ((r - g >= 6) & (r - g < 26) & (abs(g - bl) < 14) & (mx < 92) & (box(s.legs >= 0, 3) > 0)))
        s.head = (yy < 84) if k not in LYING else (xx >= 118)
        s.skin = on(b) & (r > 150) & (g > 60) & (r > g + 40) & (r > bl + 50)
        s.hands = [list(zip(*(t.tolist() for t in np.nonzero(s.skin & (xx >= x0) & (xx <= x1) & (yy >= y0) & (yy <= y1))))) for x0, y0, x1, y1 in HANDS[k]]


class Outfit:
    def __init__(s, name):
        s.dir = HERE / name
        if not (s.dir / 'outfit.json').exists(): raise SystemExit(f'There is no {name}/outfit.json')
        s.out = s.dir / 'Next'; s.name, s.set = name, json.loads((s.dir / 'outfit.json').read_text('utf-8'))
        (s.out / 'dots').mkdir(parents=True, exist_ok=True)
        s.mats = s.set['materials']; s.names = list(s.mats); s.log = {}; s.gone = {}; s.shown = {}
        s.anchor = [(i, lab(c)) for i, n in enumerate(s.names) for c in s.mats[n]['colors']]
        # Her skin, so that a tan coat doesn't take her legs for cloth.
        s.anchor += [(-1, lab(c)) for c in SKIN]
        s.lines = [i for i, n in enumerate(s.names) if s.mats[n].get('line')]
        s.tight = s.names.index(s.set['legs']) if s.set.get('legs') in s.names else None
        # Clothes with embroidery, folds and buttons. Flat ones with glowing lines or leggings are still finished the old way.
        s.rich = s.tight is None and not s.lines

    def versions(s, k): return sorted(s.dir.glob(f'painted/{NAME[k]} *.png'), key=lambda p: p.stat().st_mtime)
    def picked(s, k):
        # A painting in Next/painted goes first, so a new one can be tried without the old version changing.
        new = s.out / 'painted' / f'{NAME[k]}.png'
        if s.out.name == 'Next' and new.exists(): return new
        v = s.versions(k); w = s.set.get('use', {}).get(k); q = [p for p in v if p.stem.split()[-1] == str(w)]
        return (q or v or [None])[-1]

    # ---- Finishing
    def sort(s, a, k=None):
        """Which material each dot is. -1: none of them, -2: outline."""
        L = lab(rgb(a)); d = np.stack([apart(L, c) for _, c in s.anchor]); i = d.argmin(0); m = np.array([n for n, _ in s.anchor])[i]
        m[d.min(0) > .075] = -1; m[dark(a)] = -2; m[~on(a)] = -3
        # Leggings are only on her legs: her dark hair is close to charcoal.
        if k and s.tight is not None: m[(m == s.tight) & ~s.zone[k]] = -1
        return m

    def read(s, k):
        # Finding the dots takes a second a picture, so it's done once for each.
        p = s.picked(k); kept = s.out / 'dots' / 'read' / p.name
        if kept.exists() and kept.stat().st_mtime > p.stat().st_mtime: return load(kept)
        im = Image.open(s.picked(k)).convert('RGB'); im.crop((12, 12, 1012, 1012)).save(s.out / 'dots' / '_.png'); a = dots(s.out / 'dots' / '_.png'); (s.out / 'dots' / '_.png').unlink(); kept.parent.mkdir(parents=True, exist_ok=True); Image.fromarray(a).save(kept); return a

    def join(s, k, a, B):
        """Her own dots, wherever the picture still shows them."""
        b, M = B.usual if s.set.get('shoes', True) else B.bare, s.sort(a, k); near = (np.abs(rgb(a) - rgb(b)).max(2) < 60) & on(a) & on(b)
        L = lab(rgb(a)); closer = apart(L, lab(rgb(b))) < np.min([apart(L, c) for _, c in s.anchor], 0) * 1.1
        hers = near & ((M < 0) | (closer & (box(M >= 0) < 6))) & (~B.clothes | B.head)
        # Dark hair and the shaded side of her tail look like a dark coat, but they're hers.
        hers |= near & ~B.clothes & (B.head | ((k not in LYING) & (xx >= 134) & (yy >= 84) & (yy < 150) & ~UMBRELLA.get(k, xx < 0)))
        if k == '16': hers &= ~((xx >= 84) & (xx < 110) & (yy >= 122))
        # Her face and neck, also when they were painted a little darker.
        cc, bb = rgb(a), rgb(b); warm = lambda c: (c[..., 0] > 120) & (c[..., 0] > c[..., 1] + 30) & (c[..., 0] > c[..., 2] + 35)
        hers |= B.head & warm(cc) & warm(bb) & on(a) & on(b) & (M < 0)
        # Whole hands, with their own outline, wherever one was painted.
        skin = on(a) & (a[..., 0] > 150) & (rgb(a)[..., 0] > rgb(a)[..., 1] + 40)
        for h in B.hands:
            m = np.zeros((200, 200), bool); m[tuple(np.array(h).T)] = True
            c = rgb(b); hers |= m | ((box(m) > 0) & on(b) & (c[..., 0] > c[..., 1] + 26) & (bright(b) < 170) & ((M != -3) | (box(m) > 1)))
        if s.tight is None and not s.set.get('covered'): hers |= near & (B.legs >= 0) & (M < 0)
        if k == '01': u = ((yy < 96) | ((xx < 84) & (yy < 118))) & ~((M >= 0) & (yy > 84)); hers |= u & on(b) & (near | (bright(b) < 90))
        # Nothing of her bare legs shows through leggings, except a hand that's in front of them.
        if s.tight is not None: hand = np.zeros((200, 200), bool); [hand.__setitem__(tuple(np.array(h).T), True) for h in B.hands]; hers &= ~((B.legs >= 0) & (box(hand) == 0) & ~B.head)
        # A dark line in the clothes is close to the outline of the leg that's under them, but it isn't that.
        if s.rich:
            near_hand = np.zeros((200, 200), bool)
            for h in B.hands: near_hand[tuple(np.array(h).T)] = True
            near_hand = box(near_hand, 2) > 0; hers &= ~((box(B.legs >= 0) > 0) & (cc.max(2) < 130) & (box(M >= 0) >= 3) & ~B.head & ~near_hand & (yy >= 84) & (cc[..., 0] < cc[..., 2] + 24))
        # Shaded gold is brown, and so is her hair.
        if s.rich and k not in LYING: hers |= (np.abs(cc - bb).max(2) < 45) & on(a) & on(b) & (bright(a) < 105) & (bright(b) < 105) & (bb[..., 0] > bb[..., 1] + 8) & (yy < 112)
        # Whatever is in the middle of her face is hers too, such as a smile the painting changed.
        if s.rich:
            for _ in range(3): hers |= B.head & ~B.clothes & on(b) & (M < 0) & (box(hers) >= 5) & (box(B.head & warm(bb), 2) >= 12)
        o = a.copy(); o[hers] = b[hers]
        if s.tight is None and not s.set.get('covered'): s.bare(k, o, M, B, hers)
        # Her tail stands still in every pose but the lying ones.
        if k not in LYING: t = (xx >= 134) & (yy >= 84) & (yy < 150) & ~UMBRELLA.get(k, xx < 0); t &= on(b) & ~B.clothes & (M < 0); o[t] = b[t]; hers |= t
        # The free part of it is always her own, its dark outline too.
        if s.rich and k not in LYING: t = TAIL & ~UMBRELLA.get(k, xx < 0) & (M < 0); o[t] = b[t]; hers |= t & on(b)
        if k in UMBRELLA: u = UMBRELLA[k] & (on(b) | (M < 0)); o[u] = b[u]; hers |= u & on(b)
        return o, hers

    def bare(s, k, o, M, B, hers):
        """Bare legs are her own, dot for dot, wherever no clothes cover them."""
        b = B.bare; c = rgb(b); hand = np.zeros((200, 200), bool)
        for h in B.hands: hand[tuple(np.array(h).T)] = True
        hand = box(hand) > 0; zone = (box(B.legs >= 0, 3) > 0) | ((k == '16') & (xx < 80) & (yy >= 124)); leg = on(b) & (c[..., 0] > c[..., 1] + 20) & (c[..., 0] > c[..., 2] + 8) & zone & ~hand
        # Clothes: big pieces only. A few dots of cloth between her toes are her toes.
        cloth = np.zeros((200, 200), bool)
        for g in pieces((M >= 0) & ~hand):
            if len(g) >= 40: cloth[tuple(np.array(g).T)] = True
        warm = on(o) & (M == -1) & (rgb(o)[..., 0] > rgb(o)[..., 1] + 30) & (rgb(o)[..., 0] > 110) & ~hand; seen = warm & (box(leg, 3) > 0)
        # Cloth keeps its own outline. Holes in it, such as folds and buttons, stay cloth.
        cover = cloth | (dark(o) & (box(cloth) > 0) & (box(seen) < 3)); cover |= (box(cover, 2) >= 15) & (box(seen) == 0)
        # The line at the end of a hem belongs to the clothes, not to the leg under it.
        if s.rich: c = rgb(o); cover |= on(o) & (bright(o) < 110) & (c[..., 0] < c[..., 2] + 24) & (beside(cloth) | (box(cloth) >= 2)) & ~hand
        # Neither does the outline of a leg that's under them.
        if s.rich: cover |= on(o) & leg & (rgb(b)[..., 0] < 130) & (box(cover) >= 3) & ~seen & ~hand
        # Where some of a leg shows, the rest of it does too, down to her toes, wherever the picture put that foot.
        show_ = leg & ~cover & (box(seen, 4) > 0); far = leg & ~cover & (box(cover, 3) == 0)
        for g in pieces(far | show_):
            g = tuple(np.array(g).T)
            if show_[g].sum() >= 20: show_[g] = True
        # The leg she kicks from is all hers: the knee behind the raised leg, the whole calf, and the gap next to it.
        if s.rich and k == '16':
            mine = leg & BENT; knee = mine & (yy < 111); near_ = (xx >= 66) & (xx < 88) & (yy >= 98) & (yy < 111); q = rgb(o)
            gray = on(o) & near_ & (q.max(2) - q.min(2) < 30) & (bright(o) > 60)
            # Painted in cloth: then it's the shape of her own knee, in the shades of that cloth.
            if (gray & knee).sum() >= 12:
                t = q[gray & (bright(o) > 120)]; t = t[t.sum(1).argsort()]; v = rgb(b)[..., 0]; mine &= ~knee; show_ &= ~knee; hers &= ~knee
                for m, p in ((knee & (v < 130), None), (knee & (v >= 130) & (v < 205), t[len(t) // 5]), (knee & (v >= 205), t[len(t) * 3 // 5])): o[m, :3] = OUT if p is None else p
                o[knee, 3] = 255; cover |= knee
                skin = (q[..., 0] > 120) & (q[..., 0] > q[..., 2] + 60) & (q[..., 0] > q[..., 1] + 50); stray = near_ & on(o) & ~knee & ~on(b) & (gray | skin | dark(o)) & (box((M == 0) & ~gray) < 3); o[stray] = 0; cover &= ~stray
            show_ |= mine; cover &= ~mine; gone = BENT & (yy >= 117) & (yy < 133) & ~on(b); o[gone] = 0; cover &= ~gone
        away = np.zeros((200, 200), bool); low = (yy >= 94) if k not in LYING else (xx < 100)
        for g in pieces(warm & low & ~hers):
            g = tuple(np.array(g).T)
            if seen[g].sum() >= 20: away[g] = True
        old = on(o) & ~cover & ~show_ & (box(show_ | seen, 2) > 0) & (box(zone, 3) > 0) & ~hand & (seen | (dark(o) & (box(cloth, 2) == 0)) | ((M >= 0) & ~cloth & (box(seen) >= 3)))
        if k in LYING: old &= xx < 100
        o[(away | (dark(o) & (box(away) > 0) & ~cover & ~hand)) & ~show_] = 0; o[old] = 0; o[show_] = b[show_]; hers |= show_; s.shown[k] = show_; s.gone[k] = (away | (old & seen)) & ~show_
        # Specks the painting left just outside her bare legs and feet.
        o[on(o) & ~on(b) & ~cover & ~hand & (box(show_, 2) > 0)] = 0
        # Between her leg and the hem there's the hem's shadow.
        gap = ~on(o) & leg & (box(show_) > 0) & (box(cover) > 0); o[gap] = (*OUT, 255)

    def tones(s, A, H):
        """The same few shades in every pose. A pose that came out lighter or darker is brought in line first."""
        S = {k: s.sort(a, k) for k, a in A.items()}; s.shade = {}
        for i, n in enumerate(s.names):
            if i in s.lines: s.shade[i] = np.array([s.mats[n]['colors'][0]]); continue
            med = {k: np.median(rgb(A[k])[m], 0) for k in A if (m := (S[k] == i) & ~H[k]).sum() > 60}
            if not med: continue
            mid = np.median(list(med.values()), 0)
            for k, v in med.items():
                f = mid / np.maximum(v, 1)
                if i != s.tight and abs(f - 1).max() > .12: s.note(k, f'The {n} was a different shade, so it was matched to the other poses')
                m = (S[k] == i) & ~H[k]; A[k][m, :3] = np.clip(rgb(A[k])[m] * f, 0, 255)
            if i == s.tight: s.shade[i] = np.array(s.mats[n]['ramp']); continue
            c = shades(np.concatenate([rgb(A[k])[(S[k] == i) & ~H[k]] for k in A]), s.mats[n].get('shades', 4)); c = c[np.argsort(c.sum(1))]
            # Two shades nobody can tell apart only make it flicker.
            keep = [c[0]]
            for q in c[1:]:
                if np.abs(q - keep[-1]).max() >= 12: keep.append(q)
            s.shade[i] = np.array(keep)
        if s.rich: s.palette(A, H, S); return
        for k, a in A.items():
            for i, c in s.shade.items():
                m = (S[k] == i) & ~H[k]
                if m.any() and i not in s.lines: a[m, :3] = c[((rgb(a)[m][:, None] - c) ** 2).sum(2).argmin(1)]
            m = dark(a) & ~H[k]; a[m, :3] = OUT

    def palette(s, A, H, S):
        """One set of colors for all the clothes in every pose, with enough of them for leaves, buttons and folds."""
        own = {k: on(a) & ~H[k] & (S[k] >= 0) for k, a in A.items()}
        c = np.concatenate([rgb(A[k])[m] for k, m in own.items()]); P = shades(c, s.set.get('colors', 40))
        # Thin dark lines on something gray are so few that they'd end up brown.
        q = c[(c.max(1) < 115) & (c.max(1) >= 40) & (np.ptp(c, 1) < 22)]
        if len(q) > 60: P = np.concatenate([P, shades(q, 5)])
        Q = lab(P); s.colors = (P, Q)
        for k, a in A.items():
            m = own[k]; L = lab(rgb(a)[m]); a[m, :3] = P[((L[:, None] - Q) ** 2).sum(2).argmin(1)]
            low = on(a) & ~H[k] & (box(S[k] >= 0) > 0) & (bright(a) < 40); a[low, :3] = OUT
            s.trim(k, a, S[k], m)

    def trim(s, k, a, M, m):
        """Embroidery: three clear tones, so it reads as leaves and doesn't glitter when she moves."""
        for i, n in enumerate(s.names):
            on_ = s.mats[n].get('on') or (s.names[0] if n == 'silver' else None)
            if not on_: continue
            under = M == s.names.index(on_); t = m & (M == i) & (box(under, 3) >= 9) & (box(M == i, 3) < 36)
            if t.sum() < 20: continue
            c = s.shade[i]; c = np.array([c[-1], c[-2], c[min(1, len(c) - 1)]]); v = rgb(a)[t].mean(1); lo, hi = np.percentile(v, (30, 65)); a[t, :3] = c[np.where(v > hi, 0, np.where(v > lo, 1, 2))]

    def still(s, A, H):
        """She sits the same way in all the stretching poses, so what she wears on her legs is the same too, dot for dot."""
        src = '13'
        if not s.rich or src not in A: return
        a = A[src]; z = (yy >= 137) & (xx < 113) & (xx >= 55)
        for k in ('12', '14', '15'):
            if k in A: A[k][z] = a[z]

    def glow(s, k, a, H):
        """A glowing line is one dot wide, and just as bright all along."""
        for i in s.lines:
            c = np.array(s.shade[i][0]); L = lab(rgb(a)); goal = lab(c); base = np.where(on(a) & ~H, 1 - np.minimum(apart(L, goal) / .16, 1), 0); p = np.pad(base, 1); l, r, u, d = p[1:-1, :-2], p[1:-1, 2:], p[:-2, 1:-1], p[2:, 1:-1]
            ridge = (base > .25) & (((base >= l) & (base > r)) | ((base >= u) & (base > d))); dim = (base > .12) & ~ridge; o = a.copy(); o[ridge, :3] = c
            others = s.sort(a, k); solid = (others >= 0) & ~np.isin(others, s.lines)
            for y, x in zip(*np.nonzero(dim)):
                w = [tuple(int(t) for t in a[v, z]) for v in range(max(0, y - 2), min(200, y + 3)) for z in range(max(0, x - 2), min(200, x + 3)) if solid[v, z]]; o[y, x] = max(set(w), key=w.count) if w else (*OUT, 255)
            a = o
            # What's left of it closes gaps in the line, but never makes it thicker.
            M = s.sort(a, k); full = (np.abs(rgb(a) - c).max(2) == 0) & on(a)
            for g in pieces((M == i) & ~full & ~H):
                ys, xs = np.array(g).T; tall = np.ptp(ys) >= np.ptp(xs)
                for y, x in g:
                    side = (full[y, x - 1] or full[y, x + 1]) if tall else (full[y - 1, x] or full[y + 1, x])
                    if not side: a[y, x, :3] = c; full[y, x] = True
                    else:
                        w = [tuple(int(t) for t in a[v, z]) for v in range(y - 2, y + 3) for z in range(x - 2, x + 3) if M[v, z] >= 0 and M[v, z] != i]; a[y, x] = max(set(w), key=w.count) if w else (*OUT, 255)
        return a

    def dress(s, k, a, B, H):
        """Tight clothes on her legs, in the shape of her own legs. Whatever was painted there makes room."""
        M = s.sort(a, k); i = s.tight; C = B.legs; ramp = s.mats[s.names[i]]['ramp']; z = yy >= LEGS_FROM.get(k, 122); o = a.copy()
        if k not in LYING: z &= (xx < 126)
        if k == '16': a, M = s.kick(o, H, M, C); o = a.copy()
        leg = (M == i) & z & ~H; core = leg & (box(leg) == 9); grown = core
        for _ in range(3): grown = (grown | beside(grown)) & leg
        cloth = (M >= 0) & (M != i); edge = dark(a) & z & (box(grown) > 0) & (box(cloth) == 0) & ~H; area = grown | edge; reach = 4 if k in ('16', *LYING) else 1
        # Bits of bare skin that were painted between her legs.
        c = rgb(o); hand = np.zeros((200, 200), bool)
        for h in B.hands: hand[tuple(np.array(h).T)] = True
        area |= (C >= 0) & (c[..., 0] > c[..., 1] + 25) & (c[..., 0] > c[..., 2] + 12) & (box(hand, 2) == 0) & ~H
        free = area | ~on(o) | (dark(o) & (box(grown, 2) > 0) & ~H)
        put = (C >= 0) & free & ((box(area, reach) > 0) | ((k == '16') & ((xx < 92) & (yy < 138)))) & ((k not in LYING) | (xx >= 35)); gone = area & ~put; o[gone] = 0
        for c, v in enumerate(ramp): o[put & (C == c)] = (*(OUT if c == 0 else v), 255)
        # Gaps against the clothes: more leg if there's leg around, or else the shadow under the hem.
        for y, x in zip(*np.nonzero(gone & ((k != '16') | (yy > 114)))):
            w = [tuple(int(t) for t in o[v, q]) for v in range(y - 1, y + 2) for q in range(x - 1, x + 2) if put[v, q] and C[v, q] > 0]
            if len(w) >= 2 or (w and box(cloth)[y, x] > 0): o[y, x] = max(set(w), key=w.count)
        # The hem's shadow.
        if k in LYING: h = put & (C > 1) & (box(cloth) > 0) & (xx > 60); o[h] = (*ramp[1], 255)
        rim = on(o) & beside(~on(o)) & put; o[rim] = (*OUT, 255)
        s.fit = getattr(s, 'fit', {}); inside = (C >= 0) & area; s.fit[k] = inside.sum() / max(1, area.sum()); return o

    def kick(s, a, H, M, C):
        """She's kicking her boot off: that foot has no shoe, and her clothes end where her skirt did, so there's a whole thigh to see."""
        shoe = (xx < 58) & (yy < 124) & ~H; a[shoe] = 0; cloth = (M >= 0) & (M != s.tight)
        a[((M == s.tight) | dark(a)) & (yy >= 96) & (yy < 128) & (xx >= 50) & (xx < 90) & ~H & (box(cloth) == 0)] = 0
        # The other shoe goes where her ankle is.
        f = [g for g in pieces((cloth | dark(a)) & (xx < 76) & (yy >= 128) & ~H) if len(g) > 60]
        if f:
            f = max(f, key=len); m = np.zeros((200, 200), bool); m[tuple(np.array(f).T)] = True; m &= (box(cloth) > 0) | (yy > 142); ys, xs = np.nonzero(m & cloth); top = xs[ys <= ys.min() + 3]; dy, dx = 134 - ys.min(), 66 - round((top.min() + top.max()) / 2)
            b = np.where(m[..., None], a, 0).astype(np.uint8); a[(xx < 76) & (yy >= 128) & ~H] = 0; b = np.roll(b, (dy, dx), (0, 1)); a[on(b)] = b[on(b)]
        # Scraps of the old picture under her thigh.
        c = rgb(a); red = on(a) & (c[..., 0] > c[..., 1] + 25) & (c[..., 0] > c[..., 2] + 12) & (xx >= 84) & (xx < 108) & (yy >= 135) & (yy < 150) & ~H; a[red] = (*OUT, 255)
        edge = np.interp(yy, [110, 113, 116, 119, 123, 128, 150], [89, 94, 99, 103, 106, 108, 108]); lap = (xx < edge) & (yy >= 110) & (yy < 147) & (xx >= 78) & (C >= 0) & ~H; a[lap & on(a)] = (*s.mats[s.names[s.tight]]['colors'][0], 255)
        # Between her coat and the top of her leg there's coat.
        for x in range(80, 94):
            c = np.nonzero(cloth[96:114, x])[0]; l = np.nonzero(C[104:122, x] >= 0)[0]
            if len(c) and len(l):
                for y in range(97 + c.max(), 104 + l.min()): a[y, x] = (*s.shade[s.names.index(s.set.get('top', s.names[0]))][-2], 255)
        lap |= (xx < edge) & (yy >= 113) & (yy < 146) & (xx >= 90); hem = s.set.get('hem')
        if hem:
            c = s.mats[hem]['colors'][0]; old = (s.sort(a) == s.names.index(hem)) & (xx > edge) & (xx < edge + 8) & (yy < 145) & (yy >= 119)
            for y, x in zip(*np.nonzero(old)): a[y, x, :3] = s.shade[s.names.index(s.set['pockets'][0]['on']) if s.set.get('pockets') else 0][-1]
            e = ~lap & beside(lap) & (xx >= edge) & (yy >= 111) & (yy < 148) & on(a); a[e, :3] = c
        low = (xx < 107) & (xx >= 84) & (yy >= 145) & on(a) & ~H; a[low] = (*OUT, 255); a[low & (yy >= 148)] = 0
        return a, s.sort(a, '16')

    def tidy(s, k, a, H):
        M = s.sort(a, k); cloth = (M >= 0) & ~H; z = (box(cloth) > 0) & (box(H & ~dark(a)) == 0) & ((yy >= 84) if k not in LYING else (xx < 200)); S = on(a)
        for _ in range(2):
            n = box(S) - S; n4 = sum(np.roll(S, q, (0, 1)).astype(int) for q in ((1, 0), (-1, 0), (0, 1), (0, -1))); S = np.where(z, np.where(S, (n4 >= 2) & (n >= 3), (n4 >= 3) | (n >= 6)), S)
        o = a.copy(); o[~S & z] = 0; o[S & ~on(a)] = (*OUT, 255); glowing = np.isin(s.sort(o, k), s.lines)
        e = on(o) & beside(~on(o)) & z & ~glowing & ~H; o[e, :3] = OUT
        rim = ~on(o) & beside(glowing & z) & (box(H) == 0); o[rim] = (*OUT, 255); a = o
        # A few dots of leggings in the middle of something else.
        if s.tight is not None:
            M = s.sort(a, k)
            for g in pieces((M == s.tight) & ~H):
                if len(g) < 5 and k is not None:
                    for y, x in g:
                        w = [tuple(int(t) for t in a[v, z]) for v in range(y - 1, y + 2) for z in range(x - 1, x + 2) if M[v, z] >= 0 and M[v, z] != s.tight]
                        if w: a[y, x] = max(set(w), key=w.count)
        # Dots that match nothing around them. In rich clothes those are buttons and leaves.
        for _ in range(0 if s.rich else 2):
            c = rgb(a); q = c[..., 0] * 65536 + c[..., 1] * 256 + c[..., 2]; o = a.copy(); M = s.sort(a, k); lit = np.isin(M, s.lines); low = on(a) & ((M >= 0) | (M == -2)) & (bright(a) < 90) & (M != (s.tight if s.tight is not None else 99)); joined = low & (box(low) >= 2)
            for y, x in zip(*np.nonzero(((M >= 0) | (M == -2)) & ~lit & ~H & ~joined & (box(on(a)) == 9))):
                w = q[y - 1:y + 2, x - 1:x + 2].ravel().tolist(); v = w.pop(4); t = lit[y - 1:y + 2, x - 1:x + 2].ravel().tolist(); t.pop(4); rest = [p for p, u in zip(w, t) if not u]
                if rest and (w.count(v) == 0 or (w.count(v) == 1 and max(rest.count(p) for p in set(rest)) >= 5)): p = max(set(rest), key=rest.count); o[y, x, :3] = (p >> 16, p >> 8 & 255, p & 255)
            a = o
        # A line between two shoes is as dark as the outline.
        if s.set.get('shoes', True): M = s.sort(a, k); feet = (box(B_legs(k) >= 0, 4) > 0) & (yy >= {'03': 138, '04': 136, '05': 136}.get(k, 200)) & (xx < 92); m = feet & (M >= 0) & (M != s.tight) & (bright(a) < 90) & (box(M == -2, 1) >= 0); a[m, :3] = OUT
        n = 0
        for g in pieces(on(a)):
            if len(g) < 14:
                for y, x in g: a[y, x] = 0
                n += len(g)
        return a

    def holes(s, k, a, B):
        """Small gaps between a hand and its cuff, where the hand was painted a little to the side."""
        h = on(master('hands', k)); M = s.sort(a, k)
        for g in pieces(~on(a)):
            t = tuple(np.array(g).T)
            if len(g) <= 14 and (box(h, 3) > 0)[t].any():
                for y, x in g:
                    w = [tuple(int(q) for q in a[i, j]) for i in range(max(0, y - 3), min(200, y + 4)) for j in range(max(0, x - 3), min(200, x + 4)) if M[i, j] >= 0]
                    if w: a[y, x] = max(set(w), key=w.count)

    def mend(s, k, a, B, H):
        """What the steps before this left behind: holes and black dots that aren't in the painting, and gaps that are but got filled."""
        r = s.read(k); M = s.sort(r, k); P, Q = s.colors; c = rgb(r); red = (c[..., 0] > c[..., 1] + 30) & (c[..., 0] > c[..., 2] + 20) & (M < 0)
        skin = lambda q: int(q[0]) > 150 and int(q[0]) > int(q[2]) + 60 and int(q[0]) > int(q[1]) + 60; b = rgb(B.bare); leg = on(B.bare) & (b[..., 0] > b[..., 1] + 30) & (b[..., 0] > b[..., 2] + 20)
        def fill(y, x):
            if on(r)[y, x] and M[y, x] >= 0: a[y, x] = (*P[((lab(c[y, x]) - Q) ** 2).sum(1).argmin()], 255); return
            if red[y, x] and leg[y, x]: a[y, x] = B.bare[y, x]; return
            w = [tuple(int(q) for q in a[i, j]) for i in range(max(0, y - 3), min(200, y + 4)) for j in range(max(0, x - 3), min(200, x + 4)) if a[i, j, 3] and a[i, j, :3].max() > 60 and (not red[y, x] or skin(a[i, j]))]
            a[y, x] = max(set(w), key=w.count) if w else (*OUT, 255)
        real = np.zeros((200, 200), bool)
        for g in pieces(~on(r)):
            if 4 <= len(g) < 400: real[tuple(np.array(g).T)] = True
        for g in pieces(real):
            t = tuple(np.array(g).T)
            free = ~H[t]
            if on(a)[t].mean() > .7 and free.sum() >= 4: a[t[0][free], t[1][free]] = 0
        # Holes: what can't be reached from outside by going straight.
        out = np.zeros((200, 200), bool); out[0] = out[-1] = out[:, 0] = out[:, -1] = True
        while True:
            n = out | (beside(out) & ~on(a))
            if (n == out).all(): break
            out = n
        for g in pieces(~on(a) & ~out & ~real & on(r)):
            for y, x in g: fill(y, x)
        black = on(a) & (bright(a) < 45) & on(r) & (bright(r) > 95) & ~H & (box(on(a)) == 9) & (box(M >= 0) > 0)
        for y, x in zip(*np.nonzero(black)): fill(y, x)
        # Where toes were painted in the wrong place, the outline around them goes too.
        lost = s.gone.get(k, np.zeros((200, 200), bool))
        if lost.any():
            core = box(box(on(a)) == 9) > 0; thin = on(a) & ~core & ~H & (box(lost, 4) > 0) & (yy >= 112); a[thin] = 0
            e = on(a) & beside(~on(a)) & ~H & (box(thin, 1) > 0); a[e, :3] = OUT
        # Clothes are never narrower than the leg that's in them.
        legs = on(B.bare) & (b[..., 0] > b[..., 1] + 20) & (b[..., 0] > b[..., 2] + 8) & (box(B.legs >= 0, 3) > 0); miss = legs & ~on(a) & (box(on(a), 2) > 0)
        if miss.any():
            edge = on(a) & beside(miss) & (bright(a) < 45) & ~H; a[miss] = (*OUT, 255); a[miss & (box(H & legs) > 0)] = B.bare[miss & (box(H & legs) > 0)]
            for y, x in zip(*np.nonzero(edge & ~beside(~on(a)))): fill(y, x)
        # Green that was left in an edge, as docs/lunaris.md does it.
        c = rgb(a); g = on(a) & ~H & (a != B.usual).any(2) & (a != B.bare).any(2) & (c[..., 1] > np.maximum(c[..., 0], c[..., 2]) + 2)
        a[g, 1] = np.maximum(c[..., 0], c[..., 2])[g]; g &= bright(a) < 75; a[g & (beside(~on(a)) | (bright(a) < 45)), :3] = OUT

    def details(s, k, a):
        """Pockets: always the same size, in the same place."""
        for d in s.set.get('pockets', []):
            if k not in d['at']: continue
            X, Y = d['at'][k]; w, h = d['size']; line = s.names.index(d['line']); on_ = s.names.index(d['on']); M = s.sort(a, k); lit = M == line; best = None
            for y in range(Y - 12, Y + 13):
                x = 92
                while x < 136:
                    if lit[y, x]:
                        e = x
                        while lit[y, e + 1]: e += 1
                        if e - x >= 5 and (M[y + 2:y + 9, x:e + 1] == on_).mean() > .7 and (best is None or e - x > best[0]): best = (e - x, x, e, y)
                        x = e
                    x += 1
            c = s.shade[on_]; main = max(c.tolist(), key=lambda v: (np.abs(rgb(a) - v).max(2) == 0).sum()); low = np.array(main) * .45; zone = np.zeros((200, 200), bool); zone[Y - 3:Y + h, X - 1:X + w + 1] = True
            if best: _, x0, x1, y0 = best; zone[y0 - 4:y0 + h + 3, x0 - 2:x1 + 3] = True; old = np.zeros_like(zone); old[y0 - 1:y0 + 2, x0 - 2:x1 + 3] = True
            else: old = np.zeros_like(zone); s.note(k, 'No pocket was painted, so one was drawn')
            clear = box(lit & ~old) == 0; ok = zone & clear & ((M == on_) | lit | dark(a)) & (box(on(a), 2) == 25) & ((s.tight is None) | (box(M == s.tight, 2) == 0)); a[ok, :3] = main
            for y, x in [(Y - 2, x) for x in range(X, X + w)] + [(Y + h - 2, x) for x in range(X + 1, X + w - 1)] + [(y, x) for x in (X - 1, X + w) for y in range(Y - 1, Y + h - 2)]:
                if ok[y, x]: a[y, x, :3] = low
            for x in range(X, X + w):
                if ok[Y, x] or (zone[Y, x] and box(on(a), 1)[Y, x] == 9 and M[Y, x] in (on_, line, -2)): a[Y, x, :3] = s.shade[line][0]

    def wear(s, k, a, B, w):
        """What goes on her legs and feet, from the masters, wherever her bare legs show."""
        legs, shoes = w.get('legs', 'bare'), w.get('shoes', 'none')
        if k not in s.shown or (legs == 'bare' and shoes == 'none'): return a
        o = a.copy(); hand = on(master('hands', k)); show_ = s.shown[k] & (a == B.bare).all(2) & ~hand; free = (show_ | ~on(a)) & ~hand
        if legs != 'bare':
            m = dyed(master('stockings', k), w.get('legs color'), 57)
            # Nocturne's own when she lies down: in another color their outline has to stay one line.
            if k in LYING and w.get('legs color'): q = master('stockings', k); e = on(q) & beside(~(on(q) | on(B.bare))) & (xx < 62); m[e, :3] = OUT
            top = B.skin & show_
            if legs == 'leggings':
                # Up over her thighs as well.
                c = rgb(B.bare).sum(2); tone = [np.array(t) for t in (OUT, *[dyed(np.full((1, 1, 4), (*t, 255), np.uint8), w.get('legs color'), 57)[0, 0, :3] for t in ((56, 44, 51), (66, 53, 59))])]
                for i, t in enumerate(tone): q = top & ~on(m) & ((c < 235) if i == 0 else (c >= 235) & (c < 400) if i == 1 else (c >= 400)); m[q, :3] = t; m[q, 3] = 255
            put = on(m) & free & (box(show_, 2) > 0); o[put] = m[put]
            o[show_ & ~on(m) & ~top & (box(on(m), 2) > 0)] = 0
            # A few dots of skin left between the stocking and the hem.
            c = rgb(o); red = on(o) & (c[..., 0] > 125) & (c[..., 0] > c[..., 1] + 55) & (c[..., 0] > c[..., 2] + 55) & (box(put, 2) > 0) & (box(hand) == 0)
            for g in pieces(red):
                if len(g) < 8:
                    for y, x in g:
                        v = [tuple(int(t) for t in o[i, j]) for i in range(y - 2, y + 3) for j in range(x - 2, x + 3) if put[i, j]]
                        if v: o[y, x] = max(set(v), key=v.count)
        if shoes == 'boots':
            m = dyed(master('boots', k), w.get('shoes color'), 38); ys, xs = np.nonzero(on(m)); feet = np.zeros((200, 200), bool)
            if len(ys): feet[ys.min() + 4:ys.max() + 6, max(0, xs.min() - 4):xs.max() + 4] = True
            put = on(m) & free & (box(show_, 3) > 0); full = np.zeros((200, 200), bool)
            for g in pieces(on(m) & free):
                g = tuple(np.array(g).T)
                if put[g].any() and len(g[0]) >= 25: full[g] = True
            # Toes and heels that would stick out of the boots.
            if full.any(): booted = on(load(BODY / 'usual' / f"{NAME[{'01': '12', '11': '10'}.get(k, k)]}.png")); o[show_ & ~full & ~booted & (box(full, 5) > 0)] = 0
            o[full] = m[full]
            for g in pieces(on(o) & feet):
                if len(g) < 6: o[tuple(np.array(g).T)] = 0
        return o

    def fixes(s, k):
        p = s.dir / 'fixes' / f'{NAME[k]}.json'; return json.loads(p.read_text()) if p.exists() else {}

    def finish(s, say=True):
        ks = [k for k in NAME if s.picked(k)]; miss = [NAME[k] for k in NAME if k not in ks]; s.log = {k: [] for k in ks}
        if not ks: raise SystemExit('Nothing is painted yet.')
        B = {k: Body(k) for k in ks}; A = {}; H = {}
        s.zone = {k: box(B[k].legs >= 0, 5) > 0 for k in ks}
        for k in ks: A[k], H[k] = s.join(k, s.read(k), B[k])
        s.tones(A, H)
        for k in ks:
            a = s.glow(k, A[k], H[k])
            if s.tight is not None: a = s.dress(k, a, B[k], H[k])
            a = s.tidy(k, a, H[k]); s.shown and s.holes(k, a, B[k]); s.rich and s.mend(k, a, B[k], H[k]); s.details(k, a); A[k] = a
        for src, dst, x0, y0, x1, y1 in s.set.get('same', []):
            if src in A and dst in A:
                m = (xx >= x0) & (xx < x1) & (yy >= y0) & (yy < y1); P, Q = s.sort(A[src], src), s.sort(A[dst], dst); c = lambda v: (v >= 0) & (v != (s.tight if s.tight is not None else 99)) | (v == -2); m &= c(P) & c(Q) & ~H[src] & ~H[dst]; A[dst][m] = A[src][m]
        s.still(A, H); plain = A; A = {k: s.wear(k, a, B[k], s.set.get('wear', {})) for k, a in plain.items()}
        s.raw = {k: a.copy() for k, a in A.items()}
        for k in ks:
            for q, v in s.fixes(k).items(): x, y = map(int, q.split(',')); A[k][y, x] = v
            Image.fromarray(A[k]).save(s.out / 'dots' / f'{NAME[k]}.png'); Image.fromarray(s.raw[k]).save(s.out / 'dots' / f'{NAME[k]} untouched.png')
        s.check(A, B, H); s.pictures(A)
        for name, w in s.set.get('looks', {}).items():
            d = s.out / 'looks' / name; d.mkdir(parents=True, exist_ok=True); L = {k: s.wear(k, a, B[k], w) for k, a in plain.items()}
            for k, a in L.items(): Image.fromarray(a).save(d / f'{NAME[k]}.png')
            s.pictures(L, d)
        if say:
            if miss: print('Not painted yet:', ', '.join(miss))
            for k in ks:
                for t in s.log[k]: print(f'{NAME[k]}: {t}')
            print(f"{len(ks)} poses, {sum(map(bool, s.log.values()))} to look at. {sum(len(s.fixes(k)) for k in ks)} dots fixed by hand.")
        return A

    # ---- Checking
    def note(s, k, t): s.log.setdefault(k, []).append(t)

    def check(s, A, B, H):
        share = {}
        for k, a in A.items():
            M = s.sort(a, k); body = B[k]; c = rgb(a); L = lab(c); skin = on(a) & (c[..., 0] > 150) & (c[..., 1] > 60) & (c[..., 0] > c[..., 1] + 40) & (c[..., 0] > c[..., 2] + 50)
            share[k] = np.array([(M == i).sum() for i in range(len(s.names))])
            for h in body.hands:
                ys, xs = np.array(h).T; got = skin[ys, xs].sum()
                if got < len(h) * .7: s.note(k, f'A hand may be missing, around {int(xs.mean())}, {int(ys.mean())}')
            head = body.head & on(body.usual) & ~body.clothes; same = (np.abs(c - rgb(body.usual)).max(2) < 60)[head].mean()
            if same < .8: s.note(k, 'Her head moved or changed')
            if s.tight is not None and s.fit.get(k, 1) < .8: s.note(k, f'The painted legs are in another place than her own ({s.fit[k]:.0%} match)')
            if s.set.get('shoes', True) and s.tight is not None:
                n = int((skin & (body.legs >= 0) & (box(body.skin, 3) == 0)).sum())
                if n > 6: s.note(k, f'{n} dots of bare skin on her legs')
            own = rgb(body.usual)[on(body.usual) & ~body.clothes]; own = lab(shades(own, 24)); mine = np.min([apart(L, c) for c in own], 0) < .06
            odd = [g for g in pieces(on(a) & (M == -1) & ~mine & ~H[k] & ~skin & (box(on(a)) == 9)) if len(g) >= 6]
            for g in odd: ys, xs = np.array(g).T; s.note(k, f'{len(g)} dots of a color that is in neither her nor the outfit, around {int(xs.mean())}, {int(ys.mean())}')
        for i, n in enumerate(s.names):
            v = np.median([share[k][i] for k in A])
            for k in A:
                if v > 20 and share[k][i] < v * .3: s.note(k, f'Hardly any {n}')
        s.flicker = {}
        for name, ks in MOVES.items():
            for p, q in zip(ks, ks[1:]):
                if p in A and q in A and name in ('Hug', 'Kneel'):
                    still = (np.abs(rgb(B[p].usual) - rgb(B[q].usual)).max(2) < 20) & on(B[p].usual) & on(B[q].usual); d = still & (np.abs(rgb(A[p]) - rgb(A[q])).max(2) > 20); s.flicker[f'{p}-{q}'] = int(d.sum())
        (s.out / 'dots' / 'checks.json').write_text(json.dumps({'notes': s.log, 'flicker': s.flicker}, indent=1), 'utf-8')

    # ---- Overview and animations
    def pictures(s, A, to=None):
        to = to or s.out
        S = Image.new('RGB', (4 * 606, 4 * 606), (66, 58, 84)); d = ImageDraw.Draw(S)
        for i, k in enumerate(NAME):
            if k in A: S.paste(show(A[k]), (i % 4 * 606, i // 4 * 606))
            d.text((i % 4 * 606 + 6, i // 4 * 606 + 5), NAME[k] + ('  *' if s.log.get(k) else ''), fill='white', font_size=20)
        S.save(to / 'Overview.png')
        if len(A) == 16 and to == s.out: s.gif(s.moves(A), 1, 'In motion.gif'); s.gif(s.moves(A), 4, 'In motion, 4 times slower.gif')
    def moves(s, p):
        hug = [('01', 1100), ('02', 70), ('03', 70), ('04', 70), ('05', 1500), ('04', 70), ('03', 70), ('02', 70)]; kneel = [('01', 1100), ('06', 50), ('07', 50), ('08', 50), ('09', 1500), ('08', 50), ('07', 50), ('06', 50)]
        legs = lambda a: np.where((yy >= 128)[..., None], p['12'], a).astype(np.uint8); up, lean, f = legs(p['12']), legs(p['14']), legs(p['13']); tops = [f, taller(up, -2), up, taller(up, 1), lean, taller(lean, 1)]
        order = json.loads((HERE.parents[1] / 'app/src/luna/lunaris-stretch.json').read_text())['stretch']
        return {'Hug': [(p[a], m) for a, m in hug], 'Kneel': [(p[a], m) for a, m in kneel], 'Stretch': [(tops[a], m) for a, m, _ in order], 'Kick': [(p['01'], 1100), (p['16'], 500)]}
    def gif(s, S, slow, name, z=3):
        tot = max(sum(m for _, m in v) for v in S.values()) * slow; cuts = {0, tot}
        for v in S.values():
            t = 0
            while t < tot:
                for _, m in v: t += m * slow; cuts.add(min(t, tot))
        def at(v, t):
            t %= sum(m for _, m in v) * slow
            for a, m in v:
                if t < m * slow: return a
                t -= m * slow
        c = sorted(cuts); c = [t for i, t in enumerate(c) if i in (0, len(c) - 1) or t - c[i - 1] >= 20]; F = []
        for t in c[:-1]:
            im = Image.new('RGB', (200 * z * len(S), 200 * z)); [im.paste(show(at(v, t), z), (i * 200 * z, 0)) for i, v in enumerate(S.values())]; F.append(im)
        pal = Image.new('RGB', (F[0].width, F[0].height * 4)); [pal.paste(F[i * len(F) // 4], (0, i * F[0].height)) for i in range(4)]; pal = pal.quantize(255, dither=0)
        F = [f.quantize(palette=pal, dither=0) for f in F]; F[0].save(s.out / name, save_all=True, append_images=F[1:], duration=[b - a for a, b in zip(c, c[1:])], loop=0, disposal=1)


def taller(a, by):
    still = (yy >= 118) | ((xx >= 138) & (yy >= 88)); up = a.copy(); up[still] = 0; up = np.roll(up, -by, 0); o = a.copy(); o[~still] = 0
    if by > 0: o[118 - by:118] = np.where(up[118 - by:118, :, 3:] > 0, up[118 - by:118], a[117:118])
    m = (up[..., 3] > 0) & (yy < 118 if by > 0 else yy < 118 - by); o[m] = up[m]; return o


if __name__ == '__main__':
    if len(sys.argv) != 2: raise SystemExit(__doc__)
    Outfit(sys.argv[1]).finish()
