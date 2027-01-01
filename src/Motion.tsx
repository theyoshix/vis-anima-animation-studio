/** The Timeline: a scene, played by several outfits at once, and where a new frame goes in. */
import { useEffect, useRef, useState } from 'react'
import { picture, type Job } from './bridge'
import { current, GROUPS, isNew, look, nameOf, painting, SCENES, stepsOf, Their, THEIR, type Book, type Outfit, type Steps } from './outfits'
import { Frame } from './Board'
import { Dialog, Reel, Time, useBeat } from './parts'

const MOST = 4
const wide = (ms: number) => 1 + Math.log2(Math.max(50, ms) / 50) * 0.55

interface Props {
  all: Outfit[]; book: Book; change: (to: (b: Book) => Book) => void; hers: Map<string, string>; jobs: Job[]; legs: string
  check: (outfit: string, key: string) => void; paint: (o: Outfit, scene: string, after: number, what: string) => void; draw: (o: Outfit, scene: string, after: number) => void; exports: (names: string[], scene: string) => void; price: string
}

export function Motion({ all, book, change, hers, jobs, legs, check, paint, draw, exports, price }: Props) {
  const [scene, setScene] = useState(() => (SCENES['Hug'] ? 'Hug' : GROUPS[0]![0]))
  const [slow, setSlow] = useState(1)
  const [playing, setPlaying] = useState(true)
  const [ask, setAsk] = useState<{ o: Outfit; i: number } | null>(null)
  const steps = stepsOf(book, scene)
  const visible = all.filter((o) => !o.kept.hidden)
  // Until somebody chooses: their own, and the two with the most frames.
  const most = visible.filter((o) => !o.own).sort((a, b) => b.has.size - a.has.size).slice(0, 2)
  const shown = visible.filter((o) => (book.lanes ? book.lanes.includes(o.name) : o.own || most.includes(o))).slice(0, MOST)
  const [i, to] = useBeat(steps.map(([, ms]) => ms), playing && !ask, slow)
  const set = (s: Steps | null) => change((b) => { const scenes = { ...b.scenes }; if (s) scenes[scene] = s; else delete scenes[scene]; return { ...b, scenes } })
  const lane = (o: Outfit) => { const l = shown.map((x) => x.name); change((b) => ({ ...b, lanes: l.includes(o.name) ? l.filter((n) => n !== o.name) : [...l, o.name].slice(-MOST) })) }
  // An outfit without one of the new frames stays on the one before it.
  const path = (o: Outfit, n: number): string | undefined => { for (let k = n; k >= 0; k--) { const p = look(current(o, steps[k]![0]), legs); if (p) return p; if (!isNew(steps[k]![0])) return undefined } return undefined }
  const at = steps[i]!

  const keys = useRef<(e: KeyboardEvent) => void>(() => {})
  keys.current = (e) => {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLButtonElement || document.querySelector('dialog[open]')) return
    if (e.key === ' ') { e.preventDefault(); setPlaying(!playing) }
    const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key]
    if (way) { setPlaying(false); to((i + way + steps.length) % steps.length) }
  }
  useEffect(() => { const f = (e: KeyboardEvent) => keys.current(e); addEventListener('keydown', f); return () => removeEventListener('keydown', f) }, [])

  return (
    <main className="motion">
      <nav className="scn" aria-label="Scenes">{GROUPS.map(([s, l]) => <button key={s} aria-pressed={s === scene} onClick={() => { setScene(s); to(0) }}>{hers.get(l.at(-1)!) && <img src={picture(hers.get(l.at(-1)!)!)} alt="" draggable={false} />}<span>{s}</span></button>)}</nav>
      <div className="live">{shown.map((o) => { const p = path(o, i); return <figure key={o.name}>{p ? <Reel all={steps.map((_, n) => path(o, n))} now={i} /> : <div className="reel"><Frame path={undefined} shadow={hers.get(at[0])} /></div>}<figcaption>{o.name}</figcaption></figure> })}{shown.length === 0 && <p className="empty">Choose an outfit below</p>}</div>
      <section className="pane lanes">
        <div className="row">
          <button className="is-main" onClick={() => setPlaying(!playing)}>{playing ? 'Stop' : 'Play'}</button>
          <div className="choice" role="group" aria-label="Speed">{([[1, 'Normal'], [2, 'Half'], [4, 'Quarter']] as const).map(([v, n]) => <button key={v} aria-pressed={v === slow} onClick={() => setSlow(v)}>{n}</button>)}</div>
          <div className="row lanes__who" role="group" aria-label="Outfits">{visible.map((o) => <button key={o.name} aria-pressed={shown.includes(o)} onClick={() => lane(o)}>{o.name}</button>)}</div>
          <div className="row lanes__step">{!playing && <><span>{nameOf(at[0])}</span><Time key={`${scene} ${i}`} ms={at[1]} set={(ms) => set(steps.map((s, n) => (n === i ? [s[0], ms] : s)))} /><button disabled={steps.length < 3} onClick={() => { set(steps.filter((_, n) => n !== i)); to(Math.max(0, i - 1)) }}>Remove step</button></>}
            {book.scenes[scene] && <button onClick={() => { set(null); to(0) }}>Reset</button>}<button disabled={!shown.length} onClick={() => exports(shown.map((o) => o.name), scene)}>Export</button></div>
        </div>
        <div className="ruler">{steps.map(([, ms], n) => <span key={n} style={{ flexGrow: wide(ms) }}>{ms} ms</span>)}</div>
        {shown.map((o) => { const now = painting(o, jobs); return (
          <div key={o.name} className="lane"><b>{o.name}</b><ol>{steps.map(([k, ms], n) => { const p = look(current(o, k), legs), next = steps[n + 1]; return (
            <li key={n} style={{ flexGrow: wide(ms) }}>
              <button className={p || !isNew(k) ? 'cell plate' : 'cell is-none'} aria-label={`${o.name}, ${nameOf(k)}`} aria-current={n === i} onClick={() => { setPlaying(false); to(n) }} onDoubleClick={() => p && !(o.own && !isNew(k)) && check(o.name, k)}><Frame path={p} shadow={hers.get(k)} />{now.has(k) && <i>Painting</i>}</button>
              {p && next && <button className="plus" aria-label={`New frame for ${o.name} after ${nameOf(k)}`} onClick={() => setAsk({ o, i: n })}>+</button>}
            </li>) })}</ol></div>) })}
      </section>
      {ask && <Between o={ask.o} left={steps[ask.i]![0]} right={steps[ask.i + 1]![0]} legs={legs} hers={hers} used={steps.map(([k]) => k)} price={price} close={() => setAsk(null)}
        use={(k) => { set([...steps.slice(0, ask.i + 1), [k, 70], ...steps.slice(ask.i + 1)]); setAsk(null) }} draw={() => { draw(ask.o, scene, ask.i); setAsk(null) }} paint={(t) => { paint(ask.o, scene, ask.i, t); setAsk(null) }} />}
    </main>
  )
}

