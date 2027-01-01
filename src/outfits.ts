/** Outfits, as the Board, Glass and the Timeline see them: everything in `Dots`, lined up with the character's own frames. */
import type { Character, FrameSet, Job, Order } from './bridge'
import { open_ } from './who'
import { setSize, SIZE } from './dots'

export interface Pose { name: string; painting?: string; old?: string; new?: string; difference?: string; /** At full size, 4096 by 4096. */ spliced?: string; cut?: string; dots: number; broke: string[]; notes: string[]; /** Her legs in something else, by name. */ looks?: Record<string, string>; /** Only one way was made, and `old` is what it was made from. */ only?: boolean; /** The version that was changed by hand. */ from?: string }
export interface Done { name: string; folder: string; made: number; result: { kind: 'outfit' | 'pictures'; of: string; missing: string[]; poses: Pose[] } }

/** What was decided about an outfit. Everything else comes from the pictures themselves. */
export interface Kept {
  /** It doesn't need the extra frames. For Lunaris: it covers her feet, so nothing comes off. */
  short?: boolean
  /** Other outfits whose frames count as this one's. */
  also?: string[]
  hidden?: boolean
  ok?: Record<string, { id: string; at: number }>
  order?: Partial<Order>
  /** Batches sent for it that aren't dots yet. */
  sent?: string[]
}
export type Steps = [key: string, ms: number][]
export interface Book {
  outfits: Record<string, Kept>
  scenes: Record<string, Steps>
  /** The outfits on the Timeline. */
  lanes: string[] | null
  /** Animations that were opened from an outfit to change one frame by hand. */
  edits: Record<string, { outfit: string; key: string; frame: string; id: string; from: string | null }>
}
export const noBook: Book = { outfits: {}, scenes: {}, lanes: null, edits: {} }

export type Layer = 'frame' | 'painting' | 'dots' | 'difference' | 'spliced' | 'cut'
export const LAYERS: readonly (readonly [Layer, string])[] = [['frame', 'Frame'], ['painting', 'Painting'], ['dots', 'Dots'], ['difference', 'Difference'], ['spliced', 'Spliced'], ['cut', 'Cut out']]
export interface Version { id: string; run: string; made: number; way: string | null; path: string; layers: Partial<Record<Layer, string>>; broke: string[]; notes: string[]; looks: Record<string, string>; from?: string }
export interface Outfit { name: string; own: boolean; kept: Kept; /** Every frame it should have, and then the new ones. */ keys: string[]; has: Map<string, Version[]>; looks: string[]; made: number; runs: string[]; /** Without those of other outfits that were joined to it. */ mine: string[]; /** Pictures that couldn't be finished, and why. */ failed: [name: string, why: string][] }

/** Whoever is open. All of this comes from their character.json, and App builds its pages anew when somebody else is opened. */
export let KNOWN: { key: string; name: string }[] = []
export let OWN = ''
export let GROUPS: readonly (readonly [string, string[]])[] = []
export let SCENES: Record<string, Steps> = {}
/** What the frames that not every outfit needs are for, and how many there are of them. */
export let EXTRA = { name: '', count: 0 }
/** Small Lunaris has scripts and a painter of her own. */
export let HERS = true
/** Their own frames can be added here. Those of a character that comes with the studio come from their app. */
export let OPEN = false
/** The words for them: her, his, their or its. */
export let THEIR = 'her'
export const Their = () => THEIR[0]!.toUpperCase() + THEIR.slice(1)
let byKey = new Map<string, string>(), extra = new Set<string>(), spots = new Map<string, [string, [number, number]][]>(), face: [number, number] | undefined

export function open(c: Character, s: FrameSet) {
  const all = s.scenes.flatMap((g) => g.frames), named = new Map(all.map((f) => [f.key, f.name]))
  open_(`${c.name}/${s.name}`); setSize(s.dots)
  KNOWN = [...new Set([...(s.order ?? []).filter((k) => named.has(k)), ...named.keys()])].map((key) => ({ key, name: named.get(key)! }))
  OWN = s.own; HERS = s.finish === 'lunaris'; OPEN = !c.built
  GROUPS = s.scenes.map((g) => [g.name, g.frames.map((f) => f.key)] as const)
  SCENES = Object.fromEntries(s.scenes.map((g) => [g.name, g.steps]))
  THEIR = { she: 'her', he: 'his', they: 'their', it: 'its' }[c.words || 'they']
  byKey = named; extra = new Set(all.filter((f) => f.optional).map((f) => f.key)); EXTRA = { name: s.optional ?? '', count: extra.size }
  spots = new Map(all.flatMap((f) => (f.look ? [[f.key, f.look] as const] : []))); face = s.face
}
export const nameOf = (key: string) => byKey.get(key) ?? key
export const isNew = (key: string) => !byKey.has(key)

