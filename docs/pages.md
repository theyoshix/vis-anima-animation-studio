# What's in the studio

## The pages

- **Board**: every outfit with its frames. A ghost isn't painted yet, a corner means it's to check, and a bar on top means it's kept. Pick frames and paint them, and drop paintings on it to turn them into dots. They can be any size and have any name: it recognizes which of her frames each one shows, and **Frame** changes that. **Details** puts experiments together into one outfit, or hides one. **Right-click an outfit** to hide or delete it: its finished runs in `Results/Dots` go to the Recycle Bin after a question, and her own frames, the reference, Batches and Draw stay
- **Glass**: a frame up close, with its layers apart: the frame it was made from, the painting and the dots, and what's between them when it was made at full size. **Keep**, **Redo** or **Edit dots**. K keeps, left and right go through the frames
- **Timeline**: a scene playing in up to four outfits. **+** between two steps makes a new frame there, painted or drawn by hand. Click a step to change its time
- **Draw**: see below
- **Light table** and **Batches**: any pictures with any prompt, and everything that was sent

What the Board is told (what's kept, hidden or put together, new steps and their times) is in `Results/Outfits.json`. The frames themselves are found in `Results/Dots`, so without that file only those choices are gone. The newest version of a frame is the one that's used, unless an older one was kept after it. **Google always shows the price first.** This PC starts right away, because it's free.

## Animating by hand

Drop finished frames on **Draw**, or choose a folder. They have to be as large as the open character's: 200 by 200 dots for small Lunaris, 256 by 256 for Star and Candy. Others are left out. The usual way to work: **Copy** a frame, **Lasso** or **Box** what should move, drag it by whole dots (or use the arrow keys, Shift for 8), then **Draw** what it uncovered. What wasn't touched is the same dots as before, so it can't flicker.

- **Compare with** picks another picture: the frame before or after, this one at the **Start**, **Her own** frame that it was painted from, or the **Painting**. **Show** puts it behind, on top as a ghost, or marks every dot that's different
- **Take** paints with the dots of that picture, in the same place. With **Lasso** and **Box**, **Pick up from** lifts a piece of it, to move and place
- **Checks** counts half dots, green that was left, loose dots and colors no frame came with. Click one to see where
- The timeline can show a frame more than once. A step only has a frame and a time
- Keys: Space plays, left and right change the step, B E T L M are the tools, Alt+click takes a color, Ctrl+Z and Ctrl+Y, Ctrl+C and Ctrl+V for what's picked up, also into another frame. Scroll zooms, and the right mouse button moves the view

It saves itself to `Results/Animations/<name>`: `frames`, `originals` (as they came) and `animation.json`. **Export** adds `sheet.png` (frames under each other), `sheet.json` (`steps` are `[frame, milliseconds]`, like Nocturne's), `moving.png`, which plays in a browser with every color, and `moving.gif`.

**Export** on the Board takes a whole outfit: its finished frames in dots and in 4K, and its scenes as they play on the Timeline. The Timeline has one for the scene that's open. Each goes to a new folder in `Results/Exports`.

**Edit dots** in Glass opens a frame here with the others of its scene, and **Put back in** makes it the newest version of that outfit's frame.

Turning paintings into dots needs Python with numpy and Pillow. The installer brings it along. In Settings, **Output folder** is where everything goes. After changing it, the studio offers to copy animations and dots along. Batches stay where they were, and still open.

**Copy from an app** shows what an app has, whether it's here, and whether the app changed since. `cargo test recipes -- --include-ignored` proves Nocturne's recipe.

For trying it with `npm run dev`, put frames in `test-frames`. The Board shows what's in `Results`, and only looks at it.
