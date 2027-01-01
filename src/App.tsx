import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { call as ask_, PACK, POSES, onDrop, onJobs, pickFolder, picture, win, type Character, type FrameSet, type Job, type Order, type People, type Pic, type Provider, type Settings } from './bridge'
import { Animate } from './Animate'
import { Board } from './Board'
import { Outfits, Pictures, type Coming, type Item, type Kind } from './Finish'
import { Glass } from './Glass'
import { Guides } from './Guides'
import { Motion } from './Motion'
import { current, forget, gather, GROUPS, HERS, isNew, keep, keyOf, look, nameOf, nextName, noBook, open, OPEN, OWN, stepsOf, Their, toCheck, type Book, type Done, type Kept, type Outfit, type Version } from './outfits'
import { Choice, Cross, Dialog, type Attempt } from './parts'
import { Export, type Leaving } from './Export'
import { ready as readyItems, Results } from './Results'
import { whose } from './who'
import { Characters } from './Characters'
import { OpenPack } from './Pack'
import { Ask, BODIES, fresh, lacks, MODEL, price, starts, Table, type Draft } from './Table'

const PROVIDERS: Record<Provider, string> = { google: 'Google AI Studio', openrouter: 'OpenRouter', comfy: 'This PC' }
type Tab = 'board' | 'glass' | 'motion' | 'draw' | 'table' | 'results' | 'guides'
const PAGES: readonly (readonly [Tab, string])[] = [['board', 'Board'], ['glass', 'Glass'], ['motion', 'Timeline'], ['draw', 'Draw']]
/** Where a new frame goes once it's been sent. */
interface Place { scene: string; after: number; key: string }
const stem = (path: string) => path.split(/[\\/]/).pop()!.replace(/\.[^.]+$/, '')

const FIRST = 'Lunaris/Sitting'
/** What was on the light table of each. From before there were characters, it's one order, and that's Lunaris's. */
const tables = (s: Settings): Record<string, Order> => { const t = s.table as Record<string, Order> | Order | null; return !t ? {} : 'provider' in t && typeof t.provider === 'string' ? { [FIRST]: t as Order } : (t as Record<string, Order>) }

