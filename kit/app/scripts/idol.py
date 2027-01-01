"""Cuts Lunaris in her stage outfits into the parts that move: src/luna/lunaris-<outfit>.webp, which src/theater/idol.ts puts together.

    python -X utf8 scripts/idol.py [folder with the pictures]

A picture is square, on flat green, and drawn in 256 by 256 dots however large it is. Star is `Lunaris Idol A.jpg` and Candy `Lunaris Idol B.jpg`,
and -3 to -6 are the same with her hand to the left and to the right, jumping, with her arm up and landing. -8 is her face with
her eyes smiling, from either. A second try has (2) after its
name and is used instead. What's missing is made up from the first one. Only what moves is taken from the others, so the rest of her doesn't
flicker. Every outfit has to be in the same pose, because the faces are drawn here once for all of them.

The parts are below each other: her tail, all of her above the waist but the arm that waves, that arm, the microphone, eyes shut, eyes smiling,
mouth shut, mouth half open, her legs, her skirt, both of them jumping, above the waist with her hand to the left, to the right and with her arm
up, her legs and skirt when she lands, and her legs three more times to dance with: -10 with her foot down, -11 kicking and -12 with the other one
out. -9 is a landing with her feet together, which is used instead of -7. Those four only give her legs: her skirt stays the one she has.
In candy -9 is a curtsy, and to dance with there's -12 with her foot down, -10 with her heel out, -13 pointing her toes and -14 on the way there."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent.parent
FROM = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent / 'art/Lunaris Pixel'
DOTS, BOX, NECK, WAIST = 256, (58, 8, 210, 250), 66, 112
# The tail that's in one piece is used for both. In candy it's 20 dots higher, behind her hand.
OUTFITS = {'star': {'letter': 'A', 'wave': True, 'tail': (0, 0), 'steps': (10, 11, 12)}, 'candy': {'letter': 'B', 'wave': False, 'tail': (1, -20), 'steps': (12, 10, 13, 14, 9)}}
SKIN, LINE, RED, TONGUE = (221, 139, 90), (84, 34, 36), (150, 48, 52), (216, 100, 92)


def dots(path, slip=0):
    pic = Image.open(path).convert('RGB')
    n = pic.width // DOTS
    a = np.asarray(pic.resize((DOTS * n, DOTS * n), Image.LANCZOS) if pic.width % DOTS else pic).astype(float).reshape(DOTS, n, DOTS, n, 3)
    if slip:
        a = np.roll(a.reshape(DOTS * n, DOTS * n, 3), -slip * n // 4, 0).reshape(DOTS, n, DOTS, n, 3)
    # Only the middle of each dot: the edges are where they run into each other.
    k = max(1, n // 4) if n > 1 else 0
    a = a[:, k:n - k, :, k:n - k].mean((1, 3))
    most = np.maximum(a[..., 0], a[..., 2])
    solid = a[..., 1] - most <= 60
    a[..., 1] = np.minimum(a[..., 1], most)  # nothing she wears is green, so what's green is the background shining through
    return np.dstack([a, solid * 255]).round().astype(np.uint8)


def only(a, mask):
    out = a.copy()
    out[~mask] = 0
    return out


def face(spots, clear):
    out = np.zeros((DOTS, DOTS, 4), np.uint8)
    for x0, y0, x1, y1 in clear:
        out[y0:y1 + 1, x0:x1 + 1] = (*SKIN, 255)
    for color, at in spots:
        for x, y in at:
            out[y, x] = (*color, 255)
    return out


EYES = [(110, 43, 117, 50), (127, 41, 136, 49)]
MOUTH = [(119, 55, 127, 61)]
SHUT = [(LINE, [(110, 47), (111, 48), (112, 49), (113, 49), (114, 49), (115, 49), (116, 48), (117, 47), (128, 46), (129, 47), (130, 48), (131, 48), (132, 48), (133, 48), (134, 47), (135, 46), (109, 46), (136, 45)])]
SMILE = [(LINE, [(110, 49), (111, 48), (112, 47), (113, 46), (114, 46), (115, 47), (116, 48), (117, 49), (113, 47), (114, 47), (128, 48), (129, 47), (130, 46), (131, 45), (132, 45), (133, 46), (134, 47), (135, 48), (131, 46), (132, 46)])]
CLOSED = [(LINE, [(120, 57), (121, 58), (122, 58), (123, 58), (124, 58), (125, 58), (126, 57)])]
HALF = [(LINE, [(120, 56), (121, 56), (122, 56), (123, 56), (124, 56), (125, 56), (126, 56), (121, 57), (125, 57)]), (RED, [(122, 57), (123, 57), (124, 57)]), (TONGUE, [(122, 58), (123, 58), (124, 58)])]

y, x = np.mgrid[:DOTS, :DOTS]


def frame(letter, k, slip=0):
    name = f"Lunaris Idol {letter}{f'-{k}' if k > 1 else ''}"
    file = next((f for f in (FROM / f'{name} (2).jpg', FROM / f'{name}.jpg') if f.exists()), FROM / f'{name}.jpg')
    if k == 1 and not file.exists():
        file = FROM / 'Stage/Candy 1K.jpg'
    return dots(file, slip) if file.exists() else None


def splice(base, new):
    """The new one, but the old dots wherever it only differs by what saving it as a JPEG did."""
    same = (np.abs(base[..., :3].astype(int) - new[..., :3]).sum(2) < 70) & (base[..., 3] == new[..., 3])
    # A lone dot that's different is noise too.
    around = sum(np.roll(~same, (i, j), (0, 1)).astype(int) for i in (-1, 0, 1) for j in (-1, 0, 1))
    return np.where((same | (around < 3))[..., None], base, new)


def down(a, n=1):
    out = np.roll(a, n, 0)
    if n > 0:
        out[:n] = 0
    return out


whole = frame('A', 1)
tan = whole[..., :3].astype(int)
tail_at = (whole[..., 3] > 0) & (x >= 148) & (y >= 97) & (y <= 158) & ((x >= 167) | (y >= 146)) & ~((x < 157) & (tan[..., 2] > 75)) & ~((x < 172) & (y < 107))
tail = only(whole, tail_at)


def brown(a):
    """What could be her tail. Skin's outlines are redder, and those of her ribbons more purple."""
    r, g, b = (a[..., i].astype(int) for i in range(3))
    found = (a[..., 3] > 0) & (r < 118) & (b < 82) & (r - g < 52) & (b - g < 14)
    # Lighter dots in the middle of it are its shine.
    for _ in range(3):
        around = sum(np.roll(found, (i, j), (0, 1)).astype(int) for i in (-1, 0, 1) for j in (-1, 0, 1)) - found
        found = found | ((a[..., 3] > 0) & (around >= 5) & (r < 165) & (r - g < 75))
    return found