/** Where to look up close, as the middle of it in dots. Nobody can know where things went in a new pose, apart from the head. */
export function places(key: string): [string, [number, number]][] {
  const at = (n: number) => Math.round(SIZE * n)
  return spots.get(key) ?? (face ? [['Face', face]] : [['Top', [at(0.5), at(0.28)]], ['Middle', [at(0.5), at(0.55)]], ['Bottom', [at(0.5), at(0.82)]]])
}

/** The place in the outfit for a finished picture: the number of a frame, or a name of its own for a new one. */
export function keyOf(name: string) {
  const k = byKey.get(name.slice(0, 2))
  if (k && name.slice(3).toLowerCase().startsWith(k.toLowerCase()) && !/^\d/.test(name.slice(3 + k.length))) return name.slice(0, 2)
  return name.replace(/ roll \d+$/, '').replace(/, \d+$/, '')
}

const inside = (d: Done, f: string) => `${d.folder}\\${f.replaceAll('/', '\\')}`

function versions(d: Done, frames: Map<string, string>): [string, Version][] {
  return d.result.poses.flatMap((p): [string, Version][] => {
    const key = keyOf(p.name), path = (f?: string) => (f ? inside(d, f) : undefined)
    const one = (f: string | undefined, way: string | null): Version | null => f ? { id: `${d.name}/${f}`, run: d.name, made: d.made, way, from: p.from, path: inside(d, f), broke: p.broke, notes: p.notes, looks: way === 'Old way' ? {} : Object.fromEntries(Object.entries(p.looks ?? {}).map(([k, v]) => [k, inside(d, v)])), layers: clean({ frame: p.only ? (path(p.old) ?? frames.get(key)) : frames.get(key) ?? (d.result.kind === 'pictures' ? path(p.old) : undefined), painting: path(p.painting), dots: inside(d, f), difference: path(p.difference), spliced: path(p.spliced), cut: path(p.cut) }) } : null
    const two = d.result.kind === 'outfit' && !p.only && p.old
    const all = [one(p.new, two ? 'New way' : null), two ? one(p.old, 'Old way') : null].filter((v) => v !== null)
    // The new way, unless something of hers changed in it.
    if (two && p.broke.length > 0) all.reverse()
    return all.map((v) => [key, v])
  })
}
const clean = <T extends object>(o: T) => Object.fromEntries(Object.entries(o).filter(([, v]) => v)) as { [K in keyof T]?: Exclude<T[K], undefined> }

/** Older ones don't say what they're of. */
const named = (d: Done): Done => (d.result.of ? d : { ...d, result: { ...d.result, of: d.name.replace(/ \d+$/, '') } })