function Between({ o, left, right, legs, hers, used, price, close, use, draw, paint }: { o: Outfit; left: string; right: string; legs: string; hers: Map<string, string>; used: string[]; price: string; close: () => void; use: (k: string) => void; draw: () => void; paint: (what: string) => void }) {
  const [what, setWhat] = useState('')
  const pic = (k: string) => <figure><div className="plate"><Frame path={look(current(o, k), legs)} shadow={hers.get(k)} /></div><figcaption>{nameOf(k)}</figcaption></figure>
  const spare = o.keys.filter((k) => isNew(k) && !used.includes(k) && current(o, k))
  return (
    <Dialog title={`New frame for ${o.name}`} close={close} foot={<><button onClick={draw}>Draw it myself</button><button className="is-main" disabled={!what.trim()} onClick={() => paint(what.trim())}>Paint with Google</button></>}>
      <div className="between">{pic(left)}<figure><div className="hole">+</div><figcaption>New</figcaption></figure>{pic(right)}</div>
      <label className="field"><span className="field__name">What moves</span><input autoFocus value={what} placeholder={`${Their()} left hand lifts to ${THEIR} knee`} onChange={(e) => setWhat(e.target.value)} /></label>
      <p className="hint">It’s made from {nameOf(left)}, for about {price}. You see the price again before anything is sent.</p>
      {spare.length > 0 && <div className="field"><span className="field__name">Or use one that’s finished</span><div className="row wrap">{spare.map((k) => <button key={k} onClick={() => use(k)}>{k}</button>)}</div></div>}
    </Dialog>
  )
}
