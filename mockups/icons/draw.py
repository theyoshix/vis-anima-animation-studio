"""Draws the icon ideas for Vis Anima and Vis Anima Animation Studio: python mockups/icons/draw.py

Every idea is a pair. Vis Anima's is smooth, with the points it's rigged by. The Animation Studio's is the same thing in dots, on a light table, with
the frame before behind it. Up to 32 pixels there's a simpler drawing. Writes an .svg for each, and board.png with all of them. Needs Pillow and Edge."""
import io, math, re, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageDraw
HERE = Path(__file__).resolve().parent
EDGE = r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
DEEP, NAVY, INK, LIGHT, PALE, SPARK, GLOW = '#0a2434', '#061723', '#06283a', '#a4ecff', '#ecfbff', '#ff9a55', '#ffd08a'

def flat(d):
    """A path of M, L, C and Z as points."""
    pts, t = [], [float(x) if re.match(r'[-\d.]', x) else x for x in re.findall(r'[MLCZ]|-?[\d.]+', d)]
    i = 0; mode = ''
    while i < len(t):
        if isinstance(t[i], str): mode = t[i]; i += 1; continue
        if mode in 'ML': pts.append((t[i], t[i + 1])); i += 2
        else:
            (x0, y0), (x1, y1, x2, y2, x3, y3) = pts[-1], t[i:i + 6]; i += 6
            for k in range(1, 17):
                u = k / 16; v = 1 - u
                pts.append((v**3 * x0 + 3 * v * v * u * x1 + 3 * v * u * u * x2 + u**3 * x3, v**3 * y0 + 3 * v * v * u * y1 + 3 * v * u * u * y2 + u**3 * y3))
    return pts

def cells(shapes, n):
    """Which of n by n dots are in any of those: a path, ('line', points, width) or ('dot', x, y, rx, ry)."""
    s = 8; im = Image.new('L', (n * s, n * s)); p = ImageDraw.Draw(im); k = n * s / 256
    for q in shapes:
        if isinstance(q, str): p.polygon([(x * k, y * k) for x, y in flat(q)], fill=255)
        elif q[0] == 'line':
            p.line([(x * k, y * k) for x, y in q[1]], fill=255, width=round(q[2] * k), joint='curve')
            for x, y in q[1]: r = q[2] * k / 2; p.ellipse((x * k - r, y * k - r, x * k + r, y * k + r), fill=255)
        else: _, x, y, a, b = q; p.ellipse(((x - a) * k, (y - b) * k, (x + a) * k, (y + b) * k), fill=255)
    small = im.resize((n, n), Image.BOX)
    return {(x, y) for x in range(n) for y in range(n) if small.getpixel((x, y)) > 127}

def dots(c, n, fill, more=''):
    """Dots as one shape, so there are no seams between them."""
    w = 256 / n
    return f'<path shape-rendering="crispEdges" d="{"".join(f"M{x * w:g} {y * w:g}h{w:g}v{w:g}h-{w:g}z" for x, y in sorted(c))}" fill="{fill}" {more}/>'

def moved(q, k, dx, dy):
    """A shape made smaller around the middle, and put somewhere else."""
    at = lambda x, y: (128 + (x - 128) * k + dx, 128 + (y - 128) * k + dy)
    if isinstance(q, str): return 'M' + 'L'.join('%g %g' % at(*p) for p in flat(q)) + 'Z'
    if q[0] == 'line': return ('line', [at(*p) for p in q[1]], q[2] * k)
    return ('dot', *at(q[1], q[2]), q[3] * k, q[4] * k)

WARM, COOL = ('#ffe9b0', '#ffb04f', '#ec6f1e'), ('#8fe6ff', '#2c9fd0', '#12638a')
def pixels(shapes, n, hues, ghost=(), hue='#3fa9d6', edge=INK):
    """An outline of one dot, and light from the top left. Behind it, where it was before."""
    c = cells(shapes, n); rim = {(x + a, y + b) for x, y in c for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))} - c; g = ''
    for i, (gx, gy) in enumerate(ghost): g = dots({(x + gx, y + gy) for x, y in c | rim} - c - rim, n, hue, f'opacity="{(.6, .28)[i]}"') + g
    k = 1 if n < 20 else 2
    dark = {(x, y) for x, y in c if (x + k, y + k) not in c and (x + k, y) not in c or (x, y + k) not in c}; lit = {(x, y) for x, y in c if ((x - 1, y) not in c or (x, y - 1) not in c)} - dark
    return c, rim, g + dots(rim, n, edge) + dots(c, n, hues[1]) + dots(dark, n, hues[2]) + dots(lit, n, hues[0])

