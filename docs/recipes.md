# Recipes

A recipe says how an app puts its pictures together, so the studio can copy every one of them. One file per app, in `recipes`. `Nocturne.json` is the example, and its
275 frames were checked dot for dot with Nocturne's own drawing code. The app's files are only ever read.

## Writing one

1. Find the app's sheets, and the code that draws them: which part goes where, in which order, and where the timing is
2. Write the recipe, and open Animate > Copy from an app. A mistake is shown there, in words
3. Look at **Not copied by this recipe**. Cover what's there, or put it in `leave` with the reason
4. **Prove it.** Have the app's own drawing code make the same pictures and compare every dot. Older exports can be out of date
5. Copy, and look at the frames

## What's in it

| | |
|---|---|
| `name`, `root` | The app, and the folder with its art |
| `finish` | The folder with the app's scripts for turning paintings into dots, if it has any: `outfit.py`, `outfit_next.py`, `compare.py` and `bring.py` |
| `sheets` | A name for each: `file`, `high` (rows in each part, one below the other), and `at` (where a part's top left corner goes in the frame) |
| `size` | How many dots a frame is wide and high. 200 if it isn't there |
| `names` | What the numbers in a column are called, for the names of frames. An empty one is left out |
| `numbers` | Lists for sums, such as something that's different for each outfit |
| `leave` | Pictures and parts nobody needs, and why |
| `animations` | See below |

An animation has a `name` and `parts`, which come after each other. `"for": {"wear": ["boots", "socks"]}` makes one for each: `{wear}` is its name, and `wear` its number.

A part has:

- `file` and `key`, for an order the app keeps in a `.json`. That's better than writing it out, since it's right after a change too. Or `rows`, written out
- `columns`: what each number in a row is. `ms` is how long it stays, 120 if there's none
- `label`: which columns the frame's name is made of. Text in a row is used as it is
- `layers`, from the back to the front: `[sheet, part, how many dots lower]`. The last two can be sums of numbers, columns and lists: `"14+act"`, `"0-nod"`,
  `"beside[wear]"`. A part below 0 isn't drawn

A row that's the same as an earlier one, apart from its time, is the same frame. A part that wouldn't fit in the frame is a mistake, not cut off.

## What it can't do yet

- Parts that bend or swing by themselves, such as the tail of Nocturne's stage outfits. Their poses are in `Nocturne stage.json`
- Movement that's worked out while the app runs. Nocturne's tail swings by itself while she changes, so its positions are frames of their own: "changing, tail"
