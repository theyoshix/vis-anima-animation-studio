"""Nocturne's recipe, with `{Nocturne}` as its folder on this PC: where NOCTURNE says, next to the studio's, or else the copy in `kit`. recipes.rs looks in the same places."""
import json, os
from pathlib import Path

STUDIO = Path(__file__).resolve().parents[3]


def read():
    at = Path(os.environ.get('NOCTURNE') or STUDIO.parent / 'Nocturne')
    if not (at / 'app/src/luna').is_dir(): at = STUDIO / 'kit'
    r = json.loads((STUDIO / 'recipes' / 'Nocturne.json').read_text('utf-8')); own = os.environ.get('LUNARIS')
    # What her scripts need can also be where her pack was opened. In `kit` there are only the scripts.
    found = [d for d in (at, own and Path(own)) if d and (Path(r['finish'].replace('{Nocturne}', d.as_posix())) / 'body/barefoot').is_dir()]
    r['finish'] = r['finish'].replace('{Nocturne}', (found or [at])[0].as_posix()); r['root'] = r['root'].replace('{Nocturne}', at.as_posix()); return r
