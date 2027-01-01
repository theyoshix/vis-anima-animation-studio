"""Finishes the 9 frames of taking off her boots and socks, and tidies legs that got stockings or boots. The parts of those frames are masters: see acts.py next to the outfit scripts."""


def frame_of(scripts, name, path=None):
    """`17` for a picture called `17 Pulls roll1`, or made from that frame."""
    import re
    from pathlib import Path
    for n in (path and Path(path).stem, name):
        for f in (Path(scripts) / 'acts').glob('* parts.png'):
            full = f.stem[:-6]
            if n and re.match(re.escape(full).replace(r'\ ', '[ _]') + r'(?![0-9a-z])', n, re.I): return full[:2]
    return None


def finish(b, o, F, a, colors):
    """`a` is the painting, lined up. `o` knows what the outfit is made of, `F` is the frame's parts, `colors` are the ones the clothes have in the other poses."""
    np = b.np; on, rgb, box, art = b.on, b.rgb, b.box, F.art; M = o.sort(a); says = []; O = np.zeros((200, 200, 4), np.uint8)
    cloth = np.zeros((200, 200), bool)
    for g in b.pieces((M >= 0) & on(a)):
        if len(g) >= 12: cloth[tuple(np.array(g).T)] = True
    # Skin, hair, socks and boots that were painted: they come from the frame instead. A dark dot is cloth if cloth is what's around it.
    c = rgb(a); warm = on(a) & (c[..., 0] > c[..., 1] + 12) & (M < 0)
    cloth |= on(a) & ~warm & (M < 0) & (box(cloth, 2) >= 9); cloth |= on(a) & (box(cloth) >= 6)
    old = F.boots | F.body
    # Always hers, in front of everything: her hands, face, hair, tail, boots and the sock she holds. Her legs, wherever no cloth was painted over them.
    same = np.abs(c - rgb(art)).max(2) < 30; same = box(same & F.legs) >= 5
    legs = (F.legs | F.neck) & (same | ~(cloth & (box(cloth) >= 5))); mine = old | legs
    new = cloth & ~mine
    # Cloth that ended up as a speck somewhere else, and gaps where her old clothes were.
    for g in b.pieces(new):
        if len(g) < 6: new[tuple(np.array(g).T)] = False
    O[new] = a[new]; m = new & (a[..., :3].max(2) >= 52)
    if m.any() and len(colors): d = np.argmin(((rgb(a)[m][:, None] - colors) ** 2).sum(2), 1); O[m, :3] = colors[d]
    O[new & (a[..., :3].max(2) < 52), :3] = b.OUT
    # Outlines of her hair that the painting left alone.
    rim = F.clothes & on(a) & ~new & (np.abs(c - rgb(art)).max(2) < 14) & (box(F.body) > 0); mine |= rim
    O[mine] = art[mine]
    gap = ~on(O) & F.clothes & on(a); near = (box(new, 2) > 0) & gap; O[near] = (*b.OUT, 255)
    # Small holes inside of her.
    for g in b.pieces(~on(O)):
        q = tuple(np.array(g).T)
        if len(g) <= 8 and on(a)[q].all(): fill(np, O, g)
    # One dark line around the clothes, as on every other frame. It goes where a line was painted, and next to the cloth where there wasn't one.
    o = on(O); side = lambda m: np.pad(m, 1)[:-2, 1:-1] | np.pad(m, 1)[2:, 1:-1] | np.pad(m, 1)[1:-1, :-2] | np.pad(m, 1)[1:-1, 2:]
    away = np.pad(~o, 1, constant_values=True); edge = new & o & (away[:-2, 1:-1] | away[2:, 1:-1] | away[1:-1, :-2] | away[1:-1, 2:])
    # The middle of the cloth next to each dot of the edge.
    v = O[..., :3].max(2).astype(float); core = new & o & ~edge; n = box(core, 2); t = np.zeros((200, 200))
    for j, i in np.argwhere(edge): m = core[max(0, j - 2):j + 3, max(0, i - 2):i + 3]; t[j, i] = v[max(0, j - 2):j + 3, max(0, i - 2):i + 3][m].mean() if m.any() else 0
    line = edge & ((v < t * .82) | (n == 0)); O[line] = (*b.OUT, 255); add = side(edge & ~line) & ~o; O[add] = (*b.OUT, 255)
    left = int((F.clothes & ~on(O) & on(a) & ~warm).sum())
    if left > 60: says.append(f'{left} dots of her usual clothes had nothing new painted over them')
    if (new & F.clothes).sum() < F.clothes.sum() * .5: says.append('Hardly any new clothes were painted')
    return O, says


