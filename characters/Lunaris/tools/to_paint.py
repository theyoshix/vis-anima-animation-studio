"""The frames a new outfit of small Lunaris needs painted, ready for the Light table.

    python -B to_paint.py <folder that isn't there yet>

Everything else Nocturne shows has the same body as one of these. Which one is in CLOTHES, measured on 2026-12-31 by laying every body over the others.
It only reads the art."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
import recipe
from colors import even

R = recipe.read()
POSES = Path(R['finish']) / 'body' / 'barefoot'
# New bodies, that only an outfit with boots or socks to take off needs.
NEW = ['pulls', 'pop', 'drops', 'lifts', 'puts down', 'leans', 'one sock', 'other sock', 'holds']
# Which frame has the clothes for the ones that aren't painted, and what's different in them.
CLOTHES = [
    ('02 Hug 1', 'boots 1, socks 1, bare 1', 'Boots or socks on her legs'),
    ('03 Hug 2', 'boots 2, one off, socks 2, bare, bare 2', 'Boots or socks on her legs'),
    ('16 Kick', 'kick 0 to kick 5', 'The flying boot'),
    ('17 Pulls', 'pulls harder', 'Her hands and the boot, by a dot or two'),
    ('22 Leans', 'wiggles', 'Her toes'),
    ('25 Holds', 'stuffs', 'The sock'),
    ('01 Umbrella', 'sitting, kicks, toe wiggles and blinks, with the umbrella', 'Her legs, toes or face'),
    ('26 No umbrella', 'the same without it, and all 16 faces', 'Her legs, toes or face'),
    ('12 Stretch 1', 'rises, up, higher', 'All of her top, 1 to 3 dots up or down'),
    ('14 Stretch 3', 'leans, leans more (stretching)', 'All of her top, 1 dot'),
    ('13 Stretch 2', 'fists', 'Nothing'),
    ('15 Stretch 4', 'rubs, rubs down', 'Her hand and face'),
    ('10 Sleep', 'asleep, smiles, ear flick', 'Her face and ear'),
    ('11 Drowsy', 'yawns, yawns wide', 'Her face and hair. Yawns wide sits about a dot to the side'),
    ('04 to 09', 'hugging and kneeling', 'Her face'),
]


def body(act):
    o = np.zeros((200, 200, 4), np.uint8); s = R['sheets']['change']; sheet = np.asarray(Image.open(Path(R['root']) / s['file']).convert('RGBA')); x, y = s['at']; h = s['high']
    for part in (2, 14 + R['names']['act'].index(act), 10):
        p = sheet[part * h:(part + 1) * h]; m = p[..., 3] > 127; o[y:y + h, x:x + p.shape[1]][m] = p[m]
    return o


if __name__ == '__main__':
    if len(sys.argv) != 2: raise SystemExit(__doc__)
    to = Path(sys.argv[1])
    if to.exists(): raise SystemExit(f'{to} is there already')
    sets = [('1, every outfit', [(f.stem, even(f.stem[:2], np.asarray(Image.open(f).convert('RGBA')))) for f in sorted(POSES.glob('*.png'))]), ('2, only with boots or socks', [(f'{17 + i} {n.capitalize()}', body(n)) for i, n in enumerate(NEW)])]
    assert [len(l) for _, l in sets] == [17, 9]
    W = Image.new('RGB', (5 * 400, 6 * 420), (92, 104, 130)); d = ImageDraw.Draw(W); at = 0
    for name, l in sets:
        (to / name).mkdir(parents=True)
        for n, a in l:
            assert a.shape == (200, 200, 4) and set(np.unique(a[..., 3])) <= {0, 255}, n
            Image.fromarray(a).save(to / name / f'{n}.png'); p = Image.fromarray(a).resize((400, 400), 0); W.paste(p, (at % 5 * 400, at // 5 * 420 + 20), p); d.text((at % 5 * 400 + 8, at // 5 * 420 + 4), n, 'white', font_size=20); at += 1
    W.save(to / 'Overview.png')
    rows = '\n'.join(f'| {a} | {b} | {c} |' for a, b, c in CLOTHES)
    (to / 'Which clothes go where.md').write_text(f'''# Frames to paint

- **1, every outfit**: 17 frames. An outfit that's always barefoot needs nothing else
- **2, only with boots or socks**: 9 more, for taking them off and putting them on again

Her hair and skin have Nocturne's exact colors in all of them, so what's made from them has too.
They're barefoot in the first folder on purpose: boots and socks go on afterwards, from her own finished art.
Don't drop this whole folder on the Light table, or the overview gets painted too. Drop the folder inside it.

## Everything else gets its clothes from these

| Painted | Used for | What's different |
|---|---|---|
{rows}

**Without the umbrella:** 26 is how she sits once it's put away, with that hand on her lap. Hugging, kneeling and kicking start from it.
''', 'utf-8')
    print(at, 'frames in', to)
