"""Draws the plain bodies that somebody new can start from, in `poses`. `python scripts/poses.py`, and `--look file.png` for a large picture of all.

Everybody in Nocturne sits in the same place on 200 by 200 dots, so these do too: on row 147, between column 32 and 176 and row 4 and 198.
They have no hair, ears, tail or clothes, because an image model would give those to everybody. Nothing of Lunaris is in them.
"""
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

N, SEAT, SAFE = 200, 147, (32, 4, 176, 198)
LINE, NEAR, FAR, THING = (70, 78, 96), (172, 180, 194), (143, 152, 170), (120, 130, 150)
HERE = Path(__file__).resolve().parent.parent / 'poses'
Y, X = np.mgrid[0:N, 0:N] + .5


def limb(*p):
    """A rounded shape through points of (x, y, radius)."""
    m = np.zeros((N, N), bool)
    for (x, y, r), (u, v, s) in zip(p, p[1:] or p):
        d = (u - x) ** 2 + (v - y) ** 2; t = np.clip(((X - x) * (u - x) + (Y - y) * (v - y)) / d, 0, 1) if d else 0
        m |= np.hypot(X - x - t * (u - x), Y - y - t * (v - y)) <= r + t * (s - r)
    return m


def oval(x, y, a, b): return ((X - x) / a) ** 2 + ((Y - y) / b) ** 2 <= 1


def draw(parts):
    """Each part covers the ones before it, and has a line around it. So which arm is in front stays clear."""
    o = np.zeros((N, N, 4), np.uint8)
    for m, c in parts:
        q = np.pad(m, 1); inner = m & q[:-2, 1:-1] & q[2:, 1:-1] & q[1:-1, :-2] & q[1:-1, 2:]
        o[m] = (*LINE, 255); o[inner] = (*c, 255)
    return o


# ---- The body: a large head, as small mascots have
head = lambda x=97, y=70: (oval(x, y, 20, 21), NEAR)
torso = lambda top=(98, 99), hip=(102, 136): (limb((*top, 12), (*hip, 11)) | limb((top[0], top[1] - 9, 5), (*top, 8)), NEAR)
arm = lambda a, b, c, tone=NEAR: (limb((*a, 5.5), (*b, 5), (*c, 4.5)) | limb((*c, 5.5)), tone)
leg = lambda a, b, c, toe, tone=NEAR: (limb((*a, 9.5), (*b, 8), (*c, 5.5), (*toe, 4.5)), tone)
L, R = (88, 101), (109, 101)
REST = arm(R, (121, 120), (130, 141), FAR)
NEXT = leg((105, 137), (88, 139), (90, 178), (82, 187), FAR)
LEGS = [NEXT, leg((97, 137), (74, 138), (56, 170), (45, 174))]
KNEE = arm(L, (80, 117), (75, 130))
umbrella = [(limb((72, 34, 1.5), (72, 112, 1.5)), THING), ((oval(84, 36, 51, 27) & (Y < 36)) | limb((84, 7, 1.5), (84, 12, 1.5)), THING)]

