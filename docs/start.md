# Start here

Everything for making a pixel art character and bringing them to life, for you and for the AI helping you. Pick what you want to do:

| You want to | Read |
|---|---|
| Make a character of your own, from a drawing or only an idea | [Make a mascot](../kit/docs/mascots.md), then [Bring them to life](moving.md) |
| Put a small one in an app of your own | [A mascot for your own app](../kit/docs/pixel-mascots.md), then [Bring them to life](moving.md) |
| Give somebody new clothes, or new frames | [From an idea to an app](workflow.md) and [Characters](characters.md) |
| Work on Lunaris | [Lunaris](lunaris.md) **first**, then [How Lunaris is built](../kit/docs/lunaris.md) |
| Copy the frames out of an app you already have | [Recipes](recipes.md) |

## Your first character

1. **See it work.** Open `kit/docs/example-mascot/play.html` in a browser. That's Pip: three pictures, cut into parts, and about 40 lines of code. He's free to use
2. **Get three pictures:** as usual, eyes closed, and happy. The prompts are in [Make a mascot](../kit/docs/mascots.md#drawing-them). The second and third are made from the first, with one thing changed
3. **Turn them into dots** with `kit/app/scripts/dots.py`, and give it the first picture for the other two
4. **Cut them into parts** with `kit/app/scripts/sitting.py`, and look at its picture for checking, enlarged
5. **Bring them to life.** Start with a blink, a nod and the tail. [Bring them to life](moving.md) has every other movement, with its times
6. **Add them here**, under **Characters > New character**, when you want to paint outfits for them or draw more frames by hand

The scripts need [Python](https://www.python.org/) with Pillow and NumPy: `pip install pillow numpy`.

**Or do steps 2 and 3 in the studio:** a new character can start from [ready-made poses](characters.md#ready-made-poses), which sit where Nocturne needs them.

## The size to ask for

Dots aren't pixels. A model makes a large picture, and the studio reads the dots out of it. So **every prompt for a model needs three things: the dots, the resolution and the aspect ratio.**

| | Dots | Aspect ratio | Resolution | Pixels for each dot |
|---|---|---|---|---|
| **Small, sitting** | 200 by 200 | **1:1** | **1K**, 1024 by 1024 | 5.12 |
| **On a stage**, such as Star and Candy | 256 by 256 | **1:1** | **1K**, 1024 by 1024 | exactly 4 |

- **Always 1:1 for frames**, also for somebody tall. They stand in the middle with room around them. Anything else can't be turned into frames here, and the dots come out stretched or cut off
- **1K is enough.** Each dot is already 4 or 5 pixels, and only its middle is read. All of Star and Candy is 1K. Sitting, hugging and kneeling were made in 4K, and changing, sleeping and the faces in 1K: you can't tell which is which
- **2K and 4K** cost more, and don't add dots. They help when a model smears small things, such as toes or fingers, at 1K
- **The same size for every picture of one character.** A change is made from a picture of the same size and shape as the one it goes with
- **Set them, don't only write them.** On the Light table they're **Size** and **Shape**. In another app or on a website, look for the same two settings. In words alone, a model can ignore them
- **Shape > Auto** follows the frame, or is 1:1 without one. The other shapes are for portraits, rooms and backgrounds
- On this PC, ComfyUI makes 1024 by 1024 as well, with an edge of 12 pixels that the studio trims

A start for any prompt: *Square picture, 1:1, 1024 by 1024. Pixel art on a grid of 200 by 200 dots, every dot the same size.*

## Working with an AI

**Copy for an AI** at the top of Guides copies a message that says where these files are. Paste it in Claude Code or something like it, add your drawing, and say what you want.

If you're the AI, this is what to keep to:

- **Ask for a drawing or a description first**, and whether they sit, stand or both. Then say which pictures are needed before anybody makes them
- **You may not be able to draw.** If you have no tool for it, write out the prompts for their character and let the person make the pictures
- **Look at every result enlarged, next to what it was made from.** A number that says it's fine isn't enough
- **Give the dots, the aspect ratio and the resolution with every prompt you write**, and say where to set the last two: [The size to ask for](#the-size-to-ask-for)
- **One change per picture, always from the original.** Only what's really different is taken from a new picture, or it flickers
- **Move whole dots.** Nothing is resized, turned or smoothed. Enlarging is nearest neighbor, by whole numbers
- **Never change somebody's finished art.** New things go next to it
- **Say the price and wait for a yes** before anything that costs money. Painting on this PC is free
- **Keys go in Settings**, typed by the person. Never ask for one or print one
- **After two misses, stop** and say what's wrong, instead of trying a tenth time
- **What you find out goes in a file**: a recipe, the character's `script.py` or one of these guides. Next time nobody has the chat anymore

## Whose character it is

Pip and the scripts are under the MIT license in `kit/LICENSE`. **Lunaris isn't:** her name, her character and her pictures are © 2026 theyoshix, all rights reserved. Learn from how she's made, and make somebody of your own.

## What's in `kit`

Nocturne's own guides, with the scripts and the example they're about, exactly as they are there. They say `app/scripts` and `docs`, and both are in `kit`. Some of what they mention is only in Nocturne, such as its Settings, its colors and Lunaris's pictures.

`idol.ts` and `sitting.ts` are in there to read: they put a character together on a stage and on a window. They won't run by themselves.
