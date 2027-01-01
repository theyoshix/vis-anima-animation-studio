"""Packs a mascot into one .mascot file, to drop on Nocturne's window or add under Settings > Lunaris > Mascot.

    python scripts/mascot.py path/to/folder [where/to/unpack/a/copy]

The folder has a mascot.json. It's what Nocturne reads (see Mascot in src/backend.ts), except that a picture also says where it's `from`:

    { "id": "pip", "name": "Pip", "about": "You're ...", "icon": "M...", "room": "room",
      "files": { "main": { "from": "../pip.png" }, "sit": { "from": "../sitting.png", "foot": 0.03 }, "room": { "from": "room.png" } },
      "pictures": [{ "file": "main", "name": "Standing", "face": { "x": 0.2, "y": 0.1, "w": 0.5, "h": 0.3 } }],
      "poses": [{ "file": "sit", "name": "Sitting" }],
      "looks": [{ "name": "Pip", "dark": true, "corners": "soft", "picture": true, "drip": false, "colors": { "accent": "#6fb4ff" } }] }

`sitting` names the file with the parts of them sitting down, which scripts/sitting.py makes. That one also says `"dots": true`.
`outfits` names more of those, for where it doesn't rain: `{ "socks": "file", "bare": "file" }`. Without them the umbrella's only set down.

`keepsake` names the picture of something small that sits in Hologram's room.

A look that says `drip` has slime running down it. Empty edges are cut off, and a face is measured after that. `foot` cuts a bit more off the bottom, so a pose stands flat on the slim window."""
import base64, io, json, sys
from pathlib import Path
from PIL import Image

home = Path(sys.argv[1])
m = json.loads((home / 'mascot.json').read_text('utf8'))
files = {}
for name, f in m['files'].items():
    if f.get('dots'):  # pixel art, which has to stay exactly as it is
        files[name] = (home / f['from']).read_bytes(); print(f'{name}: {len(files[name]) // 1024} KB, as it is'); continue
    im = Image.open(home / f['from'])
    im = im.convert('RGBA' if im.mode in ('RGBA', 'LA', 'P') else 'RGB')
    if im.mode == 'RGBA':
        a = im.getchannel('A')
        if a.getextrema()[0] > 250: im = im.convert('RGB')
        else: im = im.crop(a.point(lambda v: 255 if v > 40 else 0).getbbox())
    if f.get('foot'): im = im.crop((0, 0, im.width, round(im.height * (1 - f['foot']))))
    k = min(1, f.get('most', 1600) / max(im.size))
    if k < 1:
        size = (round(im.width * k), round(im.height * k))
        im = im.convert('RGBa').resize(size, Image.LANCZOS).convert('RGBA') if im.mode == 'RGBA' else im.resize(size, Image.LANCZOS)
    b = io.BytesIO(); im.save(b, 'WEBP', quality=90, method=6)
    files[name] = b.getvalue()
    print(f'{name}: {im.width} x {im.height}, {len(b.getvalue()) // 1024} KB')
m['files'] = {n: base64.b64encode(b).decode() for n, b in files.items()}
out = home / f"{m['name']}.mascot"
out.write_text(json.dumps({'mascot': 1, **m}, ensure_ascii=False), 'utf8')
print(out, out.stat().st_size // 1024, 'KB')
if len(sys.argv) > 2:
    to = Path(sys.argv[2]) / m['id']; to.mkdir(parents=True, exist_ok=True)
    for n, b in files.items(): (to / f'{n}.webp').write_bytes(b)
    (to / 'mascot.json').write_text(json.dumps({k: v for k, v in m.items() if k != 'files'}, ensure_ascii=False), 'utf8')
