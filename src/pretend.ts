/** A pretend engine for looking at the window in a browser. Nothing here goes online, and it isn't in the built app. */
import type { Character, Job, Order, People, Pic, Settings } from './bridge'
import { SIZE, toText } from './dots'
import lunaris from '../characters/Lunaris/character.json'
import bodySet from '../poses/Sitting/set.json'
import { KNOWN, type Done } from './outfits'

let settings: Settings = { out: '', minutes: 1, theme: 'blue', calm: false, at: 'Lunaris/Sitting', table: null }
const listeners = new Set<() => void>()
const keys = new Set<string>(['google'])
const poses = ['01 Umbrella', '02 Hug 1', '17 Pulls', 'Kneeling', 'Waving', 'Yawning', 'Stretching 1', 'Stretching 2', 'Boots off', 'Asleep']

const urls = Object.values(import.meta.glob<string>('../test-frames/*.png', { query: '?url', import: 'default', eager: true }))

export const picture = (path: string) => {
  if (path.startsWith('data:')) return path
  if (/^(Results|poses)/.test(path)) return '/' + encodeURI(path.replaceAll('\\', '/'))
  const m = /^test\\.\\(\d+)$/.exec(path)
  if (m && urls.length) return urls[Number(m[1]) % urls.length]!
  let h = 0
  for (const c of path) h = (h * 31 + c.charCodeAt(0)) >>> 0
  const cloth = /roll/.test(path) ? `hsl(${h % 360} 60% 70%)` : '#4a4f7a'
  const back = /roll/.test(path) ? '<rect width="20" height="20" fill="#0f0"/>' : ''
  const x = h % 3
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" shape-rendering="crispEdges">${back}<path fill="#48282c" d="M${6 + x} 2h7v7h-7zM${5 + x} 9h9v7h-9z"/><path fill="#f3d9c9" d="M${7 + x} 4h5v4h-5z"/><path fill="${cloth}" d="M${6 + x} 10h7v5h-7z"/><path fill="#f3d9c9" d="M${6 + x} 16h2v2h-2zM${10 + x} 16h2v2h-2z"/></svg>`)}`
}

const make = (o: Order, id: string, state: Job['state'], got: boolean): Job => ({
  id, made: Date.now() / 1000 - 700, order: o, state, remote: 'batches/pretend', folder: 'C:\\Pretend\\' + o.name, done: got ? o.frames.length * o.rolls - 1 : 0, failed: got ? 1 : 0, error: null, cost: got && o.provider !== 'comfy' ? 0.31 : null, kept: {}, checked: Date.now() / 1000, dots: got && o.provider === 'comfy' ? o.name || 'Batch' : null,
  shots: (o.frames.length ? o.frames : ['Picture']).flatMap((f, i) => Array.from({ length: o.rolls }, (_, r) => {
    const name = (o.frames.length === 1 && o.title) || f.split('\\').pop()!.replace('.png', '')
    const bad = got && i === 3 && (r === 1 || o.provider === 'comfy')
    return { key: `${i}_${r}`, name, frame: o.frames.length ? f : null, roll: r + 1, files: got && !bad ? [`C:\\Pretend\\${name} roll ${r + 1}.png`] : [], error: bad ? 'It only said: I can’t edit this one.' : null }
  })),
})

const base: Order = { name: 'Sundress', provider: 'google', when: 'batch', shape: '', model: 'gemini-nano-banana-3', prompt: 'Dress her in the sundress from image 1.', outfit: 'C:\\Art\\Sundress.png', frames: poses.map((p) => `C:\\Art\\${p}.png`), rolls: 2, size: '1K', background: 'green', thinking: 'MEDIUM', png: true, clothes: 'red plaid pajamas', legs: 'covered', color: '#a82832', socks: '#f5e6c8', title: '', at: '' }
let jobs: Job[] = [make({ ...base, name: 'Raincoat', rolls: 1 }, '2', 'running', false), make(base, '1', 'done', true)]
const changed = () => { for (const f of listeners) f() }
export const onJobs = (f: () => void) => { listeners.add(f); return () => void listeners.delete(f) }
export const pick = async (many: boolean) => (many ? base.frames : [base.outfit!])

