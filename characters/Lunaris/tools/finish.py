"""Turns paintings into dots with the scripts that are already trusted, and puts what comes out next to each other. The studio starts this by itself.

    python -B finish.py outfit <scripts> <outfit> <to>       every pose, the old way (outfit.py) and the new way (outfit_next.py)
    python -B finish.py poses <scripts> <list.json> <to>     a new outfit on her usual poses, such as Google's pictures. The same list; the outfit's colors are found by themselves
    python -B finish.py frames <scripts> <list.json> <to>    new poses, such as the next frames of an animation (newframe.py). The same list
    python -B finish.py pictures <scripts> <list.json> <to>  single pictures (bring.py). The list has {"name", "picture", "from"} for each

Her hair and skin come out in the colors she has in Nocturne: colors.py does that, on what the new way made. `New way` stays exactly as the script made it.
Not one of those scripts is changed or copied into here, and nothing is written next to them: they work on a copy that's thrown away afterwards.
With `poses` there's also `Full size`, with every step from the painting to the dots: fullsize.py does that.
`to` is a folder that isn't there yet. It only gets its name once everything's in it."""
import json, os, re, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

PINK = (255, 60, 190, 255)
HERS = 'Nocturne colors'


def one(way, scripts, copy):
    """One of the two ways, in a process of its own, since both call their things the same."""
    sys.path.insert(0, scripts); sys.argv = [way]
    import lap
    w = __import__(way); lap.know(w); w.Outfit(copy).finish(say=False)