/** Who's open. Everything else is built anew for each, so nothing of one ever ends up with another. */
export function App() {
  const [settings, setSettings] = useState<Settings | null>(null)
  const [people, setPeople] = useState<People | null>(null)
  const [keys, setKeys] = useState<string[]>([])
  const [setup, setSetup] = useState(false)
  const [choosing, setChoosing] = useState(false)
  const [live, setLive] = useState<string[]>([])
  /** Goes up when the output folder got something the pages haven't seen. */
  const [moves, setMoves] = useState(0)
  const [error, setError] = useState('')
  /** Keeps what the open pages haven't saved. They say no while they're busy. */
  const [pack, setPack] = useState<string | null>(null)
  const leave = useRef<() => Promise<boolean>>(async () => true)
  const attempt = useCallback(async <T,>(p: Promise<T>): Promise<T | undefined> => {
    try { setError(''); return await p } catch (e) { setError(String(e)); return undefined }
  }, [])
  const last = useRef<Settings | null>(null)
  const save = useCallback((to: (s: Settings) => Settings) => { if (!last.current) return; const s = to(last.current); last.current = s; setSettings(s); void attempt(ask_('set_settings', { to: s })) }, [attempt])
  useEffect(() => {
    void (async () => { const s = await ask_<Settings>('settings'); setKeys(await ask_('keys_there')); last.current = s; setSettings(s) })().catch((e) => setError(String(e)))
    const load = () => void ask_<Job[]>('jobs_all').then((l) => setLive(l.filter((j) => ['sending', 'waiting', 'running', 'unsure'].includes(j.state)).map((j) => j.order.at || FIRST)))
    load()
    return onJobs(load)
  }, [])
  const out = settings?.out
  const look = useCallback(async () => { const p = await attempt(ask_<People>('characters')); if (p) { setPeople(p); if (p.wrong.length) setError(p.wrong.join('. ')) } }, [attempt])
  useEffect(() => { if (out !== undefined) void look() }, [out, moves, look])
  useEffect(() => { if (settings) { document.documentElement.dataset.theme = settings.theme; document.documentElement.classList.toggle('calm', settings.calm) } }, [settings?.theme, settings?.calm])

  const find = (at: string): [Character, FrameSet] | undefined => { const c = people?.all.find((c) => at.startsWith(`${c.name}/`)), s = c?.sets.find((s) => at === `${c.name}/${s.name}`); return c && s && [c, s] }
  const now = settings && people && (find(settings.at) ?? find(FIRST))
  const at = now ? `${now[0].name}/${now[1].name}` : ''
  // A set that got other frames is as good as another one.
  const shape = now ? JSON.stringify(now[1]) + now[0].words : ''
  useMemo(() => { if (now) open(...now) }, [at, shape])
  const go = async (to: string) => { if (to === at) return true; if (!(await leave.current())) return false; save((s) => ({ ...s, at: to })); return true }

  const alert = error && <div className="error" role="alert"><span>{error}</span><button aria-label="Dismiss" onClick={() => setError('')}><Cross /></button></div>
  if (!settings || !now) return <div className="app"><Bar />{alert}</div>
  return (
    <>
      <Studio key={`${at} ${shape}`} who={at} character={now[0]} set={now[1]} face={people!.faces[at]} settings={settings} save={save} keys={keys} moves={moves} attempt={attempt} error={error} setError={setError} setSetup={setSetup} choose={() => setChoosing(true)} openPack={setPack} leave={leave} looked={look} />
      {choosing && <Characters people={people!} at={at} live={live} attempt={attempt} close={() => setChoosing(false)} go={async (to) => { if (await go(to)) setChoosing(false) }} ready={() => leave.current()} saved={async (to) => { await look(); await go(to); setChoosing(false) }}
        remove={async (n) => { if (at.startsWith(`${n}/`) && !(await go(FIRST))) return; await attempt(ask_('delete_character', { name: n })); await look() }} openPack={(p) => { setChoosing(false); setPack(p) }} />}
      {pack && <OpenPack key={pack} path={pack} close={() => setPack(null)} ready={() => leave.current()} saved={async (n) => { await look(); if (at.startsWith(`${n}/`)) setMoves((m) => m + 1); else setChoosing(true) }} />}
      {setup && <Setup settings={settings} save={(s) => save((o) => ({ ...s, table: o.table, at: o.at }))} keys={keys} attempt={attempt} moved={() => setMoves((n) => n + 1)} changed={async () => setKeys(await ask_('keys_there'))} close={() => setSetup(false)} />}
    </>
  )
}

interface Open { who: string; character: Character; set: FrameSet; face: string | undefined; settings: Settings; save: (to: (s: Settings) => Settings) => void; keys: string[]; moves: number; attempt: Attempt; error: string; setError: (e: string) => void; setSetup: (on: boolean) => void; choose: () => void; openPack: (path: string) => void; leave: { current: () => Promise<boolean> }; looked: () => Promise<void> }

