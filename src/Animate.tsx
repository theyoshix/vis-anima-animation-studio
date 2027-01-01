/** Animating by hand: frames of whole dots, and a timeline that says which one shows for how long. A frame that's played twice is the same frame, so nothing flickers. */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { call as ask, pickFolder, pickPictures } from './bridge'
import { whose } from './who'
import { check, colors, empty, fromText, inside, lift, line, put, same, SIZE, there, toText, used, type Color, type Dots, type Lifted } from './dots'
import { HERS, SCENES, Their, THEIR } from './outfits'
import { Choice, Dialog, Time, type Attempt } from './parts'

interface Frame { id: number; name: string; dots: Dots; first: Dots }
interface Step { id: number; frame: number; ms: number }
interface Doc { frames: Frame[]; steps: Step[] }
interface Sent { name: string; dots: string | null; first?: string | null }
interface Listed { name: string; frames: number; changed: number }
interface App { name: string; error: string | null; animations: { name: string; frames: number; state: 'new' | 'same' | 'changed'; of: string | null }[]; left: string[] }

/** The outfit that an animation was opened from, and the frame of it that goes back. */
export interface Origin { outfit: string; frame: string }
type Tool = 'draw' | 'erase' | 'take' | 'lasso' | 'box'
type With = 'before' | 'after' | 'first' | 'hers' | 'painting'
/** Pictures a frame was made from, if they're still there. */
export type Made = Partial<Record<'hers' | 'painting', string>>
type View = 'off' | 'behind' | 'ghost' | 'changes'
const FROM = (): Record<With, string> => ({ before: 'the frame before', after: 'the frame after', first: 'how it was when you started', hers: `${THEIR} own frame`, painting: 'the painting' })

const TOOLS: readonly (readonly [Tool, string, string])[] = [['draw', 'Draw', 'b'], ['erase', 'Erase', 'e'], ['take', 'Take', 't'], ['lasso', 'Lasso', 'l'], ['box', 'Box', 'm']]
/** How Nocturne plays these poses. */
const MOVES: Record<string, [string, number][]> = {
  Hug: [['01', 1100], ['02', 70], ['03', 70], ['04', 70], ['05', 1500], ['04', 70], ['03', 70], ['02', 70]],
  Kneel: [['01', 1100], ['06', 50], ['07', 50], ['08', 50], ['09', 1500], ['08', 50], ['07', 50], ['06', 50]],
  Kick: [['01', 1100], ['16', 500]],
}
let last = 0
const id = () => ++last
const number = (c: Color) => (c[0] << 16) | (c[1] << 8) | c[2]

function paint(c: HTMLCanvasElement | null, d: Dots) { c?.getContext('2d')?.putImageData(new ImageData(d, SIZE, SIZE), 0, 0) }

function Thumb({ dots }: { dots: Dots }) {
  const ref = useRef<HTMLCanvasElement>(null)
  useEffect(() => paint(ref.current, dots), [dots])
  return <canvas ref={ref} width={SIZE} height={SIZE} />
}