def grown(mask, n):
    return np.any([np.roll(mask, (i, j), (0, 1)) for i in range(-n, n + 1) for j in range(-n, n + 1)], 0)


def tailless(a, star):
    """Without her tail, which is a part of its own. In candy it's higher, except where she jumps."""
    if star:
        dark = (a[..., :3].max(2) < 110) & (a[..., 2] < 75) & (x >= 152)
        return only(a, ~(tail_at | (grown(tail_at, 1) & dark)))
    near = grown(np.roll(tail_at, (-20, 1), (0, 1)), 3) & (x >= 163) & ((x >= 172) | (y >= 126))
    return only(a, ~(near & brown(a)))


def hem(a, deep):
    """Where her skirt ends in every column when her thighs go off to the sides: below the last of the white it's trimmed with."""
    r, g, b = (a[..., i].astype(int) for i in range(3))
    trim = (a[..., 3] > 0) & (np.minimum(np.minimum(r, g), b) > 95) & (r - b < 60) & (b > 120) & (y >= 130) & (y <= deep)
    ends = np.where(trim.any(0), DOTS - trim[::-1].argmax(0), 0)
    return np.array([np.median([e for e in ends[max(0, c - 2):c + 3] if e] or [149]) for c in range(DOTS)]).astype(int) + 1