SIT = [REST, torso(), *LEGS, head(), KNEE]
SHELTER = [REST, torso(), *LEGS, head(), *umbrella, arm(L, (78, 116), (72, 102))]
up = lambda a, b, tone=FAR: leg((105 + a, 137), (84 + b, 114), (77 + b, 138), (66 + b, 141), tone)
POSES = {
    'Sitting': [('01', 'Sitting', SIT), ('02', 'Eyes closed', SIT), ('03', 'Happy', SIT)],
    'Umbrella': [('04', 'Umbrella', SHELTER), ('05', 'Umbrella closed', SHELTER), ('06', 'Umbrella happy', SHELTER)],
    'Hug': [('07', 'Hug 1', [torso(), leg((106, 137), (86, 124), (74, 150), (64, 154), FAR), leg((98, 137), (76, 124), (60, 148), (49, 151)), head(95, 71), arm(R, (108, 120), (90, 129)), arm(L, (77, 112), (66, 121))]),
            ('08', 'Hug 2', [torso((97, 101)), up(0, 8), up(-7, -2, NEAR), head(92, 75), arm((106, 104), (100, 122), (78, 127)), arm((85, 104), (74, 117), (88, 125))])],
    'Kneel': [('09', 'Kneel', [(limb((102, 145, 9), (112, 154, 7), (134, 152, 5), (143, 149, 4)), FAR), torso((98, 103), (103, 141)), (limb((105, 144, 9.5), (82, 151, 8.5)), FAR), (limb((98, 145, 9.5), (72, 151, 8.5)), NEAR), head(97, 74), arm((109, 105), (110, 125), (94, 139), FAR), arm((88, 105), (80, 122), (77, 139))])],
    'Kick': [('10', 'Kick', [REST, torso(), NEXT, leg((97, 137), (73, 128), (48, 114), (42, 105)), head(), KNEE])],
    'Lying': [('11', 'Sleep', [leg((92, 134), (66, 138), (44, 141), (36, 141), FAR), (limb((130, 128, 12), (94, 133, 11.5)), NEAR), leg((92, 133), (68, 127), (46, 137), (37, 140)), (oval(151, 120, 21, 20), NEAR), arm((126, 130), (132, 140), (148, 141))]),
              ('12', 'Drowsy', [leg((92, 134), (66, 138), (44, 141), (36, 141), FAR), (limb((126, 117, 12), (94, 133, 11.5)), NEAR), leg((92, 133), (68, 127), (46, 137), (37, 140)), (oval(137, 89, 20, 21), NEAR), arm((126, 118), (128, 140), (144, 141))])],
    'Stretch': [('13', 'Stretch', [torso(), *LEGS, arm(R, (124, 84), (130, 58), FAR), arm(L, (72, 84), (64, 58)), head(97, 72)]),
                ('14', 'Stretch more', [torso((96, 99)), *LEGS, arm((107, 99), (122, 78), (124, 50), FAR), arm((86, 102), (67, 94), (52, 78)), head(92, 74)])],
}
STEPS = {'Sitting': [('01', 1800), ('02', 120), ('01', 1400), ('03', 900)], 'Umbrella': [('04', 1800), ('05', 120), ('04', 1400), ('06', 900)], 'Hug': [('01', 1100), ('07', 90), ('08', 1500), ('07', 90)], 'Kneel': [('01', 1100), ('09', 1500)], 'Kick': [('01', 1100), ('10', 500)], 'Lying': [('11', 1500), ('12', 900)], 'Stretch': [('01', 500), ('13', 1400), ('14', 1400)]}


def main():
    done = [(k, n, draw(p)) for g in POSES.values() for k, n, p in g]
    for k, n, a in done:
        y, x = np.nonzero(a[..., 3])
        if x.min() < SAFE[0] or x.max() >= SAFE[2] or y.min() < SAFE[1] or y.max() >= SAFE[3]: raise SystemExit(f'{k} {n} is outside of where everything has to be: {x.min()} to {x.max()}, {y.min()} to {y.max()}')
    if '--look' in sys.argv:
        s, w = 2, 5; o = Image.new('RGB', (w * N * s, -(-len(done) // w) * N * s), (236, 240, 246)); d = ImageDraw.Draw(o)
        for i, (k, n, a) in enumerate(done):
            x, y = i % w * N * s, i // w * N * s; q = Image.fromarray(a).resize((N * s, N * s), 0); o.paste(q, (x, y), q)
            d.rectangle([x + SAFE[0] * s, y + SAFE[1] * s, x + SAFE[2] * s, y + SAFE[3] * s], outline=(150, 190, 215)); d.line([x, y + SEAT * s, x + N * s, y + SEAT * s], fill=(235, 90, 110), width=2); d.text((x + 8, y + 6), f'{k} {n}', fill=(40, 50, 66), font_size=20)
        o.save(sys.argv[sys.argv.index('--look') + 1]); return
    to = HERE / 'Sitting/Frames'; to.mkdir(parents=True, exist_ok=True)
    for f in to.glob('*.png'): f.unlink()
    for k, n, a in done: Image.fromarray(a).save(to / f'{k} {n}.png')
    # Each has to play by itself, so the frames that another scene has are left out there.
    own = {g: {k for k, _, _ in l} for g, l in POSES.items()}
    scenes = [{'name': g, 'frames': [{'key': k, 'name': n} for k, n, _ in l], 'steps': [s for s in STEPS[g] if s[0] in own[g] | own['Sitting']]} for g, l in POSES.items()]
    (HERE / 'Sitting/set.json').write_text(json.dumps({'name': 'Sitting', 'own': 'Usual', 'dots': N, 'finish': 'general', 'scenes': scenes}, indent=1) + '\n', 'utf-8', newline='\n')


main()