export function Animate({ flush, active, attempt, dropped, wanted, origin, layers, give }: { /** Saves what's open. Nobody else is opened before that's done. */ flush: { current: () => Promise<boolean> }; layers: (animation: string, frame: string) => Made; origin: (name: string) => Origin | undefined; give: (name: string, dots: string) => Promise<void>; wanted: { name: string } | null; active: boolean; attempt: Attempt; dropped: { paths: string[] } | null }) {
  const [at] = useState(whose)
  const call = useCallback(<T,>(n: string, a?: Record<string, unknown>) => ask<T>(n, { at, size: SIZE, ...a }), [at])
  const [name, setName] = useState<string | null>(null)
  const [doc, setDoc] = useState<Doc>({ frames: [], steps: [] })
  const [list, setList] = useState<Listed[]>([])
  const [fresh, setFresh] = useState<Sent[] | null>(null)
  const [skipped, setSkipped] = useState(0)
  const [apps, setApps] = useState(false)
  const saved = useRef(new Map<string, Dots>())
  const now = useRef({ name, doc })
  now.current = { name, doc }
  const kept = useRef<Doc>(doc)
  const [state, setState] = useState<'Saved' | 'Saving' | 'Not saved'>('Saved')

  const reload = useCallback(() => void call<Listed[]>('animations').then(setList).catch(() => setList([])), [])
  useEffect(() => { if (active && name === null) reload() }, [active, name, reload])

  // It saves itself, into its own folder. One at a time, and always what's newest.
  const busy = useRef<Promise<boolean> | null>(null)
  const save = useCallback(async (): Promise<boolean> => {
    while (busy.current) await busy.current
    const { name: n, doc: d } = now.current
    if (n === null || d === kept.current) return true
    const work = (async () => {
      setState('Saving')
      const frames = d.frames.map((f): Sent => ({ name: f.name, dots: saved.current.get(f.name) === f.dots ? null : toText(f.dots), first: saved.current.has(f.name) ? null : toText(f.first) }))
      const ok = (await attempt(call('save_animation', { name: n, frames, steps: d.steps.map((s) => [d.frames.findIndex((f) => f.id === s.frame), s.ms]), new: false }).then(() => true))) === true
      if (ok) { saved.current = new Map(d.frames.map((f) => [f.name, f.dots])); kept.current = d }
      setState(ok ? 'Saved' : 'Not saved')
      return ok
    })()
    busy.current = work
    const ok = await work
    busy.current = null
    // It may have changed meanwhile, also back to how it was.
    return ok && now.current.doc !== d ? save() : ok
  }, [attempt])
  flush.current = save
  useEffect(() => { if (name === null) return; if (doc === kept.current) { if (!busy.current) setState('Saved'); return } setState('Not saved'); const t = setTimeout(() => void save(), 900); return () => clearTimeout(t) }, [doc, name, save])

  const add = useCallback(async (paths: string[]) => {
    if (!paths.length) return
    const got = await attempt(call<{ frames: Sent[]; skipped: number }>('finished_frames', { paths }))
    if (!got) return
    setSkipped(got.skipped)
    if (now.current.name === null) return setFresh(got.frames)
    setDoc((d) => join(d, got.frames))
  }, [attempt])
  useEffect(() => { if (dropped) void add(dropped.paths) }, [dropped])

  const open = async (n: string) => {
    const a = await attempt(call<{ name: string; frames: Sent[]; steps: [number, number][] }>('open_animation', { name: n }))
    if (!a) return
    const frames = a.frames.map((f): Frame => ({ id: id(), name: f.name, dots: fromText(f.dots!), first: fromText(f.first!) }))
    const d = { frames, steps: a.steps.map(([f, ms]): Step => ({ id: id(), frame: frames[f]!.id, ms })) }
    saved.current = new Map(frames.map((f) => [f.name, f.dots]))
    kept.current = d
    setState('Saved'); setDoc(d); setName(a.name)
  }
  // Another page made one. What's open is saved first.
  const did = useRef(wanted)
  useEffect(() => { if (wanted && wanted !== did.current) { did.current = wanted; void save().then((ok) => { if (ok) void open(wanted.name) }) } }, [wanted])
  const start = async (n: string, got: Sent[]) => {
    const d = join({ frames: [], steps: [] }, got)
    const made = await attempt(call('save_animation', { name: n, frames: d.frames.map((f) => ({ name: f.name, dots: toText(f.dots), first: toText(f.first) })), steps: d.steps.map((s, i) => [i, s.ms]), new: true }).then(() => true))
    if (!made) return
    setFresh(null)
    await open(n)
  }

  return (
    <main className={name === null ? 'anim anim--start' : 'anim'} hidden={!active}>
      {name === null ? (
        <section className="glass" data-drop="frames">
          <div className="empty">
            <p>Drop finished frames here</p>
            <div className="row"><button className="is-main" onClick={async () => add(await pickPictures(true))}>Choose frames</button><button onClick={async () => { const f = await pickFolder(); if (f) void add([f]) }}>Choose a folder</button><button onClick={() => setApps(true)}>Copy from an app</button></div>
            <p className="hint">{SIZE} by {SIZE} dots. Other sizes are left out. Your pictures are copied and stay as they are.</p>
          </div>
          {list.length > 0 && <div className="opens"><h3>Your animations</h3><div className="row">{list.map((a) => <button key={a.name} onClick={() => void open(a.name)}><b>{a.name}</b> {a.frames === 1 ? '1 frame' : `${a.frames} frames`}</button>)}</div></div>}
        </section>
      ) : (
        <Table key={name} name={name} doc={doc} set={setDoc} active={active} state={state} attempt={attempt} add={add}
          origin={origin(name)} layers={(f) => layers(name, f)} give={async (dots) => { if (await save()) await give(name, dots) }}
          close={async () => { if (await save()) setName(null) }}
          exports={async () => { if (await save()) await attempt(call('export_animation', { name })) }} />
      )}
      {apps && <Apps attempt={attempt} close={() => { setApps(false); reload() }} open={(n) => { setApps(false); void open(n) }} />}
      {fresh && <New count={fresh.length} skipped={skipped} close={() => setFresh(null)} make={(n) => start(n, fresh)} />}
    </main>
  )
}