export function gather(all_: Done[], hers: string[], book: Book): Outfit[] {
  const done = all_.map(named)
  const frames = new Map(hers.map((p) => [p.split(/[\\/]/).pop()!.slice(0, 2), p]))
  const joined = new Set(Object.values(book.outfits).flatMap((k) => k.also ?? []))
  const names = [...new Set([...done.map((d) => d.result.of), ...Object.keys(book.outfits)])].filter((n) => n !== OWN && !joined.has(n))
  const make = (name: string, own = false): Outfit => {
    const kept = book.outfits[name] ?? {}
    const mine = done.filter((d) => d.result.of === name || kept.also?.includes(d.result.of))
    const has = new Map<string, Version[]>()
    if (own) for (const [key, path] of frames) has.set(key, [{ id: key, run: '', made: 0, way: null, path, layers: { frame: path, dots: path }, broke: [], notes: [], looks: {} }])
    for (const d of mine) for (const [key, v] of versions(d, frames)) { if (own && !isNew(key)) continue; const l = has.get(key); if (l) l.push(v); else has.set(key, [v]) }
    // One that was changed by hand still has the frame and the painting of the first.
    for (const l of has.values()) for (const v of l) { let p: Version | undefined = v; for (let i = 0; p?.from && i < l.length; i++) { const f: string = p.from; p = l.find((x) => x.id === f) } if (p && p !== v) v.layers = { ...v.layers, ...clean({ frame: p.layers.frame, painting: p.layers.painting }) } }
    const want = KNOWN.map((k) => k.key).filter((k) => own || !kept.short || !extra.has(k) || has.has(k))
    return { name, own, kept, has, keys: [...want, ...[...has.keys()].filter(isNew).sort()], looks: [...new Set([...has.values()].flat().flatMap((v) => Object.keys(v.looks)))], made: Math.max(0, ...mine.map((d) => d.made)), runs: mine.map((d) => d.name), mine: mine.filter((d) => d.result.of === name).map((d) => d.name), failed: mine.flatMap((d) => d.result.poses.filter((p) => !p.new && !has.has(keyOf(p.name))).map((p): [string, string] => [nameOf(keyOf(p.name)), p.broke[0] ?? 'It couldn’t be finished'])) }
  }
  const all = names.map((n) => make(n))
  // A new one has nothing yet, and goes first.
  all.sort((a, b) => (b.made || Infinity) - (a.made || Infinity) || a.name.localeCompare(b.name))
  return [make(OWN, true), ...all]
}

/** What counts for a frame: the one that was kept, until something newer comes in. */
export function current(o: Outfit, key: string): Version | undefined {
  const l = o.has.get(key), ok = o.kept.ok?.[key]
  if (!l?.length) return undefined
  return ok && l[0]!.made <= ok.at ? (l.find((v) => v.id === ok.id) ?? l[0]) : l[0]
}
export const look = (v: Version | undefined, legs: string) => v && (v.looks[legs] ?? v.path)
export const isKept = (o: Outfit, key: string) => { const v = current(o, key); return o.own && !isNew(key) ? true : !!v && o.kept.ok?.[key]?.id === v.id }
export const missing = (o: Outfit) => o.keys.filter((k) => !o.has.has(k))
export const toCheck = (o: Outfit) => o.keys.filter((k) => o.has.has(k) && !isKept(o, k))
export const keep = (k: Kept, o: Outfit, key: string, v: Version): Kept => ({ ...k, ok: { ...k.ok, [key]: { id: v.id, at: Math.max(v.made, o.has.get(key)?.[0]?.made ?? 0) } } })

/** Everything that was decided about an outfit, gone. Outfits that were joined to it are on their own again. */
export const forget = (b: Book, name: string): Book => ({
  ...b,
  outfits: Object.fromEntries(Object.entries(b.outfits).filter(([n]) => n !== name).map(([n, k]) => [n, k.also?.includes(name) ? { ...k, also: k.also.filter((x) => x !== name) } : k])),
  lanes: b.lanes && b.lanes.filter((n) => n !== name),
  edits: Object.fromEntries(Object.entries(b.edits).filter(([, e]) => e.outfit !== name)),
})

const LIVE: Job['state'][] = ['sending', 'unsure', 'waiting', 'running']
/** The frames of an outfit that are being painted right now. */
export const painting = (o: Outfit, jobs: Job[]) => new Set(jobs.filter((j) => LIVE.includes(j.state) && j.order.name.trim() === o.name).flatMap((j) => j.shots.filter((s) => !s.files.length && !s.error).map((s) => keyOf(s.name))))
/** Batches of an outfit that came back and aren't dots yet. */
export const back = (o: Outfit, jobs: Job[]) => jobs.filter((j) => o.kept.sent?.includes(j.id) && !j.dots && !LIVE.includes(j.state) && j.shots.some((s) => s.files.length))

export const stepsOf = (book: Book, scene: string) => book.scenes[scene] ?? SCENES[scene] ?? []
/** The next free name for a frame after this one: Hug 3b, Hug 3c. */
export function nextName(key: string, taken: string[]) {
  const stem = nameOf(key).replace(/(?<=\d)[b-z]$|(?<=[a-z]) [b-z]$/, '')
  const gap = /\d$/.test(stem) ? '' : ' '
  return [...'bcdefghijklmnopqrstuvwxyz'].map((l) => stem + gap + l).find((n) => !taken.includes(n)) ?? `${stem} new`
}
