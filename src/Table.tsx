/** The light table: what goes in, what to do with it, and what it costs before it's sent. */
import { useState } from 'react'
import { call, picture, pickPictures, type Legs, type Order, type Pic } from './bridge'
import { SIZE } from './dots'
import { HERS, THEIR } from './outfits'
import { Choice, Cross, Dialog, type Attempt } from './parts'

export interface Draft extends Omit<Order, 'outfit' | 'frames'> { outfit: Pic | null; frames: Pic[] }

export const MODEL = { google: 'gemini-nano-banana-3', openrouter: 'google/gemini-nano-banana-3', comfy: 'qwen-image-2.1' } as const

export const fresh: Draft = { name: '', provider: 'google', when: 'batch', model: MODEL.google, prompt: '', outfit: null, frames: [], rolls: 1, size: '1K', shape: '', background: 'green', thinking: 'MEDIUM', png: true, clothes: '', legs: 'bare', color: '#bebbc5', socks: '#f5e6c8', title: '', at: '' }

/** Dollars for one picture in a batch (December 2026). Right away costs twice that. */
const PRICE = { '1K': 0.0168, '2K': 0.0252, '4K': 0.0567 } as const
/** What's sent and the thinking add a little to each. */
const EXTRA = 0.003

/** Width to height: all that Google makes. The first is the shape of the frame, or square without one. */
const SHAPES = ['', '1:1', '4:5', '5:4', '3:4', '4:3', '2:3', '3:2', '9:16', '16:9', '1:4', '4:1', '1:8', '8:1', '21:9']
const PIXELS = { '1K': 1024, '2K': 2048, '4K': 4096 } as const

/** Minutes for a picture on this PC. */
const MINUTES = 2.5

const LEGS: readonly (readonly [Legs, string])[] = [['bare', 'None'], ['knees', 'Knee'], ['covered', 'Ankle'], ['all', 'Feet']]

export const starts = (): readonly (readonly [string, string])[] => [
  ['Outfit swap', `Edit image 2. Dress the character in the outfit from image 1, and change nothing else: keep ${THEIR} pose, face, hair, proportions, size and position exactly as they are in image 2. Keep the same pixel art style, the same pixel size and the same outline color. Take only the clothes from image 1, not its pose, face or background. Keep the background flat, solid #00FF00 green with no shadow.`],
  ['New frame', 'Image 2 is one frame of an animation. Draw the next frame: [what moves, and where to]. Everything else stays exactly where it is in image 2, with the same face, clothes, proportions and size. Keep the same pixel art style, the same pixel size and the same outline color. Keep the background flat, solid #00FF00 green with no shadow.'],
]

const SAME = 'Pixel art on a 200 by 200 grid, every pixel the same size, no anti-aliasing, with a dark outline one pixel wide. Flat, solid #00FF00 green background with nothing else in it: no shadow, no ground, no text.'
const BODY = 'only shows the pose and the place. Nothing of it stays visible: no gray, and not its round head or thin limbs as they are. The head, hands, feet and seat go exactly where it has them, at the same size. Hair, ears, a tail and loose clothes can go past its edge.'
/** What somebody new is painted with, on the plain bodies. */
export const BODIES = {
  first: `The plain gray body ${BODY} Draw this character in that pose: [hair, face, eyes, clothes, shoes and colors, or “the character in image 1” with a drawing as the reference]. ${SAME}`,
  pose: `The plain gray body in image 2 ${BODY} Draw the character from image 1 in the pose of image 2, with the same face, hair, clothes, proportions and colors as in image 1. ${SAME}`,
  closed: 'Keep everything in this picture exactly the same: position, size, colors, outline and background. Only change the eyes: closed, as two short curved lines.',
  happy: 'Keep everything in this picture exactly the same: position, size, colors, outline and background. Only change the face: a big smile with the mouth a little open, and the eyes closed from smiling, as two short curves that bend upward.',
}