function Studio({ who, character, set, face, settings, save, keys, moves, attempt, error, setError, setSetup, choose, openPack, leave, looked }: Open) {
  const call = useCallback(<T,>(n: string, a?: Record<string, unknown>) => ask_<T>(n, { at: who, ...a }), [who])
  const [draft, setDraft] = useState<Draft>(fresh)
  const [all_, setJobs] = useState<Job[]>([])
  const jobs = useMemo(() => all_.filter((j) => (j.order.at || FIRST) === who), [all_, who])
  const [tab, setTab] = useState<Tab>('board')
  const [shown, setShown] = useState<string | null>(null)
  const [over, setOver] = useState<'outfit' | 'frames' | null>(null)
  const [dropped, setDropped] = useState<{ paths: string[] } | null>(null)
  const [coming, setComing] = useState<Coming | null>(null)
  const [recipe, setRecipe] = useState(false)
  const [leaving, setLeaving] = useState<Leaving | null>(null)
  const [busy, setBusy] = useState('')
  const [wanted, setWanted] = useState<{ name: string } | null>(null)
  const [ask, setAsk] = useState<{ draft: Draft; place?: Place } | null>(null)
  const [sending, setSending] = useState(false)
  // The Board
  const [done, setDone] = useState<Done[] | null>(null)
  const [hers, setHers] = useState<string[]>([])
  const [guide, setGuide] = useState<string[]>([])
  const [book, setBook] = useState<Book>(noBook)
  const [name, setName] = useState<string | null>(null)
  const [at, setAt] = useState('02')
  const [picks, setPicks] = useState<Set<string>>(new Set())
  const [legs, setLegs] = useState('Bare')
  const ready = useRef(false)
  /** What's in the file, or nothing while it isn't read yet or can't be. Then it's never written over. */
  const onDisk = useRef<Book | null>(null)

  const flush = useRef<() => Promise<boolean>>(async () => true)
  const reload = useCallback(async () => { const d = await attempt(call<Done[]>('finished')); setDone((o) => d ?? o ?? []) }, [attempt, call])

  useEffect(() => {
    const load = () => void call<Job[]>('jobs_all').then(setJobs)
    void (async () => {
      const old = tables(settings)[who]
      if (old) setDraft(await fromOrder(old))
      ready.current = true
    })().catch((e) => setError(String(e)))
    load()
    return onJobs(load)
  }, [])

  const out = settings.out
  useEffect(() => {
    onDisk.current = null
    void (async () => {
      const b = await attempt(call<Partial<Book> | null>('book'))
      if (b !== undefined) { const whole = { ...noBook, ...b }; onDisk.current = whole; setBook(whole) } else setBook(noBook)
      const said = b === undefined
      await Promise.all([call<Done[]>('finished').then(setDone), call<string[]>('hers').then(setHers), ...(set.guide ? [call<string[]>('hers', { at: set.guide }).then(setGuide, () => {})] : [])]).catch((e) => { if (!said) setError(String(e)); setDone((d) => d ?? []) })
    })()
  }, [out, moves, attempt, call])
  useEffect(() => { if (onDisk.current && book !== onDisk.current) { onDisk.current = book; void attempt(call('save_book', { to: book })) } }, [book, attempt])

  // A batch on this PC puts itself into dots.
  const turned = jobs.map((j) => j.dots).join()
  useEffect(() => { if (ready.current) void reload() }, [turned, reload])

  // What's on the table is kept for next time.
  useEffect(() => {
    if (!ready.current) return
    const t = setTimeout(() => keepTable(draft), 600)
    return () => clearTimeout(t)
  }, [draft])
  const keepTable = (d: Draft) => save((s) => ({ ...s, table: { ...tables(s), [who]: toOrder(d) } }))
  // Somebody else is only opened once everything here is kept.
  leave.current = async () => { if (busy || sending) { setError('Wait until this is done first'); return false } if (!(await flush.current())) return false; if (ready.current) keepTable(draft); return true }

  const add = useCallback(async (paths: string[], where: 'outfit' | 'frames') => {
    if (!paths.length) return
    const got = await attempt(call<Pic[]>('look_at', { paths }))
    if (!got) return
    if (!got.length) return setError('There are no pictures in that')
    setDraft((d) => where === 'outfit' ? { ...d, outfit: got[0]! } : { ...d, title: '', frames: [...d.frames, ...got.filter((p) => !d.frames.some((f) => f.path === p.path))] })
  }, [attempt])

  const outfits = useMemo(() => gather(done ?? [], hers, book), [done, hers, book])
  const frames = useMemo(() => new Map(hers.map((p) => [stem(p).slice(0, 2), p])), [hers])
  const shadows = useMemo(() => new Map([...guide, ...hers].map((p) => [stem(p).slice(0, 2), p])), [guide, hers])
  const one = outfits.find((o) => o.name === name) ?? outfits.find((o) => !o.own && !o.kept.hidden) ?? outfits[0]!
  const show = (n: string) => { setName(n); setPicks(new Set()); setLegs((l) => (outfits.find((o) => o.name === n)?.looks.includes(l) ? l : 'Bare')) }
  const change = (n: string, to: (k: Kept) => Kept) => setBook((b) => ({ ...b, outfits: { ...b.outfits, [n]: to(b.outfits[n] ?? {}) } }))

  const bring = useCallback(async (paths: string[]) => {
    const got = await attempt(call<Pic[]>('look_at', { paths }))
    if (!got) return
    if (!got.length) return setError('There are no pictures in that')
    setComing({ name: one.own ? '' : one.name, own: one.own && OPEN, items: got.map((p) => ({ name: p.name, picture: p.path, from: null })) })
  }, [attempt, one.own, one.name])

  useEffect(() => {
    const where = (p: { x: number; y: number }) => document.elementFromPoint(p.x, p.y)?.closest('[data-drop=outfit]') ? 'outfit' as const : 'frames' as const
    return onDrop((p) => setOver(p && where(p)), (paths, p) => {
      if (document.querySelector('dialog[open]')) return
      const pack = paths.find((f) => f.toLowerCase().endsWith(`.${PACK}`))
      if (pack) return openPack(pack)
      if (tab === 'draw') return setDropped({ paths })
      if (tab === 'table' || tab === 'results') { setTab('table'); return void add(paths, where(p)) }
      void bring(paths)
    })
  }, [add, bring, tab])

  // ---- Painting
  const order = (o: Outfit, keys: string[]): Order => {
    const k = o.kept.order ?? {}, provider: Provider = k.provider === 'comfy' ? 'comfy' : 'google'
    return { ...toOrder(fresh), prompt: starts()[0]![1], ...k, provider, model: k.model ?? MODEL[provider], when: provider === 'comfy' ? 'now' : (k.when ?? 'batch'), name: o.name, title: '', frames: keys.flatMap((q) => frames.get(q) ?? []) }
  }
  const onTable = async (o: Order) => { const d = await attempt(fromOrder(o)); if (d) { setDraft(d); setTab('table') } }
  const sent = (id: string, d: Draft, place?: Place) => {
    const o = outfits.find((x) => x.name === d.name.trim())
    if (!o) { setShown(id); return setTab('results') }
    const { name: _, frames: __, title: ___, when, model, ...rest } = toOrder(d)
    change(o.name, (k) => ({ ...k, sent: d.provider === 'comfy' ? k.sent : [...(k.sent ?? []), id], order: d.title || d.provider === 'openrouter' ? k.order : { ...rest, ...(d.provider === 'comfy' ? { when: k.order?.when } : { when }), ...(model === MODEL[d.provider] ? {} : { model }) } }))
    if (place) insert(place)
    setPicks(new Set())
    if (tab === 'table') { setName(o.name); setTab('board') }
  }
  const send = async (d: Draft, place?: Place) => {
    setSending(true)
    const id = await attempt(call<string>('send', { order: toOrder(d) }))
    setSending(false); setAsk(null)
    if (id) sent(id, d, place)
  }
  /** An outfit can only be made from frames that are there. */
  const has = (l: string[]) => { const ok = l.some((k) => frames.has(k)); if (!ok) setError(`${Their()} own frames come first. Add them on the Board, in ${OWN}`); return ok }
  const paint = async (o: Outfit, keys_: string[]) => {
    if (!has(keys_)) return
    const d = await attempt(fromOrder(order(o, keys_)))
    if (!d) return
    // Whatever is missing is filled in on the light table.
    if (lacks(d) || !d.outfit || (d.provider !== 'comfy' && !keys.includes(d.provider))) { setDraft(d); return setTab('table') }
    if (d.provider === 'comfy') void send(d); else setAsk({ draft: d })
  }
  /** Somebody new, on the plain bodies: the first picture, then the faces from that, and the other poses with it as the reference. */
  const paintBody = async (l: string[]) => {
    const key = l[0]!, face = ({ '02': ['01', 'closed'], '03': ['01', 'happy'], '05': ['04', 'closed'], '06': ['04', 'happy'] } as const)[key], first = frames.get('01')
    const o = { ...toOrder(fresh), name: OWN }
    if (face) {
      const from = frames.get(face[0])
      if (!from) return setError(`${nameOf(face[0])} comes first. ${nameOf(key)} is made from it`)
      return void onTable({ ...o, title: `${key} ${nameOf(key)}`, frames: [from], prompt: BODIES[face[1]] })
    }
    if (!first && key !== '01') return setError(`${nameOf('01')} comes first. The others are made with it`)
    void onTable({ ...o, outfit: first ?? null, frames: l.flatMap((k) => shadows.get(k) ?? []), prompt: first ? BODIES.pose : BODIES.first })
  }
  const cost = (o: Outfit, n: number) => { const p = price({ ...fresh, ...order(o, []), outfit: null, frames: Array.from({ length: n }, () => ({ path: '', name: '', width: 0, height: 0 })) }); return o.kept.order?.provider === 'comfy' ? `free, about ${p.long}` : `about ${p.money}` }

  // ---- New frames
  const insert = ({ scene, after, key }: Place) => setBook((b) => { const l = stepsOf(b, scene); return { ...b, scenes: { ...b.scenes, [scene]: [...l.slice(0, after + 1), [key, 70], ...l.slice(after + 1)] } } })
  const placeFor = (scene: string, after: number): Place => ({ scene, after, key: nextName(stepsOf(book, scene)[after]![0], [...outfits.flatMap((o) => o.keys), ...Object.values(book.scenes).flat().map(([k]) => k), ...jobs.map((j) => j.order.title)]) })
  const paintNew = async (o: Outfit, scene: string, after: number, what: string) => {
    const place = placeFor(scene, after), from = current(o, stepsOf(book, scene)[after]![0])
    if (!from) return
    const k = o.kept.order ?? {}
    const d = await attempt(fromOrder({ ...toOrder(fresh), ...(k.provider === 'comfy' ? {} : k), provider: 'google', model: MODEL.google, when: k.when ?? 'batch', outfit: null, name: o.name, title: place.key, frames: [from.path], prompt: `The picture is one frame of an animation. Draw the next frame: ${what.replace(/\.$/, '')}. Everything else stays exactly where it is, with the same face, clothes, proportions and size. Keep the same pixel art style, the same pixel size and the same outline color. Keep the background flat, solid #00FF00 green with no shadow.` }))
    if (!d) return
    if (!keys.includes('google')) { setError('Add your Google key first'); return setSetup(true) }
    setAsk({ draft: d, place })
  }
  const toDraw = async (o: Outfit, title: string, paths: string[], edit: Omit<Book['edits'][string], 'outfit' | 'frame'>) => {
    const n = await attempt(call<string>('animation_from', { name: `${o.name} ${title}`, paths: [...new Set(paths)] }))
    if (!n) return false
    setBook((b) => ({ ...b, edits: { ...b.edits, [n]: { ...edit, outfit: o.name, frame: stem(paths[0]!) } } }))
    setWanted({ name: n }); setTab('draw')
    return true
  }
  const drawNew = async (o: Outfit, scene: string, after: number) => {
    const l = stepsOf(book, scene), place = placeFor(scene, after), [a, b] = [current(o, l[after]![0]), current(o, l[after + 1]![0])]
    if (a && await toDraw(o, place.key, [a.path, ...(b ? [b.path] : [])], { key: place.key, id: '', from: a.path })) insert(place)
  }
  const edit = async (o: Outfit, key: string, v: Version) => {
    const had = Object.entries(book.edits).find(([, e]) => e.id === v.id && e.outfit === o.name)
    if (had && (await attempt(call<{ name: string }[]>('animations')))?.some((a) => a.name === had[0])) { setWanted({ name: had[0] }); return setTab('draw') }
    // The others of its scene come along, to compare with and to take dots from.
    const near = (GROUPS.find(([, l]) => l.includes(key))?.[1] ?? []).filter((k) => k !== key).flatMap((k) => current(o, k)?.path ?? [])
    await toDraw(o, nameOf(key), [v.path, ...near.filter((p) => stem(p) !== stem(v.path))], { key, id: v.id, from: v.path })
  }
  /** What a frame on the Draw page was made from: her own, and the painting of the outfit it belongs to. */
  const layers = (animation: string, frame: string) => {
    const e = book.edits[animation], key = e && frame === e.frame ? e.key : keyOf(frame.replace(/ copy( \d+)?$/, ''))
    const o = outfits.find((x) => x.name === e?.outfit)
    const v = o && ((frame === e?.frame && o.has.get(key)?.find((x) => x.id === e.id)) || current(o, key))
    return { hers: v?.layers.frame ?? frames.get(key), painting: v?.layers.painting }
  }
  const give = async (animation: string, dots: string) => {
    const e = book.edits[animation]
    if (!e || !(await attempt(call<string>('edited', { of: e.outfit, name: isNew(e.key) ? e.key : `${e.key} ${nameOf(e.key)}`, dots, from: e.from })))) return
    await reload()
    setName(e.outfit); setAt(e.key); setTab('glass')
  }

  const remove = async (o: Outfit) => {
    const ok = await attempt(call('delete_outfit', { runs: o.mine }).then(() => true))
    // Some of it may be gone when the rest couldn't go.
    await reload()
    if (!ok) return
    setBook((b) => forget(b, o.name))
    if (name === o.name || one.name === o.name) { setName(null); setPicks(new Set()) }
  }

  // ---- Into dots
  const finish = async (label: string, p: Promise<string>, job?: string, own?: boolean) => {
    setComing(null); setRecipe(false); setBusy(label); setTab('board')
    const made = await attempt(p)
    await reload()
    if (own) { await call<string[]>('hers').then(setHers, () => {}); void looked() }
    setBusy('')
    if (!made) return
    show(made.replace(/ \d+$/, ''))
    if (job) setBook((b) => ({ ...b, outfits: Object.fromEntries(Object.entries(b.outfits).map(([n, k]) => [n, k.sent?.includes(job) ? { ...k, sent: k.sent.filter((s) => s !== job) } : k])) }))
  }

  const under = jobs.filter((j) => ['sending', 'waiting', 'running', 'unsure'].includes(j.state)).length
  const check = (key: string) => { setAt(key); setTab('glass') }
  const google = { ...fresh, ...order(one, []), provider: 'google' as const, outfit: null, frames: [{ path: '', name: '', width: 0, height: 0 }] }

  return (
    <div className={HERS ? 'app' : 'app is-whole'}>
      <Bar>
        <button className="who" aria-haspopup="dialog" onClick={choose}>{face && <img src={picture(face)} alt="" draggable={false} />}<b>{character.name}</b><span>{set.name}</span></button>
        <nav>{PAGES.map(([t, n]) => <button key={t} aria-pressed={tab === t} onClick={() => setTab(t)}>{n}</button>)}</nav>
        {(tab === 'glass') && <span className="bar__where" data-tauri-drag-region>{one.name}</span>}
        <nav className="bar__end">
          <button aria-pressed={tab === 'table'} onClick={() => setTab('table')}>Light table</button>
          <button aria-pressed={tab === 'results'} onClick={() => setTab('results')}>Batches{under > 0 && <i className="badge">{under}</i>}</button>
          <button aria-pressed={tab === 'guides'} onClick={() => setTab('guides')}>Guides</button>
          <button onClick={() => setSetup(true)}>Settings</button>
        </nav>
      </Bar>
      <Animate flush={flush} key={`animate ${settings.out} ${moves}`} active={tab === 'draw'} attempt={attempt} dropped={dropped} wanted={wanted} origin={(n) => book.edits[n]} layers={layers} give={give} />
      {tab === 'draw' ? null
        : tab === 'table' ? <Table draft={draft} set={setDraft} add={add} over={over} hasKey={draft.provider === 'comfy' || keys.includes(draft.provider)} setup={() => setSetup(true)} attempt={attempt} sent={sent} toOrder={toOrder} />
        : tab === 'results' ? <Results jobs={jobs} shown={shown} show={setShown} attempt={attempt} again={onTable} dots={(c) => setComing(OPEN && c.name === OWN ? { ...c, own: true, fresh: false } : c)} open={(n) => { show(n.replace(/ \d+$/, '')); setTab('board') }} />
        : tab === 'guides' ? <Guides attempt={attempt} />
        : !done ? <main />
        : tab === 'glass' ? <Glass key={one.name} one={one} at={at} go={setAt} legs={legs} hers={frames} keep={(key, v) => change(one.name, (k) => keep(k, one, key, v))} redo={(key) => void paint(one, [key])} edit={(key, v) => void edit(one, key, v)} />
        : tab === 'motion' ? <Motion all={outfits} book={book} change={setBook} hers={shadows} jobs={jobs} legs={legs} check={(n, key) => { show(n); check(key) }} paint={(...a) => void paintNew(...a)} draw={(...a) => void drawNew(...a)} exports={(all, scene) => setLeaving({ all, scene })} price={price(google).money} />
        : <Board all={outfits} one={one} show={show} at={one.keys.includes(at) ? at : one.keys[0]!} go={setAt} picks={picks} pick={(l) => setPicks(new Set(l))} hers={shadows} jobs={jobs} legs={legs} setLegs={setLegs} moving={!settings.calm} busy={busy} cost={(l) => cost(one, l.length)}
            change={change} paint={(l) => void paint(one, l)} setup={(l) => (has(l) ? void onTable(order(one, l)) : undefined)} check={check} edit={(key) => { const v = current(one, key); if (v) void edit(one, key, v) }} keepAll={() => change(one.name, (k) => toCheck(one).reduce((q, key) => keep(q, one, key, current(one, key)!), k))}
            add={(w) => (w === 'recipe' ? setRecipe(true) : setComing({ name: one.own ? '' : one.name, own: one.own && OPEN, items: [] }))} bodies={set.guide === POSES ? (l) => void paintBody(l) : undefined} dots={(j) => setComing({ ...readyItems(j), ...(one.own && OPEN ? { own: true, fresh: false } : {}) })} rolls={(j) => { setShown(j.id); setTab('results') }} folder={(o) => void attempt(call('open_output', { name: o.runs[0] }))} remove={(o) => void remove(o)} exports={(o) => setLeaving({ all: [o.name] })}
            animate={async () => { const n = await attempt(call<string>('animation_from', { name: one.name, paths: [...new Set(one.keys.flatMap((k) => look(current(one, k), legs) ?? []))] })); if (n) { setWanted({ name: n }); setTab('draw') } }}
            fresh={(n, k) => { change(n, () => k); setName(n); setPicks(new Set()) }} />}
      <svg width="0" height="0" style={{ position: 'absolute' }} aria-hidden="true"><filter id="nogreen" x="0" y="0" width="1" height="1" colorInterpolationFilters="sRGB"><feColorMatrix values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  3 -3 3 1.4 0" /></filter></svg>
      {error && <div className="error" role="alert"><span>{error}</span><button aria-label="Dismiss" onClick={() => setError('')}><Cross /></button></div>}
      {ask && <Ask draft={ask.draft} busy={sending} close={() => setAsk(null)} send={() => void send(ask.draft, ask.place)} />}
      {recipe && <Outfits attempt={attempt} close={() => setRecipe(false)} run={(o) => void finish(o.name, call('finish_outfit', { of: o.app, name: o.name }))} />}
      {coming && <Pictures first={coming} hers={frames} shadows={shadows} attempt={attempt} close={() => setComing(null)} run={(n: string, items: Item[], kind: Kind) => void finish(n, call('finish_pictures', { name: n, items, kind }), coming.job, kind === 'own')} />}
      {leaving && <Export from={leaving} outfits={outfits} book={book} attempt={attempt} close={() => setLeaving(null)} />}
    </div>
  )
}

