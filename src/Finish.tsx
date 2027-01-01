/** Paintings into dots, by the trusted scripts: which ones, and what they were made from. */
import { useEffect, useState } from 'react'
import { call, picture, pickPictures, type Pic } from './bridge'
import { HERS, isNew, keyOf, KNOWN, nameOf, OWN, Their, THEIR } from './outfits'
import { SIZE } from './dots'
import { Choice, Cross, Dialog, type Attempt } from './parts'

interface Recipe { app: string; name: string; painted: number }
export interface Item { name: string; picture: string; from: string | null }
/** Pictures that came from somewhere else in the studio, ready to go. */
export interface Coming { name: string; items: Item[]; /** They were asked for as new frames. */ fresh?: boolean; /** The batch they're from. */ job?: string; /** They're the character's own frames. */ own?: boolean }
export type Kind = 'poses' | 'frames' | 'pictures' | 'own'

export function Outfits({ attempt, close, run }: { attempt: Attempt; close: () => void; run: (o: Recipe) => void }) {
  const [all, setAll] = useState<Recipe[] | null>(null)
  useEffect(() => void attempt(call<Recipe[]>('outfits')).then((l) => setAll(l ?? [])), [attempt])
  return (
    <Dialog title="Finish an outfit" close={close}>
      {all?.length === 0 && <p>No recipe has any outfits.</p>}
      <ul className="dots__outfits">{all?.map((o) => <li key={o.app + o.name}><b>{o.name}</b><span>{o.painted === 1 ? '1 painting' : `${o.painted} paintings`}</span><button className="is-main" aria-label={`Finish ${o.name}`} disabled={!o.painted} onClick={() => run(o)}>Finish</button></li>)}</ul>
      <p className="hint">Takes about half a minute. The outfit’s own folder stays as it is.</p>
    </Dialog>
  )
}

/** What was decided about a picture. `key` is the frame it shows: null for a pose of its own, and nothing while it's being looked at. */
type Row = Item & { key?: string | null }
const named = (i: Item, own?: boolean): string | undefined => (own ? [i.name, i.from && stem(i.from)] : [i.from && stem(i.from), i.name]).map((n) => n && keyOf(n)).find((k) => k && !isNew(k)) || undefined
const stem = (path: string) => path.split(/[\\/]/).pop()!.replace(/\.[^.]+$/, '')

