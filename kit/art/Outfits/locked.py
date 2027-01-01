"""Paints an outfit with Qwen while everything that's hers stays locked: only clothes and background can change. A trial next to `outfit.py paint`, which stays as it is.

    python locked.py "Gold Coat" 16 03 --seeds 7001 7002 [--plain] [--legs knees|bare|covered] [--color 190,187,197]

It paints from her barefoot art. Where the clothes cover her legs, the skin is filled in with the color of that cloth first (the guide).
  --legs    how far down the clothes go. `knees` (as the Gold Coat), `bare` (a short skirt), or `covered` (long pants, to the ankle; not for the 9 boots and socks frames)
  --plain   the way outfit.py does it, to compare with: no guide and nothing locked
    python locked.py folders <ComfyUI's input folder> [190,187,197]     makes the folders that the workflow Lunaris 10 paints from

Pictures go into <outfit>/Next/Locked, never into `painted`. ComfyUI has to be running. About 2 minutes a picture."""
import argparse, sys
from outfit import *
import acts
from acts import Frame, POSES9

ALL = {**NAME, **acts.NAMES}

GRAY = (190, 187, 197)


def legs(k, how='knees'):
    """Her bare legs and feet, and the part of them that stays bare."""
    b = Body(k).bare; m = master('bare', k); leg = on(m)
    if how == 'bare': return leg, leg
    if how == 'covered':
        # Down to the ankle: her feet are whatever is inside of the shoes when she wears her boots. Kneeling, they don't show.
        p = master('boots', k); c = rgb(p); shoe = on(p) & (np.abs(c[..., 0] - c[..., 1]) < 9) & (yy >= 100 if k not in LYING else xx < 60); f = np.zeros_like(leg)
        for g in pieces(shoe):
            if len(g) >= 60: f[tuple(np.array(g).T)] = True
        # The raised foot in the kick never has a shoe.
        if k == '16': f |= (xx < 56) & (yy < 125)
        return leg, leg & (box(f) >= 3)
    # The Gold Coat ends below her knees, and its finished poses show where that is.
    a = load(HERE / 'Gold Coat/Next/dots' / f'{NAME[k]}.png'); own = leg & (a == b).all(2)
    keep = np.zeros_like(leg)
    for g in pieces(own):
        if len(g) >= 20: keep[tuple(np.array(g).T)] = True
    return leg, keep


def base(k): return Body(k).bare if k in NAME else Frame(k).art


def guide(k, how, color):
    if k in ALL and k not in NAME:
        F = Frame(k); b = F.art.copy(); m = F.knees() if how == 'knees' else F.legs if how == 'covered' else F.legs & False; c = rgb(b); v = c[..., 0]; skin = v > c[..., 1] + 40; c = np.array(color)
        # Stockings are darker than skin, and just as light once they're cloth.
        f = np.where(skin, np.where(v < 130, .39, np.where(v < 205, .79, 1)), np.where(v < 45, .39, np.where(v < 60, .79, 1))); b[m, :3] = (c * f[m][:, None]).round(); return b
    b = Body(k).bare.copy(); leg, keep = legs(k, how); m = leg & ~keep; hand = np.zeros((200, 200), bool)
    for h in Body(k).hands: hand[tuple(np.array(h).T)] = True
    m &= ~(box(hand) > 0)
    # Kneeling, her lower legs and feet are behind her: under a coat, not in cloth.
    if how == 'knees' and k in ('07', '08', '09'): m &= xx < 112
    v = rgb(b)[..., 0]; c = np.array(color)
    for lo, hi, f in ((0, 130, .39), (130, 205, .79), (205, 256, 1)): b[m & (v >= lo) & (v < hi), :3] = (c * f).round()
    return b


def full(k):
    """What's always hers in one of the 16 poses: her head and hair, hands, tail and umbrella. Not her legs."""
    B = Body(k); m = np.zeros((200, 200), bool); leg = on(master('bare', k)); c = rgb(B.bare)
    for h in B.hands: m[tuple(np.array(h).T)] = True
    m |= on(B.bare) & ((B.head & ~B.clothes) | (c[..., 0] > c[..., 1] + 14) & (c[..., 2] > c[..., 1] - 8) & ~leg)
    if k in UMBRELLA: m |= UMBRELLA[k] & on(B.bare)
    if k == '01': m |= on(B.bare) & ((yy < 84) | (xx < 84) & (yy < 99) | (xx < 71) & (yy < 118))
    # Loose bits of her neck and of outlines would end up on top of a collar.
    for g in pieces(m):
        if len(g) < 12: m[tuple(np.array(g).T)] = False
    return m | (box(m) >= 7) & on(B.bare)