const alone_ = (d: Draft) => d.provider === 'openrouter' || (d.provider === 'google' && d.frames.length === 0)
/** How many pictures an order makes, and what that takes. */
export function price(d: Draft) {
  const many = (alone_(d) ? 1 : d.frames.length) * d.rolls, minutes = Math.round(many * MINUTES)
  return {
    many, things: many === 1 ? '1 picture' : `${many} pictures`,
    money: `$${(many * ((d.provider === 'google' ? PRICE[d.size] : PRICE['1K']) + EXTRA) * (d.when === 'now' ? 2 : 1)).toFixed(2)}`,
    long: minutes < 90 ? `${minutes} min` : `${(minutes / 60).toFixed(1)} hours`,
  }
}
/** Whether something has to be filled in before it can go. */
export const lacks = (d: Draft) => (d.provider === 'comfy' ? !d.outfit || !d.frames.length || !d.clothes.trim() : !d.prompt.trim())

/** Nothing that costs money goes without this. */
export function Ask({ draft: d, busy, close, send }: { draft: Draft; busy: boolean; close: () => void; send: () => void }) {
  const { many, things, money } = price(d), google = d.provider === 'google', alone = alone_(d)
  return (
    <Dialog title={`Send ${things}?`} close={() => !busy && close()} foot={<><button disabled={busy} onClick={close}>Not yet</button><button className="is-main" disabled={busy} onClick={send}>{busy ? 'Sending' : `Send for about ${money}`}</button></>}>
      <p>{google ? 'Google' : 'OpenRouter'} bills your key about {money}. {d.when === 'batch' ? 'A batch can take up to a day, and you can close the app meanwhile.' : 'Keep the app open until they’re back.'}</p>
      {google && !alone && !d.outfit && !d.title && <p className="note">There’s no reference, so only the prompt says what changes.</p>}
      {google && alone && d.outfit && <p className="note">There are no frames, so this makes {things} from the reference alone.</p>}
      {/\[[^\]]+\]/.test(d.prompt) && <p className="note">The prompt still has a part in [brackets] for you to fill in.</p>}
      {many > 4 && google && <p className="hint">New prompt? One frame first is the cheapest way to try it.</p>}
    </Dialog>
  )
}

interface Props {
  draft: Draft; set: React.Dispatch<React.SetStateAction<Draft>>; add: (paths: string[], where: 'outfit' | 'frames') => Promise<void>; over: 'outfit' | 'frames' | null
  hasKey: boolean; setup: () => void; attempt: Attempt; sent: (id: string, d: Draft) => void; toOrder: (d: Draft) => Order
}

export const Sprite = ({ path, name }: { path: string; name: string }) => <img src={picture(path)} alt={name} draggable={false} loading="lazy" onLoad={(e) => { if (e.currentTarget.naturalWidth <= 256) e.currentTarget.classList.add('is-small') }} />