/** What the apps have, and which of it is here. */
function Apps({ attempt, close, open }: { attempt: Attempt; close: () => void; open: (name: string) => void }) {
  const [all, setAll] = useState<App[] | null>(null)
  const [busy, setBusy] = useState(false)
  const look = useCallback(async () => setAll((await attempt(ask<App[]>('recipes_all'))) ?? []), [attempt])
  useEffect(() => void look(), [look])
  const copy = async (recipe: string, names: string[]) => { setBusy(true); await attempt(ask('copy_animations', { recipe, names })); await look(); setBusy(false) }
  return (
    <Dialog wide title="Copy from an app" close={close}>
      {!all ? <p className="hint">Looking</p> : all.length === 0 ? <p>There are no recipes yet. The guide is docs/recipes.md.</p> : all.map((a) => {
        const due = a.animations.filter((m) => m.state !== 'same').map((m) => m.name)
        return (
          <section key={a.name} className="app-art">
            <header><h3>{a.name}</h3>{due.length > 0 && <button className="is-main" disabled={busy} onClick={() => void copy(a.name, due)}>{busy ? 'Copying' : `Copy all ${due.length}`}</button>}</header>
            {a.error && <p className="note">{a.error}</p>}
            {a.left.length > 0 && <div className="note"><b>Not copied by this recipe</b><ul>{a.left.map((l) => <li key={l}>{l}</li>)}</ul></div>}
            <ul className="app-art__all">{a.animations.map((m) => (
              <li key={m.name}><b>{m.name}</b><span>{m.frames} frames</span><span data-state={m.state}>{{ new: 'Not here yet', same: 'Same as the app', changed: 'Changed in the app' }[m.state]}</span>
                <div className="row">{m.of && <button aria-label={`Open ${m.of}`} onClick={() => open(m.of!)}>Open</button>}{m.state !== 'same' && <button disabled={busy} aria-label={`Copy ${m.name}`} onClick={() => void copy(a.name, [m.name])}>{m.of ? 'Copy again' : 'Copy'}</button>}</div></li>
            ))}</ul>
          </section>
        )
      })}
    </Dialog>
  )
}

/** Adds frames with a name nobody has yet, and plays each one after the last. */
function join(d: Doc, got: Sent[]): Doc {
  const names = new Set(d.frames.map((f) => f.name.toLowerCase()))
  const frames = got.map((g): Frame => { const dots = fromText(g.dots!); return { id: id(), name: free(g.name, names), dots, first: dots } })
  return { frames: [...d.frames, ...frames], steps: [...d.steps, ...frames.map((f) => ({ id: id(), frame: f.id, ms: 120 }))] }
}

function free(want: string, names: Set<string>) {
  let n = want
  for (let i = 2; names.has(n.toLowerCase()); i++) n = `${want} ${i}`
  names.add(n.toLowerCase())
  return n
}

function New({ count, skipped, close, make }: { count: number; skipped: number; close: () => void; make: (name: string) => Promise<void> }) {
  const [n, setN] = useState('')
  return (
    <Dialog title="New animation" close={close} foot={<><button onClick={close}>Cancel</button><button className="is-main" disabled={!n.trim()} onClick={() => void make(n.trim())}>Create</button></>}>
      <form onSubmit={(e) => { e.preventDefault(); if (n.trim()) void make(n.trim()) }}><label className="field"><span className="field__name">Name</span><input autoFocus value={n} onChange={(e) => setN(e.target.value)} /></label></form>
      <p className="hint">{count === 1 ? '1 frame' : `${count} frames`}{skipped > 0 && `. ${skipped === 1 ? '1 picture was' : `${skipped} pictures were`} left out, because of the size.`}</p>
    </Dialog>
  )
}

interface TableProps { layers: (frame: string) => Made; origin: Origin | undefined; give: (dots: string) => Promise<void>; name: string; doc: Doc; set: React.Dispatch<React.SetStateAction<Doc>>; active: boolean; state: string; attempt: Attempt; add: (paths: string[]) => Promise<void>; close: () => void; exports: () => void }

