// Somebody small who sits on things and nods along: pixel art, cut into parts by scripts/sitting.py. On windows she's drawn by
// src-tauri/src/sitting.rs, which goes on without this page. What's here is for pictures in it, and does the same.
import { known } from '../theater/mood'
import { player } from '../player'
import { store } from '../store'
import { getWords, words } from '../words'
import bare from './lunaris-bare.webp'
import order from './lunaris-change.json'
import changing from './lunaris-change.webp'
import looks from './lunaris-faces.webp'
import napping from './lunaris-nap.webp'
import jammiesOrder from './lunaris-pajamas.json'
import jammies from './lunaris-pajamas.webp'
import jammiesBare from './lunaris-pajamas-bare.webp'
import jammiesChange from './lunaris-pajamas-change.webp'
import jammiesNap from './lunaris-pajamas-nap.webp'
import jammiesStretch from './lunaris-pajamas-stretch.webp'
import boots from './lunaris-sitting.webp'
import socks from './lunaris-socks.webp'
import airs from './lunaris-stretch.json'
import stretching from './lunaris-stretch.webp'

export const WIDE = 144, /** How wide she is lying down. */ LONG = 190, HIGH = 194, /** The row she sits on, how far her hand reaches, and how many rows are free above her once the umbrella's down. */ SEAT = 143, HAND = 112, FOLD = 36
const PARTS = 14, /** There can be more: with the toes up, all of them but the head, hugging their knees and kneeling, three on the way to each of those, and an umbrella put down next to them. */ TOES = 14, POSE = 15, MOVES = 17, BESIDE = 23, /** What she does while she changes, after the head that comes first in all of them. */ ACTS = 14, AWAKE = 0, ASLEEP = 1, FLICK = 3
export const HAPPY = 2
/** The rest of Lunaris's faces, in the order scripts/faces.py puts them in. Nobody else has them. */
export const [SURPRISED, AMAZED, POUT, HUM, SING, WINK, BLEP, SHY, EMBARRASSED, FLIRTY, FLIRTIER, FLUSTERED, GREMLIN, SMUG, SMUGGER, STARRY] = Array.from({ length: 16 }, (_, i) => i + 4)
const NONE = -99
/** What somebody else does instead. */
const plain = (head: number) => (head < 4 ? head : [WINK, BLEP, SHY, EMBARRASSED, FLIRTY, FLIRTIER, FLUSTERED, STARRY].includes(head) ? HAPPY : AWAKE)
/** Where those go among the usual 144 dots. */
const FACE = { x: 28, y: 24, wide: 92, high: 62 }
let faces: Promise<Uint32Array> | null = null
const faced = () => (faces ??= (async () => {
  const img = new Image(); img.src = looks; await img.decode()
  const pen = new OffscreenCanvas(img.width, img.height).getContext('2d', { willReadFrequently: true })!
  pen.drawImage(img, 0, 0)
  return new Uint32Array(pen.getImageData(0, 0, img.width, img.height).data.buffer)
})())
/** What being clicked on does to her: the first time she likes it, and if it goes on it gets to be a bit much. Gives a face, and for how long. */
export function poked() {
  let n = 0, last = -9999
  return (t: number): [number, number] => {
    n = t - last < 2500 ? n + 1 : 0; last = t
    return n ? [[SHY, FLUSTERED, EMBARRASSED, POUT][Math.min(3, n - 1)], n > 3 ? 4000 : 2200] : [[HAPPY, WINK, HAPPY, BLEP][Math.floor(Math.random() * 4)], 2000]
  }
}
/** Which of the parts are showing, and how many dots her head's down. `legs` are still, or one of them kicks. 3 and 4 are the same kicks where
 *  it's quiet, which are only her toes if she has any to show. At 5 she hugs her knees, at 6 she kneels, and at 7 she's asleep. Without those pictures
 *  she sits as usual, except that 5 is her toes. From 8 on she's on her way to hugging her knees, and from 11 on to kneeling: see `mover`. At 14 she
 *  taps her boots, if she has them on. */
