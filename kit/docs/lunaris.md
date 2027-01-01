# How small Lunaris is built

For whoever changes her: which script makes what, what plays it, and what to watch out for. Every script says at its top exactly what it
takes, and that's kept up to date. This page is the map. To make a mascot of your own, see [mascots.md](mascots.md) instead.

Her original pictures aren't in the repo, so the scripts that cut them only run where those are (`art/Lunaris Pixel`). What they make is.

## The parts

| Script in `app/scripts` | Makes, in `app/src/luna` | What it is |
|---|---|---|
| `sitting.py` with `lunaris/sitting.json`, `-socks`, `-bare` | `lunaris-sitting`, `-socks`, `-bare` | Sitting, in each outfit: tail, legs, body, head, blinking, knees up, kneeling |
| `changing.py`, then `sitting.py` with `sitting-change.json` | `lunaris-change` and its `.json` | Boots and socks on and off |
| `napping.py` | `lunaris-nap` | Lying down, dreaming, yawning, the umbrella |
| `stretching.py` | `lunaris-stretch` and its `.json` | Stretching, rubbing an eye |
| `pajamas.py` | `lunaris-pajamas`, `-bare`, `-change` and its `.json`, `-nap`, `-stretch` | All of it in her pajamas, in paw socks and barefoot |
| `faces.py` | `lunaris-faces` | Sixteen faces that go with anything she wears while sitting |
| `idol.py` | `lunaris-star`, `lunaris-candy` | On stage: singing, dancing, jumping |
| `dots.py` | | Any drawing on green into 200 by 200 dots. For new things and for mascots |

Those `.json` files next to the pictures are the order things are played in: a picture, for how many milliseconds, which face, how far down her head is.

Each has an `-export.py` that saves large cutouts, GIFs and emoji for use outside Nocturne. `moving.py` writes those.

## Who draws her

She's drawn in two places, and **a change to one nearly always needs the other**:

- **In the page:** `src/luna/sitting.ts` puts her together and decides how she sits. `src/luna/perch.ts` has her on a pane: dragging, clicks, sleep, making
  room for buttons. `src/theater/strip.ts` and `stage.ts` use the same.
- **On windows:** `src-tauri/src/sitting.rs`, a window of her own that goes on while Nocturne's in the tray. `Mind` decides how she sits on a thread of its own, and her
  windows are on another, so dragging Nocturne never waits for her.

On stage it's only `src/theater/idol.ts`. `src/luna/who.ts` decides who's here and what they wear: `worn()` is what she has on right now, and `out()` has her put her
boots on for The Strip.

## Numbers both sides share

- A picture is 200 by 200 dots. 144 by 194 of it is used, and she sits on row 143 of that (147 of the 200). Her clothes with boots next to them are wider **on the left**.
- Parts are below each other in one picture: 0 to 4 tail, 5 to 7 legs, 8 and 9 body with the umbrella up and down, 10 to 13 her head awake, asleep, happy and
  flicking an ear. Then what not everybody has: 14 toes, 15 hugging her knees, 16 kneeling, 17 to 22 on the way there, 23 the umbrella next to her.
- `legs` in a `Look`: 0 to 2 still or kicking, 3 and 4 the same where it's quiet, 5 hugging her knees, 6 kneeling, 7 asleep, 8 to 13 on the way, 14 tapping her boots.
- `head`: 0 to 3 as above, and from 4 on `FACES` in `faces.py`, in that order. `plain` is what a mascot without them shows.
- Late is from 9 PM to 7 AM.

## When she does what

| | |
|---|---|
| On the beat | Nods, kicks every fourth beat, sways over four. Where it's quiet only her toes move |
| A drop | Deeper nods, starry eyes for 3 seconds |
| Clicked | Happy, a wink or a blep, then shy, flustered, embarrassed, and a pout from the fifth in a row |
| Carried | Surprised, and a pout after 4.5 seconds. Put down: smug or a blep |
| 4 songs skipped, each within 10 seconds | Pouts for 5 seconds |
| A heart | Flirty or a wink |
| Something she does in the chat, like \*winks\* | The face that goes with it: `src/luna/moods.ts`. Not while she's asleep |
| Synced lyrics | Hums along for three lines, or just listens for three |
| Every 40 seconds or so | Whatever's on her mind, for 2.8 seconds |
| Every 4 to 7 minutes | A stretch |
| No music | Stretches, yawns, lies down, dreams. Waking up she rubs an eye and stretches |
| The mouse needs what's behind her feet | Kneels until half a second after it's gone |

## The exact method

This is how all of small Lunaris was made, and it still makes every one of her pictures again, byte for byte. `python scripts/prove.py` shows that.
**Don't improve it.** Every new way of reading her pictures so far has been worse. What's in `src/luna` is what anything new has to match.

1. **Upscale.** A picture under 4096 pixels is made 4096 with nearest neighbor, never anything smooth. The first poses were done from 4K. The later scripts read
   1K as it is, which comes to nearly the same, since they only look at the middle of each dot
2. **Read the dots.** She's 200 by 200 of them. For each one, take the middle, from .3 to .7 of its width and height, and the median of that. The edges are where a
   JPG mixes colors. Never leave out rows, average, or work out a different number of dots: her sleeping pictures are really drawn in 250, and reading them as 200
   still looks better than anything else that was tried. Stage outfits are the exception, with 256: `idol.py`
