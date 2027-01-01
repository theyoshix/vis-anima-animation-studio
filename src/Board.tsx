/** One page for every outfit. Each of the character's frames has a place, and the ones that aren't there yet are shadows. */
import { useMemo, useState } from 'react'
import { picture, pickPictures, type Job, type Provider } from './bridge'
import { back, current, EXTRA, GROUPS, HERS, isKept, isNew, KNOWN, look, missing, nameOf, OPEN, painting, SCENES, Their, THEIR, toCheck, type Kept, type Outfit } from './outfits'
import { Choice, Cross, Dialog, Menu, Reel, useBeat } from './parts'
import { Sprite } from './Table'

const FILTERS = ['All', 'To paint', 'To check'] as const
const WHERE: readonly (readonly [Provider, string])[] = [['google', 'Google'], ['comfy', 'This PC']]

/** Of the plain bodies: the same pose with another face. Those are made one by one. */
const FACES = ['02', '03', '05', '06']
const plural = (n: number) => (n === 1 ? '1 picture is' : `${n} pictures are`)

interface Props {
  all: Outfit[]; one: Outfit; show: (name: string) => void; at: string; go: (key: string) => void; picks: Set<string>; pick: (keys: string[]) => void
  /** Their own frames, or somebody else's poses where there are none yet. */ hers: Map<string, string>; jobs: Job[]; legs: string; setLegs: (l: string) => void; moving: boolean; busy: string; cost: (keys: string[]) => string
  change: (name: string, to: (k: Kept) => Kept) => void; paint: (keys: string[]) => void; setup: (keys: string[]) => void; check: (key: string) => void; edit: (key: string) => void; keepAll: () => void
  /** Puts frames that aren't there yet on the Light table, on the plain bodies. */ bodies: ((keys: string[]) => void) | undefined
  add: (what: 'pictures' | 'recipe') => void; dots: (j: Job) => void; rolls: (j: Job) => void; folder: (o: Outfit) => void; remove: (o: Outfit) => void; exports: (o: Outfit) => void; animate: () => void; fresh: (name: string, k: Kept) => void
}

