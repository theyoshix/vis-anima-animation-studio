"""Finishes a painting that kept her exactly where she was, as Google does: dot by dot against the frame it was made from, the way her own art was made.

The outfit scripts tell clothes from her by color. They cope with paintings that moved her, but lose clothes in the color of her skin or hair, and parts of green ones.
Here nothing depends on the colors of the clothes. What's the same as in the frame is the frame's, and everything else is what was painted.
Tried on 2026-12-31 with all of her frames in 8 colors, with bare and covered legs: tools/try_colors.py does that again."""
from types import SimpleNamespace
import numpy as np
from colors import hers
from fullsize import cloth as usual


def far(a, base): return np.where((a[..., 3] > 0) & (base[..., 3] > 0), np.abs(a[..., :3].astype(int) - base[..., :3]).max(2), 999)


class Frame:
    """What has to be known about a frame. `B` is a pose's `Body`, or one of the 9 from acts.py."""
    def __init__(s, b, k, B, base):
        s.k, s.B, s.base = k, B, base; s.lying = k in b.LYING; none = np.zeros((200, 200), bool); s.head = none; s.kept = none; s.pose = k in b.NAME
        lying = s.lying
        if s.pose:
            own = none.copy(); s.head = B.head.astype(bool)          # as numbers, a mask would pick rows instead of dots
            for h in B.hands: own[tuple(np.array(h).T)] = True
            # The same dots as `bare` in the outfit scripts: the map of her legs leaves out some of their edge, and the foot she stands on in the kick.
            c = base[..., :3].astype(int); zone = (b.box(B.legs >= 0, 3) > 0) | ((k == '16') & (b.xx < 80) & (b.yy >= 124))
            s.legs = (base[..., 3] > 0) & zone & (c[..., 0] > c[..., 1] + 20) & (c[..., 0] > c[..., 2] + 8) & (b.box(own) == 0) & (~B.head | lying)
            s.own = own | ((B.head | ((b.xx >= 134) & (not lying))) & hers(base) & ~s.legs)
            # Her umbrella is as black as her clothes, but it isn't one of them.
            if k == '01': s.kept = (base[..., 3] > 0) & (b.yy < 100) & (b.xx < 88)
            if k in ('12', '13', '14', '15'): s.kept = (base[..., 3] > 0) & (b.xx > 148)
        else: s.legs, s.head, s.kept = B.legs, b.yy < 84, B.boots; s.own = B.body & (hers(base) | s.head)
        s.feet = s.legs & (b.on(b.master('boots', k)) if s.pose else s.legs)


def fits(a, F): return bool((far(a, F.base) < 45)[F.own].mean() >= .97)


def cloth(b, a, F):
    """The picture with everything of hers from the frame, and which dots were painted."""
    base = F.base; d = far(a, base); o = b.settled(a, base); same = (d < 45) & hers(base)
    # Where cloth covers her legs, a dot of it can happen to have the color of the skin that was there. Then the rest of her leg isn't there either.
    bare = b.box((d < 30) & F.legs, 3) >= .8 * np.maximum(b.box(F.legs, 3), 1)
    same &= (b.box(same) >= 4) & (~F.legs | bare); cover = F.legs & ~bare; o[cover] = a[cover]; o[same] = base[same]
    # Her head has no clothes on it, so its outline is the frame's as well.
    kept = (F.kept | (F.head & (b.yy < 78) & (not F.lying))) & (d < 45); o[kept] = base[kept]
    # None of her old clothes: not a dot that's a little darker, nor one that stuck out where there's nothing now.
    c = base[..., :3].astype(int); black = c[..., 1] >= c[..., 0] - 1          # her hair's outline has more red in it. The hood behind her neck hasn't
    assert kept.dtype == bool
    old = usual(base) & ~kept & ((d >= 14) | black) & (o == base).all(2); o[old] = a[old]
    odd = ((a[..., 3] > 0) != (base[..., 3] > 0)) & ~F.head & (b.box((hers(base) & ~F.legs) | kept) == 0); o[odd] = a[odd]
    new = (o[..., 3] > 0) & (o != base).any(2)
    # Outline that the green got into: a brown one turns olive. Not if there's cloth of that color next to it.
    c = o[..., :3].astype(int); mid = (c[..., 0] + c[..., 2]) // 2; green = (c[..., 1] > mid + 4) & (c[..., 1] > c[..., 0] * .74)
    rim = new & b.beside(o[..., 3] == 0); olive = rim & green & (c.sum(2) < 420) & (b.box(new & green & ~rim, 2) < 3)
    # Cream and yellow cloth looks a little green by those numbers, but its outline is brown.
    warm = rim & green & ~olive & (c.sum(2) < 420) & (c[..., 0] > 60) & (b.box(new & ~rim & (c[..., 1] >= c[..., 0]), 2) < 3)
    o[olive, 1] = (mid * .9)[olive]; o[warm, 1] = np.minimum(c[..., 1], c[..., 0] * .72)[warm]; o[warm, 2] = np.maximum(c[..., 2], c[..., 0] * .44)[warm]
    # The background can shine through a gap of a dot or two.
    most = np.maximum(c[..., 0], c[..., 2]); shine = new & (c[..., 1] > most + 6); shine &= b.box(shine, 2) < 6; o[shine, 1] = most[shine]
    return o, new


