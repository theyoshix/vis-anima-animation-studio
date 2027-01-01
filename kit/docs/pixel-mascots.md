# A small mascot for your own app

How to draw, cut and animate a small pixel character like the ones in Nocturne, for any app. For one inside Nocturne you don't need this page:
see [mascots.md](mascots.md).

It's written for people and for the AI helping them. Working in Claude Code or something like it, say *“Read docs/pixel-mascots.md, and help me
bring this character to life in my app”*, and give it your drawings.

**See it work first:** open [`example-mascot/play.html`](example-mascot/play.html) in a browser. That's Pip in about 40 lines of code, with nothing else from Nocturne: he
breathes with his tail, blinks, nods along as you type, likes being clicked, and falls asleep.

## The idea

Don't draw an animation. Draw **one picture**, cut it into parts, and move those. A blink is a second head, a nod is the head one dot lower, and
a swinging tail is five tails. So:

- Everything that isn't moving is exactly the same from one moment to the next, and nothing flickers
- Parts mix freely. Three legs, five tails and four heads are already 60 different pictures
- A new face later goes with everything there is

## What the pictures have to be

Give an AI this list as it is. Each one is there because leaving it out went wrong.

1. **200 by 200 dots**, every dot the same size, and nothing smoothed. Dots are there or not: no half see-through edges
2. **One pose, from slightly to the side**, all of them in the picture, with a dark outline one dot wide
3. **The line they sit on is row 147.** Whatever hangs over it is below. Change it if you like, but it's the same in every picture
4. **A flat background that's nowhere on them.** Green usually, or see-through for somebody green
5. **What's going to move is easy to cut off:** a tail that isn't in front of the body, two legs with a gap between them, a neck or collar where the head ends
6. **No two parts the same color where they touch.** A black sleeve on a black skirt can't be told apart when cutting. Give one a lighter edge
7. **At least three pictures:** as usual, eyes closed, and happy. Each is made from the first one, with one thing changed

[mascots.md](mascots.md#drawing-them) has prompts for image models that work.

## Cutting it up

The scripts in [`app/scripts`](../app/scripts) do this for any character. They need Python with Pillow and NumPy.

1. **`dots.py`** turns a drawing into 200 by 200 real dots. Give it the first picture as well when it's a changed one, and it takes over only what's
   really different. This is what stops flicker
2. **`sitting.json`** says in boxes where the head, tail and legs are. [mascots.md](mascots.md#saying-what-moves) explains it, and [Pip's](example-mascot/sitting.json) is a good start
3. **`sitting.py`** cuts and moves the parts and makes the finished picture, plus one to check

**Look at the picture for checking, enlarged, every time.** The usual trouble:

| What you see | What it is |
|---|---|
| A hole at the neck when they nod | The head's box goes down too far |
| Bits left behind when something moves | Its box is too small |
| Two tails | It's still in the body's picture as well |
| A shimmer when they blink | The model redrew more than the eyes. Run `dots.py` with the first picture |
| Pieces of the wrong part | Two parts of nearly the same color. Use smaller boxes |

## The finished picture

144 dots wide, and one part of 194 rows below the other. They sit on row 143 of each.

| Part | What it is |
|---|---|
| 0 to 4 | The tail, from one side to the other |
| 5 to 7 | Legs: still, one kicking, the other kicking |
| 8, 9 | The body, with an umbrella and without. Without one they're the same |
| 10 to 13 | The head: awake, eyes closed, happy, flicking an ear |

Draw them in this order: tail, legs, body, head. All go in the same place, only the head goes a dot or two lower to nod.

## Bringing them to life

What makes them seem alive isn't more pictures, it's **when** things happen:

- **Never on a fixed beat.** A blink every 4 seconds looks like a machine. Once in every 4 seconds, at a different moment each time, doesn't. `now` in `play.html` does that
- **Short.** A blink is about 0.15 seconds, a nod 0.1, and a happy face a second or so
- **They answer to something.** Pick two or three things in your app, and what they do about them

| Something happens | They |
|---|---|
| Somebody's typing, or music plays | Nod along, kick their legs |
| It's done, saved, or a goal's reached | Are happy for a second or two |
| They're clicked | Are happy, then a bit fed up if it goes on |
| Something went wrong | Look worried. Never blame anyone |
| Nothing for a while | Fall asleep, and wake up when somebody's back |

- **One place decides, another draws.** Work out from the time and what's happened how they look right now, as in `look`. Keep that apart from the drawing, and it can
  be tested and changed without touching a picture
- **More only when this feels right.** In order of what it's worth: more faces, lying down to sleep, being carried, changing clothes. [How Lunaris is built](lunaris.md) shows all of it, and what went wrong

## Being a good guest

- Draw only when something's changed, a few times a second at most, and stop completely when they're asleep or can't be seen
- A whole number of screen pixels for every dot, and `image-rendering: pixelated`. At 150% scaling, count real pixels
- Never in front of something people need. Have them move, or let clicks through
- A switch to turn them off, that's easy to find. Hold still for people who turned animations off in their system
- No sound unless somebody asked for it

## Learning from somebody else's mascot

**With a folder that has the drawings in it**, follow one picture all the way through, in this order:

| Look at | To learn |
|---|---|
| The original drawing, next to the 200 by 200 one | How much detail survives, and how thick lines and eyes have to be |
| The usual picture, next to eyes closed | How little changes. Compare them dot by dot: only the eyes should differ |
| `sitting.json`, with its boxes drawn over the 200 by 200 picture | Where to cut a head, legs and whatever swings, and what was left out with `not` |
| The finished picture | How the parts look by themselves |
| Frames, if there are any. Their names can say for how long each is shown | Timing: how short a blink and a nod are, and how long nothing happens |

Then do the same steps with your own drawing. Copy the method and the sizes, but not the boxes: those only fit the character they were made for.

**With only a `.mascot` file**, which is a zip with another name, there's `mascot.json`, saying what each picture is for, and the finished pictures. The one for sitting is laid
out as in the table above. It's good for comparing sizes, but the drawings and boxes aren't in it.

**Learn from how it's made, not from who it is.** The character belongs to whoever drew them. Don't publish their pictures, hand them to an image model, or make somebody who
could be taken for them, unless they've said that's fine. Pip is free to use, and Lunaris's pictures aren't.

## Done when

- [ ] Nothing's torn, doubled or missing in the picture for checking
- [ ] Only what should move does. Put two moments on top of each other to see
- [ ] They sit on the edge, not above it or in it
- [ ] They're nice to have around for ten minutes, not just one
- [ ] Asleep or hidden, the app draws nothing
- [ ] They can be turned off