3. **Cut.** Green is `g > 90`, `g > 1.3 r` and `g > 1.3 b`. A dot is there or it isn't, never half. What's left has its green lowered to the larger of red and blue
4. **Match the colors** to a finished picture of hers (`lstsq` over the dots that are the same in both). A new pose has nothing to compare with, and uses what was
   found for another one: `RIGHT` in `napping.py`
5. **Outline** that came out olive gets `(72, 40, 44)`. Skin at an edge gets the nearest color she really has: `snapped` in `changing.py`
6. **Splice.** Only what's really different is taken from the new picture. The rest comes from the finished one, dot for dot, or she flickers
7. **Cut into parts** and put them below each other in one lossless `.webp`. Boxes and rows are in the scripts and in `scripts/lunaris/*.json`
8. **Animate** by moving whole dots: the tail and legs swing a row at a time, the head drops on the beat, and anything else is a picture per step. That's `sitting.ts`
   and `sitting.rs`, and `idol.ts` on stage
9. **Enlarge** by whole numbers with nearest neighbor only. The 4096 px cutouts are her 200 dots at 20 pixels each, not a cleaned-up JPG

In which order, since some need what others made: `sitting.py` with `sitting`, `-socks` and `-bare`; `changing.py`; `sitting.py` with `sitting-change`; `stretching.py`,
`faces.py`; `napping.py`. `idol.py` goes by itself. It was last proven with Python 3.14, numpy 2.5 and Pillow 13.

`npm run check` fails if any finished picture of hers changes. A new one is added with `node scripts/check-art.mjs --add`.

## Bringing in a new picture

1. **Is there a finished one already?** Every pose she has is in `art/Lunaris Pixel/Outfits`, as 200 px and 4096 px cutouts. Use those, never the JPG they came from
2. Otherwise run `dots.py` on it, **with the finished picture it was made from**. That's steps 1 to 3 and 6 above
3. Match her colors and outline, steps 4 and 5
4. Compare it with the finished picture dot by dot, and look at it enlarged next to the original. Only what was meant to change may be different

## Adding something

**A face:** draw it from her usual one with the umbrella closed, changing only the face and ears. Add its name to the **end** of `FACES`, run `faces.py`, add its number in
`sitting.ts` and `sitting.rs`, raise the highest number in `Look::unpack`, and decide when it shows, in `sits` and `Mind::feels` or where something happens to her.

**Something she does** from beginning to end: `changing.py` is the one to copy. Take whatever hasn't changed from pictures she already has, or it flickers. Put the
order in a `.json`, so both sides play the same.

**An outfit:** a `.json` that's `like` `sitting.json`, a name in `who.ts` and in `outfit` in `sitting.rs`, and a line in the Wardrobe in `settings/pages.ts`, which makes its picture from the same parts. Changing into it needs pictures of its own.
Her pajamas (`clothes` in `store.ts`, next to `outfit`, which is her feet) have sheets for everything she does. Asleep and stretching, the barefoot upper bodies come after the ones in socks. No boots go with them, so she neither puts any on for The Strip nor takes them off afterwards.

**Her tail while she sleeps needs extra attention in every new outfit.** It's drawn over her from the finished pictures, and where it starts only suits her skirt: the same spot on
pants is the back of her thigh. Look at it enlarged, in all nine tail positions, asleep and yawning, and ask where it seems to grow from. It should be her lower back, at the
waistband, and never her thigh or her belly.

One position that works is the one in `pajamas.py`: 22 dots right and 9 up from where it is in `lunaris-nap`, so it comes over her hip from behind, right where her pants begin.
It starts two dots above her outline with a dark edge, the rest of its root is left out because that's behind her, and whatever it lies on is drawn before it, her shirt's hem too.
Hiding it behind her altogether doesn't work: then it seems to come from her belly.

**A dance:** pictures from the outfit's original one, `OUTFITS` in `idol.py`, and the steps in `idol.ts`. Every outfit has a character: Star is energetic, Candy dainty.

## What went wrong before

- **Boots:** hers are cute ankle boots. Models draw combat boots unless told.
- **Flicker:** anything a model redraws is slightly off. Only take what's really different.
- **Dark on dark:** her sleeve, skirt and tail are nearly the same color, so cutting by color takes pieces of the wrong one. Boxes and single dots (`patch`) are safer.
- **Her tail** moves by itself. If it's still in a picture as well, there are two.
- **JPGs** smear skin into the outline and lose faint blushes. See `snapped` in `changing.py` and `mark` in `faces.py`.
- **Nothing drawn while nothing changes.** Every timer ends when what it's for is over, and asleep without music she only wakes the PC for the next dream.

## Trying it

- `npm run check`, and `cargo test -- sitting` for the parts of it that are in Rust
- Look at every sheet enlarged, on a color that isn't in it
- Watch it once on a pane **and** on a window, with music, paused, and in The Strip
- In a debug build her window listens for a few messages so tests don't have to wait or move the mouse: `DROP`, `PRETEND` (the hour) and `MOUSE` in `sitting.rs`