const toOrder = (d: Draft): Order => ({ ...d, at: whose(), when: d.provider === 'comfy' ? 'now' : d.when, outfit: d.provider === 'openrouter' ? null : (d.outfit?.path ?? null), frames: d.provider === 'openrouter' ? [] : d.frames.map((f) => f.path) })

async function fromOrder(o: Order): Promise<Draft> {
  const [outfit, frames] = await Promise.all([ask_<Pic[]>('look_at', { paths: o.outfit ? [o.outfit] : [] }), ask_<Pic[]>('look_at', { paths: o.frames })])
  return { ...fresh, ...o, outfit: outfit[0] ?? null, frames }
}

function Bar({ children }: { children?: React.ReactNode }) {
  return (
    <header className="bar" data-tauri-drag-region>
      <strong data-tauri-drag-region>Vis Anima <span>Animation Studio</span></strong>
      {children}
      <div className="bar__win">
        <button aria-label="Minimize" onClick={win.minimize}><svg viewBox="0 0 12 12" width="12" height="12"><path d="M2 6h8" stroke="currentColor" strokeWidth="1.4" /></svg></button>
        <button aria-label="Maximize" onClick={win.maximize}><svg viewBox="0 0 12 12" width="12" height="12"><path d="M2 2h8v8H2z" fill="none" stroke="currentColor" strokeWidth="1.4" /></svg></button>
        <button aria-label="Close" className="is-close" onClick={win.close}><Cross /></button>
      </div>
    </header>
  )
}

