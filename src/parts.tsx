/** Small controls the whole window shares. */
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { picture } from './bridge'

export type Attempt = <T>(p: Promise<T>) => Promise<T | undefined>

export function Choice<T extends string | number>({ label, value, all, set }: { label: string; value: T; all: readonly (readonly [T, string])[]; set: (v: T) => void }) {
  return (
    <div className="field" role="group" aria-label={label}>
      <span className="field__name">{label}</span>
      <div className="choice">{all.map(([v, name]) => <button key={v} aria-pressed={v === value} onClick={() => set(v)}>{name}</button>)}</div>
    </div>
  )
}

/** Like Choice, but any number of them. */
export function Many<T extends string>({ label, on, all, set }: { label: string; on: Set<T>; all: readonly { id: T; name: string; off?: boolean }[]; set: (to: Set<T>) => void }) {
  const flip = (v: T) => { const s = new Set(on); if (!s.delete(v)) s.add(v); set(s) }
  return (
    <div className="field" role="group" aria-label={label}>
      <span className="field__name">{label}</span>
      <div className="row wrap">{all.map((a) => <button key={a.id} aria-pressed={on.has(a.id) && !a.off} disabled={a.off} onClick={() => flip(a.id)}>{a.name}</button>)}</div>
    </div>
  )
}

export function Dialog({ title, close, children, foot, wide }: { title: string; close: () => void; children: ReactNode; foot?: ReactNode; wide?: boolean }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => { ref.current?.showModal() }, [])
  return (
    <dialog ref={ref} className={wide ? 'dialog dialog--wide' : 'dialog'} aria-label={title} onCancel={(e) => { e.preventDefault(); close() }} onMouseDown={(e) => { if (e.target === e.currentTarget) close() }}>
      <div className="dialog__in">
        <header><h2>{title}</h2><button aria-label="Close" onClick={close}><Cross /></button></header>
        <div className="dialog__body">{children}</div>
        {foot && <footer>{foot}</footer>}
      </div>
    </dialog>
  )
}

/** What a right click offers. It closes with Escape, a click elsewhere, or when the window loses focus. */
export function Menu({ at: [x, y], label, close, all }: { at: [number, number]; label: string; close: () => void; all: { name: string; go: () => void; danger?: boolean; off?: boolean }[] }) {
  const ref = useRef<HTMLDivElement>(null)
  const [to, setTo] = useState<[number, number]>([x, y])
  useLayoutEffect(() => { const r = ref.current!.getBoundingClientRect(); setTo([Math.max(6, Math.min(x, innerWidth - r.width - 6)), Math.max(6, Math.min(y, innerHeight - r.height - 6))]) }, [x, y])
  useEffect(() => {
    const before = document.activeElement
    ref.current!.querySelector<HTMLElement>('button:not(:disabled)')?.focus()
    const away = (e: Event) => { if (!ref.current?.contains(e.target as Node)) close() }
    addEventListener('pointerdown', away, true); addEventListener('blur', close); addEventListener('resize', close); addEventListener('wheel', away, true)
    return () => { removeEventListener('pointerdown', away, true); removeEventListener('blur', close); removeEventListener('resize', close); removeEventListener('wheel', away, true); if (before instanceof HTMLElement && before.isConnected) before.focus() }
  }, [])
  const keys = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape' || e.key === 'Tab') { e.preventDefault(); return close() }
    const l = [...ref.current!.querySelectorAll<HTMLElement>('button:not(:disabled)')], i = l.indexOf(document.activeElement as HTMLElement)
    const to = { ArrowDown: i + 1, ArrowUp: i - 1 + l.length, Home: 0, End: l.length - 1 }[e.key]
    if (to !== undefined) { e.preventDefault(); l[to % l.length]?.focus() }
  }
  return <div ref={ref} className="menu" role="menu" aria-label={label} style={{ left: to[0], top: to[1] }} onKeyDown={keys} onContextMenu={(e) => e.preventDefault()}>{all.map((a) => <button key={a.name} role="menuitem" className={a.danger ? 'is-danger' : undefined} disabled={a.off} onClick={() => { close(); a.go() }}>{a.name}</button>)}</div>
}

export const Cross = () => <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" stroke="currentColor" strokeWidth="1.6" /></svg>

/** Milliseconds, taken over once it's typed: with Enter, or by going somewhere else. */
export function Time({ ms, set }: { ms: number; set: (ms: number) => void }) {
  const [t, setT] = useState(String(ms))
  useEffect(() => setT(String(ms)), [ms])
  const done = () => { const n = Math.min(60_000, Math.max(10, Math.round(Number(t)))); if (!t.trim() || !Number.isFinite(n)) return setT(String(ms)); setT(String(n)); if (n !== ms) set(n) }
  return <label className="ms"><input inputMode="numeric" value={t} onChange={(e) => setT(e.target.value)} onBlur={done} onKeyDown={(e) => { if (e.key === 'Enter') { done(); e.currentTarget.blur() } if (e.key === 'ArrowUp' || e.key === 'ArrowDown') { e.preventDefault(); const n = Math.min(60_000, Math.max(10, ms + (e.key === 'ArrowUp' ? 10 : -10))); set(n) } }} /><span>ms</span></label>
}

/** Goes through steps by their own times, and stands still while nobody is looking. */
export function useBeat(times: number[], on: boolean, slow = 1): [number, (i: number) => void] {
  const [at, setAt] = useState(0)
  const [seen, setSeen] = useState(!document.hidden && document.hasFocus())
  const i = times.length ? at % times.length : 0, ms = times[i]
  useEffect(() => {
    const f = () => setSeen(!document.hidden && document.hasFocus())
    addEventListener('focus', f); addEventListener('blur', f); document.addEventListener('visibilitychange', f)
    return () => { removeEventListener('focus', f); removeEventListener('blur', f); document.removeEventListener('visibilitychange', f) }
  }, [])
  useEffect(() => {
    if (!on || !seen || times.length < 2) return
    const t = setTimeout(() => setAt((i + 1) % times.length), ms! * slow)
    return () => clearTimeout(t)
  }, [i, ms, on, seen, slow, times.length])
  return [i, setAt]
}

/** One of several pictures. All of them are there already, so nothing flickers when it changes. */
export const Reel = ({ all, now }: { all: (string | undefined)[]; now: number }) => {
  const shown = all[now]
  return <div className="reel">{[...new Set(all.filter((p) => p !== undefined))].map((p) => <img key={p} src={picture(p)} alt="" draggable={false} style={{ visibility: p === shown ? 'visible' : 'hidden' }} />)}</div>
}
