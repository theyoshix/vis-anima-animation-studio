"""The wisp with anime eyes, in a few ways: python mockups/icons/wisp.py. Writes wisp.png, wisp red.png and an .svg for each. The shapes are draw.py's."""
from draw import *

TALL = 'M142 14 C148 58 210 90 210 148 C210 192 174 220 128 220 C82 220 46 192 46 148 C46 110 74 94 82 52 C94 74 100 84 110 90 C126 72 142 48 142 14Z'
HUES = {'blue': ('#0a3f63', '#1f95d1', '#8df0ff', SPARK), 'amber': ('#7a2a08', '#f0781f', '#ffd98a', '#8df0ff'),
        # Lunaris's own, from her finished picture.
        'red': ('#6a0d16', '#e2192d', '#ff8078', '#ffe3d6')}
MARK = '#c41f35'
LASH = 'M-24 0 C-25 -26 -11 -37 4 -36 C16 -35 23 -27 25 -15 L35 -18 C33 -8 28 -2 21 0 C19 -18 11 -24 0 -24 C-11 -24 -19 -16 -24 0Z'
SMALL = ['KK', 'WK', 'IK']

def eye(x, y, out, hue):
    """A smooth one. `out` is which way its lashes go."""
    d, i, b, o = HUES[hue]; n = f'{hue}{x}'
    return (f'<defs><linearGradient id="{n}" x1="0" y1="0" x2="0" y2="1"><stop offset=".1" stop-color="{d}"/><stop offset=".55" stop-color="{i}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs><g transform="translate({x} {y}) scale({out} 1)">'
        f'<ellipse rx="21" ry="29" fill="{INK}"/><ellipse cy="2" rx="16.5" ry="24" fill="url(#{n})"/><ellipse cy="-1" rx="7.5" ry="12" fill="{NAVY}"/>'
        f'<path d="{LASH}" fill="{INK}"/></g>'
        f'<ellipse cx="{x - 7}" cy="{y - 11}" rx="7.5" ry="8.5" fill="#fff"/><circle cx="{x + 7}" cy="{y + 14}" r="4.5" fill="{o}"/>')
def smooth(hue, s, whiskers=False):
    k = 1.22 if s else 1
    faces = ''.join(eye(x, 0, o, hue) for x, o in ((-31, -1), (31, 1)))
    cheeks = '' if s else f'<g fill="{SPARK}" opacity=".55"><ellipse cx="76" cy="186" rx="10" ry="5.5"/><ellipse cx="180" cy="186" rx="10" ry="5.5"/></g><path d="M121 189q7 7 14 0" fill="none" stroke="{INK}" stroke-width="4.5" stroke-linecap="round"/>'
    if whiskers and not s:
        marks = ''.join(f'<path d="M{128 + o * a} {y}L{128 + o * b} {y + d}" stroke="{MARK}" stroke-width="6.5" stroke-linecap="round"/>' for o in (-1, 1) for a, b, y, d in ((50, 68, 181, -3), (46, 62, 193, 3)))
        cheeks = marks + cheeks[cheeks.index('<path'):]
    net = '' if s else f'<path d="M142 16L110 90L82 52M110 90L46 148M110 90L160 78L210 148M160 78L142 16M46 148L82 204M210 148L174 204" fill="none" stroke="{INK}" stroke-opacity=".38" stroke-width="3.5" stroke-linejoin="round"/>' + ''.join(f'<circle cx="{x}" cy="{y}" r="6.5" fill="{PALE}" stroke="{INK}" stroke-width="3.5"/>' for x, y in ((82, 54), (110, 90), (46, 148), (210, 148), (82, 205), (174, 205)))
    return f'<g transform="translate(128 132) scale(.9) translate(-128 -124)"><path d="{TALL}" fill="url(#soul)"/>{net}<g transform="translate(128 154) scale({k})">{faces}</g>{cheeks}{"" if s else node(142, 18, 11)}</g>'
def paint(rows, x, y, n, hue, flip=False):
    d, i, b, o = HUES[hue]; c = {'K': INK, 'W': '#fff', 'D': d, 'I': i, 'B': b, 'O': o}
    return ''.join(dots({(x + k, y + r) for r, l in enumerate(rows) for k, q in enumerate(l) if q == w}, n, h) for w, h in c.items())