export interface Look { sway: number; legs: number; down: boolean; head: number; nod: number; /** Which picture of her changing it is, which leaves out `legs` and `down`. */ act?: number; /** Lying down, what of her it is: see `lie`. */ nap?: number; /** And stretching: see `reach`. */ up?: number }
export const CALM: Look = { sway: 3, legs: 0, down: false, head: AWAKE, nod: 0 }

/** Something that puts her together, once her picture is here. */
export async function sheet(src: string, acts = false) {
  const img = new Image()
  img.crossOrigin = 'anonymous'; img.src = src
  await img.decode()
  const own = [boots, socks, bare, jammies, jammiesBare].includes(src) ? await faced() : null
  const wide = img.width, parts = img.height / HIGH, toes = parts > TOES
  if (wide < WIDE || wide > 400 || (acts ? parts <= ACTS || parts % 1 : ![PARTS, TOES + 1, MOVES, BESIDE, BESIDE + 1].includes(parts))) throw Error('that picture isn’t made for sitting')
  const pen = new OffscreenCanvas(wide, img.height).getContext('2d', { willReadFrequently: true })!
  pen.drawImage(img, 0, 0)
  const all = new Uint32Array(pen.getImageData(0, 0, wide, img.height).data.buffer), size = wide * HIGH
  // How many rows higher they are when they kneel, so that's on the edge they sit on. Only what's below their middle counts. Hugging their
  // knees they still sit on it, with their feet a bit in front.
  const low = (p: number) => { let y = HIGH; const left = wide - WIDE; while (y > 0 && !all.subarray((p * HIGH + y - 1) * wide + left, (p * HIGH + y - 1) * wide + left + 88).some((d) => d >>> 24 > 127)) y--; return Math.max(0, y - SEAT - 2) }
  const moves = parts >= BESIDE
  const rise = parts > POSE ? [0, low(POSE + 1), ...(moves ? [0, 0, 0, 0, low(MOVES + 4), low(MOVES + 5)] : [])] : null
  const build = (from: Uint32Array) => { const out = new Uint32Array(size), bytes = new Uint8Array(out.buffer); return (l: Look) => {
    out.fill(0)
    const up = join(all, from, out, own && l.head > 3 ? { ...l, head: from === all ? NONE : AWAKE } : { ...l, head: plain(l.head) }, wide, toes, rise, parts > BESIDE)
    // Which way the dots of a face are turned is about the same for all of them. Only an ear can be where there was nothing.
    if (own && l.head > 3) for (let y = 0; y < FACE.high; y++) for (let x = 0; x < FACE.wide; x++) {
      const p = own[((l.head - 4) * FACE.high + y) * FACE.wide + x], row = y + FACE.y + l.nod - up, i = row * wide + wide - WIDE + FACE.x + x
      if (p >>> 24 > 127 && row >= 0) out[i] = from === all ? p : out[i] || 0xff008080
    }
    return bytes
  } }
  /** The umbrella's own light, if it has any: the mean of what's bright and not red on it, 0 to 1. */
  const beds = [napping, jammiesNap], shade = beds.includes(src) ? NAP.umbrella : 8, lit = [...all.subarray(shade * size, (shade + 1) * size)].filter((p) => p >>> 24 > 127).map((p) => [p & 255, (p >> 8) & 255, (p >> 16) & 255]).filter(([r, g, b]) => Math.min(g, b) - r > 115)
  const halo = [0, 1, 2].map((k) => lit.reduce((sum, c) => sum + c[k], 0) / Math.max(1, lit.length) / 255)
  return Object.assign(build(all), { halo, /** How wide it is. More than usual means there's something next to them, on the left. */ wide, toes, poses: !!rise, moves, /** The same, but which way every dot faces. */ bumps: () => (acts && src !== changing && src !== jammiesChange ? lain(all, wide, beds.includes(src)) : build(relief(all, wide, src === jammies || src === jammiesBare ? TOES + 1 : PARTS))) })
}
/** What the parts of her lying down are, by scripts/napping.py: nine tails from left to right, the umbrella, her legs by what she wears, and the rest
 *  of her, which is asleep, smiling, flicking an ear, or yawning in two ways. */
