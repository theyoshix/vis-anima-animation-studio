/** Looking closely: the frame, the painting and the dots as sheets of glass, and what usually goes wrong up close. */
import { useEffect, useRef, useState } from 'react'
import { picture } from './bridge'
import { current, isKept, LAYERS, look, nameOf, places, toCheck, type Layer, type Outfit, type Version } from './outfits'
import { SIZE } from './dots'
import { Frame } from './Board'

const FULL: Layer[] = ['difference', 'spliced', 'cut']
/** How much larger the two close ups are, and how many dots fit in them. */
const ZOOM = 4, HIGH = 168

export function Glass({ one: o, at, go, legs, hers, keep, redo, edit }: { one: Outfit; at: string; go: (key: string) => void; legs: string; hers: Map<string, string>; keep: (key: string, v: Version) => void; redo: (key: string) => void; edit: (key: string, v: Version) => void }) {
  const have = o.keys.filter((k) => o.has.has(k))
  const key = have.includes(at) ? at : have[0]
  const [spread, setSpread] = useState(1)
  const [off, setOff] = useState<Set<Layer>>(new Set(FULL))
  const [seen, setSeen] = useState<Record<string, string[]>>({})
  const [spot, setSpot] = useState('Face')
  const [free, setFree] = useState<[number, number] | null>(null)
  const [id, setId] = useState<string | null>(null)
  const all = key ? o.has.get(key)! : [], v = all.find((x) => x.id === id) ?? (key ? current(o, key) : undefined)
  const spots = key ? places(key) : [], now = spots.find(([n]) => n === spot) ?? spots[0]
  const mark = `${o.name}/${v?.id}`
  useEffect(() => { if (now && v) setSeen((s) => (s[mark]?.includes(now[0]) ? s : { ...s, [mark]: [...(s[mark] ?? []), now[0]] })) }, [mark, now?.[0]])
  const move = (to: string) => { setSpot('Face'); setFree(null); setId(null); go(to) }
  const step = (n: number) => { if (key) move(have[(have.indexOf(key) + n + have.length) % have.length]!) }
  const kept = !!key && !!v && o.kept.ok?.[key]?.id === v.id && isKept(o, key)
  const done = () => { if (!key || !v || o.own) return; keep(key, v); const next = toCheck(o).filter((k) => k !== key); const after = next.find((k) => o.keys.indexOf(k) > o.keys.indexOf(key)) ?? next[0]; if (after) move(after); else setId(null) }

  const keys = useRef<(e: KeyboardEvent) => void>(() => {})
  keys.current = (e) => {
    if (document.querySelector('dialog[open]') || e.ctrlKey || e.altKey || e.metaKey || (e.target instanceof HTMLInputElement && e.key.startsWith('Arrow'))) return
    if (e.key === 'ArrowRight') step(1)
    if (e.key === 'ArrowLeft') step(-1)
    if (e.key.toLowerCase() === 'k') done()
    if (e.key === ' ' && !(e.target instanceof HTMLButtonElement)) { e.preventDefault(); setSpread(spread > 0.5 ? 0 : 1) }
  }
  useEffect(() => { const f = (e: KeyboardEvent) => keys.current(e); addEventListener('keydown', f); return () => removeEventListener('keydown', f) }, [])

  const strip = useRef<HTMLDivElement>(null)
  useEffect(() => { void strip.current?.querySelector('[aria-pressed=true]')?.scrollIntoView({ inline: 'nearest', block: 'nearest' }) }, [key])

  if (!key || !v) return <main className="glassy glassy--none"><p className="empty">{o.name} has no finished frames yet</p></main>
  const there = LAYERS.map(([l, n]) => [l, n, l === 'dots' ? look(v, legs) : v.layers[l]] as const).filter(([, , p]) => p)
  const sheets = there.filter(([l]) => !off.has(l))
  const center = free ?? now![1]
  const from = v.layers.painting ?? v.layers.frame
  return (
    <main className="glassy">
      <section className="deep">
        <div className="stack" style={{ '--s': spread } as React.CSSProperties} onPointerMove={(e) => { if (spread > 0.02) return; const r = e.currentTarget.getBoundingClientRect(); setFree([((e.clientX - r.left) / r.width) * SIZE, ((e.clientY - r.top) / r.height) * SIZE]) }} onPointerLeave={() => setFree(null)}>
          {sheets.map(([l, n, p], i) => <div key={l} className="sheet" style={{ '--n': i - (sheets.length - 1) / 2 } as React.CSSProperties}><img src={picture(p!)} alt={n} data-layer={l} draggable={false} /><span>{n}</span></div>)}
        </div>
        <div className="deep__name"><h2>{nameOf(key)}</h2>{all.length > 1 && <div className="choice wrap" role="group" aria-label="Version">{all.map((x) => <button key={x.id} aria-pressed={x === v} onClick={() => setId(x.id)}>{x.run || 'Frame'}{x.way && `, ${x.way.toLowerCase()}`}</button>)}</div>}</div>
        <div className="deep__tools"><div className="choice" role="group" aria-label="Layers">{there.map(([l, n]) => <button key={l} aria-pressed={!off.has(l)} onClick={() => setOff((s) => { const t = new Set(s); if (!t.delete(l)) t.add(l); return t })}>{n}</button>)}</div><label className="spread">Spread<input type="range" min="0" max="100" value={spread * 100} onChange={(e) => setSpread(Number(e.target.value) / 100)} /></label></div>
      </section>
      <aside className="pane insp">
        <div className="loupes"><Loupe path={from} at={center} name={v.layers.painting ? 'Painting' : 'Frame'} /><Loupe path={look(v, legs)} at={center} name="Dots" /></div>
        <h3>Look at</h3>
        <ul className="spots">{spots.map(([n]) => <li key={n}><button aria-pressed={n === now![0]} onClick={() => { setFree(null); setSpot(n); if (!(seen[mark] ?? []).includes(n)) setSeen((s) => ({ ...s, [mark]: [...(s[mark] ?? []), n] })) }}><span>{n}</span><small data-seen={(seen[mark] ?? []).includes(n)}>{(seen[mark] ?? []).includes(n) ? 'Looked at' : 'Not yet'}</small></button></li>)}</ul>
        <p className="hint">{spread > 0.02 ? 'Slide Spread to zero to look anywhere with the mouse.' : 'Move over the picture to look anywhere.'}</p>
        {v.broke.map((t) => <p key={t} className="wrong">{t}</p>)}
        {v.notes.map((t) => <p key={t} className="hint">{t}</p>)}
        {!o.own && <div className="row insp__end"><button className="is-main" disabled={kept} onClick={done}>{kept ? 'Kept' : 'Keep'}</button><button disabled={!hers.has(key)} onClick={() => redo(key)}>Redo</button><button onClick={() => edit(key, v)}>Edit dots</button></div>}
      </aside>
      <div className="film" ref={strip}>{have.map((k) => <button key={k} className={`cell plate ${isKept(o, k) ? 'is-kept' : 'is-due'}`} aria-label={`${nameOf(k)}, ${isKept(o, k) ? 'kept' : 'to check'}`} aria-pressed={k === key} onClick={() => move(k)}><Frame path={look(current(o, k), legs)} shadow={undefined} /><span>{nameOf(k)}</span></button>)}</div>
    </main>
  )
}

/** A part of a picture at whole sizes. */
function Loupe({ path, at, name }: { path: string | undefined; at: [number, number]; name: string }) {
  const box = useRef<HTMLDivElement>(null)
  const [wide, setWide] = useState(160)
  useEffect(() => { const o = new ResizeObserver(([e]) => setWide(e!.contentRect.width)); o.observe(box.current!); return () => o.disconnect() }, [])
  const x = Math.round(at[0] - wide / ZOOM / 2), y = Math.round(at[1] - HIGH / ZOOM / 2)
  return <figure><div ref={box} className="loupe" role="img" aria-label={`${name}, up close`} style={path ? { backgroundImage: `url("${picture(path)}")`, backgroundSize: `${SIZE * ZOOM}px`, backgroundPosition: `${-x * ZOOM}px ${-y * ZOOM}px` } : undefined} /><figcaption>{name}</figcaption></figure>
}