def steps(pic, a, skirt, mix=True):
    """Only her legs from another picture, in the colors of the first one, going on under the skirt she already has.
    `mix` takes dots that are nearly the same from the first one, which isn't for legs that are somewhere else."""
    both = (pic[..., 3] > 0) & (a[..., 3] > 0) & (y < WAIST) & (np.abs(pic[..., :3].astype(int) - a[..., :3]).sum(2) < 70)
    off = [(a[..., i][both].astype(float) - pic[..., i][both]).mean() for i in range(3)]
    fixed = pic.copy()
    fixed[..., :3] = np.clip(pic[..., :3] + np.array(off), 0, 255).round()
    fixed = splice(a, fixed) if mix else fixed
    # Its outlines are nearly black, and hers are a dark purple.
    def edge(p):
        inside = p[..., 3] > 0
        return inside & ~np.all([np.roll(inside, s, (0, 1)) for s in ((0, 1), (0, -1), (1, 0), (-1, 0))], 0) & (y > 160) & (p[..., :3].max(2) < 75)
    new = edge(fixed) & (np.abs(fixed[..., :3].astype(int) - a[..., :3]).sum(2) + 999 * (a[..., 3] == 0) > 0)
    tone = np.median(a[edge(a)][:, :3], 0)
    fixed[new, :3] = np.maximum(fixed[new, :3], tone).round()
    # Between her laces there's some of the green that was behind her.
    if letter == 'B':
        r, g, b = (fixed[..., i].astype(int) for i in range(3))
        lace = (y > 190) & (a[..., 3] > 0) & (a[..., :3].max(2) < 130) & (a[..., 0] > a[..., 1].astype(int) + 25)
        fixed[(y > 190) & (fixed[..., 3] > 0) & (g > b + 6) & (g > r - 25) & (r < 150) & (g > 58), :3] = np.median(a[lace][:, :3], 0).round()
    # In candy her stockings are as white as what her skirt's trimmed with, so that ends where the skirt she has does, give or take a few dots.
    hang = only(skirt, y < 160)[..., 3] > 0
    ends = np.where(hang.any(0), DOTS - hang[::-1].argmax(0), 150)
    legs = only(fixed, (y >= (ends if letter == 'B' else hem(fixed, 157))) & (y >= 146) & ~(tail_at | (grown(tail_at, 1) & (x >= 152) & brown(fixed))))
    if letter == 'B':  # The ribbons hang from the skirt she has.
        legs = only(legs, ~(grown(skirt[..., 3] > 0, 2) & (y < 174) & ((x <= 98) | (x >= 156))) & ~((y < 172) & (x >= 158)) & ~((y < 172) & (x <= 97)))
    # What's left of the other skirt has nothing below it.
    for col in range(DOTS):
        rows = np.flatnonzero(legs[:, col, 3])
        if len(rows) and rows[0] < 162:
            solid = rows[0]
            while solid < (ends[col] + 4 if letter == 'B' else 175) and legs[solid, col, 3] and min(legs[solid, col, :3]) > 95 and legs[solid, col, 2] > 120:
                legs[solid, col] = 0
                solid += 1
            if legs[solid, col, 3] and not legs[solid:solid + 4, col, 3].all():
                legs[solid:solid + 4, col] = 0
                continue
            # And her thighs go up behind the one that's drawn over them.
            red, green, blue = (int(v) for v in legs[min(solid + 1, DOTS - 1), col, :3])
            if legs[solid, col, 3] and skirt[:, col, 3].any() and red - max(green, blue) > 25 and green >= blue - 6:
                legs[max(0, solid - 9):solid, col] = legs[min(solid + 1, DOTS - 1), col] if legs[min(solid + 1, DOTS - 1), col, 3] else legs[solid, col]
    if letter == 'B':
        near = sum(np.roll(legs[..., 3] > 0, (i, j), (0, 1)).astype(int) for i in (-1, 0, 1) for j in (-1, 0, 1)) - 1
        legs = only(legs, (near >= 2) & ~((y < 178) & (x >= 158)))
        for col in range(DOTS):
            rows = np.flatnonzero(legs[:, col, 3])
            if len(rows) and rows[0] < 160:
                end = rows[0]
                while end < DOTS and legs[end, col, 3]:
                    end += 1
                run = legs[rows[0]:end, col, :3].astype(int)
                if end - rows[0] < 6 and not ((run[:, 0] - run[:, 2] > 60) & (run[:, 0] > 150)).any():
                    legs[rows[0]:end, col] = 0
    return legs


# Her eyes smiling are from the picture of that, which there's one of for all outfits.
for letter in 'AB':
    glad = frame(letter, 8)
    if glad is not None:
        plain = frame(letter, 1)
        changed = (np.abs(glad[..., :3].astype(int) - plain[..., :3]).sum(2) > 24) & (x >= 109) & (x <= 137) & (y >= 40) & (y <= 54)
        happy = only(glad, changed)
        break
else:
    happy = face(SMILE, EYES)

