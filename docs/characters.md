# Characters

The studio works on one **set of frames** at a time: small Lunaris sitting, Lunaris as Star, or somebody else entirely. The button next to the app's name switches, and everything on every page belongs to whoever is open.

## Where everything is

| What | Where |
|---|---|
| Lunaris: who she is, and her scripts | `characters/Lunaris/character.json`, `characters/Lunaris/tools` |
| What she makes, sitting | `Results`, as always: `Dots`, `Animations`, `Exports`, `Outfits.json` and the batches |
| What she makes as Star or Candy | `Results/Characters/Lunaris/Star` and `.../Candy` |
| Somebody added in the app | `Results/Characters/<Name>/character.json`, with a folder for each set |
| Their own frames | `Frames` in the set's folder. A frame that gets replaced is kept in `Frames/Before` |
| Finishing for everybody but small Lunaris | `tools/general.py` |

`Results` isn't in Git, so other people's characters never are either. **Back `Results/Characters` up yourself.**

## Lunaris stays as she is

Her sitting frames have `"finish": "lunaris"`. They go through the same scripts as before, and nothing in `tools/general.py` touches them. When the scripts moved to her folder on 2027-01-01, 222 files were made before and after, with every kind of finishing she has: all were the same, dot for dot. The app can't change or delete a character that comes with it.

Never make her scripts more general to suit somebody else. Change `general.py`, or write that character a `script.py`.

## Adding somebody

**Characters > New character.** Start from *Ready-made poses*, which the next part is about. Or choose *My own* and name the frames, or take the frames of somebody who's there: their poses show as shadows until the new ones arrive, with the same timing. Then **Add their frames** on the Board. Each picture is either finished (as many pixels as dots, each there or not), and comes in exactly as it is, or larger, and is read dot by dot. Behind it there has to be one flat color, or nothing. Green isn't needed, which helps a character who's green.

**Add a set** is for the same character in other frames, such as standing, or larger for a stage.

## Ready-made poses

Plain gray bodies, in `poses`, to draw on or to give an image model. They sit exactly where Nocturne needs a mascot: on row 147, between column 32 and 176 and row 4 and 198. The Board marks that. They have no hair, ears, tail or clothes, because a model would give those to everybody.

| Poses | Frames | For |
|---|---|---|
| Sitting | 01 open eyes, 02 closed, 03 happy | Nocturne: `down` and `up` are 01, `shut` is 02, `happy` is 03 |
| Umbrella | 04 open eyes, 05 closed, 06 happy | Nocturne, if they have one: `down` is 01, `up` is 04, `shut` is 05, `happy` is 06 |
| Hug, Kneel, Kick, Lying, Stretch | 07 to 14 | Animations here. Nocturne doesn't use them for a mascot |

1. **Paint Sitting** on the Board puts the first body on the Light table with a prompt. Fill in the part in [brackets], or add a drawing of them as the reference and say “the character in image 1”
2. When it's back, **Into dots**, and look at it closely. Everything else is made from this one, so try again until it's right
3. Select *Eyes closed* and *Happy*, and choose **Paint this** for each. They're made from the first picture, and whatever didn't change stays the same, dot for dot
4. **Paint … poses** makes the others, with the first picture as the reference

Or draw them yourself on the files in `poses/Sitting/Frames`, and add them with **Add their frames**. Then go on with *Saying what moves* in [Make a mascot](../kit/docs/mascots.md), with the pictures from their `Frames` folder.

`python scripts/poses.py` draws the bodies, and `--look all.png` shows them together. Numbers never change their meaning, so new poses come after 14.

## How the others are finished

`general.py` follows the same method as Lunaris's scripts, without knowing anybody's colors:

1. The middle of each dot is read, and the flat background goes
2. The picture is lined up with the frame it was made from (up to 5 dots), and its colors are fitted to that
3. What's the same as in the frame is the frame's, dot for dot. Everything else is as painted
4. What was painted gets the same few colors in every picture of the batch
5. All five steps are saved at full size

What it can't do, and her scripts can: put her own hands and feet back over a painting, make boots and stockings out of one bare picture, or know skin from cloth in the same color. Look at each result in Glass.

`python -B tools/try_general.py <folder with finished frames>` dresses frames in 8 colors the way a model would return them, and counts wrong dots. On 2027-01-01, 228 of 228 were fine: Star, Candy and the sitting frames. Those were made by a script, not by a model.

### A script for one character

A `script.py` in the character's folder is used if it's there:

```python
def after(new, painted, frame, name):
    """new: the finished dots. painted: the picture as it was read. frame: what it was made from, or None. All are height x width x 4."""
    return new
```

## Packs

A pack is somebody in one file, `Name.animapack`: to keep as a backup, or to give to somebody else who has the studio. Under **Characters**, select who it's for, then choose **Save as a pack**. Somebody with more than one set, such as Lunaris with Sitting, Star and Candy, can be saved as a whole or only the selected one. To open one, choose **Add from a pack** there, or drop it on the window.

| In it | |
|---|---|
| The character | Who they are, their own frames, and their `script.py` if they have one |
| Outfits and animations too | Everything in `Dots` and `Animations`, and what the Board knows. Batches and exports stay out |
| For Lunaris | Her frames and her scripts come with the studio. The private pictures that small Lunaris is finished with only come in a pack |