export function Board({ all, one: o, show, at, go, picks, pick, hers, jobs, legs, setLegs, moving, busy, cost, change, paint, setup, check, edit, keepAll, bodies, add, dots, rolls, folder, remove, exports, animate, fresh }: Props) {
  const [filter, setFilter] = useState<(typeof FILTERS)[number]>('All')
  const [dialog, setDialog] = useState<'new' | 'details' | 'add' | null>(null)
  const [hidden, setHidden] = useState(false)
  const [menu, setMenu] = useState<{ name: string; at: [number, number] } | null>(null)
  const [going, setGoing] = useState<string | null>(null)
  const less = missing(o), due = toCheck(o), now = painting(o, jobs), came = back(o, jobs)
  const wanted = less.filter((k) => !now.has(k))
  const chosen = picks.size ? [...picks] : wanted
  // The first picture by itself, and then every pose that's made with it.
  const start = less.includes('01') ? wanted.filter((k) => k === '01') : wanted.filter((k) => !FACES.includes(k) && hers.has(k) && !isNew(k))
  const here = o.kept.order?.provider === 'comfy'
  const fits = (k: string) => filter === 'All' || (filter === 'To paint' ? !o.has.has(k) : due.includes(k))
  const groups = ([...GROUPS, ['New frames', o.keys.filter(isNew)]] as const).map(([n, l]) => [n, l.filter((k) => o.keys.includes(k) && fits(k))] as const).filter(([, l]) => l.length)
  const shelf = all.filter((x) => !x.kept.hidden || hidden || x === o)
  const asked = all.find((x) => x.name === menu?.name), gone = all.find((x) => x.name === going)
  const toggle = (k: string) => pick(picks.has(k) ? [...picks].filter((p) => p !== k) : [...picks, k])

  return (
    <main className="board" data-drop="pictures">
      <nav className="shelf" aria-label="Outfits">
        <ul>{shelf.map((x) => <li key={x.name}><Card outfit={x} on={x === o} hers={hers} legs={legs} moving={moving} jobs={jobs} show={() => show(x.name)} menu={x.own ? undefined : (at) => setMenu({ name: x.name, at })} /></li>)}</ul>
        <button onClick={() => setDialog('new')}>New outfit</button>
        {all.some((x) => x.kept.hidden) && <button aria-pressed={hidden} onClick={() => setHidden(!hidden)}>Hidden</button>}
      </nav>

      <section className="mid">
        <header className="pane head">
          <h2>{o.name}</h2><span>{[less.length && `${less.length} to ${o.own ? 'add' : 'paint'}`, due.length && `${due.length} to check`].filter(Boolean).join(', ') || 'Complete'}</span>
          {o.looks.length > 0 && <div className="choice" role="group" aria-label="Legs">{['Bare', ...o.looks].map((l) => <button key={l} aria-pressed={l === legs} onClick={() => setLegs(l)}>{l}</button>)}</div>}
          <div className="choice" role="group" aria-label="Show">{FILTERS.map((f) => <button key={f} aria-pressed={f === filter} onClick={() => setFilter(f)}>{f}</button>)}</div>
          <button onClick={() => setDialog('add')}>Add</button><button disabled={!o.has.size} onClick={() => exports(o)}>Export</button>{!o.own && <button onClick={() => setDialog('details')}>Details</button>}
        </header>
        <div className="scenes">
          {busy && <p className="note" role="status">Working on {busy}</p>}
          {came.map((j) => <div key={j.id} className="note back"><span>{plural(j.shots.reduce((n, s) => n + s.files.length, 0))} back{j.failed > 0 && `, ${j.failed} failed`}</span>{j.order.rolls > 1 && <button onClick={() => rolls(j)}>Choose rolls</button>}<button className="is-main" disabled={!!busy} onClick={() => dots(j)}>Into dots</button></div>)}
          {o.failed.map(([n, why]) => <p key={n} className="note"><b>{n}</b> {why}</p>)}
          {o.own && OPEN && less.length > 0 && <div className="note back"><span>Every outfit is made from these frames, so they come first.</span>{bodies && start.length > 0 && <button disabled={!!busy} onClick={() => bodies(start)}>{start.length === 1 ? `Paint ${nameOf(start[0]!)}` : `Paint ${start.length} poses`}</button>}<button className="is-main" disabled={!!busy} onClick={() => add('pictures')}>Add {THEIR} frames</button></div>}
          {groups.map(([name, keys]) => (
            <section key={name} className="scene"><h3>{name}</h3><ul>{keys.map((k) => {
              const v = current(o, k), state = now.has(k) ? 'Painting' : v && !isKept(o, k) ? 'To check' : ''
              return <li key={k}><button className={`cell plate${state === 'To check' ? ' is-due' : ''}${picks.has(k) ? ' is-picked' : ''}`} aria-label={`${nameOf(k)}${v ? '' : ', not painted yet'}${state && `, ${state.toLowerCase()}`}`} aria-pressed={k === at} onClick={(e) => { go(k); if (e.ctrlKey && !o.own) toggle(k) }} onDoubleClick={() => v && !o.own && check(k)}>
                <Frame path={look(v, legs)} shadow={hers.get(k)} /><span>{nameOf(k)}</span>{state === 'Painting' && <i>Painting</i>}
              </button></li>
            })}</ul></section>
          ))}
          {groups.length === 0 && <p className="empty">{filter === 'To paint' ? 'Everything is painted' : 'Nothing to check'}</p>}
        </div>
        {!o.own && (wanted.length > 0 || picks.size > 0 || due.length > 0) && (
          <footer className="pane tray">
            {chosen.length > 0 ? <>
              <b>{chosen.length === 1 ? '1 frame' : `${chosen.length} frames`}</b><span>{cost(chosen)}</span>
              {HERS && <div className="choice" role="group" aria-label="Paint with">{WHERE.map(([p, n]) => <button key={p} aria-pressed={(p === 'comfy') === here} onClick={() => change(o.name, (k) => ({ ...k, order: { ...k.order, provider: p, model: undefined } }))}>{n}</button>)}</div>}
              {picks.size > 0 && <button onClick={() => pick([])}>Clear</button>}
              <button onClick={() => setup(chosen)}>Setup</button>
              <button className="is-main" onClick={() => paint(chosen)}>{picks.size ? 'Paint picked' : 'Paint all missing'}</button>
            </> : <><b>{due.length} to check</b><span>Everything is painted</span><button onClick={keepAll}>Keep all</button><button className="is-main" onClick={() => check(due[0]!)}>Check</button></>}
          </footer>
        )}
      </section>

      <Side o={o} at={at} hers={hers} legs={legs} moving={moving} painting={now.has(at)} picked={picks.has(at)} toggle={() => toggle(at)} check={() => check(at)} redo={() => paint([at])} edit={() => edit(at)} body={bodies && o.own && hers.has(at) && !now.has(at) ? () => bodies([at]) : undefined} />

      {dialog === 'new' && <Fresh taken={all.map((x) => x.name.toLowerCase())} close={() => setDialog(null)} make={(n, k) => { setDialog(null); fresh(n, k) }} />}
      {dialog === 'details' && <Details o={o} all={all} close={() => setDialog(null)} change={(f) => change(o.name, f)} folder={() => folder(o)} animate={() => { setDialog(null); animate() }} />}
      {menu && asked && <Menu key={menu.at.join()} at={menu.at} label={asked.name} close={() => setMenu(null)} all={[
        { name: 'Details', go: () => { show(asked.name); setDialog('details') } },
        { name: 'Export', off: !asked.has.size, go: () => exports(asked) },
        { name: 'Open folder', off: !asked.runs.length, go: () => folder(asked) },
        { name: asked.kept.hidden ? 'Show' : 'Hide', go: () => change(asked.name, (k) => ({ ...k, hidden: !k.hidden })) },
        { name: 'Delete', danger: true, go: () => setGoing(asked.name) },
      ]} />}
      {gone && <Gone o={gone} live={painting(gone, jobs).size > 0 || !!busy} close={() => setGoing(null)} go={() => { setGoing(null); remove(gone) }} />}
      {dialog === 'add' && <Dialog title="Add to the Board" close={() => setDialog(null)}>
        <button onClick={() => { setDialog(null); add('pictures') }}>{o.own && OPEN ? `${Their()} own frames` : `Paintings${o.own ? '' : ` of ${o.name}`}`}</button>
        {HERS && <button onClick={() => { setDialog(null); add('recipe') }}>An outfit from Nocturne’s tools</button>}
        <p className="hint">You can also drop them on the Board.</p>
      </Dialog>}
    </main>
  )
}

