"""Gets frames ready for ComfyUI on this PC: the guide, the lock and the words that `locked.py` came up with (the workflow Lunaris 10). The studio does the painting itself.

    python -B local.py <scripts> <list.json> <folder>

The list has the outfit's picture, its words, how far down it goes, and the frames. What comes out is in <folder>/ready.json. Only reads what's in <scripts>."""
import json, sys
from pathlib import Path
from types import SimpleNamespace

scripts, what, to = sys.argv[1:4]; sys.argv = sys.argv[:1]; sys.path.insert(0, scripts)
import lap, locked as l
lap.know(l)
from outfit import Outfit
from PIL import Image

GONE = 'no hoodie, no skirt, no black cloth, no gloves, no stockings and no shoes. Her feet are bare.'
SOCKS = 'no hoodie, no skirt, no black cloth, no gloves, no dark stockings and no shoes.'
order = json.loads(Path(what).read_text('utf-8')); to = Path(to); to.mkdir(parents=True, exist_ok=True); how = order['legs']; done = []
color = tuple(int(order['color'].lstrip('#')[i:i + 2], 16) for i in (0, 2, 4)); clothes = order['clothes'].strip().rstrip('.') + '.'
o = SimpleNamespace(set={'words': clothes, 'gone': SOCKS if how == 'all' else GONE}); o.words = lambda k: Outfit.words(o, k)

# With socks, nothing of her legs stays bare. locked.py only knows clothes that end at the ankle or above.
known = l.legs
def usual(k, how='knees'):
    # There's no Gold Coat in this pose, so it ends where it does in the one with the same legs.
    if k != lap.K or how != 'knees': return known(k, how)
    leg = known(k, 'bare')[0]; return leg, leg & known(lap.LIKE, how)[1]
def legs(k, how='knees'):
    if how != 'all': return usual(k, how)
    leg = usual(k, 'bare')[0]; return leg, leg & False
l.legs = legs


def rgb_of(v): return tuple(int(v.lstrip('#')[i:i + 2], 16) for i in (0, 2, 4))


def socks(k, g):
    """Her feet in the color of the socks, with their own shape and shading. Filled in like the pants, they came out as round mittens."""
    np = l.np; b = l.Body(k).bare; foot = usual(k, 'covered')[1] & l.on(b); hand = np.zeros((200, 200), bool)
    for h in l.Body(k).hands: hand[tuple(np.array(h).T)] = True
    foot &= l.box(hand) == 0; v = l.rgb(b)[..., 0]; edge = l.beside(~l.on(b)) | (l.box(foot) < 9); c = np.array(rgb_of(order['socks'])); o = g.copy()
    # Dark lines inside of a foot are toes. A sock only has a soft shade there.
    # The shade is a warm one, as on the socks that Google painted.
    f = np.ones((200, 200, 3)); f[v < 205] = (.86, .78, .74); f[(v < 130) & edge] = (.45, .36, .33); o[foot, :3] = (c * f[foot]).round(); return o



def around(k, lock):
    """Locks the background around her feet, 2 dots away, so socks can't grow. Not next to the pants, whose cuffs are wider than her ankles."""
    np = l.np; b = l.Body(k).bare; leg, foot = usual(k, 'covered'); foot = foot & l.on(b); far = ~l.on(b) & (l.box(l.on(b), 2) == 0) & (l.box(foot, 14) > 0) & (l.box(leg & ~foot, 6) == 0)
    m = np.zeros((200, 200, 4), np.uint8); m[far] = 255; m = Image.fromarray(m).resize((1000, 1000), 0); o = np.array(lock); p = np.zeros((1024, 1024), bool); p[12:1012, 12:1012] = np.array(m)[..., 3] > 0; o[p, 0] = 0; return Image.fromarray(o)


SHAPE = (' Her feet in <image1> already have the color of the socks: the socks fit closely and keep exactly that shape, with the same slim heel, arch and toe end, no thicker, no rounder and no longer. '
         'They look like the socks in <image2>. The whole sock is one light color, and its sole is only slightly shaded, never brown or dark. Paw pads are pink. A sole that faces the viewer has one single paw print, close to the toes, and its heel is plain. A foot seen from the side or from above has no paw print.')

im = Image.open(order['outfit']).convert('RGBA'); white = Image.new('RGBA', im.size, (255, 255, 255, 255)); white.alpha_composite(im); white.convert('RGB').save(to / 'Outfit.png')
for f in order['frames']:
    name, key = f['name'], f['key']; k = name[:2]
    if l.ALL.get(k) is None or not (name == l.ALL[k] or name.startswith(l.ALL[k] + ' (')): done.append({'key': key, 'error': 'This PC only knows her 26 frames to paint, by their names'}); continue
    if k not in l.NAME and how in ('covered', 'all'): done.append({'key': key, 'error': 'She takes off long stockings and boots here. Clothes this long need frames of their own'}); continue
    g = l.guide(k, how, color); said = l.words(o, k, how)
    if how == 'all': g = socks(k, g); said = said.replace(' Her pose stays exactly', SHAPE + ' Her pose stays exactly', 1)
    hers = g.copy(); hers[~l.own(k, how)] = 0; over = Image.new('RGBA', (1024, 1024)); over.paste(Image.fromarray(hers).resize((1000, 1000), 0), (12, 12))
    p = {n: to / f'{key} {n}.png' for n in ('guide', 'lock', 'hers')}; l.big(g).save(p['guide']); lock = l.locks(k, how); (around(k, lock) if how == 'all' else lock).save(p['lock']); over.save(p['hers'])
    # The same names every time, so ComfyUI's input folder doesn't fill up. There's only ever one picture under way.
    graph = l.graph('Studio guide.png', 'Studio outfit.png', said, f['seed'], 'x', 'Studio lock.png'); graph['9'] = {'class_type': 'PreviewImage', 'inputs': {'images': ['8', 0]}}
    done.append({'key': key, 'graph': graph, **{n: str(q) for n, q in p.items()}})
(to / 'ready.json').write_text(json.dumps(done, ensure_ascii=False, indent=1), 'utf-8')
