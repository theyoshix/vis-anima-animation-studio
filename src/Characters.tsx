/** Everybody the studio works on, and the form for somebody new: who they are, how large a frame is, and which frames there are. */
import { useState } from 'react'
import { call, pickPack, picture, POSES, type Character, type Framed, type FrameSet, type People, type Words } from './bridge'
import { SavePack } from './Pack'
import { Choice, Cross, Dialog, type Attempt } from './parts'

const WORDS: readonly (readonly [Words, string])[] = [['she', 'She'], ['he', 'He'], ['they', 'They'], ['it', 'It']]
const SIZES = [64, 128, 200, 256]
const count = (s: FrameSet) => s.scenes.reduce((n, g) => n + g.frames.length, 0)
type Editing = { character?: Character; set?: FrameSet }

interface Props { people: People; at: string; /** Who still has something being painted. */ live: string[]; attempt: Attempt; close: () => void; go: (at: string) => Promise<void>; /** Keeps what's open. */ ready: () => Promise<boolean>; saved: (at: string) => Promise<void>; remove: (name: string) => Promise<void>; openPack: (path: string) => void }

export function Characters({ people, at, live, close, go, ready, saved, remove, openPack }: Props) {
  const [edit, setEdit] = useState<Editing | null>(null)
  const [going, setGoing] = useState<Character | null>(null)
  const [pick, setPick] = useState(at)
  const [packing, setPacking] = useState(false)
  const on = people.all.flatMap((c) => c.sets.map((s) => ({ c, s, k: `${c.name}/${s.name}` }))), now = on.find((x) => x.k === pick) ?? on.find((x) => x.k === at)
  if (packing && now) return <SavePack key="pack" character={now.c} set={now.s} close={() => setPacking(false)} />
  if (edit) return <Form key="form" {...edit} people={people} close={() => setEdit(null)} ready={ready} saved={saved} />
  if (going) {
    const busy = live.some((l) => l.startsWith(`${going.name}/`))
    return (
      <Dialog key="gone" title={`Delete ${going.name}?`} close={() => setGoing(null)} foot={<><button autoFocus onClick={() => setGoing(null)}>Cancel</button><button className="is-danger" disabled={busy} onClick={() => { const n = going.name; setGoing(null); void remove(n) }}>Delete</button></>}>
        <p>The whole folder goes to the Recycle Bin: the frames, every outfit, the animations, the batches and what was exported.</p>
        <p>The pictures you added are copies, so yours stay where they are.</p>
        {busy && <p className="wrong">Something is still being painted. Wait until that’s done, or cancel it in Batches.</p>}
      </Dialog>
    )
  }
  return (
    <Dialog key="all" wide title="Characters" close={close} foot={<><div className="row cast__new"><button onClick={() => setEdit({})}>New character</button><button onClick={() => void pickPack().then((p) => { if (p) openPack(p) })}>Add from a pack</button></div>{now && <><button onClick={() => setPacking(true)}>Save {now.s.name} as a pack</button><button className="is-main" onClick={() => void go(now.k)}>Open {now.s.name}</button></>}</>}>
      <p className="hint">Click to select, double-click to open.</p>
      {people.all.map((c) => (
        <section key={c.name} className="cast">
          <header><h3>{c.name}</h3>{!c.built && <div className="row"><button aria-label={`Add a set to ${c.name}`} onClick={() => setEdit({ character: c })}>Add a set</button><button aria-label={`Delete ${c.name}`} onClick={() => setGoing(c)}>Delete</button></div>}</header>
          <ul>{c.sets.map((s) => { const k = `${c.name}/${s.name}`, n = count(s); return (
            <li key={k}>
              <button className="cell plate" aria-pressed={k === now?.k} aria-current={k === at || undefined} onClick={() => setPick(k)} onDoubleClick={() => void go(k)}>{people.faces[k] && <img src={picture(people.faces[k])} alt="" draggable={false} />}<span>{s.name}</span><small>{n === 1 ? '1 frame' : `${n} frames`}, {s.dots} dots</small>{k === at && <small>Open now</small>}</button>
              {!c.built && <button aria-label={`Change ${c.name}, ${s.name}`} onClick={() => setEdit({ character: c, set: s })}>Change</button>}
            </li>) })}</ul>
        </section>
      ))}
    </Dialog>
  )
}

interface Part { id: number; name: string; frames: (Framed & { id: number; /** It's there already, and pictures go by its name. */ old?: boolean })[]; steps: [string, number][]; old?: boolean; /** Which of the plain bodies it's from. */ pose?: string }
let last = 0
const id = () => ++last
const parts = (s: FrameSet, old: boolean): Part[] => s.scenes.map((g) => ({ id: id(), name: g.name, steps: g.steps, old, frames: g.frames.map((f) => ({ ...f, id: id(), old })) }))
const plain = (): Part[] => [{ id: id(), name: 'Standing', steps: [], frames: [{ id: id(), key: '01', name: 'Stand' }] }]