export const Frame = ({ path, shadow }: { path: string | undefined; shadow: string | undefined }) => (path ? <img src={picture(path)} alt="" draggable={false} /> : shadow ? <img className="ghost" src={picture(shadow)} alt="" draggable={false} /> : null)

/** The first scene an outfit has enough frames for, and what it looks like there. */
function usePlaying(o: Outfit, legs: string, on: boolean, want?: string) {
  const [steps, paths] = useMemo(() => {
    const full = (s: string) => SCENES[s]!.map(([k, ms]) => [look(current(o, k), legs), ms] as const).filter(([p]) => p)
    const names = Object.keys(SCENES), best = want && full(want).length > 1 ? want : names.find((s) => full(s).length > 1 && SCENES[s]!.every(([k]) => k === '26' || o.has.has(k))) ?? names.find((s) => new Set(full(s).map(([p]) => p)).size > 1)
    const l = best ? full(best) : []
    return [l.map(([, ms]) => ms), l.map(([p]) => p)]
  }, [o, legs, want])
  const [i] = useBeat(steps, on)
  return [paths, i] as const
}

function Card({ outfit: o, on, hers, legs, moving, jobs, show, menu }: { outfit: Outfit; on: boolean; hers: Map<string, string>; legs: string; moving: boolean; jobs: Job[]; show: () => void; menu: ((at: [number, number]) => void) | undefined }) {
  const [paths, i] = usePlaying(o, legs, moving)
  const done = o.keys.length - missing(o).length, first = o.keys.map((k) => current(o, k)).find(Boolean), live = painting(o, jobs).size
  return (
    <button className="card" aria-pressed={on} onClick={show} onContextMenu={(e) => { e.preventDefault(); const r = e.currentTarget.getBoundingClientRect(); menu?.(e.button === 2 ? [e.clientX, e.clientY] : [r.left + 20, r.top + 20]) }}>
      <div className="card__pic">{paths.length ? <Reel all={paths} now={i} /> : <Frame path={look(first, legs)} shadow={hers.get('02') ?? hers.values().next().value} />}</div>
      <b>{o.name}</b><small>{live ? `Painting ${live}` : `${done} of ${o.keys.length}`}</small><span className={live ? 'fill is-live' : 'fill'}><i style={{ width: `${(100 * done) / o.keys.length}%` }} /></span>
    </button>
  )
}