const NAP = { umbrella: 9, legs: 10, top: 13 }
const lie = (tail: number, legs: number, top: number, umbrella: boolean): Look => ({ ...CALM, down: !umbrella, nap: tail | (legs << 4) | (top << 6) | (+umbrella << 9) })
const lies = (n: number, parts: number) => [...(n >> 9 ? [NAP.umbrella] : []), NAP.legs + ((n >> 4) & 3), n & 15, NAP.top + ((n >> 6) & 7) + (parts > NAP.top + 5 && ((n >> 4) & 3) === 2 ? 5 : 0)]
/** And of her stretching, by scripts/stretching.py: five tails, her legs by what she wears, and her upper bodies. */
const reach = (tail: number, legs: number, top: number, umbrella = false): Look => ({ ...CALM, down: true, up: tail | (legs << 3) | (top << 5) | (+umbrella << 8) })
/** In her pajamas there are upper bodies for both, and the closed umbrella's where the boots would be: see scripts/pajamas.py. */
const reaches = (n: number, parts: number) => { const legs = (n >> 3) & 3, two = parts > 16; return [...(two && n >> 8 ? [5] : []), n & 7, 5 + legs, 8 + ((n >> 5) & 7) + (two && legs === 2 ? 8 : 0)] }
/** Which way her dots face when she lies there or stretches, which is worked out when it's asked for. */
function lain(all: Uint32Array, wide: number, bed: boolean) {
  const size = wide * HIGH, out = new Uint32Array(size), bytes = new Uint8Array(out.buffer), is = new Uint8Array(size), dots = new Uint32Array(size)
  return (l: Look) => {
    is.fill(0); out.fill(0)
    for (const part of bed ? lies(l.nap ?? 0, all.length / size) : reaches(l.up ?? 0, all.length / size)) for (let i = 0, k = part * size; i < size; i++) if (all[k + i] >>> 24 > 127) { is[i] = bed && part === NAP.umbrella ? 2 : 1; dots[i] = all[k + i] }
    round(is, dots, wide, (i, v) => { out[i] = v })
    return bytes
  }
}
/** Lays the parts over each other, and says how many rows higher that is. `all` says where there's anything. `NONE` is without a head. */
function join(all: Uint32Array, from: Uint32Array, out: Uint32Array, l: Look, wide: number, toes: boolean, rise: number[] | null, beside: boolean): number {
  const size = wide * HIGH, one = l.legs > 7 ? l.legs - 6 : +(l.legs === 6), pose = rise && l.legs > 4 && l.legs < 14, up = pose ? rise[one] : 0, legs = l.legs < 3 ? 5 + l.legs : l.legs === 14 && beside ? TOES : l.legs > 5 ? 5 : toes ? TOES : l.legs === 5 ? 5 : 3 + l.legs
  for (const [part, by] of l.nap !== undefined ? lies(l.nap, all.length / size).map((q) => [q, 0]) : l.up !== undefined ? reaches(l.up, all.length / size).map((q) => [q, 0]) : l.act !== undefined ? [[l.sway, 0], [ACTS + l.act, 0], [10 + l.head, l.nod]] : pose ? [[l.sway, 0], [POSE + one, 0], ...(beside ? [[BESIDE, up]] : []), [10 + l.head, l.nod]] : [[l.sway, 0], [legs, 0], [8 + +l.down, 0], [10 + l.head, l.nod]]) if (part >= 0) for (let low = by - up, k = part * size, i = Math.max(0, -low) * wide; i < size - Math.max(0, low) * wide; i++) if (all[k + i] >>> 24 > 127) out[i + low * wide] = from[k + i]
  return up
}
/** Makes a flat picture round, so light can come from somewhere: it swells from its edges, and what's painted lighter stands out a bit. Each
 *  part's looked at where it belongs, with the others around it, or there'd be an edge wherever two of them meet. The umbrella's a thing of its
 *  own. Red and green say which way a dot faces, and blue whether it's the umbrella. */