def fill(np, a, dots):
    """Gives dots the color that's most common next to them, from the outside in."""
    left = [tuple(p) for p in dots]
    for _ in range(12):
        if not left: return
        todo, wait = [], []
        for y, x in left:
            v = [tuple(int(t) for t in a[j, i]) for j in range(max(0, y - 1), min(200, y + 2)) for i in range(max(0, x - 1), min(200, x + 2)) if a[j, i, 3] and (j, i) not in left and a[j, i, :3].max() >= 40]
            (todo if v else wait).append(((y, x), max(set(v), key=v.count) if v else None))
        if not todo: return
        for p, c in todo: a[p] = c
        left = [p for p, _ in wait]


def knee(b, a, k):
    """In the kick, her other knee shows above the raised leg. If the clothes cover that thigh they cover the knee as well, and paintings tend to forget it."""
    if k != '16': return a
    np = b.np; c = b.rgb(a); skin = lambda c: (c[..., 0] > c[..., 1] + 30) & (c[..., 1] > c[..., 2] + 4) & (c[..., 1] < c[..., 0] * .72)
    thigh = (b.xx >= 87) & (b.xx <= 94) & (b.yy >= 117) & (b.yy <= 121) & b.on(a); was = b.rgb(b.master('bare', k)); it = b.on(b.master('bare', k)) & (b.yy >= 106) & (b.yy <= 110) & (b.xx >= 70) & (b.xx <= 86)
    if not thigh.any() or skin(c)[thigh].mean() > .3: return a
    # Only what's leg now: the coat may hang over it.
    leg = it & b.on(a) & (skin(c) | (np.abs(c - was).max(2) < 40) | (b.bright(a) < 80)); o = a.copy(); v = [tuple(int(x) for x in p) for p in a[thigh & (b.bright(a) > 60)]]
    if not v: return a
    o[leg & (was[..., 0] >= 130)] = max(set(v), key=v.count); o[leg & (was[..., 0] < 130)] = (*b.OUT, 255); return o


def patched(b, a, B, k):
    """In stockings or boots there's no bare skin left between them and the hem: bits that the outfit scripts missed get the color next to them."""
    np = b.np; c = b.rgb(a); hand = np.zeros((200, 200), bool)
    for h in B.hands: hand[tuple(np.array(h).T)] = True
    skin = b.on(a) & (c[..., 0] > 115) & (c[..., 0] > c[..., 1] + 45) & (c[..., 0] > c[..., 2] + 50) & (c[..., 1] < c[..., 2] + 58) & (b.box(hand, 2) == 0) & ~B.head & (b.yy >= 92) & (b.xx < 134)
    # All of a bit goes, or what's left of it would color the rest.
    leg = b.box((B.legs >= 0) | b.on(b.master('bare', k)), 2) > 0; o = a.copy()
    for g in b.pieces(skin):
        # A thin rim is one of those however long it is. Her thighs above the stockings are wider, and stay.
        q = tuple(np.array(g).T); m = np.zeros((200, 200), bool); m[q] = True
        if (len(g) <= 60 or (b.box(m)[q] >= 9).mean() < .12) and leg[q].mean() >= .5: fill(np, o, g)
    return o