function Side({ o, at, hers, legs, moving, painting, picked, toggle, check, redo, edit, body }: { body: (() => void) | undefined; o: Outfit; at: string; hers: Map<string, string>; legs: string; moving: boolean; painting: boolean; picked: boolean; toggle: () => void; check: () => void; redo: () => void; edit: () => void }) {
  const v = current(o, at), base = v?.layers.frame ?? hers.get(at), own = o.own && !isNew(at)
  const [x, setX] = useState(50)
  const [paths, i] = usePlaying(o, legs, moving, GROUPS.find(([, l]) => l.includes(at))?.[0])
  return (
    <aside className="pane insp">
      <div className="row"><h2>{nameOf(at)}</h2><span>{painting ? 'Painting' : !v ? (own ? 'Not added yet' : 'Not painted yet') : own ? `${Their()} own frame` : isKept(o, at) ? 'Kept' : 'To check'}</span></div>
      <div className="wipe" style={{ '--x': `${x}%` } as React.CSSProperties} onPointerMove={(e) => { const r = e.currentTarget.getBoundingClientRect(); setX(Math.min(100, Math.max(0, ((e.clientX - r.left) / r.width) * 100))) }}>
        {v ? <><img src={picture(look(v, legs)!)} alt="Dots" draggable={false} />{base && !own && <><div className="wipe__over"><img src={picture(base)} alt="Frame" draggable={false} /></div><i /><span>Frame</span><span>Dots</span></>}</> : <><Frame path={undefined} shadow={hers.get(at)} />{body && <svg className="place" viewBox="0 0 200 200" aria-hidden="true"><path d="M32 4h144v194H32z" /><path d="M0 147h200" /></svg>}</>}
      </div>
      {body && !v && <p className="hint">They sit on the line, and everything stays inside the frame.</p>}
      {own && !v && body && <button className="is-main" onClick={body}>Paint this</button>}
      {!own && (v ? <><div className="row"><button className="is-main" onClick={check}>Look closer</button><button disabled={painting || isNew(at)} onClick={redo}>Redo</button><button onClick={edit}>Edit dots</button></div>{v.broke.map((t) => <p key={t} className="wrong">{t}</p>)}</>
        : <button className="is-main" disabled={painting} onClick={toggle}>{picked ? 'Leave out' : 'Pick for painting'}</button>)}
      {paths.length > 1 && <><h3>In motion</h3><div className="plate moving"><Reel all={paths} now={i} /></div></>}
    </aside>
  )
}

