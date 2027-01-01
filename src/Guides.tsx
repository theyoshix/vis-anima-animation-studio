/** The guides in `docs` and `kit`, to read and search here. They come along in the app itself, so they're there without the files too. */
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { call } from './bridge'
import type { Attempt } from './parts'

const FILES = import.meta.glob<string>(['../docs/*.md', '!../docs/shipping.md', '../kit/docs/*.md'], { query: '?raw', import: 'default', eager: true })
const ALL: readonly (readonly [string, readonly (readonly [string, string])[]])[] = [
  ['', [['docs/start.md', 'Start here']]],
  ['Your own', [['kit/docs/mascots.md', 'Make a mascot'], ['docs/moving.md', 'Bring them to life'], ['kit/docs/pixel-mascots.md', 'A mascot for your own app']]],
  ['Lunaris', [['docs/lunaris.md', 'Lunaris'], ['kit/docs/lunaris.md', 'How Lunaris is built']]],
  ['This studio', [['docs/workflow.md', 'From an idea to an app'], ['docs/characters.md', 'Characters'], ['docs/pages.md', 'What’s in the studio'], ['docs/recipes.md', 'Recipes']]],
]
const NAMES = new Map(ALL.flatMap(([, l]) => l))

/** What a heading is called in a link. */
const slug = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').trim().replace(/ /g, '-')
const bare = (s: string) => s.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/[*`\\]/g, '')
type Block = { kind: 'h'; level: number; text: string } | { kind: 'p'; text: string } | { kind: 'quote'; text: string } | { kind: 'code'; text: string } | { kind: 'list'; items: string[]; first: number | null } | { kind: 'table'; rows: string[][] }

/** As much of Markdown as the guides use. */
export function blocks(md: string): Block[] {
  const l = md.replace(/\r/g, '').split('\n'), out: Block[] = []
  const item = /^(?:[-*]|(\d+)\.) +(.*)$/, starts = (s: string) => /^(#{1,4} |```|> ?|\|)/.test(s) || item.test(s)
  for (let i = 0; i < l.length;) {
    const s = l[i]!, h = /^(#{1,4}) (.*)$/.exec(s), m = item.exec(s)
    if (!s.trim()) i++
    else if (h) { out.push({ kind: 'h', level: h[1]!.length, text: h[2]! }); i++ }
    else if (s.startsWith('```')) { const t: string[] = []; for (i++; i < l.length && !l[i]!.startsWith('```'); i++) t.push(l[i]!); i++; out.push({ kind: 'code', text: t.join('\n') }) }
    else if (s.startsWith('|')) { const r: string[][] = []; for (; l[i]?.startsWith('|'); i++) if (!/^\|[\s|:-]+\|?$/.test(l[i]!) || !l[i]!.includes('-')) r.push(l[i]!.replace(/^\||\|\s*$/g, '').split(/(?<!\\)\|/).map((c) => c.trim())); out.push({ kind: 'table', rows: r }) }
    else if (s.startsWith('>')) { const t: string[] = []; for (; l[i]?.startsWith('>'); i++) t.push(l[i]!.replace(/^> ?/, '')); out.push({ kind: 'quote', text: t.join(' ') }) }
    else if (m) {
      const items: string[] = []
      for (; i < l.length; i++) {
        const n = item.exec(l[i]!)
        if (n && !!n[1] === !!m[1]) items.push(n[2]!)
        else if (/^\s+\S/.test(l[i]!)) items[items.length - 1] += ` ${l[i]!.trim()}`
        else break
      }
      out.push({ kind: 'list', items, first: m[1] ? Number(m[1]) : null })
    } else { const t = [s]; for (i++; i < l.length && l[i]!.trim() && !starts(l[i]!); i++) t.push(l[i]!); out.push({ kind: 'p', text: t.join(' ') }) }
  }
  return out
}

/** Where a link in `from` goes, if that's a guide. */
function target(from: string, href: string): [string, string] | null {
  const [path = '', part = ''] = href.split('#')
  if (/^\w+:/.test(href)) return null
  const at = path ? from.split('/').slice(0, -1) : from.split('/')
  for (const p of path.split('/')) if (p === '..') at.pop(); else if (p && p !== '.') at.push(p)
  const to = at.join('/')
  return NAMES.has(to) ? [to, part] : null
}

function Line({ text, from, go }: { text: string; from: string; go: (to: string, part: string) => void }): ReactNode {
  return text.split(/(`[^`]+`|\*\*.+?\*\*|\[(?:[^\]]|\](?!\())+\]\([^)]+\)|(?<![\\*\w])\*[^*\s][^*]*\*)/g).map((s, i) => {
    if (s.startsWith('`') && s.length > 2) return <code key={i}>{s.slice(1, -1)}</code>
    if (s.startsWith('**') && s.length > 4) return <b key={i}><Line text={s.slice(2, -2)} from={from} go={go} /></b>
    const a = /^\[(.+)\]\(([^)]+)\)$/.exec(s)
    if (a) { const to = target(from, a[2]!), inside = <Line text={a[1]!} from={from} go={go} />; return to ? <button key={i} className="link" onClick={() => go(...to)}>{inside}</button> : <span key={i}>{inside}</span> }
    if (i % 2 && s.startsWith('*')) return <em key={i}>{s.slice(1, -1)}</em>
    return s.replace(/\\([*|_[\]])/g, '$1')
  })
}

