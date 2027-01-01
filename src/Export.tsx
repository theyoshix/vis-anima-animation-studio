/** Everything that's finished in an outfit, for using anywhere else: its frames, and its scenes as they play on the Timeline. */
import { useMemo, useState } from 'react'
import { call } from './bridge'
import { SIZE } from './dots'
import { current, GROUPS, isNew, look, nameOf, stepsOf, toCheck, type Book, type Outfit } from './outfits'
import { Choice, Dialog, Many, type Attempt } from './parts'

export interface Leaving { /** To choose from. */ all: string[]; /** Only this scene, from the Timeline. */ scene?: string }
type Kind = 'dots' | 'cut' | 'green' | 'moving' | 'gif' | 'sheet'
const FRAMES = () => [{ id: 'dots', name: `${SIZE} by ${SIZE}` }, { id: 'cut', name: '4K, see-through' }, { id: 'green', name: '4K, on green' }] as const
const MOVING = [{ id: 'moving', name: 'PNG that moves' }, { id: 'gif', name: 'GIF' }, { id: 'sheet', name: 'Sheet for an app' }] as const
const BARE = 'Bare'

/** A scene with what the outfit has of it. Like on the Timeline, one without a new frame stays on the one before it. */
function playing(o: Outfit, book: Book, scene: string, legs: string) {
  const steps: [string, number][] = []
  let missing = 0, before: string | undefined
  const gone = new Set<string>()
  for (const [k, ms] of stepsOf(book, scene)) {
    const p = look(current(o, k), legs) ?? (isNew(k) ? before : undefined)
    if (p) steps.push([p, ms]); else if (!gone.has(k)) { gone.add(k); missing++ }
    before = p
  }
  return { steps, missing, moves: new Set(steps.map(([p]) => p)).size > 1, worn: legs === BARE || stepsOf(book, scene).some(([k]) => current(o, k)?.looks[legs]) }
}

export function Export({ from, outfits, book, attempt, close }: { from: Leaving; outfits: Outfit[]; book: Book; attempt: Attempt; close: () => void }) {
  const [name, setName] = useState(from.all[0]!)
  const o = outfits.find((x) => x.name === name)!
  const [off, setOff] = useState<Set<string>>(new Set())
  const [picked, setPicked] = useState<Set<string> | null>(from.scene ? new Set([from.scene]) : null)
  const [kinds, setKinds] = useState<Set<Kind>>(new Set(from.scene ? ['moving', 'gif'] : ['dots', 'cut', 'moving', 'gif']))
  const [large, setLarge] = useState(4)
  const [busy, setBusy] = useState(false)
  const looks = [BARE, ...o.looks], legs = looks.filter((l) => !off.has(l))
  const scenes = useMemo(() => GROUPS.map(([s]) => ({ id: s, ...playing(o, book, s, BARE) })), [o, book])
  const on = picked ?? new Set(scenes.filter((s) => s.moves && !s.missing).map((s) => s.id))
  const has = (l: readonly { id: Kind }[]) => l.some((k) => kinds.has(k.id))
  const worn = (n: string, l: string) => (l === BARE ? n : `${n}, ${l}`)
  const shots = !has(FRAMES()) ? [] : legs.flatMap((l) => o.keys.flatMap((k) => {
    const v = current(o, k), dots = l === BARE ? v?.path : v?.looks[l]
    return dots ? [{ name: worn(isNew(k) ? k : `${k} ${nameOf(k)}`, l), dots, cut: (l === BARE && v?.layers.cut) || null, green: (l === BARE && v?.layers.spliced) || null }] : []
  }))
  const moving = !has(MOVING) ? [] : legs.flatMap((l) => scenes.filter((s) => on.has(s.id)).map((s) => ({ name: worn(s.id, l), ...playing(o, book, s.id, l) })).filter((s) => s.moves && s.worn).map(({ name, steps }) => ({ name, steps })))
  const count = (n: number, one: string, more: string) => n > 0 && `${n} ${n === 1 ? one : more}`
  const less = o.keys.filter((k) => !current(o, k)).length, due = toCheck(o).length
  const go = async () => {
    setBusy(true)
    const made = await attempt(call('export_outfit', { want: { name: o.name, shots, scenes: moving, kinds: [...kinds], large } }))
    setBusy(false)
    if (made) close()
  }
  return (
    <Dialog title={from.all.length > 1 ? 'Export' : `Export ${o.name}`} close={close} foot={<><span className="leaving" role="status">{busy ? 'Exporting' : [count(shots.length, 'frame', 'frames'), count(moving.length, 'animation', 'animations')].filter(Boolean).join(', ') || 'Nothing chosen'}</span><button className="is-main" disabled={busy || !(shots.length + moving.length)} onClick={() => void go()}>Export</button></>}>
      {from.all.length > 1 && <Choice label="Outfit" value={name} all={from.all.map((n) => [n, n] as const)} set={setName} />}
      {o.looks.length > 0 && <Many label="Legs" on={new Set(legs)} all={looks.map((l) => ({ id: l, name: l }))} set={(s) => setOff(new Set(looks.filter((l) => !s.has(l))))} />}
      <Many label="Frames" on={kinds} all={FRAMES()} set={setKinds} />
      <Many label="Animations" on={kinds} all={MOVING} set={setKinds} />
      {has(MOVING) && <>
        <Many label="Scenes" on={on} all={scenes.map((s) => ({ id: s.id as string, name: s.moves && s.missing ? `${s.id}, ${s.missing} missing` : s.id, off: !s.moves }))} set={setPicked} />
        {(kinds.has('moving') || kinds.has('gif')) && <Choice label="Animation size" value={large} all={[1, 2, 4, 8].map((n) => [n, String(SIZE * n)] as const)} set={setLarge} />}
        {kinds.has('gif') && <p className="hint">A GIF plays almost anywhere, but has room for only 255 colors. The PNG keeps all of them.</p>}
      </>}
      {has(FRAMES()) && less + due > 0 && <p className="hint">{[less && `${less} not painted yet, so left out`, due && `${due} still to check`].filter(Boolean).join('. ')}.</p>}
    </Dialog>
  )
}