function Fresh({ taken, close, make }: { taken: string[]; close: () => void; make: (name: string, k: Kept) => void }) {
  const [name, setName] = useState('')
  const [pic, setPic] = useState<string | null>(null)
  const [short, setShort] = useState(false)
  const n = name.trim(), bad = /[\\/:*?"<>|]|^\.|\.$/.test(n) ? 'That name can’t be used for a file' : taken.includes(n.toLowerCase()) ? 'That one is on the Board already' : ''
  const go = () => { if (n && !bad) make(n, { short, order: pic ? { outfit: pic } : {} }) }
  return (
    <Dialog title="New outfit" close={close} foot={<><button onClick={close}>Cancel</button><button className="is-main" disabled={!n || !!bad} onClick={go}>Create</button></>}>
      <form onSubmit={(e) => { e.preventDefault(); go() }}><label className="field"><span className="field__name">Name</span><input autoFocus value={name} maxLength={60} onChange={(e) => setName(e.target.value)} /></label></form>
      {bad && <p className="wrong">{bad}</p>}
      <div className="field"><span className="field__name">Reference</span><div className="outfit">{pic ? <><Sprite path={pic} name="Reference" /><button className="take" aria-label="Remove reference" onClick={() => setPic(null)}><Cross /></button></> : <button onClick={() => void pickPictures(false).then(([f]) => f && setPic(f))}>Choose a picture</button>}</div></div>
      {EXTRA.count > 0 && <Choice label={EXTRA.name} value={short ? 'no' : 'yes'} all={[['yes', `Yes, ${KNOWN.length} frames`], ['no', `No, ${KNOWN.length - EXTRA.count} frames`]]} set={(v) => setShort(v === 'no')} />}
    </Dialog>
  )
}

/** The last question before an outfit goes. */
function Gone({ o, live, close, go }: { o: Outfit; live: boolean; close: () => void; go: () => void }) {
  const n = o.mine.length, hand = [...o.has.values()].flat().filter((v) => o.mine.includes(v.run) && v.notes.includes('Changed by hand')).length, also = o.kept.also ?? []
  return (
    <Dialog title={`Delete ${o.name}?`} close={close} foot={<><button autoFocus onClick={close}>Cancel</button><button className="is-danger" disabled={live} onClick={go}>Delete</button></>}>
      <p>{n === 0 ? 'It has no finished frames, so it only leaves the Board.' : `Its finished frames go to the Recycle Bin: ${n === 1 ? '1 folder' : `${n} folders`}, with every version${hand ? `, ${hand} changed by hand` : ''}.`}</p>
      {n > 0 && <ul className="gone">{o.mine.map((r) => <li key={r}>{r}</li>)}</ul>}
      <p>{Their()} own frames, the reference and everything in Batches and Draw stay.</p>
      {also.length > 0 && <p>{also.join(', ')} {also.length === 1 ? 'goes' : 'go'} back on the Board.</p>}
      {live && <p className="wrong">It’s still being worked on. Wait until that’s done, or cancel it in Batches.</p>}
    </Dialog>
  )
}

function Details({ o, all, close, change, folder, animate }: { animate: () => void; o: Outfit; all: Outfit[]; close: () => void; change: (to: (k: Kept) => Kept) => void; folder: () => void }) {
  const also = o.kept.also ?? []
  const others = [...also, ...all.filter((x) => !x.own && x !== o && x.runs.length > 0 && !x.kept.also?.length).map((x) => x.name)]
  return (
    <Dialog title={o.name} close={close} foot={o.runs.length > 0 && <><button onClick={folder}>Open folder</button><button onClick={animate}>All frames to Draw</button></>}>
      {EXTRA.count > 0 && <Choice label={EXTRA.name} value={o.kept.short ? 'no' : 'yes'} all={[['yes', `Yes, ${KNOWN.length} frames`], ['no', `No, ${KNOWN.length - EXTRA.count} frames`]]} set={(v) => change((k) => ({ ...k, short: v === 'no' }))} />}
      <Choice label="On the Board" value={o.kept.hidden ? 'no' : 'yes'} all={[['yes', 'Shown'], ['no', 'Hidden']]} set={(v) => change((k) => ({ ...k, hidden: v === 'no' }))} />
      {others.length > 0 && <div className="field"><span className="field__name">Also use the frames of</span><div className="row wrap">{others.map((n) => <button key={n} aria-pressed={also.includes(n)} onClick={() => change((k) => ({ ...k, also: also.includes(n) ? also.filter((x) => x !== n) : [...also, n] }))}>{n}</button>)}</div><p className="hint">They move in here. Press it again to take them out.</p></div>}
    </Dialog>
  )
}
