/** Somebody in one file: saving it, with or without a password, and opening one. */
import { useEffect, useState } from 'react'
import { call, savePack, type Character, type FrameSet } from './bridge'
import { Choice, Dialog } from './parts'

const SHORTEST = 12
interface Thing { id: string; set: string; kind: 'frame' | 'outfit' | 'animation' | 'plays' | 'pictures'; name: string }
interface Done { name: string; added: number; updated: number; kept: number }
interface Info { locked: boolean; /** Who it can update, by the name they have here. */ there: string | null; /** It's them for certain, and not only the same name. */ sure: boolean; free: string; older: boolean; new: Thing[]; update: Thing[]; yours: Thing[]; same: number; name: string; sets: number; only: string | null; outfits: number; animations: number; bytes: number; code: boolean; own: boolean; built: boolean }
const size = (n: number) => (n < 1e6 ? `${Math.max(1, Math.round(n / 1e3))} KB` : `${(n / 1e6).toFixed(n < 1e7 ? 1 : 0)} MB`)
const some = (n: number, one: string, many: string) => (n === 1 ? `1 ${one}` : `${n} ${many}`)

export function SavePack({ character: c, set, close }: { character: Character; set: FrameSet; close: () => void }) {
  const [whole, setWhole] = useState(c.sets.length < 2)
  const [weight, setWeight] = useState<number | null>(null)
  const [all, setAll] = useState(true)
  const [lock, setLock] = useState(false)
  const [word, setWord] = useState('')
  const [again, setAgain] = useState('')
  const [busy, setBusy] = useState(false)
  const [wrong, setWrong] = useState('')
  const [done, setDone] = useState('')
  const who = whole ? c.name : `${c.name}, ${set.name}`, only = whole ? '' : set.name, hers = c.built && (whole || set.finish === 'lunaris'), most = all || (c.built && !hers)
  useEffect(() => { let on = true; setWeight(null); call<number>('weigh_pack', { name: c.name, set: only, all: most }).then((n) => { if (on) setWeight(n) }, (e) => { if (on) setWrong(String(e)) }); return () => { on = false } }, [only, most])
  const short = [...word].length < SHORTEST, fine = !!weight && (!lock || (!short && word === again))
  const go = async () => {
    setWrong('')
    try {
      const to = await savePack(who)
      if (!to) return
      setBusy(true)
      const n = await call<number>('save_pack', { name: c.name, set: only, all: most, password: lock ? word : '', to })
      setWord(''); setAgain(''); setDone(`${to.split(/[\\/]/).pop()} is saved, ${size(n)}.`)
    } catch (e) { setWrong(String(e)) } finally { setBusy(false) }
  }
  if (done) return <Dialog key="done" title={`${who} is packed`} close={close} foot={<button className="is-main" autoFocus onClick={close}>Done</button>}><p>{done}</p>{lock ? <p>Keep the password somewhere safe. Nobody can open the pack without it, and nobody can get it back.</p> : <p>Anybody who has the file can open it.</p>}</Dialog>
  return (
    <Dialog key="save" title={`Save ${who} as a pack`} close={() => { if (!busy) close() }} foot={<>{wrong && <span className="wrong" role="alert">{wrong}</span>}{busy && <span className="leaving" role="status">Saving…</span>}<button disabled={busy} onClick={close}>Cancel</button><button className="is-main" disabled={!fine || busy} onClick={() => void go()}>Save</button></>}>
      <p>One file to keep as a backup, or to give to somebody who has the studio.</p>
      {c.sets.length > 1 && <Choice label="Who goes in" value={whole ? 'whole' : 'one'} all={[['one', `Only ${set.name}`], ['whole', `All of ${c.name}`]]} set={(v) => setWhole(v === 'whole')} />}
      {(!c.built || hers) && <Choice label="What goes in" value={all ? 'all' : 'one'} all={[['all', 'Outfits and animations too'], ['one', c.built ? 'Only the private pictures' : 'Only the character']]} set={(v) => setAll(v === 'all')} />}
      {weight === 0 ? <p className="note" role="status">There’s nothing to save yet. {c.built ? `The frames of ${whole ? c.name : set.name} come with the studio, and no outfits or animations were made with them.` : 'There are no frames.'}</p>
        : <p className="hint">{weight === null ? 'Looking…' : `About ${size(weight)}.`}{most && ' Batches and exports stay out.'}{c.built && ` The frames come with the studio${hers ? ', and the private pictures for finishing Lunaris are in the pack if they’re on this PC' : ''}.`}</p>}
      <Choice label="Who can open it" value={lock ? 'lock' : 'open'} all={[['open', 'Anybody'], ['lock', 'With a password']]} set={(v) => setLock(v === 'lock')} />
      {lock && <form className="form" onSubmit={(e) => { e.preventDefault(); if (fine && !busy) void go() }}>
        <label className="field"><span className="field__name">Password</span><input type="password" autoFocus autoComplete="off" value={word} onChange={(e) => setWord(e.target.value)} /></label>
        <label className="field"><span className="field__name">Again</span><input type="password" autoComplete="off" value={again} onChange={(e) => setAgain(e.target.value)} /></label>
        <button hidden />
      </form>}
      {lock && <p className={again && !short && word !== again ? 'wrong' : 'hint'} role="status">{again && !short && word !== again ? 'They aren’t the same yet.' : `At least ${SHORTEST} characters. Four or five random words are hard to guess and easy to keep. If it’s lost, so is the pack.`}</p>}
    </Dialog>
  )
}