def outfit(scripts, name, part, src=None):
    src = src or Path(scripts) / name
    if not (src / 'outfit.json').exists(): raise SystemExit(f'There is no {name}/outfit.json')
    with tempfile.TemporaryDirectory() as t:
        t = Path(t) / 'copy'; t.mkdir(); shutil.copy2(src / 'outfit.json', t)
        # With their times, because the newest painting of a pose is the one that counts.
        for d in ('painted', 'fixes', 'Next/painted'):
            if (src / d).exists(): shutil.copytree(src / d, t / d)
        both = [subprocess.Popen([sys.executable, '-B', __file__, 'one', w, scripts, str(t)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT) for w in ('outfit', 'outfit_next')]
        said = [p.communicate()[0].decode('utf-8', 'replace').strip() for p in both]
        for p, s in zip(both, said):
            if p.returncode: raise SystemExit(s.splitlines()[-1] if s else 'The script stopped without saying why')
        sys.path.insert(0, scripts); sys.argv = ['compare']
        import acting, compare as c, lap, outfit as first
        lap.know(c, first)
        o, was = c.Outfit(str(t)), first.Outfit(str(t)); ks = [k for k in c.NAME if o.picked(k)]; o.zone = {k: c.box(c.Body(k).legs >= 0, 5) > 0 for k in ks}
        hers = colors(scripts); note = [json.loads((d / 'dots' / 'checks.json').read_text('utf-8'))['notes'] for d in (o.dir, o.out)]; poses = []
        for k in ks:
            n = f'{c.NAME[k]}.png'; old, new = c.load(o.dir / 'dots' / n), c.load(o.out / 'dots' / n); B = c.Body(k)
            broke = c.broke(o, k, old, new, B, B.usual if o.set.get('shoes', True) else B.bare, o.read(k)); a, b = was.picked(k), o.picked(k)
            for d, p in (('Old way', old), ('New way', new), ('Difference', marked(new, old))): save(part / d / n, p)
            last = 'New way'
            if hers: last = HERS; save(part / last / n, acting.knee(c, hers.evened(k, new, B), k))
            # Without the edge that the scripts leave out as well, so it lines up with the dots.
            (part / 'Paintings').mkdir(exist_ok=True); c.Image.open(b).convert('RGB').crop((12, 12, 1012, 1012)).save(part / 'Paintings' / n)
            poses.append({'name': c.NAME[k], 'painting': f'Paintings/{n}', 'old': f'Old way/{n}', 'new': f'{last}/{n}', 'difference': f'Difference/{n}', 'dots': int((old != new).any(2).sum()),
                          'broke': broke, 'notes': [*note[1].get(k, []), *([f'The old way used another painting: {a.stem}'] if a.read_bytes() != b.read_bytes() else [])]})
        for d, to in ((o.dir, 'Old way'), (o.out, 'New way')):
            for f in ('Overview.png', 'In motion.gif'):
                if (d / f).exists(): (part / 'Overviews').mkdir(exist_ok=True); shutil.copy(d / f, part / 'Overviews' / f'{to}, {f}')
        for d in sorted((o.out / 'looks').glob('*')) if (o.out / 'looks').exists() else []:
            for k, p in zip(ks, poses):
                B = c.Body(k); a = acting.patched(c, c.load(d / f'{c.NAME[k]}.png'), B, k); save(part / 'Looks' / d.name / f'{c.NAME[k]}.png', acting.knee(c, hers.evened(k, a, B) if hers else a, k))
                p.setdefault('looks', {})[d.name] = f'Looks/{d.name}/{c.NAME[k]}.png'
        return {'kind': 'outfit', 'of': name, 'missing': [c.NAME[k] for k in c.NAME if k not in ks], 'poses': poses}


def pose_of(name, path=None):
    """Which of the 17 poses a picture is of: its name starts the way the frame's does, such as `03 Hug 2 roll1`."""
    import outfit as o
    for n in (path and Path(path).stem, name):
        for k, full in o.NAME.items():
            if n and re.match(re.escape(full).replace(r'\ ', '[ _]') + r'(?![0-9])', n, re.I): return k
    return None


GONE = 150
MOVED = 'Her hands or legs aren’t where they were in that frame. If it’s a new pose, finish it as a new frame'


def moved_away(b, a, base, said):
    """Says so when a picture isn't the pose it's taken for. Otherwise she'd get the hands and legs of the old one as well.
    Clothes can cover her, but never leave nothing where her hands, legs or feet were."""
    from colors import hers
    gone = hers(base) & ~b.on(a); gone &= b.box(gone) >= 6
    if gone.sum() >= GONE: said.append(MOVED)


def poses(scripts, items, part, name):
    """Lays each picture out the way our own paintings are, and lets the outfit scripts do the rest."""
    sys.path.insert(0, scripts); sys.argv = ['bring']
    import bring as b, lap, materials
    lap.know(b)
    import acting, fullsize, place
    hers = colors(scripts); how = {}; same = []; exact = []; large = []
    np = b.np; sets = []; other = []; acts = []; done = []; missing = []
    nine = (Path(scripts) / 'acts.py').exists()
    for i in items:
        k = pose_of(i['name'], i.get('from'))
        if not k and nine and (f := acting.frame_of(scripts, i['name'], i.get('from'))): acts.append((f, i)); continue
        if not k: other.append(i); continue
        try:
            B = b.Body(k); pic = b.Image.open(i['picture']).convert('RGBA')
            a, said, at_ = read(b, pic, B.bare); lap.put_away(b, k, a, B.bare, said); how[id(a)] = (i, at_)
            moved_away(b, a, B.bare, said)
            if fullsize.again(a, B.bare): same.append((b.NAME[k], a, said, i, at_, hers.even(k, B.bare) if hers else B.bare)); continue
            frame = hers.even(k, b.Body(k, raw=True).bare) if hers else B.bare
            F = place.Frame(b, k, B, frame)
            if place.fits(a, F): exact.append((b.NAME[k], a, said, i, F)); continue
            # Every roll of a pose gets a turn of its own, since the scripts take one painting of each.
            at = next((q for q in sets if k not in q), None)
            if at is None: at = {}; sets.append(at)
            at[k] = (a, said)
        except (SystemExit, Exception) as e: done.append({'name': i['name'], 'dots': 0, 'notes': [], 'broke': [str(e) or type(e).__name__]})
    nines = []
    if acts:
        import acts as nine
        for k, i in acts:
            F = nine.Frame(k)
            try:
                a, said, at_ = read(b, b.Image.open(i['picture']).convert('RGBA'), F.art); how[id(a)] = (i, at_)
                moved_away(b, a, F.art, said)
                if fullsize.again(a, F.art): same.append((F.name, a, said, i, at_, F.art))
                elif place.fits(a, at_frame := place.Frame(b, k, F, F.art)): exact.append((F.name, a, said, i, at_frame))
                else: nines.append((k, F, a, said, i))
            except (SystemExit, Exception) as e: done.append({'name': i['name'], 'dots': 0, 'notes': [], 'broke': [str(e) or type(e).__name__]})
    if sets or nines:
        # One that nothing can be done with doesn't keep the others from being finished.
        try: found = materials.find(b, [(k, a) for q in sets for k, (a, _) in q.items()] or [('03', a) for _, _, a, _, _ in nines])
        except (SystemExit, Exception) as e:
            for full, i in [(b.NAME[k], how[id(a)][0]) for q in sets for k, (a, _) in q.items()] + [(F.name, i) for _, F, _, _, i in nines]:
                done.append({'name': i['name'], 'dots': 0, 'notes': [], 'broke': [f'{e}. If it’s a new pose, finish it as a new frame']})
            sets, nines, found = [], [], {'covered': False}
    if sets or nines:
        # Her own stockings and boots, from the masters. Both are always made, so choosing between them takes no time.
        if not found['covered']: found['looks'] = {'Stockings': {'legs': 'stockings'}, 'Boots': {'legs': 'stockings', 'shoes': 'boots'}}
        (part / 'Colors.json').write_text(json.dumps(found, indent=1), 'utf-8')
    for n, q in enumerate(sets, 1):
        to = part if n == 1 else part / '_'
        with tempfile.TemporaryDirectory() as t:
            t = Path(t) / 'new'; (t / 'painted').mkdir(parents=True); (t / 'outfit.json').write_text(json.dumps(found), 'utf-8')
            for k, (a, _) in q.items():
                g = np.zeros((200, 200, 3), np.uint8); g[:] = (0, 255, 0); g[b.on(a)] = a[b.on(a)][:, :3]
                W = b.Image.new('RGB', (1024, 1024), (0, 255, 0)); W.paste(b.Image.fromarray(g).resize((1000, 1000), 0), (12, 12)); W.save(t / 'painted' / f'{b.NAME[k]} 1.png')
            r = outfit(scripts, name, to, t)
        for p in r['poses']:
            k = p['name'][:2]; p['notes'] = q[k][1] + p['notes']; B = b.Body(k); large.append((p, q[k][0], hers.even(k, B.bare) if hers else B.bare, False))
            if found['covered']:
                # Whatever covers her legs was painted, so none of it can be hers.
                p['broke'] = [x for x in p['broke'] if not x.startswith(('feet', 'bent leg', 'legs'))]; p['notes'].append('Her legs are covered, so look closely at what she wears there: that is as it was painted')
            if n > 1:
                p['name'] += f', {n}'
                for s in ('painting', 'old', 'new', 'difference'): d = Path(p[s]).parent; p[s] = f"{d}/{p['name']}.png"
                p['looks'] = {l: f"Looks/{l}/{p['name']}.png" for l in p.get('looks', {})}
                # Each pose has the same few folders, and one more with her colors.
                for d in ('Paintings', 'Old way', 'New way', 'Difference', HERS, *(f'Looks/{l}' for l in p['looks'])):
                    f = to / d / f"{p['name'].rsplit(', ', 1)[0]}.png"
                    if f.exists(): f.rename(part / d / f"{p['name']}.png")
        if n > 1:
            for f in (to / 'Overviews').glob('*'): f.rename(part / 'Overviews' / f'{f.stem}, {n}{f.suffix}')
            shutil.rmtree(to)
        done += r['poses']
    if nines:
        # The clothes get the colors they have in the other poses.
        have = []
        for p in done:
            if p.get('new') and pose_of(p['name']):
                a = b.load(part / p['new']); B = b.Body(p['name'][:2]); c = b.rgb(a); have.append(c[b.on(a) & (b.bright(a) >= 52) & ~((c[..., 0] > c[..., 1] + 26) & (c[..., 2] > c[..., 1] - 45) & (c[..., 0] > c[..., 1] * 1.3)) & ~B.head & ~B.skin])
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / 'outfit.json').write_text(json.dumps(found), 'utf-8'); o = b.Outfit(t); seen = {}
            if not have: have = [b.rgb(a)[(o.sort(a) >= 0) & b.on(a)] for _, _, a, _, _ in nines]
            P = b.shades(np.concatenate(have), 44)
            for k, F, a, said, i in nines:
                seen[k] = seen.get(k, 0) + 1; name_ = F.name if seen[k] == 1 else f'{F.name}, {seen[k]}'; z, more = acting.finish(b, o, F, a, P); n = f'{name_}.png'
                g = np.zeros((200, 200, 4), np.uint8); g[:] = (0, 255, 0, 255); g[b.on(a)] = a[b.on(a)]
                (part / 'Paintings').mkdir(exist_ok=True); b.Image.fromarray(g).convert('RGB').resize((1000, 1000), 0).save(part / 'Paintings' / n); save(part / 'New way' / n, z); save(part / 'Made from' / n, F.art); save(part / 'Difference' / n, marked(z, F.art))
                done.append({'name': name_, 'painting': f'Paintings/{n}', 'old': f'Made from/{n}', 'new': f'New way/{n}', 'difference': f'Difference/{n}', 'dots': int((z != F.art).any(2).sum()), 'broke': more, 'notes': said + ['Her hands, legs, socks and boots are from this frame in Nocturne'], 'only': True}); large.append((done[-1], a, F.art, False))
    seen = {}
    # Painted so exactly that it can be compared dot by dot.
    made = place.finish(b, [(a, F) for _, a, _, _, F in exact]) if exact else []
    # A coat can hide her feet when she kneels, so one picture that shows them bare is enough for the outfit.
    bare = any(place.barefoot(z, F) for (*_, F), z in zip(exact, made))
    for (full, a, said, i, F), z in zip(exact, made):
        base = F.base; seen[full] = seen.get(full, 0) + 1; name_ = full if seen[full] == 1 else f'{full}, {seen[full]}'; n = f'{name_}.png'
        g = np.zeros((200, 200, 4), np.uint8); g[:] = (0, 255, 0, 255); g[b.on(a)] = a[b.on(a)]
        (part / 'Paintings').mkdir(exist_ok=True); b.Image.fromarray(g).convert('RGB').resize((1000, 1000), 0).save(part / 'Paintings' / n); save(part / 'New way' / n, z); save(part / 'Made from' / n, base); save(part / 'Difference' / n, marked(z, base))
        done.append({'name': name_, 'painting': f'Paintings/{n}', 'old': f'Made from/{n}', 'new': f'New way/{n}', 'difference': f'Difference/{n}', 'dots': int((z != base).any(2).sum()), 'broke': [], 'notes': said + ['She is exactly where she was, so whatever is the same comes from the frame, dot for dot'], 'only': True}); large.append((done[-1], a, base, False))
        for l, q in (place.looks(b, z, F, hers) if bare else {}).items(): save(part / 'Looks' / l / n, q); done[-1].setdefault('looks', {})[l] = f'Looks/{l}/{n}'
    # The same frame again, with nothing changed on purpose.
    for full, a, said, i, _, base in same:
        seen[full] = seen.get(full, 0) + 1; name_ = full if seen[full] == 1 else f'{full}, {seen[full]}'; n = f'{name_}.png'; z, off, cloth = fullsize.same_frame(b, a, base)
        g = np.zeros((200, 200, 4), np.uint8); g[:] = (0, 255, 0, 255); g[b.on(a)] = a[b.on(a)]
        (part / 'Paintings').mkdir(exist_ok=True); b.Image.fromarray(g).convert('RGB').resize((1000, 1000), 0).save(part / 'Paintings' / n); save(part / 'New way' / n, z); save(part / 'Made from' / n, base); save(part / 'Difference' / n, marked(b.settled(a, base), base))
        note = f'The same frame again. {off} of its dots were painted differently, and {cloth} of those are in her clothes and were kept. The rest is the frame’s'
        done.append({'name': name_, 'painting': f'Paintings/{n}', 'old': f'Made from/{n}', 'new': f'New way/{n}', 'difference': f'Difference/{n}', 'dots': off, 'broke': [], 'notes': said + [note], 'only': True}); large.append((done[-1], a, base, True))
    def whole(x):
        p, a, base, again = x; i, (trimmed, move) = how[id(a)]
        return fullsize.save(part / 'Full size', p['name'], b.Image.open(i['picture']), trimmed, move, a, b.load(part / p['new']), base, again)
    # Four at a time: each needs about 300 MB while it's worked on.
    # try_colors.py only looks at the dots, and skips this.
    if not os.environ.get('STUDIO_DOTS_ONLY'):
      with ThreadPoolExecutor(4) as t:
        for (p, *_), (files, wrong, own, kept) in zip(large, t.map(whole, large)): p |= files; p['broke'] = p['broke'] + wrong; p['notes'].append(f'Full size: {own} dots are hers, {kept} are as painted')
    # On a frame that was made here itself, she has the hands and feet of that frame.
    if known := [i for i in other if i.get('from')]:
        import newframe
        done += [new_one(b, fullsize, newframe, hers, i, part) for i in known]; other = [i for i in other if not i.get('from')]
    if other:
        # Read the way single pictures are, which keeps the painted hands.
        for p in pictures(scripts, other, part)['poses']: p['notes'].insert(0, 'Not one of the frames it knows, so her hands and feet are as they were painted'); done.append(p)
    for p in done:
        if MOVED in p['notes']: p['notes'].remove(MOVED); p['broke'] = [MOVED, *p['broke']]
    there = {p['name'][:2] for p in done if pose_of(p['name'])}; missing = [n for k, n in b.NAME.items() if k not in there] if there else []
    done.sort(key=lambda p: p['name']); return {'kind': 'outfit', 'of': name, 'missing': missing, 'poses': done}