DEFS = f'''<defs><linearGradient id="deep" x1="0" y1="0" x2=".6" y2="1"><stop stop-color="#1c6484"/><stop offset=".55" stop-color="{DEEP}"/><stop offset="1" stop-color="{NAVY}"/></linearGradient>
<radialGradient id="table" cx=".5" cy=".46" r=".72"><stop stop-color="#fff"/><stop offset=".5" stop-color="#cdf4ff"/><stop offset="1" stop-color="#5cc3e6"/></radialGradient>
<linearGradient id="rim" x1="0" y1="0" x2="1" y2="1"><stop stop-color="{PALE}"/><stop offset=".5" stop-color="#4fb6dc"/><stop offset="1" stop-color="{SPARK}"/></linearGradient>
<linearGradient id="soul" gradientUnits="userSpaceOnUse" x1="80" y1="30" x2="170" y2="220"><stop stop-color="#fff"/><stop offset=".5" stop-color="{LIGHT}"/><stop offset="1" stop-color="#3aa4d4"/></linearGradient>
<linearGradient id="warm" gradientUnits="userSpaceOnUse" x1="0" y1="40" x2="0" y2="216"><stop stop-color="{GLOW}"/><stop offset="1" stop-color="{SPARK}"/></linearGradient>
<linearGradient id="iris" gradientUnits="userSpaceOnUse" x1="0" y1="80" x2="0" y2="200"><stop stop-color="#0c4a68"/><stop offset=".55" stop-color="#2fa6d6"/><stop offset="1" stop-color="{LIGHT}"/></linearGradient></defs>'''