- **With a password, the file is really locked.** Nobody can see whose it is or what's in it, and a changed file doesn't open. Nobody can get a lost password back. Whoever has the file can try passwords for as long as they like, so use four or five random words
- **The name of the file isn't locked.** Call it something else if that matters
- **A password doesn't protect it from somebody you gave it to.** Once it's open, it's pictures in a folder
- **Where your reference pictures are isn't in it**, except in Lunaris's own
- **A script is a program.** It runs on your PC, so it's left out unless you say **Add**. Only do that with your own packs, or from somebody you trust

### Opening a newer one

Everybody gets an ID that never changes, whatever they're called. The studio knows by that whether a pack is for somebody who's here:

| In the pack | What happens |
|---|---|
| Something that isn't here | It's added |
| Something you haven't changed since the last pack | It's updated |
| Something you changed | Yours stays, unless you choose the pack's |
| Something that's only here | It stays. Nothing is ever deleted because a pack doesn't have it |
| A script that's new or different | You're asked every time. An ID can be copied, so it doesn't prove who made a pack |

- What gets replaced goes to the **Recycle Bin**
- With an **older pack** than the last one you opened, nothing is replaced unless you choose it
- **Somebody new** adds them next to the one you have, under another name and with an ID of their own. That's also what happens when two characters happen to have the same name
- The Board's notes about outfits are put together by themselves, and yours count

`from.json` in the character's folder has a print of everything that was last taken from a pack. Without it, everything that's different counts as changed by you.

Small Lunaris is finished by her own scripts once those pictures are there, and like everybody else until then. They go in the studio's own data, in `Lunaris`, and the scripts from `kit/art/Outfits` are put next to them. A script in a pack of hers is never used. `characters/Lunaris/pack.json` lists the pictures, and `src-tauri/src/pack.rs` says how a pack is built.

## character.json

The app writes it. By hand, it's:

| | |
|---|---|
| `id` | Made by the app once. Leave it out for somebody new |
| `name`, `words` | The name is the folder's too. `she`, `he`, `they` or `it` |
| `sets` | One or more, each with the following |
| `name`, `own`, `dots` | The set, what the clothes in its own frames are called, and how wide a frame is: 16 to 512 |
| `finish` | `general`, or `lunaris` for small Lunaris only |
| `scenes` | `name`, `frames` and `steps`, which is how it plays: `[["01", 1100], ["02", 70]]`, in milliseconds |
| a frame | `key` (two digits, which its file starts with), `name`, `optional` if not every outfit needs it, and `look`: places to check up close, such as `["Face", [97, 73]]`, in dots |
| `optional` | What the optional frames are for, as the app asks it |
| `guide` | Whose poses show as shadows, such as `Lunaris/Sitting`, or `~Poses/Sitting` for the plain bodies |
| `recipe` | The recipe and the animation in it that the frames are copied from the first time |
| `order`, `face` | The order on the Board if it isn't that of the scenes, and where the face is |

A key never changes its meaning once there are pictures: they go by it.

## Star and Candy

Nothing of theirs is private: their frames come from Nocturne's public pictures, and outfits for them are finished by `tools/general.py`, like everybody else's.

Lunaris on stage is 256 dots, and everything about it comes from Nocturne: `app/scripts/idol.py` (cuts Google's pictures into parts), `app/src/theater/idol.ts` (puts them together and dances) and `app/scripts/idol-export.py`. The result is in `recipes/Nocturne stage.json`, so nothing has to be worked out again.

- **Google's pictures** are `Lunaris Idol A*.jpg` (Star) and `B*.jpg` (Candy) in `art/Lunaris Pixel`: all 1:1 in 1K, 1024 by 1024, so 4 pixels for each dot. Where there's a ` (2)`, that one was used
- **Parts** are 152 by 242, below each other in `lunaris-star.webp` and `lunaris-candy.webp`, and go at 58, 8 in the 256

| Part | | Part | |
|---|---|---|---|
| 0 | Tail | 10 | Legs and skirt, jumping |
| 1 | Above the waist, without the arm | 11, 12 | Hand left, hand right |
| 2 | The arm | 13 | Arm up |
| 3 | Microphone | 14, 15 | Legs and skirt, landing |
| 4, 5 | Eyes shut, happy | 16 | Foot down |
| 6, 7 | Mouth shut, half open | 17, 18 | Star: kick, side step. Candy: heel, toe |
| 8, 9 | Legs, skirt | 19, 20 | Candy: leg out, crossed |

| Picture | Star (A) | Candy (B) |
|---|---|---|
| none, -3, -4 | Stand, hand left, hand right | Stand, hand in, hand out |
| -5, -6 | Jump, arm up | Jump, arm up |
| -7, -8 | Landing in a squat, happy eyes | Landing in a squat, happy eyes (used for both) |
| -9 | Landing with her feet together | Curtsy |
| -10 | Foot down | Heel |
| -11, -12 | Kick, side step | -12: foot down |
| -13, -14 | | Toe, leg out |

Crossed is Candy's curtsy legs under her usual skirt, as part 20. Star is energetic and Candy is dainty: that's why one lands and the other curtsies.

In Nocturne the tail swings, her body bends over her legs and her face changes. The studio's frames are her poses standing still. Her faces are an animation of their own in **Draw > Copy from an app**.

An outfit for the stage is 9 frames for Star or 11 for Candy. Bringing a new one into Nocturne isn't built: it would have to be cut into these parts again.