def frames(scripts, items, part):
    """Pictures of her in poses of their own, such as the next frames of an animation: newframe.py."""
    sys.path.insert(0, scripts); sys.argv = ['bring']
    import bring as b, fullsize, newframe
    hers = colors(scripts)
    with ThreadPoolExecutor(4) as t: done = list(t.map(lambda i: new_one(b, fullsize, newframe, hers, i, part), items))
    return {'kind': 'outfit', 'of': '', 'missing': [], 'poses': done}


def new_one(b, fullsize, newframe, hers, i, part):
    # Under the name of the old one it would be taken for that later on.
    import acting
    if pose_of(i['name']) or acting.frame_of(str(Path(b.__file__).parent), i['name'], None): i = {**i, 'name': f"New {i['name']}"}
    p = {'name': i['name'], 'dots': 0, 'broke': [], 'notes': [], 'only': True}; n = f"{p['name']}.png"
    try:
        pic = b.Image.open(i['picture']).convert('RGBA'); base = finished(b, i['from']) if i.get('from') else None
        if base is not None and hers:
            # One of the 16 as they were drawn has slightly other colors than in Nocturne.
            k = next((f.stem[:2] for f in sorted((Path(b.__file__).parent / 'body' / 'barefoot').glob('*.png')) if (b.load(f) == base).all()), None); base = hers.even(k, base) if k else base
        a, said, (trimmed, move) = read(b, pic, base); z, own, says, p['broke'] = newframe.finish(b, a, base); p['notes'] = said + says
        g = b.np.zeros((200, 200, 4), b.np.uint8); g[:] = (0, 255, 0, 255); g[b.on(a)] = a[b.on(a)]
        save(part / 'New way' / n, z); (part / 'Paintings').mkdir(exist_ok=True); b.Image.fromarray(g).convert('RGB').resize((1000, 1000), 0).save(part / 'Paintings' / n); p |= {'painting': f'Paintings/{n}', 'new': f'New way/{n}'}
        if base is not None: save(part / 'Made from' / n, base); save(part / 'Difference' / n, marked(z, base)); p |= {'old': f'Made from/{n}', 'difference': f'Difference/{n}', 'dots': int((z != base).any(2).sum())}
        if not os.environ.get('STUDIO_DOTS_ONLY'): files, wrong, *_ = fullsize.save(part / 'Full size', i['name'], b.Image.open(i['picture']), trimmed, move, a, z, base, tone=True); p |= files; p['broke'] += wrong
    except (SystemExit, Exception) as e: p['broke'].append(str(e) or type(e).__name__)
    return p