function relief(all: Uint32Array, WIDE: number, parts: number): Uint32Array {
  const size = WIDE * HIGH, out = new Uint32Array(all.length), is = new Uint8Array(size), dots = new Uint32Array(size), BRIM = 68
  for (let part = 0; part < parts; part++) {
    const o = part * size
    is.fill(0)
    // The one that's looked at goes on last, so all of it can be seen.
    for (const q of [3, part === TOES ? TOES : 5, part === 9 ? 9 : 8, 10, part]) for (let i = 0; i < size; i++) if (all[q * size + i] >>> 24 > 127) { is[i] = q === 8 && i < BRIM * WIDE ? 2 : 1; dots[i] = all[q * size + i] }
    round(is, dots, WIDE, (i, v) => { if (all[o + i] >>> 24 > 127) out[o + i] = v })
  }
  return out
}
/** Says which way every dot there is faces. */
function round(is: Uint8Array, dots: Uint32Array, WIDE: number, put: (i: number, v: number) => void) {
    const size = WIDE * HIGH, ROUND = 13, far = new Float32Array(size), high = new Float32Array(size)
    // How far it is to the edge: once from the top left, and once from the bottom right.
    const next = (i: number, x: number, y: number, by: number) => { const u = (i % WIDE) + x, v = Math.floor(i / WIDE) + y, k = i + x + y * WIDE; return (u < 0 || v < 0 || u >= WIDE || v >= HIGH || is[k] !== is[i] ? 0 : far[k]) + by }
    for (let i = 0; i < size; i++) far[i] = is[i] && Math.min(ROUND, next(i, -1, 0, 1), next(i, 0, -1, 1), next(i, -1, -1, 1.41), next(i, 1, -1, 1.41))
    for (let i = size - 1; i >= 0; i--) if (is[i]) far[i] = Math.min(far[i], next(i, 1, 0, 1), next(i, 0, 1, 1), next(i, 1, 1, 1.41), next(i, -1, 1, 1.41))
    for (let i = 0; i < size; i++) { const p = dots[i], k = 1 - far[i] / ROUND; high[i] = is[i] ? ROUND * Math.sqrt(1 - k * k) + ((p & 255) * 0.3 + ((p >> 8) & 255) * 0.59 + ((p >> 16) & 255) * 0.11) * 0.014 : 0 }
    for (let i = 0; i < size; i++) if (is[i]) {
      const x = i % WIDE, y = (i - x) / WIDE, at = (u: number, v: number) => (u < 0 || v < 0 || u >= WIDE || v >= HIGH || is[v * WIDE + u] !== is[i] ? 0 : high[v * WIDE + u])
      const dx = (at(x - 1, y) - at(x + 1, y)) * 0.5 + (at(x - 2, y) - at(x + 2, y)) * 0.15, dy = (at(x, y - 1) - at(x, y + 1)) * 0.5 + (at(x, y - 2) - at(x, y + 2)) * 0.15, l = Math.hypot(dx, dy, 1)
      put(i, ((255 << 24) | ((is[i] === 2 ? 255 : 0) << 16) | (Math.round((dy / l) * 127 + 128) << 8) | Math.round((dx / l) * 127 + 128)) >>> 0)
    }
}
/** Has them get to another pose instead of just being in it. Give it how they should sit, and it changes that to how far they are, and says in how
 *  many milliseconds to ask again, or 0 once they're there. src-tauri/src/sitting.rs does the same. */
export function mover() {
  let at = 0, due = 0, there = 0
  return (l: Look, t: number, put: Sheet, moves: boolean): number => {
    const to = l.legs === 5 || l.legs === 7 ? 4 : l.legs === 6 ? -4 : 0
    if (!put.moves || !moves) { at = put.moves ? to : 0; return 0 }
    if (at !== to && t >= due) {
      at += Math.sign(to - at)
      // From one pose to the other they don't sit down in between.
      if (!at && to) at = Math.sign(to)
      // Quick out of the mouse's way, and slow when they're sleepy.
      due = t + (l.legs === 7 ? 130 : to < 0 ? 50 : 70)
      if (at === to) there = t + 110
    }
    if (at !== to || (at && t < there)) l.nod = at === to ? 1 : [0, 2, 1, 0, 0][Math.abs(at)]
    if (at !== to || Math.abs(at) === 4) l.legs = !at ? 0 : at === 4 ? (l.legs === 7 ? 7 : 5) : at === -4 ? 6 : 7 + Math.abs(at) + (at < 0 ? 3 : 0)
    return at !== to ? Math.max(1, due - t) : at && t < there ? there - t : 0
  }
}
/** What she does while she dreams, `t` seconds in: where her tail is, which face, and for how many milliseconds it stays that way. Mostly nothing. Her
 *  tail twitches now and then, or an ear does, and about twice a minute it goes all the way over to the other side. */