interface Frame { name: string; dots: string | null; first: string | null }
const made = new Map<string, { name: string; frames: Frame[]; steps: [number, number][] }>()

/** Whatever 200 by 200 pictures are in `test-frames`, for trying the Animate page in a browser. */
async function layer(path: string) { const i = new Image(); i.src = picture(path); await i.decode(); const c = new OffscreenCanvas(SIZE, SIZE).getContext('2d')!; c.imageSmoothingEnabled = false; c.drawImage(i, 0, 0, SIZE, SIZE); const d = c.getImageData(0, 0, SIZE, SIZE).data; for (let k = 0; k < d.length; k += 4) if (d[k]! < 90 && d[k + 1]! > 165 && d[k + 2]! < 90) d.fill(0, k, k + 4); return toText(d as never) }
async function testFrames(): Promise<Frame[]> {
  const all = import.meta.glob<string>('../test-frames/*.png', { query: '?url', import: 'default', eager: true })
  return Promise.all(Object.entries(all).map(async ([path, url]) => {
    const b = await createImageBitmap(await (await fetch(url)).blob(), { premultiplyAlpha: 'none', colorSpaceConversion: 'none' })
    const c = new OffscreenCanvas(SIZE, SIZE).getContext('2d')!
    c.drawImage(b, 0, 0)
    let s = ''
    for (const v of c.getImageData(0, 0, SIZE, SIZE).data) s += String.fromCharCode(v)
    return { name: path.split('/').pop()!.replace('.png', ''), dots: btoa(s), first: null }
  }))
}

// The real ones on this PC, if there are any. They're only looked at.
let finished: Done[] = Object.entries(import.meta.glob<Done['result']>('../Results/Dots/*/result.json', { import: 'default', eager: true })).map(([p, result], i) => { const name = p.split('/').at(-2)!; return { name, folder: `Results\\Dots\\${name}`, made: 1000 + i, result } }).reverse()
const hers = Object.keys(import.meta.glob('../Results/Frames to paint/*/*.png', { query: '?url' })).map((p) => p.replace('../', '').replaceAll('/', '\\')).sort()
const books = new Map<string, unknown>()
const people: Character[] = [{ ...lunaris, built: true } as unknown as Character]
const stage = Object.keys(import.meta.glob('../Results/Characters/*/*/Frames/*.png', { query: '?url' })).map((p) => p.replace('../', '').replaceAll('/', '\\')).sort()
const added = new Map<string, string[]>()
const bodies = Object.keys(import.meta.glob('../poses/Sitting/Frames/*.png', { query: '?url' })).map((p) => p.replace('../', '').replaceAll('/', '\\')).sort()
const framesOf = (at: string) => {
  if (at === '~Poses/Sitting') return bodies
  if (at === 'Lunaris/Sitting') return hers.length ? hers : KNOWN.map((k) => `C:\\Pretend\\${k.key} ${k.name}.png`)
  const l = stage.filter((p) => p.startsWith(`Results\\Characters\\${at.replace('/', '\\')}\\`))
  return l.length ? l : at.startsWith('Lunaris/') ? people[0]!.sets.find((s) => at.endsWith(s.name))!.scenes.flatMap((s) => s.frames).map((f) => `C:\\Pretend\\${f.key} ${f.name}.png`) : (added.get(at) ?? [])
}
const mine = new Map<string, Done[]>()
const finish = (name: string, kind: string, names: string[]) => {
  finished = [{ name, folder: 'test', made: Date.now() / 1000, result: { kind: kind as 'outfit', of: name.replace(/ \d+$/, ''), missing: kind === 'outfit' ? ['11 Drowsy'] : [], poses: names.map((n, i) => ({ name: n, painting: `a/${i}`, old: `b/${i}`, new: `c/${i + 1}`, difference: `d/${i}`, ...(kind === 'outfit' ? { spliced: `g/${i}`, cut: `h/${i}` } : {}), dots: 40, broke: i === 1 ? ['feet: 12 dots'] : [], notes: i === 2 ? ['Her head moved or changed'] : [], ...(kind === 'outfit' && (/^(1[7-9]|2)/.test(n) ? { only: true, broke: [] } : { looks: { Boots: `e/${i}`, Stockings: `f/${i}` } })) })) } }, ...finished]
  return name
}