def dotted(hue, s, body=WARM, ghost='#3fa9d6', whiskers=False):
    if s:
        n = 16; out = pixels([moved(TALL, .84, 0, 3)], n, body)[2]
        return out + paint(SMALL, 5, 8, n, hue) + paint(SMALL, 9, 8, n, hue)
    n = 64; k, dx, dy = .86, 12, 4; out = pixels([moved(TALL, k, dx, dy)], n, body, ((-7, 0), (-12, 1)), ghost)[2]
    d, i, b, o = HUES[hue]; c = lambda *q: cells(q, n)
    # Both eyes are the same dots, so they can't come out a little different.
    for side in (-1, 1):
        x, y, g = 128 + dx + side * 30, 152, 1
        e = lambda ex, ey, a, h: ('dot', x + ex * g, y + ey * g, a * g, h * g)
        lash = 'M' + 'L'.join(f'{x + px * side * g * .93} {y + (py + (4 if py < -25 else 0)) * g}' for px, py in flat(LASH)) + 'Z'
        iris = c(e(0, 2, 16.5, 24)); low = max(q for _, q in iris); top = min(q for _, q in iris); at = lambda p: (p[1] - top) / (low - top)
        out += dots(c(e(0, 0, 20, 28)), n, INK) + dots({p for p in iris if at(p) < .42}, n, d) + dots({p for p in iris if .42 <= at(p) < .74}, n, i) + dots({p for p in iris if at(p) >= .74}, n, b)
        out += dots(c(e(0, 0, 7, 11)), n, NAVY) + dots(c(lash), n, INK) + dots(c(e(-7, -11, 7, 8)), n, '#fff') + dots(c(e(7, 13, 4, 4)), n, o)
    blush, mouth = ('#ff7d5c', '#8a2f0c') if body is WARM else ('#ffb48a', INK)
    if whiskers:
        for l, r in ((23, 44),): out += dots({(l + q, 46) for q in range(4)} | {(r + q, 46) for q in range(4)} | {(l + 1 + q, 49 - (q > 1)) for q in range(4)} | {(r - 1 + q, 49 - (q < 2)) for q in range(4)}, n, MARK)
    else:
      for x in (23, 44): out += dots({(x + q, 47 + r) for q in range(4) for r in range(2)}, n, blush)
    return out + dots({(33, 47), (34, 48), (35, 48), (36, 47)}, n, mouth)

BLUE = ('#e9fbff', '#8fe0fa', '#3a9fcd')
WAYS = [('A', 'Blue eyes', 'The same eyes in both apps', 'blue', 'blue', WARM, '#3fa9d6', False), ('B', 'Swapped', 'Each has the other’s color in its eyes', 'amber', 'blue', WARM, '#3fa9d6', False), ('C', 'One spirit', 'Blue in both, the same little spirit in dots', 'amber', 'amber', BLUE, SPARK, False),
        ('D', 'Lunaris’s red', 'Her eyes, on blue and orange', 'red', 'red', WARM, '#3fa9d6', False), ('E', 'Red, one spirit', 'Her eyes, blue in both', 'red', 'red', BLUE, SPARK, False), ('F', 'With her whiskers', 'E, with the red marks on her cheeks', 'red', 'red', BLUE, SPARK, True)]
def board(ways, to):
    rows = ''
    for no, name, say, a, b, body, ghost, marks in ways:
        row = ''
        for t, app in ((0, 'Vis Anima'), (1, 'Animation Studio')):
            f = (lambda s: dotted(b, s, body, ghost, marks)) if t else (lambda s: smooth(a, s, marks)); stem = f'Wisp {no}, {app}'
            (HERE / f'{stem}.svg').write_text(icon(f(False), t, False), 'utf8'); (HERE / f'{stem}, small.svg').write_text(icon(f(True), t, True), 'utf8')
            img = lambda x, px: f'<img width="{px}" height="{px}" src="{(HERE / x).as_uri()}">'
            sizes = ''.join(f'<span style="background:{g}">' + img(f'{stem}.svg', 64) + img(f'{stem}.svg', 48) + img(f'{stem}, small.svg', 32) + img(f'{stem}, small.svg', 16) + '</span>' for g in ('#1b1d22', '#e9ecef'))
            row += f'<figure>{img(f"{stem}.svg", 256)}<div>{sizes}</div></figure>'
        rows += f'<section><h2><b>{no}</b> {name}</h2><p>{say}</p>{row}</section>'
    shoot(f'''<style>body{{margin:0;padding:24px 34px;background:#22303a;color:#ecfbff;font:20px Segoe UI}}section{{display:grid;grid-template:auto 1fr/210px 1fr 1fr;gap:0 24px;padding:20px 0;border-top:1px solid #466}}header{{display:grid;grid-template-columns:210px 1fr 1fr;gap:24px;padding-bottom:12px;font-weight:600}}
    h2{{margin:20px 0 6px;font-size:28px}}h2 b{{color:#ff9a55}}p{{margin:0;color:#b4d6e2;grid-column:1}}figure{{margin:0;display:flex;gap:18px;align-items:center;grid-row:1/3;grid-column:2}}figure+figure{{grid-column:3}}figure div{{display:grid;gap:12px}}span{{display:flex;gap:12px;align-items:center;padding:12px 14px;border-radius:8px}}</style>
    <header><i></i><div>Vis Anima</div><div>Vis Anima Animation Studio</div></header>{rows}''', 1400, 980, HERE / to)
if __name__ == '__main__': board(WAYS[:3], 'wisp.png'); board(WAYS[3:], 'wisp red.png')