def read(b, pic, base):
    """The dots of a painting, in the same place as the frame it was made from. Also says whether the edge was trimmed, and how far it was moved."""
    said = []; trimmed = False; q = b.np.array(pic); c = q[..., :3].astype(int)
    # Some models paint the green a little darker or uneven, and then it isn't taken for the background.
    flat = (c[..., 1] > 150) & (c[..., 0] < 60) & (c[..., 2] < 60) & (q[..., 3] > 0); q[flat, :3] = (0, 255, 0); pic = b.Image.fromarray(q)
    with tempfile.TemporaryDirectory() as t:
        f = Path(t) / 'p.png'
        if edged(b, pic, base): trimmed = True; pic = pic.crop((12, 12, 1012, 1012)); said.append('The edge was trimmed')
        if green_clothes(b, pic): a = apart_from_green(b, pic, f); said.append('Her clothes are green, so only the flat green around her was taken away')
        else:
            pic.save(f); a = b.dots(f); c = b.rgb(a)
            # Nothing of hers is that green.
            a[(c[..., 1] > 130) & (c[..., 1] > c[..., 0] * 2) & (c[..., 1] > c[..., 2] * 2)] = 0
    if base is None: return a, said, (trimmed, (0, 0))
    a, (j, x) = lined_up(b, a, base); way = [f"{abs(v)} {'dot' if abs(v) == 1 else 'dots'} {d[v > 0]}" for v, d in ((j, ('up', 'down')), (x, ('left', 'right'))) if v]
    if way: said.append(f"Moved {' and '.join(way)} to line up with her")
    return a, said, (trimmed, (j, x))


