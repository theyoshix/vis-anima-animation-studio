# Vis Anima Animation Studio

Make a pixel art character, give them outfits, and bring them to life. A Windows app.

![The Board, with a fox's first frame done and gray bodies where the others go](.github/pictures/board.png)

Describe somebody or bring a drawing, and the studio takes it from there: it paints them in every pose, turns the paintings into clean dots, and lets you animate them by hand.

![A gray body, the fox that was painted on it, and the same fox in 200 by 200 dots](.github/pictures/fox.png)

## What it does

- **Starts from ready-made poses.** 14 plain bodies show an image model where the head, hands and feet go. The sitting ones are exactly where [Nocturne](https://github.com/theyoshix/nocturne) needs a mascot
- **Paints** characters, outfits and new frames with Nano Banana 3
- **Turns paintings into pixel art.** What a change didn't touch stays the same, dot for dot, so nothing flickers
- **Keeps track** of every outfit, frame by frame: what's done, what's missing and what to check
- **Animates in whole dots.** Copy a frame, lasso an arm, move it, and draw what it uncovered
- **Exports** frames, sprite sheets, GIF and moving PNG
- **Packs** a character into one file, to back up or share, with a password if you like. Opening a newer one keeps what you changed
- **Comes with guides** for making a mascot from nothing, for you and for an AI helping you

![All 14 ready-made poses](.github/pictures/poses.png)

## Get it

Download the installer from [Releases](https://github.com/theyoshix/vis-anima-animation-studio/releases/latest). It needs Windows 10 or 11, and brings everything else along. Windows may warn you that it doesn't know the app yet: **More info > Run anyway**.

Then choose **New character**, or read **Start here** under **Guides**.

## What it costs

The studio is free. Painting needs a **Google AI Studio key of your own**, and Google bills you for it: about 2 cents a picture in a batch, and about 5 right away (January 2027). The studio shows an estimate and asks before it sends anything. Drawing by hand, and everything after painting, costs nothing.

Your key is kept in Windows' credential store. Your pictures stay on your PC, except the ones you send to be painted.

## Read more

- [Start here](docs/start.md): every guide, and what it's for
- [What's in the studio](docs/pages.md): every page, and the keys for drawing
- [How it's built](docs/code.md): running it from its code, and what each file does

Its sibling is [Vis Anima](https://github.com/theyoshix/vis-anima), an editor for 2D puppets.

## License

MIT for the code. The studio comes with Lunaris, who shows how it all works: she and every picture of her are © 2026 theyoshix, all rights reserved. See [LICENSE](LICENSE).

The fox was made up for these pictures, and painted with Nano Banana 3.
