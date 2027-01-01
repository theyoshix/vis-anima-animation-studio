// Lunaris standing on the stage with a microphone. scripts/idol.py cuts her pictures into parts, and here they're put together row by row, so
// she bends her knees, jumps, nods, waves, swings her tail and sings without ever leaving the dots she's drawn in.
import star from '../luna/lunaris-star.webp'
import candy from '../luna/lunaris-candy.webp'
import { player } from '../player'
import { setPrefs, store } from '../store'
import { lips } from './lips'
import { beats, getWords, lineNow, over, pause, sung, words, wordTime, type Beat } from '../words'
import type { Mood } from './mood'

/** How large she is, the column she stands on, and the row her boots end at. */
export const IDOL = { wide: 152, high: 242, mid: 61, feet: 240 }
const NECK = 58, WAIST = 104, FITS = { star: { src: star, tail: 149 }, candy: { src: candy, tail: 129 } }
type Fit = keyof typeof FITS
const TAIL = 0, REST = 1, ARM = 2, MIC = 3, SHUT = 4, SMILE = 5, CLOSED = 6, HALF = 7, LEGS = 8, SKIRT = 9, JUMP = 10, LEFT = 11, RIGHT = 12, LIFT = 13, LAND = 14, DOWN = 16
// From here on every outfit has steps of its own.
const KICK = 17, STEP = 18, HEEL = 17, TOE = 18, OUT = 19, CROSS = 20

/** What to wear this time: never the same twice in a row, not even after a restart. The Theater and a pane
 *  each go by their own last one, or together they'd come out the same after every start. */
export function fit(at: 'hall' | 'pane'): Fit { const left = (Object.keys(FITS) as Fit[]).filter((f) => f !== store.prefs.stageWore[at]), now = left[Math.floor(Math.random() * left.length)]; setPrefs({ stageWore: { ...store.prefs.stageWore, [at]: now } }); return now }

export interface Stance { nod: number; /** How many dots she sinks into her knees. Her skirt comes down over them, so her legs stay the way they're drawn. */ bend: number; legs: typeof LEGS | typeof JUMP | typeof LAND | typeof DOWN | typeof HEEL | typeof TOE | typeof OUT | typeof CROSS; arm: typeof ARM | typeof LEFT | typeof RIGHT | typeof LIFT; tail: number; eyes: 0 | typeof SHUT | typeof SMILE; mouth: 0 | typeof HALF | typeof CLOSED }
/** Standing there, for a picture. */
export const still = (): Stance => ({ nod: 0, bend: 0, legs: LEGS, arm: ARM, tail: 0, eyes: 0, mouth: CLOSED })
/** Something that puts her together. */
export async function idol(name: Fit) {
  const img = new Image()
  img.crossOrigin = 'anonymous'; img.src = FITS[name].src
  await img.decode()
  const { wide, high } = IDOL, pen = new OffscreenCanvas(wide, img.height).getContext('2d', { willReadFrequently: true })!
  pen.drawImage(img, 0, 0)
  const all = new Uint32Array(pen.getImageData(0, 0, wide, img.height).data.buffer), out = new Uint32Array(wide * high), bytes = new Uint8Array(out.buffer), low = FITS[name].tail
  return (s: Stance) => {
    out.fill(0)
    // While she waves her hand's next to her head, and would be cut in two if only that moved.
    const { bend } = s, rest = s.arm === ARM, nod = rest ? s.nod : 0
    const row = (part: number, from: number, y: number, dx = 0) => {
      if (from < 0 || from >= high) return
      const a = (part * high + from) * wide, b = y * wide
      for (let x = Math.max(0, dx); x < Math.min(wide, wide + dx); x++) { const p = all[a + x - dx]; if (p >>> 24) out[b + x] = p }
    }
    for (let y = 0; y < high; y++) {
      const body = y - bend, up = Math.max(0, low - body), head = body - nod < NECK, from = head ? body - nod : body
      // The higher up her tail, the further and the later it swings.
      row(TAIL, body, y, Math.round(Math.sin(s.tail - up * 0.045) * 4 * Math.min(1, up / 50)))
      row(s.legs, y, y)
      if (body >= WAIST) { if (s.legs !== JUMP) row(s.legs === LAND ? LAND + 1 : SKIRT, body, y); row(rest ? REST : s.arm, body, y); continue }
      row(rest ? REST : s.arm, from, y)
      if (head) { if (s.eyes) row(s.eyes, from, y); if (s.mouth) row(s.mouth, from, y) }
      if (rest) row(ARM, body, y)
      row(MIC, body, y)
    }
    return bytes
  }
}

