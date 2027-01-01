# Make your own mascot

A mascot takes Lunaris's place: a name, pictures, a way of talking, colors, and a small version who sits on your windows and nods to the
music. It's one `.mascot` file. Only pictures and settings are read from it, and nothing in it can run.

You don't have to write any code. If you use Claude Code, open this repo in it and say something like *“Read docs/mascots.md and help me make a
mascot out of this drawing”*.

[`example-mascot/`](example-mascot) is a finished one, Pip, to copy from. Pip is under the [MIT license](../LICENSE) like the code. Lunaris's
pictures aren't, so please don't use them in yours.

For a small one in an app of your own instead, see [pixel-mascots.md](pixel-mascots.md).

## Try the example

You need [Python](https://www.python.org/) and this repo. From `app`:

```bash
pip install pillow numpy
python scripts/sitting.py ../docs/example-mascot/sitting.json
python scripts/mascot.py ../docs/example-mascot
```

That makes `docs/example-mascot/Pip.mascot`. Drop it on Nocturne's window, or add it under Settings > Lunaris > Mascot. Adding a newer
file with the same `id` replaces the old one. Choosing Lunaris there brings her back, with the look you had before.

## 1. The simple version: one picture

A folder with a picture and this `mascot.json` is enough:

```json
{
  "id": "pip",
  "name": "Pip",
  "about": "You’re a small, curious robot who runs on music.",
  "files": { "main": { "from": "pip.png" } },
  "pictures": [{ "file": "main", "name": "Standing", "face": { "x": 0.2, "y": 0.05, "w": 0.5, "h": 0.3 } }]
}
```

Then `python scripts/mascot.py path/to/folder`.

| What | Meaning |
|---|---|
| `id` | Lowercase letters, digits and `-`, 40 at most. Keep it the same between versions |
| `name` | Up to 60 characters |
| `about` | What a language model is told about them, up to 2,000 characters. Only used if you chat with them |
| `icon` | The path (`d`) of a 24 by 24 SVG drawing, for buttons |
| `files` | Every picture by a name of your own (letters as in `id`), and where it's `from`. PNG, WebP and JPG all work |
| `pictures` | The portraits, at least one. `face` is where the face is, from 0 to 1 across and down |
| `poses` | Pictures of them holding on to the top edge of the slim window: `[{ "file": "peek", "name": "Peeking" }]` |
| `sitting` | The small one who sits, from part 2 |
| `room` | The file of a background that comes with them |
| `keepsake` | The file of something small of theirs, like a plushie. It sits by the husky's bed in Hologram's room, even while somebody else is out |
| `looks` | Colors, from part 3 |

- A see-through PNG looks best. Empty edges are cut off first, so measure `face` on what's left.
- A keepsake is a see-through picture too, about 160 by 200 pixels, standing on its bottom edge. The room is hi-bit pixel art with its lights off, so
  something a little dim fits in best. Its shadow and the light of the lamps are added for you.
- For a file, `"foot": 0.03` cuts that much off the bottom, so a pose stands flat on the edge. `"most"` is its longest side in pixels, usually 1600.
- For a picture, `"solid": true` says it has a background of its own. `least` is how narrow a piece of it still looks right, and `at` where
  that piece is, both from 0 to 1.

## 2. The small one who sits

This is pixel art, 200 by 200 dots, cut into parts that move by themselves. It takes three pictures, or four with an umbrella:

| Name | Picture |
|---|---|
| `down` | Sitting on an edge, legs hanging over it |
| `up` | The same with an umbrella up, for The Strip, where it rains. Without one, use `down` again |
| `shut` | The same as `up` with the eyes closed, for blinking |
| `happy` | The same as `up`, smiling with the eyes closed |

### Where everything goes

Everybody sits in the same place, or they'd float above the window or sink into it. In dots, from the top left:

- **They sit on row 147.** What they sit with ends there, and everything that hangs over the edge is below it.
- **Everything's between column 32 and 176, and row 4 and 198.** Their body is around column 95.
- **From column 144 on, only what hangs or floats**, such as a tail. The edge they sit on can end there.
- An umbrella takes the top 36 rows of that. Without one they're best kept free.

### Drawing them

Draw them yourself in any pixel editor and save PNGs of 200 by 200. Or have an image model do it, on a flat green background. A prompt that
works, with an outline of the seat or Pip's `sitting.png` as the reference:

> Pixel art on a 200 by 200 grid, every pixel the same size, no anti-aliasing. [Your character] sitting on an invisible ledge, seen from slightly
> to the side, legs hanging down over it. Whole body in the picture. Dark one-pixel outline. Flat pure green #00FF00 background, nothing
> else in the picture: no ledge, no shadow, no text.

Then for every other picture, give the model **the first one** and change one thing:

> Keep everything in this picture exactly the same: position, size, colors, outline, background. Only change the eyes: closed, as two
> short curved lines.

What helps:

- Always start from the original, never from an edited one. Small mistakes add up.
- Say exactly where something ends up and what's empty now. Vague or gentle wording tends to come back unchanged.
- One change per picture. Green clothes on green don't work: make the background see-through instead.

### Turning those into dots

```bash
python scripts/dots.py sitting.jpg pictures/sitting.png --look look.png
python scripts/dots.py closed.jpg "pictures/eyes closed.png" pictures/sitting.png
python scripts/dots.py happy.jpg pictures/happy.png pictures/sitting.png
```

The third name is the picture it was made from. Whatever hasn't really changed is taken from there dot for dot, so only the eyes blink and the
rest doesn't flicker. If it says thousands of dots are different after closing the eyes, the model moved something: have it try again.

`look.png` is large, with a line every 10 dots. Check there that they sit on row 147, and read off the places for the next step.

### Saying what moves

`sitting.json` says where the parts are. Boxes are `[left, top, right, bottom]` in dots, and the last two aren't in it anymore. This is Pip's:

```json
{
 "art": { "up": "pictures/sitting.png", "shut": "pictures/eyes closed.png", "happy": "pictures/happy.png", "down": "pictures/sitting.png" },
 "to": "sitting.webp",
 "crop": [32, 4, 176, 198],
 "seat": 147,
 "head": { "in": [[56, 24, 131, 94]] },
 "sway": [{ "in": [[127, 130, 166, 198]], "from": 134, "reach": 46, "by": 5 }],
 "legs": [
  { "in": [[66, 149, 90, 190]], "from": 150, "by": -3 },
  { "in": [[90, 149, 112, 190]], "from": 150, "by": 3 }
 ],
 "flick": [[86, 25, 101, 47, 1]]
}
```

- `head` nods on the beat. End it at the chin. Boxes under `not` are left out of it.
- `sway` is a tail, a cable, hair: it hangs from row `from`, swings all the way `reach` rows further down (below nought for up), and `by` is
  how far that is. `curl` moves its tip up and down.
- `legs` are always two. Each hangs from row `from`, and its bottom kicks `by` dots to the side.
- `flick` is the tip of an ear or antenna, and how far it goes.
- Leave `crop` and `seat` as they are.

There's more for later, all of it explained at the top of [`sitting.py`](../app/scripts/sitting.py): `wiggle` for toes, `poses` for hugging their knees and kneeling,
`between` for getting there, `bob` for what floats, `beside` for what's put down next to them.

```bash
python scripts/sitting.py path/to/sitting.json look.png
```

`look.png` has them in 15 positions. Look at it closely: a hole at the neck means `head` is too low, and a piece left behind means a box is too
small. `cut off:` means something's outside of `crop`.

Add the result to `mascot.json`. `"dots": true` keeps every dot as it is:

```json
"files": { "sitting": { "from": "sitting.webp", "dots": true } },
"sitting": "sitting"
```

Other clothes for where it doesn't rain go in `"outfits": { "socks": "a-file", "bare": "another" }`, and each is another `sitting.json`. One that says
`"like": "sitting.json"` only needs what's different.

## 3. Colors

`looks` are listed under Settings > Look while they're here, and the first is put on when they arrive:

```json
"looks": [{ "name": "Pip", "dark": true, "corners": "chamfer", "colors": { "accent": "#78ffd6", "back": "#060d14" } }]
```

- `colors` are plain ones like `#78ffd6`, or `#78ffd6c0` for see-through. The twelve that matter most: `back`, `panel`, `head`, `sunk`, `text`, `dim`,
  `accent`, `accent-deep`, `on-accent`, `spark`, `edge`, `rule`. All of them, with what they're for, are in [`tokens.ts`](../app/src/theme/tokens.ts).
- What you leave out comes from Hologram, or from Daylight with `"dark": false`.
- `corners`: `round`, `soft`, `chamfer`, `notch`, `scoop`, `ticket` or `brackets`.
- `"picture": true` puts their `room` behind the panes. `"oled": true` moves everything by a hair now and then. `"drip": true` has slime run down it.
- `text` on `panel`, and `on-accent` on `accent`, have to be easy to read.

## 4. Pack it and try it

```bash
python scripts/mascot.py path/to/folder
```

Then check, with music on:

- Portrait and face: Settings > Lunaris, and their pane (T)
- Sitting: Settings > Lunaris (your character's name once they're on), on panes, on windows and on Slim, in all three sizes
- The Strip and On stage in the Theater. There they sit; the singing and dancing are only Lunaris's

If Nocturne says the file is damaged, a name in `files` has something other than lowercase letters, digits and `-` in it. A file can be 60 MB at most.

## What only Lunaris does

Changing clothes herself, stretching, lying down to sleep, the sixteen faces, and dancing need pictures made for her alone. A mascot swaps clothes at
once, naps sitting up, and shows their usual or happy face instead. [How she's built](lunaris.md) is there if you'd like to add that to your
own copy of Nocturne.