function dream(t: number) {
  const LONG = 6, n = Math.floor(t / LONG), u = t - n * LONG - dice(n * 5 + 3) * 3, r = dice(n * 7 + 2), over = n % 5 === 4, right = Math.floor(n / 5) % 2 === 1, smile = +(dice(n * 3 + 1) < 0.45)
  const side = (k: number) => (right ? 8 - k : k), next = (n + 1) * LONG * 1000 - t * 1000 + 1
  if (u < 0) return { tail: side(1), top: smile, ms: -u * 1000 + 1 }
  const [every, way] = over ? [0.17, [2, 3, 4, 5, 6, 7, 8, 8]] : r < 0.65 ? [0.11, [2, 3, 2, 1, 0, 0]] : [0.12, r < 0.9 ? [1, 1, 1] : []], i = Math.floor(u / every)
  if (i >= way.length) return { tail: side(over ? 7 : 1), top: smile, ms: next }
  return { tail: side(way[i]), top: !over && r >= 0.65 && i % 2 === 0 ? 2 : smile, ms: ((i + 1) * every - u) * 1000 + 1 }
}
/** Has Lunaris go to sleep: a stretch, a yawn, and then she dreams. Asked for a look like `change` is, but `put` can be another one each time. Once she's
 *  no longer `asleep` she yawns, rubs an eye and stretches. With `just` that's all she does, once. */
export async function nap(as: string, just = false, wet = false) {
  const night = cozy(as), [bed, air] = await Promise.all([sheet(night ? jammiesNap : napping, true), sheet(night ? jammiesStretch : stretching, true)]), legs = Math.max(0, WEARS.indexOf(feet(as)))
  let since = 0, woke = 0, stays = false
  type Now = { look: Look; ms: number }
  const plays = (u: number, l: number[][]): Now | null => { for (const [top, ms, tail] of l) { if (u < ms) return { look: reach(tail, legs, top, wet), ms: ms - u + 1 }; u -= ms } return null }
  const yawn = (u: number, l: number[], umbrella: boolean): Now | null => { for (let i = 0; i < l.length; i++) { if (u < l[i]) return { look: lie(1, legs, 3 + (i % 2), umbrella), ms: l[i] - u + 1 }; u -= l[i] } return null }
  const FIRST = airs.stretch.reduce((n, s) => n + s[1], 0)
  const step = (t: number, asleep: boolean, umbrella: boolean, calm: boolean): Now | null => {
    since ||= t
    const u = t - since
    if (just) return calm ? null : plays(u, airs.stretch)
    if (!asleep) {
      // If she hadn't even lain down yet, she finishes that stretch and stays up.
      if (!woke && u < FIRST) stays = true
      if (calm || stays) return calm ? null : plays(u, airs.stretch)
      woke ||= t
      return yawn(t - woke, [250, 650, 300], umbrella) ?? plays(t - woke - 1200, [...airs.rubs, ...airs.stretch])
    }
    woke = 0
    if (calm) return { look: lie(1, legs, 1, umbrella), ms: 0 }
    const first = plays(u, airs.stretch) ?? yawn(u - FIRST, [500, 1100, 500], umbrella)
    if (first) return first
    const d = dream((u - FIRST - 2100) / 1000)
    return { look: lie(d.tail, legs, d.top, umbrella), ms: d.ms }
  }
  const it = { put: air, now(t: number, asleep: boolean, umbrella: boolean, calm: boolean) { const a = step(t, asleep, umbrella, calm); if (a) it.put = a.look.up === undefined ? bed : air; return a } }
  return it
}
export type Sheet = Awaited<ReturnType<typeof sheet>>
const WEARS = ['boots', 'socks', 'bare']
/** Her pajamas are the same two over again, without boots: what she has on her feet, by what src/luna/who.ts calls it. */
export const cozy = (as: string) => as.startsWith('pajamas')
export const feet = (as: string) => (as === 'pajamas' ? 'socks' : as === 'pajamas-bare' ? 'bare' : as)
/** Whether that's something of hers, so that she can change, sleep and stretch in it. */
export const hers = (as: string) => WEARS.includes(feet(as))
/** How Lunaris gets out of one outfit and into another, one thing after the other: a picture, for how many milliseconds, which face, and how many
 *  dots her head's down. scripts/changing.py makes it. */