def palette(b, c):
    """The colors of the clothes. Something small in a color of its own, such as pink paws on white socks, gets its own too."""
    P = b.shades(c, 48)
    for _ in range(16):
        d = np.sqrt(((c[:, None] - P) ** 2).sum(2)).min(1); m = d > 16
        if m.sum() < 6: break
        q = c[m][np.argmax([(np.abs(c[m] - v).max(1) < 14).sum() for v in c[m][:400]])]; P = np.vstack([P, c[m][np.abs(c[m] - q).max(1) < 14].mean(0).round().astype(int)])
    return P


def finish(b, all_):
    """`all_` has the dots and the `Frame` of every picture of one outfit, because its colors have to be the same in all of them."""
    import acting
    done = [cloth(b, a, F) for a, F in all_]; new = [b.rgb(o)[m] for o, m in done]; P = palette(b, np.concatenate(new)) if sum(map(len, new)) > 100 else None; out = []
    for (o, m), (a, F) in zip(done, all_):
        z = o.copy()
        if P is not None and m.any(): z[m, :3] = P[np.argmin(((b.rgb(o)[m][:, None] - P) ** 2).sum(2), 1)]
        # Specks that hang together with nothing.
        for g in b.pieces(z[..., 3] > 0):
            q = tuple(np.array(g).T)
            if len(g) < 12 and not (F.base[..., 3] > 0)[q].any(): z[q] = 0
        # In the kick, her other knee may have been left bare under cloth.
        knee = hers(F.base) & (b.yy >= 106) & (b.yy <= 110) & (b.xx >= 70) & (b.xx <= 86)
        out.append(acting.knee(b, z, F.k) if F.k == '16' and (z == F.base).all(2)[knee].mean() > .5 else z)
    return out


def barefoot(z, F): return bool(F.pose and F.feet.any() and (z == F.base).all(2)[F.feet].mean() >= .9)


def looks(b, z, F, colors):
    """Her own stockings and boots, for an outfit that leaves her feet bare: the outfit scripts put them on."""
    if not F.pose or (z == F.base).all(2)[F.legs].sum() < 20: return {}
    import acting, lap, outfit_next as n
    lap.know(n)
    shown = F.legs & (z == F.base).all(2); a = z.copy(); a[shown] = F.B.bare[shown]; out = {}
    for name, w in (('Stockings', {'legs': 'stockings'}), ('Boots', {'legs': 'stockings', 'shoes': 'boots'})):
        o = acting.patched(b, n.Outfit.wear(SimpleNamespace(shown={F.k: shown}), F.k, a, F.B, w), F.B, F.k); left = (o == a).all(2) & ~shown
        # No gap between the stockings and the hem.
        for g in b.pieces(shown & (o[..., 3] == 0) & (b.box(o[..., 3] > 0) >= 4)):
            if (b.yy[tuple(np.array(g).T)] < (150 if F.k in b.LYING else 135)).all() and (F.k not in b.LYING or (b.xx[tuple(np.array(g).T)] > 62).all()): acting.fill(np, o, g)
        if colors: o = colors.evened(F.k, o, F.B)
        o[left] = z[left]; out[name] = o
    return out