export async function answer(name: string, a: Record<string, any>): Promise<unknown> {
  const job = jobs.find((j) => j.id === a.id)
  switch (name) {
    case 'animations': return [...made.values()].map((m) => ({ name: m.name, frames: m.frames.length, changed: 0 }))
    case 'layer': return layer(String(a.path))
    case 'finished_frames': return { frames: await testFrames(), skipped: 2 }
    case 'open_animation': return structuredClone(made.get(a.name))
    case 'save_animation': {
      const old = made.get(a.name)
      if (a.new && old) throw `There's already an animation called ${a.name}`
      made.set(a.name, { name: a.name, steps: a.steps, frames: a.frames.map((f: Frame) => { const was = old?.frames.find((o) => o.name === f.name); return { name: f.name, dots: f.dots ?? was?.dots, first: f.first ?? was?.first } }) })
      return
    }
    case 'export_outfit': (globalThis as Record<string, unknown>).exported = a.want; await new Promise((r) => setTimeout(r, 500)); return { folder: '', enlarged: 0 }
    case 'export_animation': case 'open_output': return
    case 'outfits': return [{ app: 'Nocturne', name: 'Gold Coat', painted: 19 }, { app: 'Nocturne', name: 'Sundress', painted: 0 }]
    case 'characters': return structuredClone({ all: people, wrong: [], faces: Object.fromEntries(people.flatMap((c) => c.sets.map((s) => [`${c.name}/${s.name}`, framesOf(`${c.name}/${s.name}`)[0]])).filter(([, f]) => f)), poses: bodySet }) as unknown as People
    case 'save_character': { if (a.new && people.some((c) => c.name === a.to.name)) throw `There's already a character called ${a.to.name}`; const i = people.findIndex((c) => c.name === a.to.name); if (i < 0) people.push(a.to); else people[i] = a.to; return }
    case 'save_pack': await new Promise((r) => setTimeout(r, 800)); return 1_826_000
    case 'weigh_pack': return a.set === 'Star' || a.set === 'Candy' ? 0 : a.all ? 375_238_062 : 1_473_718
    case 'look_pack': {
      await new Promise((r) => setTimeout(r, 300))
      if (!a.password) return { locked: true }
      if (a.password !== 'a few random words') throw 'That isn’t the password, or the pack is damaged'
      const there = people.some((c) => c.name === 'Mika'), t = (kind: string, name: string) => ({ id: `${kind}/${name}`, set: 'Sitting', kind, name })
      return { locked: false, name: 'Mika', sets: 1, only: null, outfits: 2, animations: 1, bytes: 1_826_000, code: true, own: false, built: false, there: there ? 'Mika' : null, sure: true, free: there ? 'Mika 2' : 'Mika', older: false, same: there ? 31 : 0, ...(there ? { new: [t('frame', 'Kick'), t('outfit', 'Raincoat 1')], update: [t('outfit', 'Coat 2')], yours: [t('plays', ''), t('frame', 'Hug 2'), t('animation', 'Wave')] } : { new: [], update: [], yours: [] }) }
    }
    case 'add_pack': {
      (globalThis as Record<string, unknown>).wanted = a.want
      await new Promise((r) => setTimeout(r, 800))
      if (a.want.update) return { name: 'Mika', added: 2, updated: 1 + a.want.take.length, kept: 3 - a.want.take.length }
      people.push({ ...structuredClone(people[0]!), name: a.want.name, built: false })
      return { name: a.want.name, added: 31, updated: 0, kept: 0 }
    }
    case 'delete_character': people.splice(people.findIndex((c) => c.name === a.name), 1); return
    case 'finished': return a.at === 'Lunaris/Sitting' ? finished : (mine.get(a.at) ?? [])
    case 'delete_outfit': finished = finished.filter((d) => !(a.runs as string[]).includes(d.name)); return
    case 'which_frames': await new Promise((r) => setTimeout(r, 600)); return (a.paths as string[]).map((p) => (/pajama/i.test(p) ? hers.find((h) => h.includes('26 ')) ?? null : null))
    case 'hers': return framesOf(a.at)
    case 'book': return books.get(a.at) ?? null
    case 'save_book': books.set(a.at, structuredClone(a.to)); return
    case 'edited': { const n = `${a.of} ${finished.length + 1}`, from = String(a.from); finished = [{ name: n, folder: from.split('\\').slice(0, -2).join('\\'), made: Date.now() / 1000, result: { kind: 'outfit', of: a.of, missing: [], poses: [{ name: a.name, new: from.split('\\').slice(-2).join('/'), old: from.split('\\').slice(-2).join('/'), only: true, dots: 12, broke: [], notes: ['Changed by hand'], from: from.split('\\').slice(-3).join('/') }] } }, ...finished]; return n }
    case 'finish_outfit': await new Promise((r) => setTimeout(r, 1500)); return finish(`${a.name} ${finished.length + 1}`, 'outfit', ['01 Umbrella', '02 Hug 1', '03 Hug 2', '04 Hug 3', '16 Kick', '17 Pulls'])
    case 'finish_pictures': if (a.kind === 'own') { added.set(a.at, [...new Set([...(added.get(a.at) ?? []), ...a.items.map((i: { name: string }) => `C:\\Pretend\\${i.name}.png`)])].sort()); return `${a.name} 1` } return finish(`${a.name} ${finished.length + 1}`, a.kind === 'pictures' ? 'pictures' : 'outfit', a.items.map((i: { name: string }) => i.name))
    case 'animation_from': { const f = (a.paths as string[]).every((p) => p.startsWith('Results')) ? await Promise.all((a.paths as string[]).map(async (p) => ({ name: '', dots: await layer(p) }))) : (await testFrames()).slice(0, a.paths.length); made.set(a.name, { name: a.name, frames: f.map((x, i) => ({ ...x, name: String(a.paths[i]).split('\\').pop()!.replace(/\.[^.]+$/, ''), first: x.dots })), steps: f.map((_, i) => [i, 120]) }); return a.name }
    case 'outputs_in': return 3
    case 'bring_along': return 3
    case 'recipes_all': return [{ name: 'Nocturne', error: null, left: ['lunaris-new.webp', 'lunaris-change.webp, part 13'], animations: ['boots off', 'socks off', 'toe wiggles, barefoot'].map((name, i) => ({ name, frames: 21 - i * 6, state: made.has(`Nocturne ${name}`) ? 'same' : i === 1 ? 'changed' : 'new', of: made.has(`Nocturne ${name}`) || i === 1 ? `Nocturne ${name}` : null })) }]
    case 'copy_animations': { const f = await testFrames(); for (const n of a.names as string[]) made.set(`Nocturne ${n}`, { name: `Nocturne ${n}`, frames: f.map((x) => ({ ...x, first: x.dots })), steps: f.map((_, i) => [i, 120]) }); return a.names }
    case 'settings': return settings
    case 'set_settings': settings = a.to; return
    case 'keys_there': return [...keys]
    case 'set_key': a.key ? keys.add(a.provider) : keys.delete(a.provider); return
    case 'look_at': return (a.paths as string[]).map((path): Pic => ({ path, name: path.split('\\').pop()!.replace('.png', ''), width: 200, height: 200 }))
    case 'jobs_all': return structuredClone(jobs)
    case 'preview': return [JSON.stringify({ key: '001_Sitting_roll1', request: { contents: [{ parts: [{ text: a.order.prompt }] }] } }, null, 2), 5_400_000]
    case 'guides': return 'C:\\Vis Anima Animation Studio'
    case 'results_folder': return settings.out || 'C:\\Users\\You\\Pictures\\Vis Anima Animation Studio'
    case 'send': { const id = String(Date.now()); jobs = [make(a.order, id, 'waiting', false), ...jobs]; changed(); setTimeout(() => { jobs = jobs.map((j) => (j.id === id ? make(a.order, id, 'done', true) : j)); changed() }, 4000); return id }
    case 'color_at': return '#a82832'
    case 'go_on': job!.state = 'running'; changed(); return
    case 'cancel': job!.state = 'cancelled'; changed(); return
    case 'forget': jobs = jobs.filter((j) => j !== job); changed(); return
    case 'choose': { const s = job!.shots.find((s) => s.files.includes(a.file))!; if (job!.kept[s.name] === a.file) delete job!.kept[s.name]; else job!.kept[s.name] = a.file; changed(); return }
  }
}