const steps = (from: string, to: string): number[][] => {
  // Into her pajamas and out of them there's nothing in between.
  if (cozy(from) !== cozy(to)) return []
  if (cozy(to)) return from === to ? [] : jammiesOrder[to === 'pajamas' ? 'socks on' : 'socks off']
  const way = [order['boots off'], order['socks off']], back = [order['boots on'], order['socks on']], a = WEARS.indexOf(from), b = WEARS.indexOf(to)
  if (a < 0 || b < 0 || a === b) return []
  // Barefoot to boots she doesn't get up in between.
  return b - a === 2 ? [...way[0].slice(0, -1), ...way[1].slice(1)] : a - b === 2 ? [...back[1].slice(0, -1), ...back[0].slice(1)] : b > a ? way[a] : back[b]
}
/** Has her change, or gives you null if there's nothing to do. What it gives is asked for a look at any time, which says for how long that's good. */
export async function change(from: string, to: string) {
  const l = steps(from, to)
  if (!l.length) return null
  const put = await sheet(cozy(to) ? jammiesChange : changing, true)
  let since = 0, sway = 2, swung = 0
  return { put, now(t: number, l0: Look): { look: Look; ms: number } | null {
    since ||= t
    let left = t - since, i = 0
    while (i < l.length && left >= l[i][1]) left -= l[i++][1]
    if (i === l.length) return null
    // Her tail goes on, one step at a time.
    if (t - swung > 110) { swung = t; sway += Math.sign(Math.round(2 + 2 * Math.sin((t - since) / 540)) - sway) }
    const [act, ms, head, nod] = l[i]
    return { look: { ...CALM, sway, act, head: head || (l0.head === ASLEEP ? ASLEEP : AWAKE), nod }, ms: Math.max(1, Math.min(ms - left, 110)) }
  } }
}
/** A picture of her, sitting still. */
export async function portrait(src: string, down = false): Promise<string> {
  const c = document.createElement('canvas')
  const s = await sheet(src)
  c.width = s.wide; c.height = HIGH
  c.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(s({ ...CALM, down })), s.wide, HIGH), 0, 0)
  return c.toDataURL()
}

