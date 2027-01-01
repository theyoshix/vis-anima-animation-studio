/** Batches, and what came back lined up next to the frames it was made from. */
import { useEffect, useState } from 'react'
import { call, type Job, type JobState, type Order, type Shot } from './bridge'
import type { Coming } from './Finish'
import { Dialog, type Attempt } from './parts'
import { Sprite } from './Table'

const STATE: Record<JobState, string> = { sending: 'Sending', unsure: 'Unsure', waiting: 'Waiting', running: 'Running', done: 'Done', failed: 'Failed', cancelled: 'Cancelled', expired: 'Expired' }
const LIVE: JobState[] = ['sending', 'unsure', 'waiting', 'running']

const when = (s: number) => new Date(s * 1000).toLocaleString('en-US', { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })

/** What of a batch goes into dots: the ones that were kept, or all of them if none was. */
export function ready(job: Job): Coming {
  const some = Object.keys(job.kept).length > 0
  return { name: job.order.name.trim() || 'Batch', job: job.id, fresh: !!job.order.title || /\bnext frame\b/i.test(job.order.prompt), items: job.shots.flatMap((s) => s.files.filter((f) => !some || job.kept[s.name] === f).map((picture) => ({ name: some || job.order.rolls === 1 ? s.name : `${s.name} roll ${s.roll}`, picture, from: s.frame }))) }
}

export function Results({ jobs, shown, show, attempt, again, dots, open }: { open: (name: string) => void; dots: (c: Coming) => void; jobs: Job[]; shown: string | null; show: (id: string) => void; attempt: Attempt; again: (o: Order) => Promise<void> }) {
  const job = jobs.find((j) => j.id === shown) ?? jobs[0]
  if (!job) return <main className="results"><p className="empty">Nothing sent yet</p></main>
  return (
    <main className="results">
      <ul className="jobs" aria-label="Batches">
        {jobs.map((j) => (
          <li key={j.id}><button aria-pressed={j === job} data-state={j.state} onClick={() => show(j.id)}>
            <b>{j.order.name.trim() || 'Batch'}</b><span>{STATE[j.state]}{LIVE.includes(j.state) ? '' : `, ${j.done} of ${j.shots.length}`}</span><small>{when(j.made)}</small>
            {j.state !== 'sending' && <i style={{ width: `${(100 * j.done) / j.shots.length}%` }} />}
          </button></li>
        ))}
      </ul>
      <One key={job.id} job={job} attempt={attempt} again={again} dots={dots} open={open} />
    </main>
  )
}

