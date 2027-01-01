# Bring them to life

Every movement that Lunaris has, how it's made, and for how long each part of it shows. It works for anybody. The times are what Nocturne uses now, after the tries that didn't look right.

Two kinds of characters are in here. **Small** ones sit on things and are 200 dots, such as Pip. **Stage** ones stand and dance and are 256 dots, such as Lunaris as Star and Candy. Pictures for both are 1:1 in 1K: [the size to ask for](start.md#the-size-to-ask-for).

## The rules behind all of it

- **Cut one picture into parts and move those.** What doesn't move is the same dots as before, so it can't flicker
- **Whole dots only.** A tail that leans is rows that each move 0, 1 or 2 dots. Nothing is turned or resized
- **When it bends, draw it.** Sliding works for a tail, a nod and toes. An arm, a knee or a fist that opens needs a picture of its own. Sliding them was tried, and looked fake
- **Small things need few pictures.** Toes are 2. A wave is 2. A blink is 1
- **At no set time.** Blinks, looks and twitches come once in every few seconds, at another moment each time
- **Only one big thing at once.** No nod while waving, no wave while jumping
- **Nothing shows for less than about 65 ms**, or it's a flicker. Legs need 100 ms, or it's a twitch

## Blinking

Another head with the eyes closed, for about **150 ms**, once in every 4 seconds or so. Small Lunaris takes 280 ms, which is slow and soft. On stage it's 130 ms.

Take only the eyes from the second picture, and the rest of the head from the first.

## Nodding

The head is drawn **1 dot lower** for about **150 ms**, right on the beat or on a key being pressed. After a drop it's 2 dots, and it comes up in two steps. Faster than about 170 beats a minute, nod on every other beat.

The head's box ends at the chin. If there's a hole at the neck, it goes down too far.

On stage she nods a little *after* the beat, on every other one, because on the beat she's in her knees.

## The tail

It swings a row at a time. Its root stays, and the further a row is from it, the further it goes.

- **Small:** five pictures made ahead of time, from one side to the other and back over four beats, or 3.4 seconds without any
- **Stage:** worked out for each row: `round(sin(time * 1.7 - up * 0.045) * 4 * min(1, up / 50))`, where `up` is how many rows it is above the root. The `up * 0.045` has the tip follow later, and that's what makes it soft

The tail has to be gone from the body's picture, or there are two. While she sleeps, hers barely moves: a twitch of 110 ms a step now and then, and about twice a minute it goes all the way over to the other side.

## Toe wiggles

Small, and everybody's favorite. In a quiet part of a song she doesn't kick. Only her toes come up for a moment, as if she's listening.

**How it's made.** One more part with both legs in it, where the toes are moved by **one dot**. In `sitting.json`:

```json
"wiggle": [[36, 166, 47, 186, 0, -1], [76, 188, 91, 194, 0, -1]]
```

That's one line for each foot: a box around the toes, and how far they go to the right and down. `-1` is one dot up.

- **Bare feet:** both go up by 1
- **Socks:** the foot that's seen from the side goes up by 1. The other one goes 1 to the left, because up looks wrong from there
- **Shoes:** the whole tip taps. It goes up by 3, and turns around the heel: `[38, 166, 58, 188, 0, -3, 58]`, where the last number is the column of the heel. It has to come off the floor without the heel going along
- **Only the toes.** Not the ball of the foot, and never the heel. If the ankle moves, the box is too large
- **No hole underneath.** What the toes leave behind stays only where there's more foot below it. `sitting.py` does that by itself. By hand in Draw, paint it in with the color next to it

**When.** Toes up on the beat and down after **half a beat**, once every four beats. A part is quiet when the 2 seconds around it are under **75%** of how loud the song is on average. Shoes tap more often: also on every fourth beat in between.

**Other places for it:**

- **Clicked:** up and down every **180 ms**, for as long as they're happy
- **Shoes just came off:** up and down three times, **130 ms** each, with a happy face. The best one she has
- **In your own app:** while something is loading, or when nobody has typed for a bit

## Kicking their legs

Each leg hangs from a row that stays, and the bottom goes **2 to 3 dots** to the side. One leg, then the other, every fourth beat, for half a beat. Never both.

Toes come first and kicks are for the louder parts. Used the other way around, a quiet song looks restless.

## Waving

For somebody on a stage, or somebody small who has an arm free.

**How it's made.** Two pictures of the upper body: the forearm tilted **25 degrees toward the head**, and 25 degrees away from it. The elbow stays where it is. Say the degrees in the prompt: with only "a little to the left", the two came out nearly the same and the wave could hardly be seen.

> Edit this image. Change only the raised forearm and hand: tilted 25 degrees toward the head, the elbow in exactly the same place. Everything else stays exactly the same.

The first version slid the arm sideways instead. It looked fake, like a sign being pushed.

**When:**

- One hand position for the first half of a beat, and the other for the second half
- **While somebody's singing:** for one bar out of every four, so 4 beats of 16. It's the last one, as an answer to what was sung
- **While nobody's singing:** for **two bars out of four**. There's nothing to do with the mouth, so she fills it by waving and dancing more
- Not while jumping, landing or in the big moment after a drop. Then the arm is straight up
- The head holds still while the hand is next to it. If only the head moved, the hand would be cut in two

Lunaris has it as both. Star's hand goes left and right, and Candy's goes in and out.

## Knees

**Don't squash the picture.** Taking rows out of the legs looked fake. Draw the legs as they are, and the whole body above them 3 dots lower, so the skirt or shirt comes down over the legs. Down and up again within about 80% of a beat, and never longer than half a second. It's 4 dots when nobody sings.

## Jumping and landing

1. Ready: 2 dots down, for 50 ms
2. In the air, with a picture of its own for the legs: `28 * k * (1 - k)` dots high, where `k` goes from 0 to 1. That's 7 dots at most, in 340 ms or 60% of a beat, whichever is shorter
3. Landing, with another picture. **How somebody lands is who they are.** Star lands with both feet, stays for 0.34 seconds and goes 2 dots deeper. Candy lands in a curtsy, for 0.6 seconds and 4 dots deeper
4. A hop of 3 dots while the feet change, so they don't slide

She jumps on every beat for a bit after a drop, and once when she's clicked.

## Dancing

A picture of the legs for each step, and the rest stays as it is. Two steps for every beat, and a bar for each pattern:

- **Both feet down between any two steps of the foot they stand on.** That's the whole trick. Without it they float
- The other foot can go from anywhere to anywhere
- Three patterns are plenty, in an order of eight bars. Give everybody their own: Star kicks and steps aside, Candy points her toes and crosses her legs
- Keep the quieter patterns for while somebody's singing

## Singing

Three mouths: shut, half open and open. Each stays for at least **65 ms**. With lyrics that have times, each word is open for 55% of its time, half open until 85%, and then shut. Eyes close on a long note.

## Ears

The tip goes **1 dot** to the side for 300 ms, once in every 6 seconds or so. Asleep as well, which is very cute.

## Getting to another pose

Three pictures on the way, **50 ms** each when it's quick and **70 ms** otherwise. Falling asleep takes 130 ms each. The head dips by a dot or two on the way, and by one more for 110 ms on arriving. Without that it's a slide show.

## Falling asleep

A stretch, a yawn of 500, 1100 and 500 ms, and then they lie down. In the stretch, what shakes goes back and forth between two pictures, 90 ms each. Waking up: a yawn, rubbing an eye at 130 ms a step, and another stretch.

## Faces

Give them a usual face, eyes closed and happy first. More come later, and go with everything because only the head changes. Clicking should get a different answer each time: happy at first, and a bit fed up by the fifth.

## Starting with little

In order of how much life it gives for the work:

1. Blink, nod, tail
2. Happy when clicked
3. Toe wiggles, or ears
4. Legs
5. Falling asleep
6. For a stage: knees, then waving, then a jump, then steps
