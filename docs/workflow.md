# From an idea to an animation in an app

This is about small Lunaris, sitting. Star, Candy and everybody else are in [characters.md](characters.md).

The whole way, for any app. **Start here** before touching anybody's art. It was written down on 2026-12-31, because too much of it only existed in a chat.
When a step changes, change it here in the same sitting.

| Step | What with | What comes out |
|---|---|---|
| 1. Copy what's there | Studio: Draw > Copy from an app | Every picture the app shows, 200 by 200, with its timing |
| 2. Paint what's missing | Studio: Light table. **This PC** (Qwen in ComfyUI) or Google | Large pictures on flat green |
| 3. Turn it into dots | Studio: Board. It runs `outfit.py`, `outfit_next.py` and `bring.py` | Finished frames, 200 by 200 |
| 4. Animate by hand | Studio: Timeline and Draw | Frames and a timeline |
| 5. Check | Studio: Checks, and the app's own checks | Nothing torn, doubled or flickering |
| 6. Into the app | Studio: Export on the Board, the Timeline or Draw, then by hand | Frames, animations, sheets and their order |

Step 6 is only half in the studio: it exports, and putting that into an app is still by hand.

Everything the studio makes goes in the **output folder**, which can be changed in Settings: `Animations`, `Dots`, and a folder for each batch. Never next to the art.

## 1. Copy what's there

An app keeps its art in parts and puts them together while it runs. `recipes/<app>.json` says how, and [recipes.md](recipes.md) says how to write one. The page
shows each animation as **Not here yet**, **Same as the app** or **Changed in the app**, and lists art that no recipe covers. That list should be empty, or have a
reason. Look at it before saying that everything was copied.

Never work from memory or from an older export: Nocturne's sitting frames from December 26 were out of date a day later.

## 2. Paint what's missing