function One({ job, attempt, again, dots, open }: { open: (name: string) => void; dots: (c: Coming) => void; job: Job; attempt: Attempt; again: (o: Order) => Promise<void> }) {
  const [big, setBig] = useState<{ shot: Shot; file: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const live = LIVE.includes(job.state)
  const here = job.order.provider === 'comfy'
  const left = job.shots.filter((s) => !s.files.length).length
  const rows = [...Map.groupBy(job.shots, (s) => s.name)]
  const missed = [...new Set(job.shots.filter((s) => s.error && s.frame).map((s) => s.frame!))]
  const got = job.shots.reduce((n, s) => n + s.files.length, 0)
  const some = Object.keys(job.kept).length > 0
  const due = ready(job)
  const doing = async (p: Promise<unknown>) => { setBusy(true); await attempt(p); setBusy(false) }
  const id = job.id
  return (
    <section className="one">
      <header>
        <h2>{job.order.name.trim() || 'Batch'}</h2>
        <span>{here && job.state === 'waiting' ? 'Waiting for the batch before it' : here && job.state === 'running' && !left ? 'Turning into dots' : STATE[job.state]}, {got} {got === 1 ? 'picture' : 'pictures'} back for {job.shots.length} asked{job.cost != null && `, $${job.cost.toFixed(2)}`}</span>
        <div className="row">
          {live && job.state !== 'sending' && job.order.when === 'batch' && <button disabled={busy} onClick={() => void doing(call('look', { id }))}>Check now</button>}
          {live && (job.remote || job.order.when === 'now') && <button disabled={busy} onClick={() => void doing(call('cancel', { id }))}>Cancel</button>}
          {here && !live && left > 0 && <button className="is-main" disabled={busy} onClick={() => void doing(call('go_on', { id }))}>Go on</button>}
          {!here && !live && missed.length > 0 && <button onClick={() => void again({ ...job.order, frames: missed })}>Failed ones again</button>}
          {job.dots && <button className={left ? '' : 'is-main'} onClick={() => open(job.dots!)}>Open dots</button>}
          {!live && due.items.length > 0 && (!job.dots || some) && <button onClick={() => dots(due)}>{some ? `Kept into dots` : 'Into dots'}</button>}
          <button onClick={() => void again(job.order)}>Use again</button>
          <button onClick={() => void attempt(call('open_folder', { id }))}>Open folder</button>
          {(!live || job.state === 'unsure') && <button onClick={() => void attempt(call('forget', { id }))}>Take off list</button>}
        </div>
      </header>
      {job.error && <p className="note">{job.error}</p>}
      {got > job.shots.length && <p className="note">More pictures came back than were asked for. They may all be billed.</p>}
      {live && job.checked > 0 && <p className="hint">Last checked {when(job.checked)}</p>}
      <div className="rows">
        {rows.map(([name, shots]) => (
          <div className="shots" key={name}>
            <h3>{name}</h3>
            <div>
              {shots[0]!.frame && <figure className="was"><Sprite path={shots[0]!.frame} name={`${name}, original`} /><figcaption>Original</figcaption></figure>}
              {shots.flatMap((s) => s.files.length ? s.files.map((file, i) => (
                <button key={file} className="shot" aria-pressed={job.kept[name] === file} aria-label={`${name}, roll ${s.roll}`} onClick={() => setBig({ shot: s, file })}>
                  <Sprite path={file} name="" /><span>{job.kept[name] === file ? 'Kept' : `Roll ${s.roll}${i ? ` extra ${i}` : ''}`}</span>
                </button>
              )) : [<div key={s.key} className={s.error ? 'shot is-bad' : 'shot is-blank'}><p>{s.error ?? (live ? '' : 'Nothing')}</p><span>Roll {s.roll}</span></div>])}
            </div>
          </div>
        ))}
      </div>
      {big && <Compare job={job} at={big} move={setBig} close={() => setBig(null)} keep={() => void attempt(call('choose', { id, file: big.file }))} />}
    </section>
  )
}

/** The original and one result over each other, or side by side. Arrow keys go through all of them. */
function Compare({ job, at, move, close, keep }: { job: Job; at: { shot: Shot; file: string }; move: (a: { shot: Shot; file: string }) => void; close: () => void; keep: () => void }) {
  const [flip, setFlip] = useState(false)
  const all = job.shots.flatMap((shot) => shot.files.map((file) => ({ shot, file })))
  const i = all.findIndex((a) => a.file === at.file)
  const go = (n: number) => { const to = all[(i + n + all.length) % all.length]; if (to) move(to) }
  useEffect(() => {
    const f = (e: KeyboardEvent) => { if (e.key === 'ArrowRight') go(1); if (e.key === 'ArrowLeft') go(-1) }
    addEventListener('keydown', f)
    return () => removeEventListener('keydown', f)
  })
  const kept = job.kept[at.shot.name] === at.file
  return (
    <Dialog wide title={`${at.shot.name}, roll ${at.shot.roll}`} close={close} foot={<>
      <button onClick={() => go(-1)}>Previous</button><button onClick={() => go(1)}>Next</button>
      {at.shot.frame && <button aria-pressed={flip} onClick={() => setFlip(!flip)}>Show original on top</button>}
      <button className="is-main" aria-pressed={kept} onClick={keep}>{kept ? 'Kept' : 'Keep this one'}</button>
    </>}>
      <div className="compare">
        {at.shot.frame && !flip && <figure><Sprite path={at.shot.frame} name="Original" /></figure>}
        <figure><Sprite path={at.file} name="Result" />{flip && at.shot.frame && <Sprite path={at.shot.frame} name="Original" />}</figure>
      </div>
    </Dialog>
  )
}