def lock(k, how):
    """What may not change: her head and hair, hands, tail, umbrella, and whatever stays bare of her legs. A dot less all around, because the model works in blocks."""
    if k not in NAME:
        F = Frame(k); m = F.body | F.boots | (F.legs & ~F.knees() if how == 'knees' else F.legs & (how == 'bare')); m |= box(m) >= 7; return m & (box(m) >= 7)
    B = Body(k); hand = np.zeros((200, 200), bool)
    for h in B.hands: hand[tuple(np.array(h).T)] = True
    keep = legs(k, how)[1]; c = rgb(B.bare); hair = on(B.bare) & (c[..., 0] > c[..., 1] + 14) & (c[..., 2] > c[..., 1] - 8) & ~on(master('bare', k))
    m = on(B.bare) & ((B.head & ~B.clothes) | hand | keep | hair)
    if k in UMBRELLA: m |= UMBRELLA[k] & on(B.bare)
    if k == '01': m |= on(B.bare) & ((yy < 84) | (xx < 84) & (yy < 99) | (xx < 71) & (yy < 118))
    # Single dots of cloth inside of it are hers too, such as her eyes.
    m |= box(m) >= 7; return m & (box(m) >= 7)


def own(k, how):
    """What gets put back over the painting afterwards, dot for dot. Thin strands of hair too, which the lock is too coarse for."""
    if k in NAME: return full(k) | (legs(k, how)[1] & on(Body(k).bare))
    F = Frame(k); return F.body | F.boots | (F.legs & ~F.knees() if how == 'knees' else F.legs)


def locks(k, how):
    """Both in one picture: no red where it may not change while painting, no green where hers goes back in."""
    m = np.zeros((200, 200, 4), np.uint8); m[:] = 255; m[lock(k, how), 0] = 0; m[own(k, how), 1] = 0; return big(m, (255, 255, 255))


def put_back(im, k, how, color=GRAY):
    """The painting, with her own dots over it."""
    g = guide(k, how, color); g[~own(k, how)] = 0; t = Image.new('RGBA', (1024, 1024)); t.paste(Image.fromarray(g).resize((1000, 1000), 0), (12, 12)); im = im.convert('RGBA'); im.alpha_composite(t); return im.convert('RGB')


def big(a, back=(0, 255, 0)):
    im = Image.new('RGBA', (200, 200), (*back, 255)); im.alpha_composite(Image.fromarray(a)); g = Image.new('RGB', (1024, 1024), back); g.paste(im.convert('RGB').resize((1000, 1000), 0), (12, 12)); return g


def spoken(o, k):
    if k in NAME: return o.words(k)
    # The same words as for the 16, with this frame's own pose, and what she has in her hands and on her feet.
    w = o.words('03'); a, z = w.split(POSES[NAME['03']]); shoes = 'no stockings and no shoes. Her feet are bare.'; assert shoes in a
    return a.replace(shoes, 'and no black sleeves. Her dark stockings and black boots stay exactly as they are.') + POSES9[k] + z


def words(o, k, how):
    w = spoken(o, k)
    if how == 'bare': return w
    end = 'exactly where her legs are already that color in <image1>' + (', and everything on her legs that is bare skin in <image1> stays bare skin.' if how == 'knees' else '.')
    return w.replace(' Her pose stays exactly', f' The cloth on her legs goes {end} Her pose stays exactly', 1)


def graph(first, sheet, text, seed, prefix, mask=None):
    g = {'1': ('UNETLoader', dict(unet_name='qwen_image_2.1_bf16.safetensors', weight_dtype='default')), '2': ('CLIPLoader', dict(clip_name='qwen3vl_8b_int8_convrot.safetensors', type='qwen_image', device='default')),
         '3': ('VAELoader', dict(vae_name='qwen_image_2.1_vae_bf16.safetensors')), '4': ('LoadImage', dict(image=first)), '5': ('LoadImage', dict(image=sheet)),
         '6': ('TextEncodeQwenImage21', {'clip': ['2', 0], 'vae': ['3', 0], 'prompt': text, 'negative_prompt': '', 'resolution': 1024, 'targets': 1, 'images.image_1': ['4', 0], 'images.image_2': ['5', 0]}),
         '10': ('QwenImage21Cache', dict(model=['1', 0], device='off', dtype='default')),
         '7': ('KSampler', dict(model=['10', 0], positive=['6', 0], negative=['6', 1], latent_image=['6', 2], seed=seed, steps=25, cfg=4, sampler_name='euler', scheduler='simple', denoise=1)),
         '8': ('VAEDecode', dict(samples=['7', 0], vae=['3', 0])), '9': ('SaveImage', dict(images=['8', 0], filename_prefix=prefix))}
    if mask: g |= {'11': ('LoadImageMask', dict(image=mask, channel='red')), '12': ('VAEEncode', dict(pixels=['4', 0], vae=['3', 0])), '13': ('SetLatentNoiseMask', dict(samples=['12', 0], mask=['11', 0]))}; g['7'][1]['latent_image'] = ['13', 0]
    return {n: {'class_type': c, 'inputs': v} for n, (c, v) in g.items()}