def backdrop(c): return (c[..., 1] > 150) & (c[..., 0] < 60) & (c[..., 2] < 60)


def green_clothes(b, pic):
    """Whether there's more green in it than the background: whole areas, not the soft edge around her."""
    np = b.np; at = ((np.arange(200) + .5) * pic.width / 200).astype(int); q = np.asarray(pic)[np.ix_(at, at)]; c = q[..., :3].astype(int)
    m = (q[..., 3] > 127) & (c[..., 1] > 60) & (c[..., 1] > c[..., 0] * 1.3) & (c[..., 1] > c[..., 2] * 1.3) & ~backdrop(c); return bool((m & (b.box(m) >= 7)).sum() > 40)


def apart_from_green(b, pic, f):
    """dots.py takes everything green away. Here only the flat green of the background goes, and it's told what's see-through instead."""
    np = b.np; q = np.array(pic); q[backdrop(q[..., :3].astype(int)), 3] = 0; b.Image.fromarray(q).save(f); a = b.dots(f); c = b.rgb(a)
    # An edge that's half background: the green goes, unless what's next to it is green cloth.
    most = np.maximum(c[..., 0], c[..., 2]); rim = b.on(a) & b.beside(~b.on(a)); green = b.on(a) & (c[..., 1] > most * 1.3); m = rim & (c[..., 1] > most + 4) & (b.box(green & ~rim, 2) < 3); a[m, 1] = most[m]; return a