const KIND = { frame: 'Frame', outfit: 'Outfit', animation: 'Animation', plays: 'Which frames there are, and how they play', pictures: 'The pictures that finishing needs' }
const called = (t: Thing, sets: boolean) => `${KIND[t.kind]}${t.name && ` ${t.name}`}${sets && t.set ? `, ${t.set}` : ''}`

function Things({ name, all, sets }: { name: string; all: Thing[]; sets: boolean }) {
  if (!all.length) return null
  return <section className="things"><h3>{name}</h3><ul>{all.map((t) => <li key={t.id}>{called(t, sets)}</li>)}</ul></section>
}

export function OpenPack({ path, close, ready, saved }: { path: string; close: () => void; ready: () => Promise<boolean>; saved: (name: string) => Promise<void> }) {
  const [info, setInfo] = useState<Info | null>(null)
  const [word, setWord] = useState('')
  const [scripts, setScripts] = useState(false)
  const [into, setInto] = useState(false)
  const [name, setName] = useState('')
  const [take, setTake] = useState<string[]>([])
  const [busy, setBusy] = useState(false)
  const [wrong, setWrong] = useState('')
  const [done, setDone] = useState<Done | null>(null)
  const file = path.split(/[\\/]/).pop()!
  const run = async (f: () => Promise<void>) => { setBusy(true); setWrong(''); try { await f() } catch (e) { setWrong(String(e)) } setBusy(false) }
  const look = () => run(async () => { const i = await call<Info>('look_pack', { path, password: word }); setInfo(i); setInto(!!i.there && i.sure); setName(i.free) })
  useEffect(() => { void look() }, [])
  const add = () => run(async () => {
    if (!(await ready())) throw 'Wait until what’s open is done'
    const d = await call<Done>('add_pack', { path, password: word, want: { update: into, name: into ? '' : name.trim(), take, scripts } })
    setWord('')
    if (into) setDone(d)
    await saved(d.name)
    if (!into) close()
  })
  const foot = (go_: string, go: () => void, off: boolean) => <>{wrong && <span className="wrong" role="alert">{wrong}</span>}{busy && <span className="leaving" role="status">Opening…</span>}<button disabled={busy} onClick={close}>Cancel</button><button className="is-main" disabled={off || busy} onClick={go}>{go_}</button></>
  const leave = () => { if (!busy) close() }
  if (done) return <Dialog key="done" title={`${done.name} is up to date`} close={close} foot={<button className="is-main" autoFocus onClick={close}>Done</button>}><p>{done.added} added, {done.updated} updated{done.kept > 0 && `, ${done.kept} kept as yours`}.</p>{done.updated > 0 && <p>What was there before is in the Recycle Bin.</p>}</Dialog>
  if (!info || info.locked) return (
    <Dialog key="word" title={file} close={leave} foot={info ? foot('Open', () => void look(), !word) : foot('Try again', () => void look(), !wrong)}>
      {info && <form className="form" onSubmit={(e) => { e.preventDefault(); if (word && !busy) void look() }}><label className="field"><span className="field__name">Password</span><input type="password" autoFocus autoComplete="off" value={word} onChange={(e) => setWord(e.target.value)} /></label></form>}
    </Dialog>
  )
  const sets = new Set([...info.new, ...info.update, ...info.yours].map((t) => t.set).filter(Boolean)).size > 1
  const nothing = into && !info.new.length && !info.update.length && !info.yours.length && !info.code
  const flip = (id: string, on: boolean) => setTake((l) => (on ? [...l, id] : l.filter((x) => x !== id)))
  return (
    <Dialog key="what" title={into ? `Update ${info.there}?` : `Add ${info.name}?`} close={leave} foot={nothing ? <button className="is-main" autoFocus onClick={close}>Done</button> : foot(into ? 'Update' : 'Add', () => void add(), !into && !name.trim())}>
      <p>{[!info.built && some(info.sets, 'set of frames', 'sets of frames'), info.only, info.outfits > 0 && some(info.outfits, 'finished run', 'finished runs'), info.animations > 0 && some(info.animations, 'animation', 'animations'), info.own && 'the pictures that finishing needs', info.code && 'a script', size(info.bytes)].filter(Boolean).join(', ')}.</p>
      {info.there && !info.built && <>
        <Choice label="This is" value={into ? 'same' : 'new'} all={[['same', `The same ${info.there}`], ['new', 'Somebody new']]} set={(v) => setInto(v === 'same')} />
        {!info.sure && <p className="note">This pack is from before packs had an ID, so only the name says it’s them.</p>}
      </>}
      {!into && <label className="field"><span className="field__name">Name</span><input value={name} maxLength={40} onChange={(e) => setName(e.target.value)} /></label>}
      {into && <>
        {nothing && <p>Everything in it is here already.</p>}
        {info.older && <p className="note">You’ve opened a newer pack than this one, so nothing here is replaced unless you choose it.</p>}
        <Things name="New" all={info.new} sets={sets} />
        <Things name="Updated" all={info.update} sets={sets} />
        {info.yours.length > 0 && <section className="things">
          <header><h3>Different here</h3>{info.yours.length > 1 && <div className="row"><button disabled={!take.length} onClick={() => setTake([])}>Keep all</button><button disabled={take.length === info.yours.length} onClick={() => setTake(info.yours.map((t) => t.id))}>Replace all</button></div>}</header>
          <ul>{info.yours.map((t) => { const on = take.includes(t.id), n = called(t, sets); return <li key={t.id}><span>{n}</span><div className="choice" role="group" aria-label={n}><button aria-pressed={!on} onClick={() => flip(t.id, false)}>Keep mine</button><button aria-pressed={on} onClick={() => on || flip(t.id, true)}>Use the pack’s</button></div></li> })}</ul>
        </section>}
        {!nothing && <p className="hint">Nothing is deleted because the pack doesn’t have it. What gets replaced goes to the Recycle Bin.</p>}
      </>}
      {info.code && <>
        <Choice label="Script" value={scripts ? 'yes' : 'no'} all={[['no', 'Leave out'], ['yes', 'Add']]} set={(v) => setScripts(v === 'yes')} />
        <p className="note">A script is a program. It runs on this PC when paintings are turned into dots, and can do anything you can. Only add it if you made this pack, or trust who did.</p>
      </>}
    </Dialog>
  )
}