export function Pictures({ first, hers, shadows, attempt, close, run }: { first: Coming | null; /** Their own frames, by number. */ hers: Map<string, string>; /** With somebody else's poses where there's no frame yet. */ shadows: Map<string, string>; attempt: Attempt; close: () => void; run: (name: string, items: Item[], kind: Kind) => void }) {
  const [items, setItems] = useState<Row[]>(() => (first?.items ?? []).map((i) => ({ ...i, key: named(i, first?.own) })))
  const [name, setName] = useState(first?.name ?? '')
  const [choosing, setChoosing] = useState<string | null>(null)
  const [own, setOwn] = useState(true)
  const base_ = !!first?.own
  const [fresh, setFresh] = useState(first?.fresh ?? false)
  const put = (p: string, to: Partial<Row>) => setItems((l) => l.map((o) => (o.picture === p ? { ...o, ...to } : o)))
  // Whatever the file is called, what it shows tells which frame it is.
  const open = items.filter((i) => i.key === undefined).map((i) => i.picture).join('\n')
  useEffect(() => {
    if (!open || fresh) return
    // There's nothing yet to compare a first frame with.
    if (base_ && !hers.size) return setItems((l) => l.map((i) => (i.key === undefined ? { ...i, key: null } : i)))
    const paths = open.split('\n')
    let on = true
    void attempt(call<(string | null)[]>('which_frames', { paths })).then((l) => { if (on) setItems((all) => all.map((i) => { const n = paths.indexOf(i.picture); return n < 0 || i.key !== undefined ? i : { ...i, key: l?.[n] ? keyOf(stem(l[n])) : null } })) })
    return () => { on = false }
  }, [open, fresh, attempt])
  const add = async () => {
    const paths = await pickPictures(true)
    if (!paths.length) return
    const got = (await attempt(call<Pic[]>('look_at', { paths }))) ?? []
    setItems((l) => [...l, ...got.filter((p) => !l.some((i) => i.picture === p.path)).map((p): Row => { const i = { name: p.name, picture: p.path, from: null }; return { ...i, key: named(i) } })])
  }
  const from = async (i: Row) => {
    const [f] = await pickPictures(false)
    if (f && (await attempt(call<Pic[]>('look_at', { paths: [f] })))?.length) put(i.picture, { from: f })
  }
  const known = fresh ? 0 : items.filter((i) => i.key).length
  const go = name.trim() && items.length > 0 && (fresh || !open) && (!base_ || (items.every((i) => i.key) && new Set(items.map((i) => i.key)).size === items.length))
  const finish = () => base_ ? run(OWN, items.map(({ key, ...i }) => ({ ...i, name: `${key} ${nameOf(key!)}`, /* Closed eyes are made from a frame of their own, so the rest stays that, dot for dot. A plain body has nothing to keep. */ from: i.from && [...hers.values()].includes(i.from) ? i.from : null })), 'own') : run(name.trim(), items.map(({ key, ...i }) => (key && !fresh ? { ...i, name: `${key} ${nameOf(key)}`, from: hers.get(key) ?? i.from } : i)), fresh ? 'frames' : !HERS || (known > 0 && own) ? 'poses' : 'pictures')
  const one = items.find((i) => i.picture === choosing)
  if (one) return (
    <Dialog key="choose" wide title="Which frame is it?" close={() => setChoosing(null)} foot={<button onClick={() => { put(one.picture, { key: null }); setChoosing(null) }}>None of these</button>}>
      <div className="which">
        <img src={picture(one.picture)} alt={one.name} />
        <ul>{KNOWN.map((k) => <li key={k.key}><button className="cell plate" aria-pressed={one.key === k.key} onClick={() => { put(one.picture, { key: k.key }); setChoosing(null) }}>{shadows.get(k.key) && <img src={picture(shadows.get(k.key)!)} alt="" draggable={false} />}<span>{k.name}</span></button></li>)}</ul>
      </div>
    </Dialog>
  )
  return (
    <Dialog key="all" wide title={base_ ? `${Their()} own frames` : 'Finish pictures'} close={close} foot={<><button onClick={() => void add()}>Add pictures</button><button className="is-main" disabled={!go} onClick={finish}>Finish</button></>}>
      {base_ ? <p className="hint">Each picture becomes one of the frames that every outfit is made from. {SIZE} by {SIZE} dots come in exactly as they are, and a larger one is read dot by dot. It needs one flat color behind it, or none.</p> : <><label className="field dots__name"><span className="field__name">Outfit</span><input autoFocus value={name} onChange={(e) => setName(e.target.value)} /></label>
      <Choice label="Pose" value={fresh ? 'new' : 'same'} all={[['same', `One of ${THEIR} frames`], ['new', 'New frame']]} set={(v) => setFresh(v === 'new')} />
      <p className="hint">{fresh ? `For new poses. Whatever didn’t move is taken from the picture it was made from, and what moved gets ${HERS ? 'her exact' : 'matching'} colors. Choose that picture for each.` : 'Any size works. Check that each has the right frame: that’s where it goes on the Board.'}</p>
      </>}
      {HERS && known > 0 && <Choice label="Hands and feet" value={own ? 'hers' : 'painted'} all={[['hers', 'Her own'], ['painted', 'As painted']]} set={(v) => setOwn(v === 'hers')} />}
      {base_ && new Set(items.filter((i) => i.key).map((i) => i.key)).size < items.filter((i) => i.key).length && <p className="wrong">Two pictures have the same frame.</p>}
      <ul className="dots__items">{items.map((i) => {
        const key = fresh ? null : i.key, base = base_ ? key && shadows.get(key) : key ? hers.get(key) : i.from
        return (
          <li key={i.picture}>
            <img src={picture(i.picture)} alt="" /><b>{i.name}</b>
            {base ? <img src={picture(base)} alt={key ? 'Frame' : 'Made from'} /> : <i />}
            {key ? <b>{nameOf(key)}</b> : key === undefined ? <small role="status">Looking</small> : base ? <small>Made from this</small> : <span>{fresh ? 'Nothing chosen' : 'No frame chosen'}</span>}
            {!fresh && <button aria-label={`Frame, ${i.name}`} onClick={() => setChoosing(i.picture)}>Frame</button>}
            {!key && !base_ && <button aria-label={`Made from, ${i.name}`} onClick={() => void from(i)}>Made from</button>}
            <button aria-label={`Remove ${i.name}`} onClick={() => setItems(items.filter((o) => o !== i))}><Cross /></button>
          </li>
        )
      })}</ul>
    </Dialog>
  )
}