def icon(body, table, small):
    w = 12 if small else 7; at = 4 + w / 2; size = 256 - 2 * at
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">{DEFS}<rect x="{at}" y="{at}" width="{size}" height="{size}" rx="54" fill="url(#{"table" if table else "deep"})" stroke="{INK if table else "url(#rim)"}" stroke-width="{w}"/>{body}</svg>'

def mesh(lines, points, hot, small):
    if small: return ''
    return f'<path d="{lines}" fill="none" stroke="{INK}" stroke-opacity=".5" stroke-width="3.5" stroke-linejoin="round"/>' + ''.join(f'<circle cx="{x}" cy="{y}" r="6.5" fill="{PALE}" stroke="{INK}" stroke-width="3.5"/>' for x, y in points) + node(*hot)
def node(x, y, r=12): return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{SPARK}" stroke="{PALE}" stroke-width="5"/>'
def eyes(l, r, y, a, b): return ''.join(f'<ellipse cx="{x}" cy="{y}" rx="{a}" ry="{b}" fill="{INK}"/><circle cx="{x - a * .3}" cy="{y - b * .45}" r="{a * .36}" fill="#fff"/>' for x in (l, r))

WISP = 'M138 30 C146 68 208 92 208 148 C208 192 172 218 128 218 C84 218 48 192 48 148 C48 112 76 98 86 64 C94 82 100 90 110 96 C126 80 138 58 138 30Z'
CAT = 'M56 46 C61 43 67 45 72 50 L106 80 C120 77 136 77 150 80 L184 50 C189 45 195 43 200 46 C204 49 205 54 205 60 L208 132 C209 180 172 210 128 210 C84 210 47 180 48 132 L51 60 C51 54 52 49 56 46Z'

def wisp(t, s):
    if not t: return f'<path d="{WISP}" fill="url(#soul)"/>' + mesh('M138 30L110 96L128 134L86 64M110 96L48 148L128 134L208 148L150 92L128 134M48 148L128 192L208 148M128 134L128 218', [(86, 64), (110, 96), (48, 148), (208, 148), (128, 218)], (138, 32), s) + eyes(102, 154, 158, 11 if not s else 15, 19 if not s else 23)
    n = 16 if s else 32
    c, rim, out = pixels([moved(WISP, .76 if s else .74, 0, 4) if s else moved(WISP, .74, 14, 4)], n, WARM, () if s else ((-4, 0), (-7, 1)))
    e = {(x, y) for x in ((6, 9) if s else (14, 15, 20, 21)) for y in ((9, 10) if s else (17, 18, 19, 20))}
    return out + dots(e, n, INK) + ('' if s else dots({(14, 17), (20, 17)}, n, '#fff'))
def cat(t, s):
    if not t: return f'<path d="{CAT}" fill="url(#soul)"/>' + mesh('M58 47L106 80L150 80L198 47M106 80L48 132L58 47M150 80L208 132L198 47M106 80L128 122L150 80M48 132L128 122L208 132M48 132L128 210L208 132M128 122L128 210', [(58, 48), (106, 80), (150, 80), (48, 132), (208, 132), (128, 210)], (198, 48), s) + eyes(94, 162, 146, 11 if not s else 16, 19 if not s else 24)
    n = 16 if s else 32
    c, rim, out = pixels([moved(CAT, .76, 0 if s else 14, 2)], n, WARM, () if s else ((-4, 0), (-7, 0)))
    e = {(x, y) for x in ((6, 9) if s else (14, 15, 20, 21)) for y in ((8, 9) if s else (16, 17, 18, 19))}
    return out + dots(e, n, INK) + ('' if s else dots({(14, 16), (20, 16)}, n, '#fff') + dots({(17, 20), (18, 20)}, n, '#a83f12'))
def letters(t, s):
    l = [(42, 72), (99, 184), (157, 72), (214, 184)]
    if not t:
        w = 40 if s else 30; d = 'M' + 'L'.join(f'{x} {y}' for x, y in l)
        joints = '' if s else ''.join(f'<circle cx="{x}" cy="{y}" r="7" fill="{DEEP}"/>' for x, y in l)
        return f'<path d="{d}" fill="none" stroke="url(#soul)" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"/>{joints}' + node(157, 164, 17 if s else 15)
    n = 16 if s else 32
    c, rim, out = pixels([moved(('line', l, 40 if s else 34), .84, 0, 0 if s else 6)], n, COOL, () if s else ((0, -3), (0, -5)))
    b = {(x, y) for x in ((9, 10) if s else (18, 19, 20)) for y in ((10, 11) if s else (20, 21, 22))}
    return out + dots(b, n, '#f0701f') + ('' if s else dots({(18, 20)}, n, '#ffd9a0'))
def eye(t, s):
    lash = 'M26 124 C54 60 112 44 160 54 C196 62 218 84 232 112 C214 98 196 92 176 90 C124 84 78 92 50 130 C42 136 30 134 26 124Z'
    low = 'M78 206 C108 222 152 222 184 202'
    if not t:
        return (f'<path d="M50 126 C80 84 180 72 216 112 C208 170 176 206 130 208 C88 208 60 172 50 126Z" fill="{PALE}"/><ellipse cx="136" cy="142" rx="{54 if s else 50}" ry="64" fill="url(#iris)"/><ellipse cx="136" cy="140" rx="20" ry="30" fill="{NAVY}"/>'
            f'<path d="{lash}" fill="{LIGHT}"/><path d="{low}" fill="none" stroke="{LIGHT}" stroke-width="{0 if s else 8}" stroke-linecap="round"/><circle cx="112" cy="114" r="17" fill="#fff"/>' + (f'<circle cx="160" cy="174" r="14" fill="{SPARK}"/>' if s else node(160, 174, 11)))
    n = 16 if s else 32; z = lambda q: moved(q, .9, 0, 0)
    white, iris, pupil = cells([z('M50 126 C80 84 180 72 216 112 C208 170 176 206 130 208 C88 208 60 172 50 126Z')], n), cells([z(('dot', 136, 142, 50, 64))], n), cells([z(('dot', 136, 140, 20, 32))], n)
    top = cells([z(lash)], n); iris -= {p for p in iris if p not in white}; edge = {(x, y) for x, y in iris if any((x + a, y + b) not in iris for a, b in ((1, 0), (-1, 0), (0, 1)))}
    hi, lo = ({(6, 6), (7, 6), (6, 7)}, {(10, 11)}) if s else ({(x, y) for x in (13, 14, 15) for y in (13, 14, 15)}, {(x, y) for x in (19, 20) for y in (20, 21)})
    return dots(white, n, '#fff') + dots(iris, n, 'url(#iris)') + ('' if s else dots(edge, n, '#0c4a68')) + dots(pupil, n, NAVY) + dots(top, n, INK) + ('' if s else dots(cells([z(('line', flat(low), 10))], n), n, INK)) + dots(hi, n, '#fff') + dots(lo, n, '#f0701f')
def wave(t, s):
    hand, elbow, sh = (196, 62), (182, 116), (128, 116)
    bones = [[(128, 84), (128, 164)], [hand, elbow, sh, (78, 128), (66, 170)], [(128, 164), (100, 222)], [(128, 164), (156, 222)]]
    if not t:
        w = 30 if s else 20
        return ''.join(f'<path d="M{"L".join(f"{x} {y}" for x, y in b)}" fill="none" stroke="url(#soul)" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>' for b in bones) + f'<circle cx="128" cy="64" r="{34 if s else 32}" fill="url(#soul)"/>' + ('' if s else ''.join(f'<circle cx="{x}" cy="{y}" r="5.5" fill="{DEEP}"/>' for x, y in (elbow, sh, (78, 128), (66, 170), (128, 164), (100, 222), (156, 222)))) + node(*hand, 17 if s else 14)
    n = 16 if s else 32; th = 26 if s else 21; z = lambda q: moved(q, .84, 0, -6)
    now = [z(('line', b, th)) for b in bones] + [z(('dot', 128, 60, 34 if s else 32, 34 if s else 32))]
    c, rim, out = pixels(now, n, COOL)
    was = [cells([z(('line', [p, elbow], th))], n) for p in ((228, 82), (238, 112))]
    return ('' if s else dots(was[1] - was[0] - c - rim, n, SPARK, 'opacity=".4"') + dots(was[0] - c - rim, n, SPARK, 'opacity=".8"')) + out + dots(cells([z(('dot', *hand, 15, 15))], n) & c, n, '#f0701f')

IDEAS = [('1', 'Wisp', 'Anima means soul: a small spirit that isn’t anybody yet', wisp), ('2', 'Cat', 'Goes with the cat moons of Nocturne and Lunamere', cat), ('3', 'Letters', 'V and A share a line, and a ball bounces through', letters), ('4', 'Eye', 'The moment somebody opens their eyes', eye), ('5', 'Hello', 'A jointed doll that waves', wave)]

def shoot(body, wide, high, to):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        page = Path(d) / 'page.html'; page.write_text('<meta charset="utf8">' + body, encoding='utf8')
        subprocess.run([EDGE, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', f'--window-size={wide},{high}', f'--user-data-dir={d}/edge', f'--screenshot={to}', page.as_uri()], capture_output=True, timeout=60, check=True)

def main():
    rows = ''
    for no, name, say, f in IDEAS:
        row = ''
        for t, app in ((0, 'Vis Anima'), (1, 'Animation Studio')):
            big, little = icon(f(t, False), t, False), icon(f(t, True), t, True)
            stem = f'{no} {name}, {app}'; (HERE / f'{stem}.svg').write_text(big, 'utf8'); (HERE / f'{stem}, small.svg').write_text(little, 'utf8')
            # Each drawing in a document of its own, so the names of its colors never meet.
            img = lambda x, px: f'<img width="{px}" height="{px}" src="{(HERE / x).as_uri()}">'
            sizes = ''.join(f'<span style="background:{b}">' + img(f'{stem}.svg', 48) + img(f'{stem}, small.svg', 32) + img(f'{stem}, small.svg', 24) + img(f'{stem}, small.svg', 16) + '</span>' for b in ('#1b1d22', '#e9ecef'))
            row += f'<figure>{img(f"{stem}.svg", 200)}<div>{sizes}</div></figure>'
        rows += f'<section><h2><b>{no}</b> {name}</h2><p>{say}</p>{row}</section>'
    shoot(f'''<style>body{{margin:0;padding:26px 34px;background:#22303a;color:#ecfbff;font:20px Segoe UI}}section{{display:grid;grid-template:auto 1fr/270px 1fr 1fr;gap:0 26px;padding:20px 0;border-top:1px solid #466}}
    header{{display:grid;grid-template-columns:270px 1fr 1fr;gap:26px;padding-bottom:12px;font-weight:600}}h2{{margin:20px 0 6px;font-size:28px}}h2 b{{color:#ff9a55}}p{{margin:0;color:#b4d6e2;grid-column:1}}figure{{margin:0;display:flex;gap:18px;align-items:center;grid-row:1/3;grid-column:2}}figure+figure{{grid-column:3}}
    figure div{{display:grid;gap:12px}}span{{display:flex;gap:12px;align-items:center;padding:12px 14px;border-radius:8px}}</style><header><i></i><div>Vis Anima</div><div>Vis Anima Animation Studio</div></header>{rows}''', 1300, 1330, HERE / 'board.png')
if __name__ == '__main__': main()
