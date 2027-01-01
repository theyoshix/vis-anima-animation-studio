"""The 9 frames of taking off her boots and socks, cut into parts: what's always hers, and what an outfit covers. Made from Nocturne's own frames.

    python acts.py          cuts them into `acts`: `17 Pulls.png` (the frame) and `17 Pulls parts.png` (which dot is what)

The parts picture can be fixed by hand in any pixel editor, with exactly these colors. Running this again overwrites it, so it asks first.
  red    head, hair, hands and tail     blue   legs: skin and stockings     yellow   boots, and the sock she holds     gray   her usual clothes"""
import sys
from outfit import *

ACTS = HERE / 'acts'
PARTS = {'body': (220, 60, 60), 'legs': (60, 120, 230), 'boots': (240, 210, 60), 'clothes': (120, 120, 120)}
# Where her boots stand, or are in her hand: x and y of the first and the last dot. The sleeve above them isn't in there.
BOOTS = {'17': [(20, 121, 40, 150), (41, 124, 68, 150)], '18': [(20, 121, 62, 152)], '19': [(20, 119, 60, 150)], '20': [(20, 112, 50, 150), (51, 118, 59, 150)], '21': [(20, 116, 49, 150)], '22': [(20, 121, 60, 150)], '23': [(20, 121, 58, 150)], '24': [(20, 121, 59, 150)], '25': [(20, 121, 58, 150)]}
# Her hands.
HANDS9 = {'17': [(53, 117, 64, 129), (65, 122, 80, 134)], '18': [(48, 118, 60, 129), (60, 123, 76, 137)], '19': [(46, 110, 59, 123), (59, 118, 75, 131)], '20': [(47, 113, 59, 122), (58, 121, 73, 133)], '21': [(34, 107, 47, 120), (73, 119, 87, 132)],
          '22': [(58, 137, 72, 145), (132, 140, 148, 149)], '23': [(55, 115, 65, 129), (73, 119, 88, 132)], '24': [(59, 121, 64, 133), (82, 128, 95, 142)], '25': [(33, 91, 49, 103), (71, 121, 88, 134)]}
NAMES = {f.stem[:2]: f.stem for f in sorted(ACTS.glob('*.png')) if not f.stem.endswith(' parts')}
POSES9 = {'17': 'she sits with her knees drawn up and pulls the boot off her raised foot with both hands. Her other boot already stands on the floor at the left', '18': 'she sits with one leg raised, its foot in a dark stocking up in the air at the left, and holds the boot that just came off in both hands',
          '19': 'she sits with her knees drawn up, both feet in dark stockings, and drops a boot next to the other one with both hands', '20': 'she sits with her knees drawn up, both feet in dark stockings, and holds a boot over the other one with both hands',
          '21': 'she sits with her knees drawn up, both feet in dark stockings. One arm is stretched far out to the left and puts a boot down next to the other one, and her other hand rests on her shin', '22': 'she leans back on her hands with her knees up, one foot in a dark stocking resting on her two boots at the left',
          '23': 'she sits with her knees drawn up and pushes the dark stocking down one shin with both hands. That knee is bare. Her boots stand at the left', '24': 'she sits with her knees drawn up. One leg is bare, and she pulls the last dark stocking off the other foot. Her boots stand at the left',
          '25': 'she sits with her knees drawn up and both legs bare. One arm is stretched straight out to the left and holds up a dark stocking, and her other hand rests on her shin'}


