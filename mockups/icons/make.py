"""Makes the real icon files of both apps from Wisp F, which was chosen on 2027-01-01:

    python -X utf8 mockups/icons/make.py "path/to/Vis Anima"

Without the path, only the Animation Studio's. 32 pixels and below have a simpler drawing of their own.
"""
import sys
from PIL import Image
from draw import *
import wisp  # After draw, which has a `wisp` of its own.

*_, hue, _, body, ghost, marks = wisp.WAYS[-1]
DRAW = (lambda s: wisp.smooth(hue, s, marks), lambda s: wisp.dotted(hue, s, body, ghost, marks))

def draw(table, small, px):
    """The icon at exactly that size, drawn by Edge, with nothing behind it."""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        page, out = Path(d) / 'page.html', Path(d) / 'out.png'
        page.write_text(f'<meta charset="utf8"><style>*{{margin:0}}svg{{display:block;width:{px}px;height:{px}px}}</style>' + icon(DRAW[table](small), table, small), 'utf8')
        subprocess.run([EDGE, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', '--default-background-color=00000000', f'--window-size={max(px, 600)},{max(px, 600)}', f'--user-data-dir={d}/edge', f'--screenshot={out}', page.as_uri()], capture_output=True, timeout=60, check=True)
        return Image.open(out).convert('RGBA').crop((0, 0, px, px))

def side(big):
    """The tall picture on the installer's first and last page: the icon over the light it stands on."""
    import random
    r = random.Random(3); w, h = 164, 314
    lines = ''.join(f'<path d="M82 262L{x} {h}" stroke="#8df0ff" stroke-opacity=".25" stroke-width=".8"/>' for x in range(-80, 260, 20))
    rings = ''.join(f'<ellipse cx="82" cy="262" rx="{a}" ry="{a * .2:.1f}" fill="none" stroke="#8df0ff" stroke-opacity="{o}" stroke-width="1.4"/>' for a, o in ((30, .95), (48, .6), (68, .3)))
    motes = ''.join(f'<circle cx="{r.uniform(20, 144):.0f}" cy="{r.uniform(20, 250):.0f}" r="{r.choice((.6, .9, 1.3))}" fill="{r.choice(('#a4ecff', '#ffb37a'))}" opacity="{r.uniform(.3, .8):.2f}"/>' for _ in range(40))
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" style="display:block;width:{w * 4}px;height:{h * 4}px"><defs><linearGradient id="n" x1="0" y1="0" x2=".4" y2="1"><stop stop-color="#1c6480"/><stop offset=".55" stop-color="#0a2536"/><stop offset="1" stop-color="#04101a"/></linearGradient>'
        f'<linearGradient id="b" x1="0" y1="1" x2="0" y2="0"><stop stop-color="#8df0ff" stop-opacity=".5"/><stop offset="1" stop-color="#8df0ff" stop-opacity="0"/></linearGradient></defs><rect width="{w}" height="{h}" fill="url(#n)"/><path d="M52 262L8 60H156L112 262Z" fill="url(#b)"/>{lines}{rings}{motes}</svg>')
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        out = Path(d) / 'side.png'; shoot('<style>*{margin:0}</style>' + svg, w * 4, h * 4, out)
        p = Image.open(out).convert('RGBA').crop((0, 0, w * 4, h * 4)).resize((w, h), Image.LANCZOS)
    p.alpha_composite(big.resize((108, 108), Image.LANCZOS), (28, 92))
    return p.convert('RGB')

def make(table, to, every=False):
    big, little = draw(table, False, 1024), draw(table, True, 512)
    at = lambda n: (little if n <= 32 else big).resize((n, n), Image.BOX if 512 % n == 0 and n <= 32 else Image.LANCZOS)
    icons = to / 'icons'
    for name, n in {'32x32': 32, '128x128': 128}.items(): at(n).save(icons / f'{name}.png')
    sizes = (16, 20, 24, 32, 40, 48, 64, 128, 256)
    at(256).save(icons / 'icon.ico', sizes=[(n, n) for n in sizes], append_images=[at(n) for n in sizes[:-1]])
    (to / 'app-icon.svg').write_text(icon(DRAW[table](False), table, False), 'utf8')
    if every:
        big.save(to / 'app-icon.png')
        for name, n in {'64x64': 64, '128x128@2x': 256, 'icon': 512, 'StoreLogo': 50}.items(): at(n).save(icons / f'{name}.png')
        for n in (30, 44, 71, 89, 107, 142, 150, 284, 310): at(n).save(icons / f'Square{n}x{n}Logo.png')
        big.save(icons / 'icon.icns')
    top = Image.new('RGBA', (150, 57), '#fff'); top.alpha_composite(at(48), (97, 5)); top.convert('RGB').save(icons / 'installer-top.bmp')
    side(big).save(icons / 'installer-side.bmp')

make(1, HERE.parent.parent / 'src-tauri')
if len(sys.argv) > 1: make(0, Path(sys.argv[1]) / 'apps/studio/src-tauri', True)
