"""Finds what an outfit is made of in its paintings: the colors that aren't hers, put together by hue. For the outfit scripts, which need them in outfit.json.

The lists of the Gold Coat and the Raincoat were written by hand. This is for an outfit nobody has written one for."""


def find(b, seen):
    """`seen` is a list of poses and their painted dots, lined up. Gives everything outfit.json needs."""
    np = b.np; new = []; skin = 0; legs = 0
    for k, a in seen:
        B = b.Body(k); c, was = b.rgb(a), b.rgb(B.bare); both = b.on(a) & b.on(B.bare)
        r, g, bl = was[..., 0], was[..., 1], was[..., 2]; her = b.on(B.bare) & (((r > 110) & (r > g + 25) & (r > bl + 20)) | ((r > 45) & (r > g + 14) & (bl > g - 8)))
        L = b.lab(c); hers = b.lab(b.shades(was[her], 24)); far = np.min([b.apart(L, q) for q in hers], 0)
        m = b.on(a) & ~(both & (np.abs(c - was).max(2) < 45)) & (b.bright(a) >= 52) & (far > .045)
        # Only where there's more of it: not the soft dots along an edge.
        m &= b.box(m) >= 5; new.append(c[m])
        # How much of her bare legs still shows.
        leg = (B.legs >= 0) & b.on(B.bare); skin += int((leg & b.on(a) & (c[..., 0] > 140) & (c[..., 0] > c[..., 1] + 35) & (c[..., 0] > c[..., 2] + 45) & (far < .06)).sum()); legs += int(leg.sum())
    c = np.concatenate(new)
    if len(c) < 200: raise SystemExit("There are no new clothes in these pictures")
    c = b.shades(c, 24); L = b.lab(c); n = np.bincount(np.argmin([((np.concatenate(new) - q) ** 2).sum(1) for q in c], 0), minlength=len(c)); left = [i for i in np.argsort(-n) if n[i] >= max(20, n.sum() * .004)]
    chroma, hue = np.hypot(L[:, 1], L[:, 2]), np.arctan2(L[:, 2], L[:, 1])
    def same(i, j):
        gray = chroma[[i, j]] < .03
        if gray.all(): return (L[i, 0] > .9) == (L[j, 0] > .9)
        return not gray.any() and abs((hue[i] - hue[j] + np.pi) % (2 * np.pi) - np.pi) < .4
    groups = []
    for i in left:
        g = next((g for g in groups if same(g[0], i)), None)
        if g is None: groups.append([i])
        else: g.append(i)
    return {'words': '', 'shoes': False, 'covered': bool(skin < legs * .12), 'wear': {'legs': 'bare', 'shoes': 'none'},
            'materials': {f'color {i + 1}': {'colors': [[int(v) for v in c[j]] for j in g], 'shades': int(min(6, max(3, len(g) + 1)))} for i, g in enumerate(groups)}}