def lined_up(b, a, base):
    np = b.np
    def fits(j, i): q = shifted(np, a, j, i); return int(((np.abs(b.rgb(q) - b.rgb(base)).max(2) < 40) & b.on(q) & b.on(base)).sum())
    j, i = max((fits(j, i), -abs(j) - abs(i), j, i) for j in range(-5, 6) for i in range(-5, 6))[2:]; return shifted(np, a, j, i), (j, i)


def shifted(np, a, j, i):
    o = np.zeros_like(a); h, w = a.shape[:2]; o[max(0, j):h + min(0, j), max(0, i):w + min(0, i)] = a[max(0, -j):h + min(0, -j), max(0, -i):w + min(0, -i)]; return o


def colors(scripts):
    """Only for the app that colors.py was made for."""
    import importlib.util as u
    s = u.spec_from_file_location('studio_colors', Path(__file__).with_name('colors.py')); m = u.module_from_spec(s); s.loader.exec_module(m)
    return m if Path(m.R['finish']).resolve() == Path(scripts).resolve() else None


def pictures(scripts, items, part):
    sys.path.insert(0, scripts); sys.argv = ['bring']
    import bring as b
    poses = []; hers = colors(scripts); known = hers and {f.stem[:2]: b.load(f) for f in sorted((Path(scripts) / 'body' / 'barefoot').glob('*.png'))}
    for i in items:
        p = {'name': i['name'], 'broke': [], 'notes': [], 'dots': 0}; n = f"{i['name']}.png"; poses.append(p)
        try:
            (part / 'Paintings').mkdir(exist_ok=True); pic = b.Image.open(i['picture']).convert('RGBA')
            base = finished(b, i['from']) if i.get('from') else None; src = i['picture']
            if edged(b, pic, base): pic = pic.crop((12, 12, 1012, 1012)); src = part / '_.png'; pic.save(src); p['notes'].append('The edge was trimmed')
            pic.resize((1000, 1000), 0).save(part / 'Paintings' / n); p['painting'] = f'Paintings/{n}'
            a, says = b.bring(src, base); save(part / 'New way' / n, a); p['new'] = f'New way/{n}'
            for s in says: (p['broke'] if s.isupper() or s.split(':')[0].split('?')[0].isupper() else p['notes']).append(s)
            # Made from one of the poses with their old colors: hers become Nocturne's. A frame from Nocturne, or from `Frames to paint`, has them already.
            k = base is not None and hers and next((k for k, q in known.items() if (q == base).all()), None)
            if k: m = (a == base).all(2); a = a.copy(); a[m] = hers.even(k, base)[m]; save(part / HERS / n, a); p['new'] = f'{HERS}/{n}'; p['notes'].append("Her hair and skin have Nocturne's colors")
            if base is not None: save(part / 'Made from' / n, base); save(part / 'Difference' / n, marked(a, base)); p |= {'old': f'Made from/{n}', 'difference': f'Difference/{n}', 'dots': int((a != base).any(2).sum())}
        except (SystemExit, Exception) as e: p['broke'].append(str(e) or type(e).__name__)
    (part / '_.png').unlink(missing_ok=True)
    return {'kind': 'pictures', 'of': '', 'missing': [], 'poses': poses}