def cut(k, a):
    c = rgb(a); r, g, b = c[..., 0], c[..., 1], c[..., 2]; mx = bright(a); z = np.full((200, 200), -1); inside = lambda L: np.any([(xx >= x0) & (xx <= x1) & (yy >= y0) & (yy <= y1) for x0, y0, x1, y1 in L], 0)
    skin = on(a) & (r > g + 26) & (r > 95); brown = on(a) & ~skin & (r >= g + 7) & (mx >= 44); black = on(a) & ~skin & ~brown
    hand = inside(HANDS9[k]); boot = inside(BOOTS[k]); low = (yy >= 104) | ((k == '18') & (xx < 60) & (yy >= 96)); tail = xx >= 124; z[on(a)] = 3
    z[brown & low & ~tail] = 1; z[skin & low & ~tail] = 1; z[(skin | brown) & (~low | tail) & (xx > (60 if k != '25' else 74))] = 0; z[black & boot] = 2; z[skin & hand] = 0; z[(yy < 84) & on(a) & ~((yy >= 80) & black)] = 0
    # The sock she holds, and what's of it in her hand.
    if k == '25': z[on(a) & (xx < 46) & (yy >= 100) & (yy < 141) & ~skin & ((r >= g + 5) | (yy < 122))] = 2; z[skin & hand] = 0
    # A dark outline belongs to what most of the dots next to it are.
    for _ in range(3):
        n = np.stack([box(z == i) for i in range(4)]); dim = on(a) & (mx < 47) & (yy >= 84) & ~(boot & black); n = n.astype(float); n[3] *= .8; z[dim] = np.where(n.max(0) > 0, n.argmax(0), z)[dim]
    # The outline of her fingers goes with them.
    rim = inside([(a - 1, b - 1, c + 1, d + 1) for a, b, c, d in HANDS9[k]]) & on(a) & (r > g + 14) & (mx < 170) & (mx >= 40) & (box((z == 0) & (mx >= 170)) > 0); z[rim & (z != 2)] = 0
    # Specks go with what's around them.
    for i in range(4):
        for p in pieces(z == i):
            if len(p) < 6: q = tuple(np.array(p).T); m = np.zeros((200, 200), bool); m[q] = True; ring = (box(m) > 0) & ~m & on(a); z[q] = np.bincount(z[ring], minlength=4).argmax() if ring.any() else i
    return z


class Frame:
    """What an outfit needs to know about one of the 9."""
    def __init__(s, k):
        s.k, s.name, s.art = k, NAMES[k], load(ACTS / f'{NAMES[k]}.png'); p = load(ACTS / f'{NAMES[k]} parts.png'); s.part = np.full((200, 200), -1)
        for i, c in enumerate(PARTS.values()): s.part[on(p) & (p[..., :3] == c).all(2)] = i
        s.body, s.legs, s.boots, s.clothes = (s.part == i for i in range(4)); c = rgb(s.art)
        # Her neck shows or it doesn't: that's up to the clothes.
        s.neck = s.body & (yy >= 88) & (yy < 100) & (xx >= 92) & (xx <= 106) & (((c[..., 0] > c[..., 2] + 45) & (c[..., 1] > c[..., 2])) | (bright(s.art) < 60)); s.body &= ~s.neck
        for g in pieces(s.body):
            if len(g) < 12 and g[0][0] >= 86: q = tuple(np.array(g).T); s.body[q] = False; s.neck[q] = True
        s.hands = np.any([(xx >= x0) & (xx <= x1) & (yy >= y0) & (yy <= y1) for x0, y0, x1, y1 in HANDS9[k]], 0) & s.body

    def knees(s):
        """The part of her legs that knee-length clothes cover."""
        if s.k == '18': return s.legs & (((yy < 123) & (xx >= 66)) | ((yy >= 123) & ((yy < 134) | (xx >= 86))))
        if s.k == '22': return s.legs & ((xx >= 87) | ((xx >= 66) & (yy < 125)))
        return s.legs & ((yy < 119) | (xx >= 86) | ((yy < 134) & (xx >= 77)))


if __name__ == '__main__':
    src = Path('F:/Coding Projects/Vis Anima Animation Studio/Results/Frames to paint/2, only with boots or socks'); ACTS.mkdir(exist_ok=True)
    if any(ACTS.glob('* parts.png')) and '--yes' not in sys.argv and input('This replaces parts that were fixed by hand. Go on? (y/n) ') != 'y': raise SystemExit
    for f in sorted(src.glob('*.png')):
        a = load(f); z = cut(f.stem[:2], a); Image.fromarray(a).save(ACTS / f.name); p = np.zeros((200, 200, 4), np.uint8)
        for i, c in enumerate(PARTS.values()): p[z == i] = (*c, 255)
        Image.fromarray(p).save(ACTS / f'{f.stem} parts.png')