/** How far her mouth's open, 0 to 1. She does what whoever's singing does, once that's known. Until then, with lyrics that have times she sings
 *  those, and without she goes by the part of the sound that voices are in. */
export function voice() {
  let of: unknown = null, line = -1, b: Beat[] = [], mean = 0, since = 0, open = 0
  return (m: Mood, dt: number, s: ReturnType<typeof lips>) => {
    getWords()
    if (!player.on) return (open = 0)
    since += dt
    // Any shorter and it's a flicker.
    if (s && !s.soon) { if (s.mouth !== open && since > 0.065) { open = s.mouth; since = 0 } return open }
    if (words.lines.some((l) => l.at !== null)) {
      const i = lineNow()
      if (of !== words.lines || i !== line) { of = words.lines; line = i; b = i < 0 ? [] : beats(i) }
      const k = i < 0 || pause(i, b) || over(words.lines[i]) ? -1 : sung(b)
      if (k < 0) return 0
      const long = Math.min(0.9, (b[k + 1]?.at ?? Infinity) - b[k].at), done = (wordTime() - b[k].at) / long
      return done < 0.55 ? 1 : done < 0.85 ? 0.5 : 0
    }
    // That can't tell a voice from a guitar, so if she's about to know better she waits.
    if (s) return (open = 0)
    const v = (m.bands[3] + m.bands[4] + m.bands[5]) / 3
    mean += (v - mean) * (1 - Math.exp(-dt / 1.5))
    if (since > 0.09) { const now = m.loud < 0.08 ? 0 : v > mean * 1.1 ? 1 : v > mean * 0.93 ? 0.5 : 0; if (now !== open) { open = now; since = 0 } }
    return open
  }
}

// Her steps, two for every beat and a bar long. Her left foot can go from anywhere to anywhere, because she stands on the other one. That one only goes
// out from having both feet down, and back to that.
const SWAY = [LEGS, LEGS, LEGS, LEGS, LEGS, LEGS, LEGS, LEGS], TAP = [DOWN, LEGS, DOWN, LEGS, DOWN, LEGS, DOWN, LEGS], KICKS = [DOWN, KICK, DOWN, LEGS, DOWN, KICK, DOWN, LEGS], SIDE = [DOWN, STEP, DOWN, LEGS, DOWN, STEP, DOWN, LEGS], BOTH = [DOWN, STEP, DOWN, KICK, DOWN, STEP, DOWN, KICK]
const POINTS = [HEEL, DOWN, TOE, DOWN, HEEL, DOWN, TOE, DOWN], SWING = [DOWN, OUT, HEEL, OUT, DOWN, OUT, TOE, OUT], CROSSED = [DOWN, CROSS, DOWN, HEEL, DOWN, CROSS, DOWN, TOE]
/** Which of them follow each other, a bar each: while she sings, and while nobody does. `foot` is the one she has to move the foot she stands on for,
 *  `rest` how long she stays the way she landed, and `dip` how deep she goes there. */
const DANCES: Record<Fit, { sung: number[][]; free: number[][]; foot: number; rest: number; dip: number }> = {
  star: { sung: [SWAY, TAP, SIDE, SIDE, TAP, SWAY, KICKS, SIDE], free: [SIDE, KICKS, BOTH, BOTH], foot: STEP, rest: 0.34, dip: 2 },
  // She lands in a curtsy.
  candy: { sung: [SWAY, POINTS, SWING, TAP, POINTS, SWAY, CROSSED, SWING], free: [POINTS, CROSSED, SWING, CROSSED], foot: CROSS, rest: 0.6, dip: 4 },
}