export function Table({ draft: d, set, add, over, hasKey, setup, attempt, sent, toOrder }: Props) {
  const [peek, setPeek] = useState<[string, number] | null>(null)
  const [ask, setAsk] = useState(false)
  const [pick, setPick] = useState<'color' | 'socks' | null>(null)
  const [busy, setBusy] = useState(false)
  const change = (c: Partial<Draft>) => set((o) => ({ ...o, ...c, ...(c.frames ? { title: '' } : {}) }))
  const google = d.provider === 'google'
  const here = d.provider === 'comfy'
  const alone = alone_(d)
  const { things, money, long } = price(d)
  const wanting = lacks(d)
  // The shape it will have, if that's known: what was chosen, or that of the first picture that goes along.
  const like = d.frames[0] ?? d.outfit, square = d.shape ? d.shape === '1:1' : !like || like.width === like.height

  const send = async () => {
    setBusy(true)
    const id = await attempt(call<string>('send', { order: toOrder(d) }))
    setBusy(false)
    setAsk(false)
    if (id) sent(id, d)
  }
  const sample = async (e: React.MouseEvent<HTMLImageElement>) => {
    const i = e.currentTarget, r = i.getBoundingClientRect()
    // The picture keeps its shape inside its box.
    const k = Math.min(r.width / i.naturalWidth, r.height / i.naturalHeight), w = i.naturalWidth * k, h = i.naturalHeight * k
    const x = (e.clientX - r.left - (r.width - w) / 2) / w, y = (e.clientY - r.top - (r.height - h) / 2) / h
    if (x < 0 || y < 0 || x > 1 || y > 1) return
    const color = await attempt(call<string>('color_at', { path: d.outfit!.path, x, y }))
    if (color && pick) change({ [pick]: color })
  }

  return (
    <main className="table">
      <aside className="side">
        <Choice label="Provider" value={d.provider} all={([['google', 'Google'], ['comfy', 'This PC'], ['openrouter', 'OpenRouter']] as const).filter(([p]) => HERS || p !== 'comfy')} set={(provider) => change({ provider, model: MODEL[provider], when: provider === 'comfy' ? 'now' : 'batch', rolls: Math.min(d.rolls, 4) })} />
        {google || here ? (
          <>
            <div className="field">
              <span className="field__name">Reference</span>
              <div className={over === 'outfit' ? 'outfit is-over' : 'outfit'} data-drop="outfit">
                {d.outfit
                  ? <><Sprite path={d.outfit.path} name={d.outfit.name} /><button className="take" aria-label="Remove reference" onClick={() => change({ outfit: null })}><Cross /></button></>
                  : <button onClick={async () => add(await pickPictures(false), 'outfit')}>Add the outfit</button>}
              </div>
            </div>
            {here ? <>
              <Choice label="Legs covered to" value={d.legs} all={LEGS} set={(legs) => change({ legs })} />
              {([['color', 'Cloth color'], ['socks', 'Sock color']] as const).filter(([k]) => (k === 'color' ? d.legs !== 'bare' : d.legs === 'all')).map(([k, name]) => <div key={k} className="field"><span className="field__name">{name}</span><div className="swatch"><i style={{ background: d[k] }} />{d.outfit ? <button onClick={() => setPick(k)}>Pick from the outfit</button> : <span>Add the outfit first</span>}</div></div>)}
            </> : <>
            <Choice label="Send" value={d.when} all={[['batch', 'Batch, half price'], ['now', 'Right away']]} set={(when) => change({ when })} />
            <Choice label="Size" value={d.size} all={[['1K', '1K'], ['2K', '2K'], ['4K', '4K']]} set={(size) => change({ size })} />
            <div className="field" role="group" aria-label="Shape"><span className="field__name">Shape</span><div className="shapes">{SHAPES.map((s) => <button key={s} aria-pressed={s === d.shape} onClick={() => change({ shape: s })}>{s || 'Auto'}</button>)}</div></div>
            {square ? <p className="hint">{PIXELS[d.size]} by {PIXELS[d.size]}, {+(PIXELS[d.size] / SIZE).toFixed(1)} pixels for each of {SIZE} dots</p> : <p className="note">Not square, so it can’t be turned into frames here. Use it for portraits and backgrounds.</p>}
            <Choice label="Background" value={d.background} all={[['green', 'Green'], ['clear', 'Transparent']]} set={(background) => change({ background })} />
            {d.background === 'green' && <Choice label="File" value={d.png ? 'png' : 'jpg'} all={[['png', 'PNG'], ['jpg', 'JPG']]} set={(f) => change({ png: f === 'png' })} />}
            <Choice label="Thinking" value={d.thinking} all={[['MINIMAL', 'Low'], ['MEDIUM', 'Medium'], ['HIGH', 'High']]} set={(thinking) => change({ thinking })} />
            </>}
          </>
        ) : <p className="note">OpenRouter’s batches only take a prompt. They can’t see your reference or your frames, so use Google for outfits.</p>}
        <Choice label={alone ? 'Pictures' : 'Rolls per frame'} value={d.rolls} all={[[1, '1'], [2, '2'], [3, '3'], [4, '4']]} set={(rolls) => change({ rolls })} />
        {!here && <label className="field"><span className="field__name">Model</span><input value={d.model} spellCheck={false} onChange={(e) => change({ model: e.target.value })} /></label>}
      </aside>

      <section className={over === 'frames' ? 'glass is-over' : 'glass'} data-drop="frames" aria-label="Frames">
        {!alone && d.frames.length > 0 && (
          <div className="glass__top"><span>{d.frames.length === 1 ? '1 frame' : `${d.frames.length} frames`}</span><button onClick={async () => add(await pickPictures(true), 'frames')}>Add</button><button onClick={() => change({ frames: [] })}>Clear</button></div>
        )}
        {!google && !here ? <p className="empty">From the prompt alone</p> : d.frames.length === 0
          ? <div className="empty"><p>Drop frames here</p><button onClick={async () => add(await pickPictures(true), 'frames')}>Choose frames</button></div>
          : <ul className="frames">{d.frames.map((f) => <li key={f.path}><Sprite path={f.path} name={f.name} /><span>{f.name}</span><button className="take" aria-label={`Remove ${f.name}`} onClick={() => change({ frames: d.frames.filter((o) => o !== f) })}><Cross /></button></li>)}</ul>}
      </section>

      <section className="ask">
        <div className="ask__text">
          <div className="ask__starts"><span className="field__name">{here ? 'Clothes' : 'Prompt'}</span>{google && starts().map(([name, text]) => <button key={name} disabled={d.prompt === text} onClick={() => change({ prompt: text })}>{name}</button>)}</div>
          {here ? <textarea key="clothes" aria-label="Clothes" value={d.clothes} spellCheck={false} placeholder="Every piece from top to bottom, with its color and how long it is. Her pose, face and hair are taken care of." onChange={(e) => change({ clothes: e.target.value })} />
          : <textarea key="prompt" aria-label="Prompt" value={d.prompt} spellCheck={false} placeholder="What should change?" onChange={(e) => change({ prompt: e.target.value })} />}
        </div>
        <div className="ask__send">
          <label className="field"><span className="field__name">Name</span><input value={d.name} placeholder="Batch" onChange={(e) => change({ name: e.target.value })} /></label>
          <p className="cost"><b>{things}</b><span>{here ? `free, about ${long}` : `about ${money}`}</span></p>
          <div className="row">
            {!here && <button disabled={wanting} onClick={async () => { const p = await attempt(call<[string, number]>('preview', { order: toOrder(d) })); if (p) setPeek(p) }}>Preview</button>}
            {hasKey ? <button className="is-main" disabled={wanting || busy} onClick={() => (here ? void send() : setAsk(true))}>{here ? 'Paint' : 'Send'}</button> : <button className="is-main" onClick={setup}>Add key</button>}
          </div>
        </div>
      </section>

      {pick && d.outfit && <Dialog wide title={pick === 'socks' ? 'Click a sock' : 'Click the cloth on her legs'} close={() => setPick(null)} foot={<><i className="swatch__now" style={{ background: d[pick] }} /><button className="is-main" onClick={() => setPick(null)}>Done</button></>}><img className="picking" src={picture(d.outfit.path)} alt={d.outfit.name} draggable={false} onClick={(e) => void sample(e)} /></Dialog>}
      {peek && <Dialog wide title={`What gets sent, ${(peek[1] / 1048576).toFixed(1)} MB`} close={() => setPeek(null)}><pre>{peek[0]}</pre></Dialog>}
      {ask && <Ask draft={d} busy={busy} close={() => setAsk(false)} send={() => void send()} />}
    </main>
  )
}