**Always 1:1 and 1K (1024 by 1024)** for frames, for 200 and for 256 dots: [the size to ask for](start.md#the-size-to-ask-for). On the Light table that's **Size** and **Shape**.

- **Which frames:** a new outfit of small Lunaris needs 16, and 9 more if there are boots or socks to take off. `python -B characters/Lunaris/tools/to_paint.py <new folder>` makes them,
  with a list of which other frames get their clothes from each. Everything else is the same body with another face, foot, tail or boot. Putting those together isn't
  a tool yet
- **Her colors:** the 16 poses in `body` were each a few shades off from Nocturne, up to 14 in the skin, and every outfit made from them had that too. `characters/Lunaris/tools/colors.py`
  evens it out against Nocturne's own frames, in every run (`Nocturne colors`, next to `New way`) and in the frames from `to_paint.py`. The poses themselves stay as they were
- **New paintings of her 16 poses:** Pictures puts her own hands, legs and feet back too (`Hands and feet: Her own`). It knows a pose by its name, such as `03 Hug 2`, or by the
  frame it was made from, so don't rename the frames to paint. `characters/Lunaris/tools/materials.py` finds the outfit's colors, which the Gold Coat and Raincoat have written by hand; they're saved
  in `Colors.json`. Pictures that sit up to 5 dots off are moved back. Several rolls of a pose come out as `03 Hug 2` and `03 Hug 2, 2`
- **The 9 frames for boots and socks** work the same way: her hands, legs, socks and boots come from the frame itself, only the clothes from the painting. `acts.py` next to the
  outfit scripts cut them into parts (`acts/17 Pulls parts.png`, which can be fixed by hand). `characters/Lunaris/tools/acting.py` finishes them
- **Boots or stockings need no painting.** Paint her barefoot, and choose the legs on the Board: Bare, Stockings or Boots. They're her own, from `masters`. Only shoes that aren't hers
  have to be painted, and then they stay as painted. An outfit that covers her legs has no such choice
- **No originals needed:** a finished frame is enlarged on green and reads back exactly. That was tried with all 275
- **Background:** the ready-made prompts end by asking for flat green. With Transparent on, take that sentence out
- Start from a finished frame of the same pose, barefoot if she wears something else on her legs. Copied frames can be the guides
- If the model keeps getting a pose wrong, color the skin that the clothes will cover in the cloth's color first. For the kick that worked in 1 of the first
  2 tries, when words alone worked in 0 of 6, and the one that was picked (6103) was made that way too. The example is `Gold Coat/Next/Kick tries/kick.py`
- **Painting on this PC**, from the Light table: her frames (`Results/Frames to paint`), a picture of the outfit, every piece of it in words, and how far down her legs it goes
  (**None**, **Knee**, **Ankle** or **Feet**, which is for socks). Click the cloth on her legs for its color. ComfyUI has to be running, and it's free. One picture at a time, saved
  as it's done, and afterwards they're on the Board by themselves. If ComfyUI is stuck, restarted or out of memory, the batch says so, keeps what's there, and **Go on** makes the rest.
  `Guides` in the batch's folder has what was sent. `characters/Lunaris/tools/local.py` makes it with `locked.py`, `src-tauri/src/comfy.rs` does the painting
- **Paw socks: use Google.** Decided on 2026-12-31. This PC is for the other outfits; what follows is how far it got with socks
- **Socks follow her real feet.** The guide already has them in the sock color, with her own heel, arch and shading, and the background around them is locked so they can't grow.
  Filled in as one flat color, they came out as round mittens. Click a sock for its color too. Asking for "a shade darker" soles made them brown, so the words now say one light color, and one print by the toes.
  Check the prints: a foot seen from the side can still get one. The
  `Pajama-Socks-Hug`, from Google, is what they should look like
- Painted from the studio so far: 03 Hug 2, 08 Kneel 3, 10 Sleep and 16 Kick, all in the pajamas (`Pajamas, light soles`). The other 21 haven't been tried there
- It only knows her 26 frames, by their names. 17 to 25 can't have clothes below her knees, because of her stockings and boots (see *Outfits with short socks*)
- **The same thing by hand: Lunaris 10** (*Paint only the clothes*, in ComfyUI). It starts from a guide with the covered skin in gray, locks everything that's hers while painting, and
  puts her own dots back afterwards. With the same seeds, the kick's legs came out right in 2 of 2, against 0 of 1 for Lunaris 8 with the first of those seeds. Its folders in ComfyUI's
  `input` (`Lunaris clothes, to the knee`, `bare legs`, `covered legs`, each with `, locks`) are made by `python -B locked.py folders <input folder>` in `art/Outfits`, and
  `locked.py` paints single poses the same way. Lunaris 8 is still the one for anything that hangs over her legs, such as a wide skirt
- One pose first. After two misses, stop and say what's wrong
- Anything that costs money: say the price, and wait for a yes

## 3. Turn it into dots

For Lunaris it's **the exact method** in [How Lunaris is built](../kit/docs/lunaris.md#the-exact-method). Don't improve it, and don't write another importer. In short: nearest neighbor
only, 200 dots, the middle of each, green cut away, a dot is there or it isn't, colors matched to a finished picture, and only what really changed is taken.

**The Board** does it, under **Add**. **An outfit from Nocturne's tools** finishes every painted pose the old and the new way. **Paintings** is for single ones, each with the finished frame it was made
from, and **Into dots** on the Board or in Batches fills that in by itself. Each time gets a new folder in `Dots`. The scripts run unchanged on a copy that's thrown away
(`characters/Lunaris/tools/finish.py`), so what comes out is what they'd make themselves, dot for dot: `cargo test real_paintings -- --ignored` proves it. Anything in red means that something
of hers changed, that the picture doesn't line up, or that it was made from another one. Look at those before using them.

Our own ComfyUI paintings of 1024 have an edge of 12 pixels. **Pictures** trims it by itself and says so. Pictures from Google don't have one and are left whole.

**Entirely new frames**, such as more steps of taking off socks or of a dance, are finished with **Pose: New frame** (`characters/Lunaris/tools/newframe.py`). Choose the finished frame each was made
from. A batch that was sent with the New frame prompt has both filled in already.

- What's the same as in that frame is the frame's, dot for dot. If only her head moved, up to 6 dots, it's the frame's head in its new place
- What moved is as Google painted it, in the exact skin, hair and cloth colors of the frame. Nothing is put back where her hands and feet used to be
- It comes out as `New` and the old name, so it's never taken for the old frame. From then on it's a frame like any other: choose it under Made from for the next one, or for an outfit
- **Look at what moved**, enlarged. That part is Google's drawing, and nothing here knows if a hand has five fingers
- Without a frame, or if everything moved, there's little or nothing to splice. For a dance, make each frame from the one before it

Tried on 2026-12-31 with Google's originals of 7 boots and socks frames, as if they were new, and 2 idol dances. Taken for a usual pose instead, 3 of those 7 got the old hands as well.
The studio warns when it notices that (never wrongly in 69 real pictures), but a small change can slip through, so choose New frame yourself.

**Two ways to tell her from her clothes**, for her usual poses, and it picks one by itself:

- **By place** (`characters/Lunaris/tools/place.py`), whenever her head, hands and tail are at least 97% where they were. It works for all 26 frames and any color. Google's pictures are that exact:
  100% of the hand and tail dots in the red pajamas. What's the same as in the frame is the frame's, everything else is as painted. It's how her own art was made
- **By color** (the outfit scripts), only for paintings that moved her, such as Qwen's without a lock. It loses red, pink and brown clothes, and parts of green ones, so painting that
  one again is better than using it for those

`python -B characters/Lunaris/tools/try_colors.py` tries every frame in 8 colors, with bare and covered legs, and counts wrong dots: 416 of 416 were fine on 2027-01-01. Give it 4 colors at a time in two windows, and it's done in a minute and a half. It dresses the hood behind her neck as well, since leftovers hid there once. **Run it after changing any of this.**
**Green clothes** are recognized, and then only the flat, bright green around her is taken away. Clothes as bright as that background can't be told from it.

**Every step at full size** is saved by Pictures with `Her own`, in `Full size` inside the result. That's the order she was first made in:

| Folder | What it is |
|---|---|
| `1 As painted` | The picture as it came. 1K is enough, since a dot is 5 pixels there |
| `2 Enlarged` | 4096 by 4096, nearest neighbor |
| `3 Spliced` | Her own face, hair, skin, hands, feet and tail over it, at the edges of the dots. The clothes are the painting's |
| `4 Cut out` | Without the green |
| `5 Dots` | 200 by 200, with the clothes' colors evened out |

`characters/Lunaris/tools/fullsize.py` does it, after the first splicing script (`cutall.py`, December 2026), which only existed in a chat. Glass shows 3 and 4 as layers.
A frame that was painted again with nothing changed is recognized by her usual clothes, and says how many dots came out differently.

**Google's originals still exist**, in `art/Lunaris Pixel`: `Lunaris Change 0` to `7` (taking off her boots and socks), `Stretch`, `Sleep` and `Face` at 1K, and sitting, hugging
and kneeling at 4K. The pictures in `Changing/4096`, `Stretching/4096` and `Asleep/4096` aren't originals: they're the 200 dots enlarged, and have nothing more in them.
All 26 frames to paint have an original. They went through the splice on 2026-12-31: `Results/Dots/Google originals 1/Full size/3 Spliced` (and `Google originals 2` for 26) is the whole set at 4K on green, with
the names the studio knows, ready to paint outfits from.

**Pictures that are already there** go in the same way: **Add**, then **Paintings**, or drop them on the Board. Any square size works, and so does any file name. The studio looks at where her hair and
skin are and says which of her frames it is (`which` in `finish.rs`), or asks when two are too close. On 2027-01-01, 119 of 121 paintings had the right frame ahead, and the other 2 were ties that it asks about.
**Made from** is only for poses that aren't one of her frames, and takes large pictures too. A closed umbrella next to her is left out of 26 by itself.

**26 No umbrella** was added on 2027-01-01. It's how she sits once the umbrella is away, with that hand on her lap, and Nocturne starts hugging, kneeling and kicking from it. Its original is
`Umbrella closed` in `art/Lunaris Pixel`, which has her boots on and the closed umbrella next to her. Nocturne cut the arm out of that, so the frame is 01 with Nocturne's own arm: `characters/Lunaris/tools/lap.py`
made its parts, in `body` and `masters` next to the outfit scripts. Those scripts only know 16 poses and weren't changed. `lap.know` tells them about it while they run.
At 4K, the arm is Google's original and the rest is the spliced 01.

**Known:** `bring.py` takes an outline dot with a lot of yellow in it for one the green got into, and gives it her skin's outline. On the Gold Coat's kick that's 4 dots.

The scripts are in `art/Outfits` of Nocturne's folder, with a copy in `kit`. The private pictures they need are only there and in [her pack](characters.md#packs). Without those, Lunaris is finished like everybody else, by `tools/general.py`:

| | |
|---|---|
| `outfit.py` | An outfit in 16 poses: paint, finish, fix. How to use it is at its top |
| `outfit_next.py`, `compare.py` | The trial version, and what got better or worse. It takes over once it's better in every pose of every outfit and the person agrees |
| `bring.py` | One new picture |
| `masters.py` | Her hands, legs and boots, which every outfit shares |

**Never redrawn:** her face, hair, hands, feet, tail, and the shape of her legs, knees and calves. They come from finished art, dot for dot.

## 4. Animate by hand

- Copy a frame and move only what should move. Everything else stays the same dots, or it flickers
- Move whole dots. Never resize, turn or smooth anything smaller than a whole boot
- A few pictures are enough: toes are 2, a quiver is 2, and getting to another pose takes 3 on the way
- Times that work: on the way to a pose 50 to 70 ms, a quiver 90, a tug 60 to 150, a wiggle 130, a twitch 110, a blink about 150, and a pose that's held 260 to 420
- In what's only moved, no new colors. The outline is one dot wide

## 5. Check

Show **Changes** on every frame: only what should move may light up. Half dots, Green left and Loose dots should be 0, and New colors only where something was painted.
Then play it at normal speed, and look at it enlarged next to the original.

## Outfits with short socks

The plan for the pajamas and paw socks, from 2026-12-31. She doesn't wear boots with them, so taking them off is a scene of its own, not frames 17 to 21:

- She pulls off one sock, then the other, and they end up in **a small pile next to her**, not stuffed into boots
- 23 One sock, 24 Other sock and 25 Holds are the poses to start from, with short socks and without the boots. Those are new frames, so nobody has painted them yet
- Afterwards the pile stays where the boots would stand. Every barefoot frame of that outfit needs it, so it's one small picture of its own that's put on top

## 6. Into the app

Only when the person says so. Nocturne's own art is never changed: something new is added next to it, by the steps in its `docs/lunaris.md`. Afterwards add it to the recipe,
so that it's covered from then on.

## So nothing gets lost

- Every animation keeps how its frames came in `originals`. Taking a frame out of an animation leaves its file there
- Copying from an app never goes over anything. If the app changed, there's a second copy
- Whatever a script knows that isn't obvious goes in a recipe or in a file here, not only in a chat
- Before redoing something from memory, search the saved chats and these files for how it was done