export function Guides({ attempt }: { attempt: Attempt }) {
  const [[at, part], setAt] = useState<[string, string]>(['docs/start.md', ''])
  const [find, setFind] = useState('')
  const [copied, setCopied] = useState(false)
  const page = useRef<HTMLElement>(null)
  const list = useMemo(() => blocks(FILES[`../${at}`] ?? ''), [at])
  useEffect(() => { const e = part && document.getElementById(`guide-${part}`); if (e) e.scrollIntoView(); else page.current?.scrollTo(0, 0) }, [at, part])
  useEffect(() => { if (!copied) return; const t = setTimeout(() => setCopied(false), 2000); return () => clearTimeout(t) }, [copied])
  const go = (to: string, p = '') => { setAt([to, p]); if (to === at && p === part && p) document.getElementById(`guide-${p}`)?.scrollIntoView() }
  /** Every section that says it, those with it in their heading first. */
  const found = useMemo(() => {
    const q = find.trim().toLowerCase()
    if (q.length < 2) return null
    const out: { file: string; head: string; top: boolean }[] = []
    for (const file of NAMES.keys()) {
      let head = '', said = false
      const done = () => { if (said) out.push({ file, head, top: head.toLowerCase().includes(q) }) }
      for (const b of blocks(FILES[`../${file}`] ?? '')) {
        if (b.kind === 'h') { done(); head = bare(b.text); said = false }
        said ||= bare(b.kind === 'list' ? b.items.join(' ') : b.kind === 'table' ? b.rows.flat().join(' ') : b.text).toLowerCase().includes(q)
      }
      done()
    }
    return out.sort((a, b) => Number(b.top) - Number(a.top))
  }, [find])
  const forAI = async () => {
    const d = await attempt(call<string>('guides', { show: false }))
    if (!d) return
    const text = `I want to make a pixel art character and bring them to life. Everything you need is in ${d}. Read ${d}\\docs\\start.md first, and follow what it says for an AI. Then ask me for a drawing or a description, and what I want to do.`
    if ((await attempt(navigator.clipboard.writeText(text).then(() => true))) === true) setCopied(true)
  }
  const line = (t: string) => <Line text={t} from={at} go={go} />
  return (
    <main className="guides">
      <aside className="side">
        <input type="text" aria-label="Search the guides" placeholder="Search" value={find} onChange={(e) => setFind(e.target.value)} />
        {found ? <ul>{found.map((f, i) => <li key={i}><button onClick={() => go(f.file, slug(f.head))}><span>{f.head}</span><small>{NAMES.get(f.file)}</small></button></li>)}{!found.length && <li className="hint">Nothing says that</li>}</ul>
          : ALL.map(([name, l]) => <section key={name}>{name && <h3>{name}</h3>}<ul>{l.map(([file, n]) => <li key={file}><button aria-pressed={file === at} onClick={() => go(file)}>{n}</button></li>)}</ul></section>)}
      </aside>
      <article ref={page} className="guide" tabIndex={-1} key={at}>
        <div className="row guide__top"><button onClick={() => void forAI()}>{copied ? 'Copied' : 'Copy for an AI'}</button><button onClick={() => void attempt(call('guides', { show: true }))}>Open folder</button></div>
        {list.map((b, i) => {
          if (b.kind === 'h') { const H = `h${Math.min(4, b.level)}` as 'h2'; return <H key={i} id={`guide-${slug(bare(b.text))}`}>{line(b.text)}</H> }
          if (b.kind === 'code') return <pre key={i}>{b.text}</pre>
          if (b.kind === 'quote') return <blockquote key={i}>{line(b.text)}</blockquote>
          if (b.kind === 'p') return <p key={i}>{line(b.text)}</p>
          if (b.kind === 'list') { const l = b.items.map((t, k) => <li key={k}>{line(t.replace(/^\[ \] /, ''))}</li>); return b.first === null ? <ul key={i}>{l}</ul> : <ol key={i} start={b.first}>{l}</ol> }
          const [head, ...rows] = b.rows
          return <table key={i}>{head!.some(Boolean) && <thead><tr>{head!.map((c, k) => <th key={k}>{line(c)}</th>)}</tr></thead>}<tbody>{rows.map((r, k) => <tr key={k}>{r.map((c, q) => <td key={q}>{line(c)}</td>)}</tr>)}</tbody></table>
        })}
      </article>
    </main>
  )
}