const dice = (n: number) => { const v = Math.sin(n * 127.1 + 11.7) * 43758.5453; return v - Math.floor(v) }
/** How she sits right now. `t` is a clock in seconds. The second one of two blinks at other times, and leans the other way. */
export function sitting(t: number, down: boolean, second = false): Look {
  if (!second) return sits(t, down)
  const l = sits(t + 17.3, down)
  return { ...l, sway: 4 - l.sway, legs: [0, 2, 1, 4, 3][l.legs] ?? l.legs }
}
/** Whether the two seconds around a beat are a good deal quieter than the song is. A station's never are. */
const quiet = { of: null as typeof known.score, mean: 0 }
function soft(at: number): boolean {
  const s = known.score
  if (!s || known.power !== null) return false
  const mean = (a: number, b: number) => { let sum = 0; for (let i = a; i < b; i++) sum += s.rows[i]; return sum / Math.max(1, b - a) }
  if (quiet.of !== s) { quiet.of = s; quiet.mean = mean(0, s.rows.length) }
  const row = (t: number) => Math.min(s.rows.length / 8, Math.max(0, Math.floor(t * s.fps))) * 8
  return mean(row(at - 1), row(at + 1)) < quiet.mean * 0.75
}
/** Several songs skipped in a row, and she'd have liked to hear one of them. */
const temper = { song: 0, since: -1e9, n: 0, until: 0 }
function sulks(): boolean {
  const t = performance.now(), id = player.track?.id ?? 0
  if (id !== temper.song) { temper.n = temper.song && t - temper.since < 10000 ? temper.n + 1 : 0; if (temper.n > 2) temper.until = t + 5000; temper.song = id; temper.since = t }
  return t < temper.until
}
/** Whether she sings along right now: a few lines, and then she just listens for a few. */
function hums(at: number, k: number): boolean {
  if (known.power !== null) return false
  getWords()
  const l = words.lines, now = at - words.shift
  let i = -1
  while (i + 1 < l.length && l[i + 1].at !== null && l[i + 1].at! <= now) i++
  if (i < 0) return !l.some((x) => x.at !== null) && k >= 0 && dice((k >> 4) * 3 + 1) < 0.5 && soft(at)
  return !!l[i].text && now < Math.min(l[i].end ?? Infinity, l[i + 1]?.at ?? Infinity, l[i].at! + 7) && dice(Math.floor(i / 3) * 5 + 2) < 0.5
}
const WHIMS = [SMUG, SMUGGER, BLEP, GREMLIN, FLIRTY, WINK]
function sits(t: number, down: boolean): Look {
  const l = nods(t, down)
  if (!player.on) return l
  if (sulks()) return { ...l, head: POUT }
  if (l.head === HAPPY) return { ...l, head: STARRY }
  if (l.head === ASLEEP) return l
  // Now and then she just has something on her mind.
  const n = Math.floor(t / 40), u = t - n * 40 - dice(n * 7 + 5) * 36
  if (u > 0 && u < 2.8) return { ...l, head: WHIMS[Math.floor(dice(n * 3 + 8) * WHIMS.length)] }
  const at = known.at - store.prefs.late, beat = (known.score?.beats ?? []).findLastIndex((b) => b <= at)
  return hums(at, beat) ? { ...l, head: beat & 1 ? SING : HUM } : l
}
function nods(t: number, down: boolean): Look {
  // Every few seconds something small, at no set time.
  const now = (every: number, long: number, salt: number) => { const n = Math.floor(t / every); return Math.abs(t - n * every - dice(n * 7 + salt) * (every - long)) * 2 < long }
  const swing = (turn: number) => Math.round(2 + 2 * Math.sin(turn * Math.PI * 2)), s = known.score, at = known.at - store.prefs.late
  if (!player.on) return { ...CALM, sway: 2, down }
  const l = s?.beats ?? []
  let lo = 0, hi = l.length
  while (lo < hi) { const mid = (lo + hi) >> 1; if (l[mid] <= at) lo = mid + 1; else hi = mid }
  let k = lo - 1, ago = at - l[k], gap = Math.min(2, Math.max(0.2, l[lo] !== undefined ? l[lo] - l[k] : s?.tempo ? 60 / s.tempo : 0.5))
  const drop = Math.min(99, ...(s?.drops ?? []).filter((d) => d[0] <= at + 0.03).map((d) => at - d[0]))
  const head = drop < 3 ? HAPPY : now(3.7, 0.28, 1) ? ASLEEP : now(6.1, 0.3, 2) ? FLICK : AWAKE
  if (k < 0 || ago > gap * 4) return { sway: swing(t / 3.4), legs: 0, down, head, nod: 0 }
  // Nobody nods three times a second.
  if (gap < 0.36) { if (k % 2) ago += gap; k >>= 1; gap *= 2 }
  const deep = drop < gap * 4 ? 2 : 1, nod = ago < Math.min(0.15, gap * 0.3) ? deep : ago < Math.min(0.24, gap * 0.45) ? deep - 1 : 0
  const out = { sway: swing(((k % 4) + Math.min(1, ago / gap)) / 4), legs: ago < gap * 0.5 ? (k % 8 === 2 ? 1 : k % 8 === 6 ? 2 : 0) : 0, down, head, nod }
  if ((out.legs || (ago < gap * 0.5 && k % 4 === 0)) && soft(at)) out.legs = out.legs ? out.legs + 2 : 14
  return out
}