def edged(b, pic, base):
    """Our Qwen workflow paints 200 dots of 5 pixels with an edge of 12 around them. Google's 1K has the same size and no edge, so the size doesn't tell.
    Both ways of reading it are tried against the finished picture. Without one, it's where the colors change. Each was right for 76 of 76 pictures."""
    if pic.size != (1024, 1024): return False
    np = b.np
    if base is not None:
        def fits(p):
            with tempfile.TemporaryDirectory() as t: f = Path(t) / 'p.png'; p.save(f); a = b.dots(f)
            return int(((np.abs(b.rgb(a) - b.rgb(base)).max(2) < 40) & b.on(a) & b.on(base)).sum())
        return fits(pic.crop((12, 12, 1012, 1012))) > fits(pic)
    a = np.asarray(pic.convert('RGB')).astype(int); x = np.arange(1, 200); e = np.abs(np.diff(a, axis=1)).sum((0, 2)) + np.abs(np.diff(a, axis=0)).sum((1, 2))
    return e[11 + 5 * x].sum() > e[np.ceil(x * 5.12 - .5).astype(int) - 1].sum()


def finished(b, f):
    """The picture it was made from: 200 dots, a large cutout of them that has every dot 20 by 20, or anything larger, which is read like a painting."""
    a = b.load(f)
    if a.shape == (4096, 4096, 4):
        q = a[48:4048, 48:4048]; s = q[::20, ::20]
        if (s.repeat(20, 0).repeat(20, 1) == q).all(): a = s.copy()
    return a if a.shape == (200, 200, 4) else b.dots(f)


def marked(new, old):
    o = new.copy(); o[(new != old).any(2)] = PINK; return o


def save(f, a):
    from PIL import Image
    f.parent.mkdir(parents=True, exist_ok=True); Image.fromarray(a).save(f)


if __name__ == '__main__':
    if sys.argv[1:2] == ['one'] and len(sys.argv) == 5: one(*sys.argv[2:]); raise SystemExit
    if len(sys.argv) != 5 or sys.argv[1] not in ('outfit', 'pictures', 'poses', 'frames'): raise SystemExit(__doc__)
    kind, scripts, what, to = sys.argv[1:]; to = Path(to); part = to.with_name(f'~{to.name}')
    if to.exists(): raise SystemExit(f'{to.name} is there already')
    part.mkdir(parents=True)
    try:
        if kind == 'outfit': r = outfit(scripts, what, part)
        else: items = json.loads(Path(what).read_text('utf-8')); r = pictures(scripts, items, part) if kind == 'pictures' else frames(scripts, items, part) if kind == 'frames' else poses(scripts, items, part, re.sub(r' \d+$', '', to.name))
        r['of'] = r['of'] or re.sub(r' \d+$', '', to.name)
        (part / 'result.json').write_text(json.dumps(r, indent=1, ensure_ascii=False), 'utf-8')
        # A virus scanner, or anything that watches the folder, can hold on to it for a moment.
        for n in range(40):
            try: os.rename(part, to); break
            except PermissionError:
                if n == 39: raise
                time.sleep(.5)
    except BaseException: shutil.rmtree(part, ignore_errors=True); raise