def paint(o, k, seed, how='knees', color=GRAY, plain=False):
    out = o.dir / 'Next' / 'Locked'; out.mkdir(parents=True, exist_ok=True); way = 'plain' if plain else 'locked'; n = f'{ALL[k]} {way} {seed}'
    if (out / f'{n}.png').exists(): print(f'{n}: there already', flush=True); return
    send(big(base(k) if plain else guide(k, how, color)), f'Locked {n}.png'); send(Image.open(o.dir / 'sheet.png').convert('RGB'), 'Outfit sheet.png')
    if not plain: send(locks(k, how), f'Locked {n} mask.png')
    i = ask('/prompt', {'prompt': graph(f'Locked {n}.png', 'Outfit sheet.png', spoken(o, k) if plain else words(o, k, how), seed, 'Lunaris/Locked', None if plain else f'Locked {n} mask.png')})['prompt_id']; t = time.time()
    while i not in (h := ask('/history/' + i)):
        # Out of memory can leave ComfyUI stuck without saying so. A picture takes about 2 and a half minutes.
        if time.time() - t > 900: raise SystemExit(f'{n}: nothing after 15 minutes. ComfyUI is probably stuck and has to be restarted. Then run this again: what is done stays')
        time.sleep(2)
    im = [x for q in h[i]['outputs'].values() for x in q.get('images', [])]
    if not im: raise RuntimeError(f"ComfyUI could not paint {ALL[k]}: {[m for m in h[i]['status']['messages'] if 'error' in m[0]]}"[:900])
    d = web.urlopen(COMFY + '/view?' + '&'.join(f'{a}={web.quote(im[0][b])}' for a, b in (('filename', 'filename'), ('subfolder', 'subfolder'), ('type', 'type')))).read()
    im = Image.open(io.BytesIO(d)); (im if plain else put_back(im, k, how, color)).save(out / f'{n}.png'); print(f'{n}: {time.time() - t:.0f} s', flush=True)


def folders(o, to, color=GRAY):
    """The same thing for ComfyUI itself (Lunaris 10): a folder of guides with their words, and one of locks, for each length."""
    for how, name in (('knees', 'to the knee'), ('bare', 'bare legs'), ('covered', 'covered legs')):
        for part, ks in (('', list(NAME if how == 'covered' else ALL)), (' test', ['03', '16', '13' if how == 'covered' else '21'])):
            a, b = Path(to) / f'Lunaris clothes, {name}{part}', Path(to) / f'Lunaris clothes, {name}{part}, locks'; a.mkdir(exist_ok=True); b.mkdir(exist_ok=True)
            for k in ks:
                n = ALL[k]; big(guide(k, how, color)).save(a / f'{n}.png'); locks(k, how).save(b / f'{n}.png')
                w = words(o, k, how); (a / f'{n}.txt').write_text(w[w.index('Her old clothes are gone'):w.index(' Keep her pose, face')], 'utf-8')
        print(name)


if __name__ == '__main__':
    if sys.argv[1:2] == ['folders']: folders(Outfit('Gold Coat'), sys.argv[2], tuple(int(v) for v in sys.argv[3].split(',')) if len(sys.argv) > 3 else GRAY); raise SystemExit
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); p.add_argument('outfit'); p.add_argument('poses', nargs='*'); p.add_argument('--seeds', nargs='+', type=int, default=[7001])
    p.add_argument('--plain', action='store_true'); p.add_argument('--legs', default='knees', choices=['knees', 'bare', 'covered']); p.add_argument('--color', default='190,187,197'); a = p.parse_args(); o = Outfit(a.outfit)
    for s in a.seeds:
        for k in a.poses or ALL: paint(o, k, s, a.legs, tuple(int(v) for v in a.color.split(',')), a.plain)