for name, how in OUTFITS.items():
    star, letter = name == 'star', how['letter']
    a = frame(letter, 1)
    mic = (a[..., 3] > 0) & (y >= 55) & (y < NECK + 3) & ((x <= 99) | ((x - 103) ** 2 + (y - 61) ** 2 <= 44) | ((x <= 100) & (y >= 64)))
    wave = (y >= 50) & (y <= 104) & (x >= 160) & ((x >= 168) | (y >= 74)) if how['wave'] else np.zeros((DOTS, DOTS), bool)
    lift = frame(letter, 6)
    # In candy her hand's in front of her skirt and her tail, so those are from where her arm's up.
    lower = a if star or lift is None else lift
    moved = tail if star else np.roll(tail, how['tail'][::-1], (0, 1))
    if not star and lift is not None:
        own = grown(moved[..., 3] > 0, 3) & (x >= 165) & ((x >= 172) | (y >= 126)) & brown(lift)
        moved = np.where(own[..., None], lift, only(moved, x < 167))

    def above(pic, arm=True):
        bare = tailless(pic, star)
        rest = only(bare, ~mic & (y < WAIST) & ~(wave & (not arm)))
        # Her hair goes on behind the microphone.
        for row in range(55, NECK + 3):
            for col in range(104, 110):
                if mic[row, col]:
                    rest[row, col] = a[50 + (row - 55) % 5, col]
        if not star and lift is not None:
            # An arm that hangs down goes on in front of her skirt.
            hand = (y >= WAIST) & (x >= 148) & (bare[..., 3] > 0) & (np.abs(pic[..., :3].astype(int) - lift[..., :3]).sum(2) > 60)
            count = sum(np.roll(hand, (i, j), (0, 1)).astype(int) for i in (-1, 0, 1) for j in (-1, 0, 1)) - hand
            hand = (hand & (count >= 2)) | ((count >= 5) & (y >= WAIST) & (pic[..., 3] > 0))
            rest[hand] = pic[hand]
        return rest

    legs = only(tailless(lower, star), y >= WAIST)
    # Her skirt's apart from her legs, so she can sink into her knees with it coming down over them. In every column it ends where her skin starts.
    r, g, b = (legs[..., i].astype(int) for i in range(3))
    skin = (legs[..., 3] > 0) & (r > 150) & (r - g > 45) & (g - b > 15) & (g - b < 75) & (y >= 146) & (y < 166) & (x >= 100) & (x <= 146)
    skirt_at = y < np.where(skin.any(0), skin.argmax(0), 155)
    if not star:  # and the ribbons hang from it
        skirt_at |= (y < 174) & ((x <= 95) | (x >= 150))
    skirt, legs = only(legs, skirt_at), only(legs, ~skirt_at)

    jump = frame(letter, 5)
    if jump is None:
        jump = np.where(skirt[..., 3:] > 0, skirt, legs)
    else:
        jump = splice(a, jump) if star else jump
        jump = only(jump, (y >= WAIST) & ~((grown(tail_at, 2) if not star else tail_at) & (x >= 160) & brown(jump)))
        jump = only(tailless(jump, True), y >= WAIST) if star else jump

    # With her arm somewhere else, all of her above the waist, because her hair falls differently behind it.
    others = [frame(letter, k) for k in (3, 4, 6)]
    others = [above(a if p is None else np.where((x >= 125)[..., None], splice(a, p), a)) for p in others]

    land = frame(letter, 7)
    if land is None:
        land_legs, land_skirt = legs, skirt
    elif star:
        r, g, b = (land[..., i].astype(int) for i in range(3))
        land = only(land, (y >= WAIST) & ~((x >= 157) & (y <= 152) & ~((x < 168) & (y < 140)) & ~((x < 163) & (y < 144)) & (r < 118) & (b < 82) & (r - g < 75)))
        ends = hem(land, 157)
        land_legs, land_skirt = only(land, y >= ends), only(land, y < ends)
    else:
        # Her hand and tail are in the way at the right, and all of her is a dot lower.
        land = only(land, (y > WAIST) & ~((x > 149 + (y - 108) * 0.86) & (y < 127)) & ~((x >= 168) & (y < 141)) & ~((x >= 165) & (y < 144) & brown(land)))
        deep = np.where((x < 98) | (x > 138), 149, 157)
        deep = np.where(x > 158, 140, deep)
        ends = np.where(x[0] < 80, 140, np.where(x[0] > 167, 0, hem(land, deep)))
        land_legs, land_skirt = only(land, y >= ends), down(only(land, y < ends), -1)
    soft = frame(letter, 9)
    if soft is not None:
        land_legs, land_skirt = steps(soft, a, skirt, star), skirt
    more = [legs if p is None else steps(p, a, skirt, star or k != 9) for k, p in ((k, frame(letter, k)) for k in how['steps'])]
    parts = [moved, above(a, False), only(a, wave & (a[..., 3] > 0) & ~tail_at), only(a, mic), face(SHUT, EYES), happy, face(CLOSED, MOUTH), face(HALF, MOUTH), legs, skirt, jump, *others, land_legs, land_skirt, *more]
    left, top, right, bottom = BOX
    out = np.vstack([p[top:bottom, left:right] for p in parts])
    file = HERE / f'src/luna/lunaris-{name}.webp'
    Image.fromarray(out).save(file, lossless=True, quality=100, method=6)
    print(name, out.shape, file.stat().st_size)