function Form({ character: c, set: s, people, close, ready, saved }: Editing & { people: People; close: () => void; ready: () => Promise<boolean>; saved: (at: string) => Promise<void> }) {
  const [name, setName] = useState(c?.name ?? '')
  const [words, setWords] = useState<Words>(c?.words || 'they')
  const some = (l: string[]) => parts({ ...people.poses!, scenes: people.poses!.scenes.filter((g) => l.includes(g.name)) }, false).map((p) => ({ ...p, pose: p.name }))
  const start = !s && people.poses ? [people.poses.scenes[0]!.name] : []
  const [from, setFrom] = useState(start.length ? POSES : '')
  const [scenes_, setScenes] = useState(start)
  const [called, setCalled] = useState(s?.name ?? (start.length ? people.poses!.name : 'Main'))
  const [own, setOwn] = useState(s?.own ?? 'Original')
  const [dots, setDots] = useState(String(s?.dots ?? 200))
  const [list, setList] = useState<Part[]>(() => (s ? parts(s, true) : start.length ? some(start) : plain()))
  const [wrong, setWrong] = useState('')
  const [busy, setBusy] = useState(false)
  const bodies = people.poses && { at: POSES, name: 'Ready-made poses', set: people.poses }
  const models = people.all.filter((x) => x !== c || !s).flatMap((x) => x.sets.map((q) => ({ at: `${x.name}/${q.name}`, name: `${x.name}, ${q.name.toLowerCase()}`, set: q })))
  const model = from === POSES ? bodies : models.find((m) => m.at === from)
  const choose = (at: string) => { const m = at === POSES ? bodies : models.find((x) => x.at === at); setFrom(at); setScenes(start); setList(at === POSES ? some(start) : m ? parts(m.set, false) : plain()); setCalled(m ? m.set.name : 'Main'); if (m) setDots(String(m.set.dots)) }
  const part = (i: number, to: (p: Part) => Part) => setList((l) => l.map((p) => (p.id === i ? to(p) : p)))
  // A number of whose poses show as shadows stays free, or a frame of their own would show the wrong one.
  const shown = (s?.guide === POSES || from === POSES ? people.poses : model?.set ?? people.all.flatMap((x) => x.sets.map((q) => [`${x.name}/${q.name}`, q] as const)).find(([k]) => k === s?.guide)?.[1])?.scenes.flatMap((g) => g.frames.map((f) => f.key)) ?? []
  const pose = (n: string) => { const on = !scenes_.includes(n), next = people.poses!.scenes.map((g) => g.name).filter((x) => (x === n ? on : scenes_.includes(x))); setScenes(next); setList((l) => on ? [...l, ...some([n])] : l.filter((p) => p.pose !== n)) }
  const free = (l: Part[]) => { const has = new Set([...shown, ...l.flatMap((p) => p.frames.map((f) => f.key))]); for (let n = 1; n < 100; n++) { const k = String(n).padStart(2, '0'); if (!has.has(k)) return k } return null }
  const grow = (i: number) => setList((l) => { const key = free(l); return key ? l.map((p) => (p.id === i ? { ...p, frames: [...p.frames, { id: id(), key, name: `${p.name.trim() || 'Frame'} ${p.frames.length + 1}` }] } : p)) : l })
  const total = list.reduce((n, p) => n + p.frames.length, 0)

  const go = async () => {
    setBusy(true); setWrong('')
    // A scene can also play frames of another one, such as sitting up first.
    const keys = new Set(list.flatMap((p) => p.frames.map((f) => f.key)))
    const scenes = list.filter((p) => p.frames.length).map((p) => {
      const steps = p.steps.filter(([k]) => keys.has(k)), played = new Set(p.steps.map(([k]) => k))
      // A frame that came along in this form plays after the others. How long is for the Timeline.
      return { name: p.name.trim(), frames: p.frames.map(({ id: _, old: __, ...f }) => ({ ...f, name: f.name.trim() })), steps: [...steps, ...p.frames.filter((f) => !f.old && !played.has(f.key)).map((f): [string, number] => [f.key, 120])] }
    })
    // Where to look up close only fits who it was made for.
    const made: FrameSet = s ? { ...s, scenes } : { name: called.trim(), own: own.trim(), dots: Number(dots), finish: 'general', ...(model ? { guide: from !== POSES && model.set.guide && !people.faces[model.at] ? model.set.guide : model.at, optional: model.set.optional, order: model.set.order } : {}), scenes: scenes.map((g) => ({ ...g, frames: g.frames.map(({ look: _, ...f }) => f) })) }
    const sets = !c ? [made] : s ? c.sets.map((x) => (x === s ? made : x)) : [...c.sets, made]
    const who = (c?.name ?? name).trim()
    try {
      if (await ready()) { await call('save_character', { to: { name: who, words, sets, built: false }, new: !c }); await saved(`${who}/${made.name}`); return }
      setWrong('Wait until what’s open is done')
    } catch (e) { setWrong(String(e)) }
    setBusy(false)
  }
  const size = Number(dots), fine = (c || name.trim()) && called.trim() && own.trim() && total > 0 && Number.isInteger(size) && size >= 16 && size <= 512
  return (
    <Dialog wide title={s ? `${c!.name}, ${s.name}` : c ? `New set for ${c.name}` : 'New character'} close={close} foot={<>{wrong && <span className="wrong" role="alert">{wrong}</span>}<button onClick={close}>Cancel</button><button className="is-main" disabled={!fine || busy} onClick={() => void go()}>{s ? 'Save' : 'Create'}</button></>}>
      <div className="form">
        {!c && <label className="field"><span className="field__name">Name</span><input autoFocus value={name} maxLength={40} onChange={(e) => setName(e.target.value)} /></label>}
        {(!c || s) && <Choice label="Pronouns" value={words} all={WORDS} set={setWords} />}
      </div>
      {!s && <>
        <div className="field" role="group" aria-label="Frames like"><span className="field__name">Frames like</span><div className="row wrap">{bodies && <button aria-pressed={from === POSES} onClick={() => choose(POSES)}>{bodies.name}</button>}<button aria-pressed={!from} onClick={() => choose('')}>My own</button>{models.map((m) => <button key={m.at} aria-pressed={m.at === from} onClick={() => choose(m.at)}>{m.name}</button>)}</div></div>
        {from === POSES && <><div className="field" role="group" aria-label="Poses"><span className="field__name">Poses</span><div className="row wrap">{bodies!.set.scenes.map((g, i) => <button key={g.name} aria-pressed={scenes_.includes(g.name)} disabled={i === 0} onClick={() => pose(g.name)}>{g.name}</button>)}</div></div>
          <p className="hint">Plain bodies to draw or paint on, in the place where Nocturne needs them. Nocturne uses Sitting, and Umbrella if you like. The others are for animations here.</p></>}
        {model && from !== POSES && <p className="hint">The same poses and the same timing. Those of {model.at.split('/')[0]} show as shadows until yours are there.</p>}
        <div className="form">
          <label className="field"><span className="field__name">Set</span><input value={called} maxLength={40} onChange={(e) => setCalled(e.target.value)} /></label>
          <label className="field"><span className="field__name">Usual outfit</span><input value={own} maxLength={40} onChange={(e) => setOwn(e.target.value)} /></label>
          <div className="field" role="group" aria-label="Dots across"><span className="field__name">Dots across</span><div className="row"><div className="choice">{SIZES.map((n) => <button key={n} aria-pressed={n === size} onClick={() => setDots(String(n))}>{n}</button>)}</div><input className="form__dots" aria-label="Dots across, from 16 to 512" inputMode="numeric" value={dots} onChange={(e) => setDots(e.target.value)} /></div></div>
        </div>
      </>}
      <h3>{total === 1 ? '1 frame' : `${total} frames`}</h3>
      {list.map((p) => (
        <fieldset key={p.id} className="part">
          <input className="part__name" aria-label="Scene" value={p.name} maxLength={40} onChange={(e) => part(p.id, (q) => ({ ...q, name: e.target.value }))} />
          <ul>{p.frames.map((f) => <li key={f.id}>{f.old ? <span>{f.name}</span> : <input aria-label={`Frame ${f.key}`} value={f.name} maxLength={40} onChange={(e) => part(p.id, (q) => ({ ...q, frames: q.frames.map((x) => (x.id === f.id ? { ...x, name: e.target.value } : x)) }))} />}<button aria-label={`Remove ${f.name}`} onClick={() => part(p.id, (q) => ({ ...q, frames: q.frames.filter((x) => x.id !== f.id) }))}><Cross /></button></li>)}
            <li><button disabled={!free(list)} onClick={() => grow(p.id)}>Add a frame</button></li></ul>
          <button aria-label={`Remove ${p.name}`} onClick={() => setList((l) => l.filter((q) => q.id !== p.id))}><Cross /></button>
        </fieldset>
      ))}
      <button disabled={!free(list)} onClick={() => setList((l) => [...l, { id: id(), name: `Scene ${l.length + 1}`, steps: [], frames: [{ id: id(), key: free(l)!, name: `Scene ${l.length + 1} 1` }] }])}>Add a scene</button>
      {s && <p className="hint">A frame that’s removed here keeps its pictures. They show under New frames.</p>}
    </Dialog>
  )
}