function Setup({ settings, save, keys, attempt, changed, moved, close }: { moved: () => void; settings: Settings; save: (s: Settings) => void; keys: string[]; attempt: Attempt; changed: () => Promise<void>; close: () => void }) {
  const [out, setOut] = useState('')
  const [before, setBefore] = useState<{ folder: string; count: number } | null>(null)
  useEffect(() => { void ask_<string>('results_folder').then(setOut) }, [settings.out])
  const change = async () => {
    const f = await pickFolder()
    if (!f || f === out) return
    const count = (await attempt(ask_<number>('outputs_in', { folder: out }))) ?? 0
    save({ ...settings, out: f })
    setBefore(count > 0 ? { folder: out, count } : null)
  }
  return (
    <Dialog title="Settings" close={close}>
      <h3>Keys</h3>
      {(['google', 'openrouter'] as const).map((p) => <Key key={p} provider={p} there={keys.includes(p)} attempt={attempt} changed={changed} />)}
      <p className="hint">Kept by Windows, on this PC only.</p>
      <h3>Output folder</h3>
      <div className="row"><span className="path">{out}</span><button onClick={() => void attempt(ask_('open_output', { name: null }))}>Open</button><button onClick={() => void change()}>Change</button></div>
      {before && <div className="note"><p>{before.count === 1 ? '1 thing you made is' : `${before.count} things you made are`} still in {before.folder}</p><div className="row"><button className="is-main" onClick={async () => { const n = await attempt(ask_<number>('bring_along', { from: before.folder })); if (n !== undefined) { setBefore(null); moved() } }}>Copy to the new folder</button></div></div>}
      <Choice label="Check batches every" value={settings.minutes} all={[[1, '1 min'], [5, '5 min'], [15, '15 min']]} set={(minutes) => save({ ...settings, minutes })} />
      <Choice label="Look" value={settings.theme} all={[['blue', 'Projector'], ['light', 'Daylight']]} set={(theme) => save({ ...settings, theme })} />
      <Choice label="Motion" value={settings.calm ? 'calm' : 'full'} all={[['full', 'Full'], ['calm', 'Calm']]} set={(v) => save({ ...settings, calm: v === 'calm' })} />
    </Dialog>
  )
}

function Key({ provider, there, attempt, changed }: { provider: Provider; there: boolean; attempt: Attempt; changed: () => Promise<void> }) {
  const [text, setText] = useState('')
  const put = async (key: string) => { await attempt(ask_('set_key', { provider, key })); setText(''); await changed() }
  return (
    <form className="row" onSubmit={(e) => { e.preventDefault(); if (text.trim()) void put(text) }}>
      <label>{PROVIDERS[provider]}<input type="password" autoComplete="off" spellCheck={false} value={text} placeholder={there ? 'Saved' : 'Paste your key'} onChange={(e) => setText(e.target.value)} /></label>
      <button disabled={!text.trim()}>Save</button>
      {there && <button type="button" onClick={() => void put('')}>Remove</button>}
    </form>
  )
}