function Table({ origin, layers, give, name, doc, set, active, state, add, close, exports }: TableProps) {
  const [at, setAt] = useState(doc.steps[0]?.id ?? 0)
  const [cur, setCur] = useState(doc.steps[0]?.frame ?? doc.frames[0]?.id ?? 0)
  const [tool, setTool] = useState<Tool>('draw')
  const [color, setColor] = useState<Color>([20, 16, 30])
  const [ref_, setRef] = useState<With>(origin ? 'hers' : 'before')
  const [view, setView] = useState<View>('off')
  /** How much of the frame is let through, and of the ghost. */
  const [clear, setClear] = useState({ behind: 0, ghost: 55 })
  const [from, setFrom] = useState<'frame' | 'other'>('frame')
  const [read, setRead] = useState<Record<string, Dots | null>>({})
  const [spot, setSpot] = useState<keyof ReturnType<typeof check> | null>(null)
  const [back, setBack] = useState<'glass' | 'white' | 'black'>('glass')
  const [held, setHeld] = useState<Lifted | null>(null)
  const [shape, setShape] = useState<[number, number][] | null>(null)
  const [stroke, setStroke] = useState<Dots | null>(null)
  const [playing, setPlaying] = useState(false)
  const [slow, setSlow] = useState(1)
  const [zoom, setZoom] = useState(3)
  const [pan, setPan] = useState<[number, number]>([0, 0])
  const [where, setWhere] = useState<[number, number] | null>(null)
  const past = useRef<Doc[]>([]), future = useRef<Doc[]>([])
  const clip = useRef<Dots | null>(null)

  const frame = doc.frames.find((f) => f.id === cur) ?? doc.frames[0]
  const spotAt = doc.steps.findIndex((s) => s.id === at && s.frame === frame?.id)
  const stepAt = spotAt >= 0 ? spotAt : doc.steps.findIndex((s) => s.frame === frame?.id)
  const step = doc.steps[stepAt]

  /** The nearest frame that way in the timeline that isn't this one. */
  const near = useCallback((way: 1 | -1): Frame | undefined => {
    const all = stepAt >= 0 ? doc.steps.map((s) => s.frame) : doc.frames.map((f) => f.id)
    const from = stepAt >= 0 ? stepAt : doc.frames.findIndex((f) => f.id === frame?.id)
    for (let i = 1; i < all.length; i++) { const f = all[(from + way * i + all.length * i) % all.length]; if (f !== frame?.id) return doc.frames.find((q) => q.id === f) }
    return undefined
  }, [doc, frame?.id, stepAt])
  const made = frame ? layers(frame.name) : {}
  useEffect(() => {
    if (!active) return
    for (const p of [made.hers, made.painting]) if (p && !(p in read)) void ask<string>('layer', { path: p, size: SIZE }).then(fromText, () => null).then((d) => setRead((r) => ({ ...r, [p]: d })))
  }, [active, made.hers, made.painting])
  const hers = made.hers ? read[made.hers] ?? undefined : undefined, painting = made.painting ? read[made.painting] ?? undefined : undefined
  const other = ref_ === 'first' ? frame?.first : ref_ === 'hers' ? hers : ref_ === 'painting' ? painting : near(ref_ === 'before' ? -1 : 1)?.dots
  const seen = (view === 'ghost' || view === 'behind') && other

  const change = useCallback((to: (d: Doc) => Doc) => set((d) => { const n = to(d); if (n === d) return d; if (past.current.at(-1) !== d) past.current = [...past.current.slice(-199), d]; future.current = []; return n }), [set])
  const redraw = useCallback((dots: Dots) => change((d) => ({ ...d, frames: d.frames.map((f) => (f.id === frame?.id ? { ...f, dots } : f)) })), [change, frame?.id])

  const drop = useCallback(() => { if (held) { redraw(put(held)); setHeld(null) } }, [held, redraw])
  const go = useCallback((f: number, s?: number) => { drop(); setCur(f); if (s !== undefined) setAt(s) }, [drop])
  const travel = (from: typeof past, to: typeof past) => {
    if (held) { setHeld(null); return }
    const d = from.current.at(-1)
    if (!d) return
    from.current = from.current.slice(0, -1)
    to.current = [...to.current, doc]
    set(d)
  }

  const shown = useMemo(() => stroke ?? (held ? put(held) : frame?.dots) ?? empty(), [stroke, held, frame?.dots])
  const palette = useMemo(() => (frame ? colors(frame.dots) : []), [frame?.dots])
  // Every color any of the frames came with.
  const firsts = doc.frames.map((f) => f.first)
  const known = useMemo(() => { const k = new Set<number>(); for (const d of new Set(hers ? [...firsts, hers] : firsts)) for (let i = 0; i < SIZE * SIZE; i++) if (there(d, i)) k.add((d[i * 4]! << 16) | (d[i * 4 + 1]! << 8) | d[i * 4 + 2]!); return k }, [doc.frames.map((f) => f.id).join(), hers])
  const checked = useMemo(() => (frame ? check(frame.dots, frame.first, known) : null), [frame?.dots, frame?.first, known])
  const moved = useMemo(() => { if (!other || !frame) return 0; let n = 0; for (let i = 0; i < SIZE * SIZE; i++) if (!same(frame.dots, other, i)) n++; return n }, [frame?.dots, other])

  // ---- Playing
  const main = useRef<HTMLCanvasElement>(null), top = useRef<HTMLCanvasElement>(null), behind = useRef<HTMLCanvasElement>(null), stage = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!playing || !active || !doc.steps.length) return
    let i = Math.max(0, stepAt), t = 0
    const next = () => {
      const s = doc.steps[i]!
      paint(main.current, doc.frames.find((f) => f.id === s.frame)!.dots)
      document.querySelector('.steps .is-on')?.classList.remove('is-on')
      document.querySelector(`[data-step='${s.id}']`)?.classList.add('is-on')
      i = (i + 1) % doc.steps.length
      t = window.setTimeout(next, s.ms * slow)
    }
    const hidden = () => { if (document.hidden) setPlaying(false) }
    next()
    document.addEventListener('visibilitychange', hidden)
    return () => { clearTimeout(t); document.removeEventListener('visibilitychange', hidden); document.querySelector('.steps .is-on')?.classList.remove('is-on') }
  }, [playing, active, doc, slow])
  const play = useCallback(() => { drop(); setPlaying((p) => !p) }, [drop])

  // ---- Drawing the stage, only when something on it changed
  useLayoutEffect(() => { if (!playing) paint(main.current, shown) }, [shown, playing])
  useLayoutEffect(() => paint(behind.current, !playing && view === 'behind' && other ? other : empty()), [other, view, playing])
  useLayoutEffect(() => {
    const over = empty()
    const mark = (i: number, r: number, g: number, b: number, a: number) => over.set([r, g, b, a], i * 4)
    if (!playing) {
      if (view === 'ghost' && other) { for (let i = 0; i < SIZE * SIZE; i++) if (there(other, i)) over.set([other[i * 4]!, other[i * 4 + 1]!, other[i * 4 + 2]!, Math.round(255 * (1 - clear.ghost / 100))], i * 4) }
      if (view === 'changes' && other) { for (let i = 0; i < SIZE * SIZE; i++) if (!same(shown, other, i)) mark(i, 255, 60, 190, 210) }
      if (spot && checked) for (const i of checked[spot]) mark(i, 255, 154, 85, 255)
      if (held) for (let i = 0; i < SIZE * SIZE; i++) {
        if (!there(held.part, i)) continue
        const x = i % SIZE, y = Math.floor(i / SIZE), X = x + held.dx, Y = y + held.dy
        const edge = x === 0 || y === 0 || x === SIZE - 1 || y === SIZE - 1 || !there(held.part, i - 1) || !there(held.part, i + 1) || !there(held.part, i - SIZE) || !there(held.part, i + SIZE)
        if (edge && X >= 0 && Y >= 0 && X < SIZE && Y < SIZE) mark(Y * SIZE + X, 164, 236, 255, 190)
      }
      if (shape) { const ends = tool === 'box' ? corners(shape) : shape; ends.forEach(([x, y], i) => { const [X, Y] = ends[tool === 'box' ? (i + 1) % ends.length : Math.min(i + 1, ends.length - 1)]!; for (const [a, b] of line(x, y, X, Y)) if (a >= 0 && b >= 0 && a < SIZE && b < SIZE) mark(b * SIZE + a, 164, 236, 255, 255) }) }
    }
    paint(top.current, over)
  }, [view, clear.ghost, other, shown, spot, checked, held, shape, playing, tool])

  // Whole screen pixels for every dot, also when Windows scales.
  const px = devicePixelRatio
  const all = useRef<Dots[]>([])
  all.current = doc.frames.map((f) => f.dots)
  const fit = useCallback(() => {
    const s = stage.current
    if (!s?.clientWidth) return
    const [l, t, w, h] = used(all.current), W = s.clientWidth * devicePixelRatio, H = s.clientHeight * devicePixelRatio
    const z = Math.max(1, Math.floor(Math.min(W / (w + 8), H / (h + 8))))
    setZoom(z)
    setPan([Math.round(W / 2 - (l + w / 2) * z), Math.round(H / 2 - (t + h / 2) * z)])
  }, [])
  useLayoutEffect(() => { if (active) fit() }, [active, fit])
  useEffect(() => {
    const s = stage.current!
    const wheel = (e: WheelEvent) => {
      e.preventDefault()
      const r = s.getBoundingClientRect(), x = (e.clientX - r.left) * devicePixelRatio, y = (e.clientY - r.top) * devicePixelRatio
      setZoom((z) => { const n = Math.min(40, Math.max(1, z + (e.deltaY < 0 ? 1 : -1) * (z > 11 ? 2 : 1))); setPan(([a, b]) => [Math.round(x - ((x - a) * n) / z), Math.round(y - ((y - b) * n) / z)]); return n })
    }
    s.addEventListener('wheel', wheel, { passive: false })
    return () => s.removeEventListener('wheel', wheel)
  }, [])
  const spotOf = (e: { clientX: number; clientY: number }): [number, number] => { const r = stage.current!.getBoundingClientRect(); return [Math.floor(((e.clientX - r.left) * px - pan[0]) / zoom), Math.floor(((e.clientY - r.top) * px - pan[1]) / zoom)] }

  // ---- The mouse
  const drag = useRef<{ kind: 'pan' | 'move' | 'shape' | 'stroke'; x: number; y: number; a: number; b: number; dots?: Dots; points?: [number, number][] } | null>(null)
  const dab = (d: Dots, x: number, y: number) => {
    if (x < 0 || y < 0 || x >= SIZE || y >= SIZE) return
    const k = (y * SIZE + x) * 4
    if (tool === 'draw') d.set([...color, 255], k)
    else if (tool === 'erase') d.fill(0, k, k + 4)
    else if (other) d.set(other.subarray(k, k + 4), k)
  }
  const down = (e: React.PointerEvent) => {
    e.currentTarget.setPointerCapture(e.pointerId)
    const [x, y] = spotOf(e)
    if (e.button !== 0) { drag.current = { kind: 'pan', x: e.clientX * px, y: e.clientY * px, a: pan[0], b: pan[1] }; return }
    if (playing) return setPlaying(false)
    if (!frame) return
    if (e.altKey) { const k = (y * SIZE + x) * 4; const d = shown[k + 3] ? shown : seen || shown; if (x >= 0 && y >= 0 && x < SIZE && y < SIZE && d[k + 3]) { setColor([d[k]!, d[k + 1]!, d[k + 2]!]); setTool('draw') } return }
    if (held) {
      const X = x - held.dx, Y = y - held.dy
      const on = [-1, 0, 1].some((q) => [-1, 0, 1].some((w) => X + q >= 0 && Y + w >= 0 && X + q < SIZE && Y + w < SIZE && there(held.part, (Y + w) * SIZE + X + q)))
      if (on) { drag.current = { kind: 'move', x, y, a: held.dx, b: held.dy }; return }
      drop()
      if (tool !== 'lasso' && tool !== 'box') return
    }
    if (tool === 'lasso' || tool === 'box') { const points: [number, number][] = [[x, y]]; drag.current = { kind: 'shape', x, y, a: 0, b: 0, points }; setShape(points); return }
    const dots = frame.dots.slice()
    dab(dots, x, y)
    drag.current = { kind: 'stroke', x, y, a: 0, b: 0, dots }
    setStroke(dots)
  }
  const move = (e: React.PointerEvent) => {
    const [x, y] = spotOf(e), g = drag.current
    if (!where || where[0] !== x || where[1] !== y) setWhere(x >= 0 && y >= 0 && x < SIZE && y < SIZE ? [x, y] : null)
    if (!g) return
    if (g.kind === 'pan') return setPan([Math.round(g.a + e.clientX * px - g.x), Math.round(g.b + e.clientY * px - g.y)])
    if (g.kind === 'move') return setHeld((h) => (h && (h.dx !== g.a + x - g.x || h.dy !== g.b + y - g.y) ? { ...h, dx: g.a + x - g.x, dy: g.b + y - g.y } : h))
    if (g.x === x && g.y === y && g.kind === 'stroke') return
    if (g.kind === 'shape') { const l = g.points!.at(-1)!; if (l[0] !== x || l[1] !== y) { g.points = tool === 'box' ? [g.points![0]!, [x, y]] : [...g.points!, [x, y]]; setShape(g.points) } return }
    g.dots = g.dots!.slice()
    for (const [a, b] of line(g.x, g.y, x, y)) dab(g.dots, a, b)
    g.x = x; g.y = y
    setStroke(g.dots)
  }
  const up = () => {
    const g = drag.current
    drag.current = null
    if (!g || !frame) return
    if (g.kind === 'stroke') { let any = false; for (let i = 0; i < SIZE * SIZE && !any; i++) any = !same(g.dots!, frame.dots, i); if (any) redraw(g.dots!); setStroke(null) }
    if (g.kind === 'shape') { setShape(null); if (g.points!.length > 1) { const mask = inside(tool === 'box' ? corners(g.points!) : g.points!), part = from === 'other' && other ? lift(other, mask, true) : null; setHeld(from === 'other' ? part && { ...part, under: frame.dots } : lift(frame.dots, mask, false)) } }
  }

  // ---- The timeline and the frames
  const setSteps = (to: (s: Step[]) => Step[]) => change((d) => ({ ...d, steps: to(d.steps) }))
  const time = (ms: number) => setSteps((l) => l.map((s) => (s.id === step?.id ? { ...s, ms } : s)))
  const shift = (way: 1 | -1) => setSteps((l) => { const i = l.findIndex((s) => s.id === step?.id), j = i + way; if (i < 0 || j < 0 || j >= l.length) return l; const n = [...l]; [n[i], n[j]] = [n[j]!, n[i]!]; return n })
  const insert = () => { if (!frame) return; drop(); const s = { id: id(), frame: frame.id, ms: step?.ms ?? 120 }; setSteps((l) => [...l.slice(0, stepAt + 1), s, ...l.slice(stepAt + 1)]); setAt(s.id) }
  const cutStep = () => { if (!step) return; const n = doc.steps[stepAt + 1] ?? doc.steps[stepAt - 1]; setSteps((l) => l.filter((s) => s.id !== step.id)); if (n) go(n.frame, n.id) }
  const copyFrame = () => {
    if (!frame) return
    const dots = held ? put(held) : frame.dots
    drop()
    const f: Frame = { id: id(), name: free(`${frame.name} copy`, new Set(doc.frames.map((q) => q.name.toLowerCase()))), dots, first: dots }, s: Step = { id: id(), frame: f.id, ms: step?.ms ?? 120 }
    change((d) => { const i = d.frames.findIndex((q) => q.id === frame.id) + 1; return { frames: [...d.frames.slice(0, i), f, ...d.frames.slice(i)], steps: [...d.steps.slice(0, stepAt + 1), s, ...d.steps.slice(stepAt + 1)] } })
    setCur(f.id); setAt(s.id)
  }
  const cutFrame = () => { if (!frame) return; setHeld(null); const n = near(1) ?? doc.frames.find((f) => f.id !== frame.id); change((d) => ({ frames: d.frames.filter((f) => f.id !== frame.id), steps: d.steps.filter((s) => s.frame !== frame.id) })); if (n) setCur(n.id) }
  const has = (p: string) => doc.frames.some((f) => f.name.startsWith(p + ' '))
  // Small Lunaris starts with the umbrella away, if that frame is there.
  const poses = Object.entries(HERS ? MOVES : SCENES).map(([n, m]) => [n, HERS && has('26') ? m.map(([p, ms]): [string, number] => [p === '01' ? '26' : p, ms]) : m] as const).filter(([, m]) => m.every(([p]) => has(p)))
  const total = doc.steps.reduce((a, s) => a + s.ms, 0)

  const own = origin && doc.frames.find((f) => f.name === origin.frame)
  const [giving, setGiving] = useState(false)
  const handBack = async () => { if (!own) return; const dots = held && own.id === frame?.id ? put(held) : own.dots; drop(); setGiving(true); await new Promise((r) => setTimeout(r)); await give(toText(dots)); setGiving(false) }

  // ---- Keys
  const keys = useRef<(e: KeyboardEvent) => void>(() => {})
  keys.current = (e) => {
    if ((e.target instanceof HTMLInputElement && (e.target.type !== 'range' || e.key.startsWith('Arrow'))) || document.querySelector('dialog[open]')) return
    const k = e.key.toLowerCase(), ctrl = e.ctrlKey || e.metaKey
    const way = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] }[k]
    const did = () => e.preventDefault()
    if (ctrl && k === 'z') { did(); return travel(e.shiftKey ? future : past, e.shiftKey ? past : future) }
    if (ctrl && k === 'y') { did(); return travel(future, past) }
    if (ctrl && k === 'c' && held) { did(); const c = put({ ...held, under: empty() }); clip.current = c; return }
    if (ctrl && k === 'v' && clip.current && frame) { did(); const under = held ? put(held) : frame.dots; if (held) redraw(under); return setHeld({ under, part: clip.current, dx: 0, dy: 0 }) }
    if (ctrl) return
    if (k === ' ') { did(); return play() }
    if (way && held) { did(); const n = e.shiftKey ? 8 : 1; return setHeld({ ...held, dx: held.dx + way[0]! * n, dy: held.dy + way[1]! * n }) }
    if (way?.[0] && doc.steps.length) { did(); const s = doc.steps[(stepAt + way[0] + doc.steps.length) % doc.steps.length]!; return go(s.frame, s.id) }
    if (k === 'enter' && held) { did(); return drop() }
    if (k === 'escape' && held) return setHeld(null)
    if (k === 'delete' && held) { redraw(held.under); return setHeld(null) }
    const t = TOOLS.find((t) => t[2] === k)
    if (t) { if (t[0] !== 'lasso' && t[0] !== 'box') drop(); setTool(t[0]) }
  }
  useEffect(() => { if (!active) { setPlaying(false); return } const f = (e: KeyboardEvent) => keys.current(e); addEventListener('keydown', f); return () => removeEventListener('keydown', f) }, [active])

  const size = { width: (zoom * SIZE) / px, height: (zoom * SIZE) / px, left: pan[0] / px, top: pan[1] / px }
  const CHECKS = [['half', 'Half dots'], ['green', 'Green left'], ['loose', 'Loose dots'], ['fresh', 'New colors']] as const

  return (
    <>
      <aside className="side anim__frames" data-drop="frames">
        <div className="row"><h2>{name}</h2><span className="hint anim__saved">{state}</span></div>
        <div className="row"><button onClick={close}>Close</button><button disabled={!doc.steps.length} onClick={exports}>Export</button></div>
        {own && <button className="is-main" disabled={giving} onClick={() => void handBack()}>Put back in {origin.outfit}</button>}
        <ul>{doc.frames.map((f) => <li key={f.id}><button aria-pressed={f.id === frame?.id} onClick={() => { setPlaying(false); go(f.id) }}><Thumb dots={f.dots} /><span>{f.name}</span></button></li>)}</ul>
        <div className="row"><button onClick={async () => add(await pickPictures(true))}>Add</button><button disabled={!frame} onClick={copyFrame}>Copy</button><button disabled={!frame} onClick={cutFrame}>Remove</button></div>
      </aside>

      <section className={`glass stage stage--${back}`} ref={stage} data-drop="frames" aria-label="Frame" onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up} onPointerLeave={() => setWhere(null)} onContextMenu={(e) => e.preventDefault()}>
        <canvas ref={behind} className="stage__behind" width={SIZE} height={SIZE} style={size} />
        <canvas ref={main} width={SIZE} height={SIZE} style={{ ...size, opacity: !playing && view === 'behind' && other ? 1 - clear.behind / 100 : 1 }} />
        <canvas ref={top} width={SIZE} height={SIZE} style={size} />
        {!playing && zoom >= 10 && <div className="stage__grid" style={{ ...size, backgroundSize: `${zoom / px}px ${zoom / px}px` }} />}
        <div className="stage__info">{where && <span>{where[0]}, {where[1]}</span>}<span>{zoom}×</span></div>
        <button className="stage__fit" onPointerDown={(e) => e.stopPropagation()} onClick={fit}>Fit</button>
      </section>

      <aside className="side anim__tools">
        <Choice label="Tool" value={tool} all={TOOLS.map(([t, n]) => [t, n] as const)} set={(t) => { if (t !== 'lasso' && t !== 'box') drop(); setTool(t) }} />
        {tool === 'take' && <p className="hint">Paints with dots from {FROM()[ref_]}.</p>}
        {(tool === 'lasso' || tool === 'box') && !held && other && <Choice label="Pick up from" value={from} all={[['frame', 'This frame'], ['other', { before: 'Before', after: 'After', first: 'Start', hers: 'Her own', painting: 'Painting' }[ref_]]]} set={setFrom} />}
        {(tool === 'lasso' || tool === 'box') && (held
          ? <div className="row"><button className="is-main" onClick={drop}>Place</button><button onClick={() => setHeld(null)}>Cancel</button><button onClick={() => setHeld((h) => h && { ...h, under: put({ ...h, dx: 0, dy: 0 }) })}>Leave a copy</button></div>
          : <p className="hint">Draw around what should move. Then drag it, or use the arrow keys.</p>)}
        <Choice label="Compare with" value={ref_} all={[['before', 'Before'], ['after', 'After'], ['first', 'Start'], ...(hers ? [['hers', `${Their()} own`] as const] : []), ...(painting ? [['painting', 'Painting'] as const] : [])]} set={setRef} />
        <Choice label="Show" value={view} all={[['off', 'Nothing'], ['behind', 'Behind'], ['ghost', 'Ghost'], ['changes', 'Changes']]} set={setView} />
        {(view === 'behind' || view === 'ghost') && <label className="field spread spread--wide"><span className="field__name">{view === 'behind' ? 'See through the frame' : 'See through the ghost'}</span><input type="range" min="0" max="100" value={clear[view]} onChange={(e) => setClear((c) => ({ ...c, [view]: Number(e.target.value) }))} /></label>}
        <div className="field"><span className="field__name">Color</span>
          <div className="swatches"><i style={{ background: `rgb(${color.join()})` }} />{palette.map((c) => <button key={number(c)} aria-label={`Color ${c.join(', ')}`} aria-pressed={number(c) === number(color)} style={{ background: `rgb(${c.join()})` }} onClick={() => { setColor(c); drop(); setTool('draw') }} />)}</div>
          <span className="hint">Alt+click takes one from the frame.</span></div>
        <div className="field"><span className="field__name">Checks</span>
          <p className="check"><span>Changed dots</span><b>{moved}</b></p>
          {CHECKS.map(([k, n]) => { const c = checked?.[k].length ?? 0; return c ? <button key={k} className="check is-off" aria-pressed={spot === k} onClick={() => setSpot(spot === k ? null : k)}><span>{n}</span><b>{c}</b></button> : <p key={k} className="check"><span>{n}</span><b>0</b></p> })}
        </div>
        <Choice label="Background" value={back} all={[['glass', 'Glass'], ['white', 'White'], ['black', 'Black']]} set={setBack} />
      </aside>

      <section className="time" aria-label="Timeline">
        <div className="time__top">
          <button className="is-main" disabled={!doc.steps.length} onClick={play}>{playing ? 'Stop' : 'Play'}</button>
          <div className="choice" role="group" aria-label="Speed">{([[1, 'Normal'], [2, 'Half'], [4, 'Quarter']] as const).map(([v, n]) => <button key={v} aria-pressed={v === slow} onClick={() => setSlow(v)}>{n}</button>)}</div>
          <span className="hint">{(total / 1000).toFixed(2)} s</span>
          {poses.length > 0 && <div className="row"><span className="hint">Nocturne’s timing</span>{poses.map(([n, m]) => <button key={n} onClick={() => { drop(); const steps = m.map(([p, ms]): Step => ({ id: id(), frame: doc.frames.find((f) => f.name.startsWith(p + ' '))!.id, ms })); setSteps(() => steps); setCur(steps[0]!.frame); setAt(steps[0]!.id) }}>{n}</button>)}</div>}
          <div className="row time__step">
            {step && <Time key={step.id} ms={step.ms} set={time} />}
            <button aria-label="Move earlier" disabled={stepAt <= 0} onClick={() => shift(-1)}><Arrow /></button><button aria-label="Move later" disabled={!step || stepAt === doc.steps.length - 1} onClick={() => shift(1)}><Arrow right /></button>
            <button disabled={!frame} onClick={insert}>Add step</button><button disabled={!step} onClick={cutStep}>Remove step</button>
          </div>
        </div>
        <ol className="steps">{doc.steps.map((s) => { const f = doc.frames.find((q) => q.id === s.frame)!; return <li key={s.id}><button data-step={s.id} aria-label={`${f.name}, ${s.ms} milliseconds`} aria-pressed={s.id === step?.id} style={{ width: Math.min(260, 74 + s.ms / 8) }} onClick={() => { setPlaying(false); go(s.frame, s.id) }}><Thumb dots={f.dots} /><span>{s.ms}</span></button></li> })}</ol>
      </section>
    </>
  )
}

function corners(p: [number, number][]): [number, number][] { const [a, b] = [p[0]!, p.at(-1)!]; return [[a[0], a[1]], [b[0], a[1]], [b[0], b[1]], [a[0], b[1]]] }

const Arrow = ({ right }: { right?: boolean }) => <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d={right ? 'M4 2l4 4-4 4' : 'M8 2L4 6l4 4'} fill="none" stroke="currentColor" strokeWidth="1.8" /></svg>