/** What she does to the music. */
export function show() {
  const sing = voice()
  let since = 9, count = 0, glad = 0, /** How long ago she got ready to jump, if she has. */ leap = -1, /** She's landed, and for how long. */ low = false, held = 0, again = false, /** She's just come out of landing, and picks her feet up for that. */ up = 9, was: Stance['legs'] = LEGS, /** How long they've been that way. */ kept = 9
  return {
    /** Somebody clicked her. */
    cheer(t: number) { glad = t + 1600; again = true; if (leap < 0) leap = 0 },
    at(m: Mood, dt: number, t: number, go: boolean, pop: number, name: Fit): Stance & { hop: number } {
      const hit = m.struck && go && player.on
      since += dt; if (hit) { since = 0; count++ }
      const sung = lips(), mouth = sing(m, dt, sung), beat = 1 / Math.max(1, m.pace || 1.6), drop = pop < 4, happy = t < glad || drop, wait = m.dim > 0.3
      // She jumps on every beat for a bit after a drop, and once if you click her. From how she lands she goes on with a little hop.
      if (!go) { leap = -1; low = again = false }
      if (low) held += dt
      const { foot, rest, dip, ...dance } = DANCES[name]
      up += dt
      if (low && !drop && held > rest) { low = false; up = 0 }
      if (leap < 0 && ((hit && drop) || (low && drop && held > 1.2))) leap = 0
      let k = -1
      if (leap >= 0) {
        leap += dt; k = (leap - 0.05) / Math.min(0.34, beat * 0.6)
        if (k >= 1) { leap = k = -1; low = (drop && pop < 3.4) || again; again = false; held = 0 }
      }
      // Otherwise she's in her knees on the beat, nods after it, and waves for a bar out of every four. While nobody's singing
      // she dances more. When she holds a note she shuts her eyes.
      const air = leap >= 0 && k >= 0, on = go && player.on && !wait && leap < 0 && !low && !drop, free = !!sung?.free, waves = on && count % 16 >= (free ? 8 : 12)
      // Two steps for every beat, or one if it's so fast that she'd trip. If the next beat's late she waits for it.
      const bars = free ? dance.free : dance.sung, bar = bars[Math.floor(count / 4) % bars.length], half = beat < 0.34 ? count % 2 : since < beat / 2 ? 0 : 1, place = beat < 0.34 ? count % 8 : (count % 4) * 2 + half
      let legs: Stance['legs'] = air ? JUMP : low ? LAND : on && since < beat * 1.2 ? (bar[place] as Stance['legs']) : LEGS
      // Any shorter and it's a twitch. And there's always both feet down before the other one goes out, and after.
      if (legs !== JUMP && legs !== LAND && was !== JUMP && was !== LAND) { if (kept < 0.1) legs = was; else if (legs !== was && (legs === foot || was === foot) && was !== DOWN) legs = DOWN }
      else if (legs === foot) legs = DOWN
      kept = legs === was ? kept + dt : 0; was = legs
      return {
        hop: air ? Math.round(28 * k * (1 - k)) : up < 0.14 ? Math.round(3 * Math.sin((Math.PI * up) / 0.14)) : 0, legs, bend: air ? 0 : low ? Math.round(2 + dip * Math.sin(Math.PI * Math.min(1, held / (rest * 0.7)))) : leap >= 0 ? 2 : on ? Math.round((free ? 4 : 3) * Math.sin(Math.PI * Math.min(1, since / Math.min(0.5, beat * 0.8)))) : 0, arm: drop && go ? LIFT : waves ? (since % beat < beat / 2 ? LEFT : RIGHT) : ARM, nod: on && since > beat * 0.2 && since < beat * 0.62 && count % 2 ? 1 : 0, tail: go ? m.time * 1.7 : 0.6,
        eyes: happy ? SMILE : wait || (go && (sung?.held || t % 4300 < 130)) ? SHUT : 0, mouth: happy && !mouth ? HALF : mouth > 0.7 ? 0 : mouth > 0.2 ? HALF : CLOSED,
      }
    },
  }
}
/** Whether she's here to sing, if she's the one in place `id`. */
export const sings = (id: string | undefined) => id === '' && store.prefs.stageFit !== 'off'
