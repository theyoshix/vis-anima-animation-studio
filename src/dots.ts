/** What can be done with a frame of dots. A dot is there or it isn't, and only whole ones move. Nothing here changes what it's given. */
/** How many dots a frame of whoever is open is wide and high. */
export let SIZE = 200
export const setSize = (n: number) => { SIZE = n }
export type Dots = Uint8ClampedArray<ArrayBuffer>
export type Color = readonly [number, number, number]

export const empty = (): Dots => new Uint8ClampedArray(SIZE * SIZE * 4)
export const there = (d: Dots, i: number) => d[i * 4 + 3]! > 0
export const same = (a: Dots, b: Dots, i: number) => { const k = i * 4; return a[k + 3] === b[k + 3] && (a[k + 3] === 0 || (a[k] === b[k] && a[k + 1] === b[k + 1] && a[k + 2] === b[k + 2])) }

export function fromText(t: string): Dots { const s = atob(t), d = empty(); for (let i = 0; i < d.length; i++) d[i] = s.charCodeAt(i); return d }
export function toText(d: Dots) { let s = ''; for (let i = 0; i < d.length; i += 8192) s += String.fromCharCode(...d.subarray(i, i + 8192)); return btoa(s) }

/** The part of the picture that's used by any of them: left, top, width and height. */
export function used(all: Dots[]): [number, number, number, number] {
  let [l, t, r, b] = [SIZE, SIZE, -1, -1]
  for (const d of all) for (let i = 0; i < SIZE * SIZE; i++) if (there(d, i)) { const x = i % SIZE, y = Math.floor(i / SIZE); l = Math.min(l, x); r = Math.max(r, x); t = Math.min(t, y); b = Math.max(b, y) }
  return r < 0 ? [0, 0, SIZE, SIZE] : [l, t, r - l + 1, b - t + 1]
}

/** Every dot on the way from one to the other, so a quick stroke has no gaps. */
export function line(x: number, y: number, x2: number, y2: number): [number, number][] {
  const n = Math.max(Math.abs(x2 - x), Math.abs(y2 - y), 1)
  return Array.from({ length: n + 1 }, (_, i) => [Math.round(x + ((x2 - x) * i) / n), Math.round(y + ((y2 - y) * i) / n)])
}

/** Which dots are inside the outline that was drawn, its edge included. */
export function inside(points: [number, number][]): Uint8Array {
  const m = new Uint8Array(SIZE * SIZE)
  const mark = (x: number, y: number) => { if (x >= 0 && y >= 0 && x < SIZE && y < SIZE) m[y * SIZE + x] = 1 }
  for (let y = 0; y < SIZE; y++) {
    const cross: number[] = []
    points.forEach(([x1, y1], i) => { const [x2, y2] = points[(i + 1) % points.length]!; if (y1 <= y !== y2 <= y) cross.push(x1 + ((y - y1) * (x2 - x1)) / (y2 - y1)) })
    cross.sort((a, b) => a - b)
    for (let i = 0; i + 1 < cross.length; i += 2) for (let x = Math.ceil(cross[i]!); x <= cross[i + 1]!; x++) mark(x, y)
  }
  points.forEach(([x, y], i) => { const [x2, y2] = points[(i + 1) % points.length]!; for (const [a, b] of line(x, y, x2, y2)) mark(a, b) })
  return m
}

/** Dots that were picked up. `under` is what's left of the frame without them. */
export interface Lifted { under: Dots; part: Dots; dx: number; dy: number }

export function lift(d: Dots, mask: Uint8Array, copy: boolean): Lifted | null {
  const under = d.slice(), part = empty()
  let any = false
  for (let i = 0; i < mask.length; i++) if (mask[i] && there(d, i)) { any = true; part.set(d.subarray(i * 4, i * 4 + 4), i * 4); if (!copy) under.fill(0, i * 4, i * 4 + 4) }
  return any ? { under, part, dx: 0, dy: 0 } : null
}

export function put({ under, part, dx, dy }: Lifted): Dots {
  const d = under.slice()
  for (let y = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++) {
    const i = y * SIZE + x, X = x + dx, Y = y + dy
    if (there(part, i) && X >= 0 && Y >= 0 && X < SIZE && Y < SIZE) d.set(part.subarray(i * 4, i * 4 + 4), (Y * SIZE + X) * 4)
  }
  return d
}

/** The colors a frame really has, without near doubles, grouped by hue. */
export function colors(d: Dots, most = 48): Color[] {
  const n = new Map<number, number>()
  for (let i = 0; i < d.length; i += 4) if (d[i + 3]) { const k = (d[i]! << 16) | (d[i + 1]! << 8) | d[i + 2]!; n.set(k, (n.get(k) ?? 0) + 1) }
  const top: Color[] = []
  for (const [k] of [...n].sort((a, b) => b[1] - a[1])) {
    const c: Color = [k >> 16, (k >> 8) & 255, k & 255]
    if (top.every((t) => Math.hypot(t[0] - c[0], t[1] - c[1], t[2] - c[2]) >= 22)) top.push(c)
    if (top.length === most) break
  }
  const hue = ([r, g, b]: Color) => { const m = Math.max(r, g, b), q = m - Math.min(r, g, b); return q < 14 ? -1 : Math.floor(((m === r ? (g - b) / q + 6 : m === g ? (b - r) / q + 2 : (r - g) / q + 4) % 6) * 2) }
  return top.sort((a, b) => hue(a) - hue(b) || a[0] + a[1] + a[2] - b[0] - b[1] - b[2])
}

export interface Checked { half: number[]; green: number[]; loose: number[]; fresh: number[] }

/** What doesn't belong in a finished frame, by Nocturne's rules: half dots, green that was left, loose bits, and colors that weren't there before. */
export function check(d: Dots, first: Dots, known: Set<number>): Checked {
  const c: Checked = { half: [], green: [], loose: [], fresh: [] }
  const seen = new Uint8Array(SIZE * SIZE)
  for (let i = 0; i < seen.length; i++) {
    if (!there(d, i)) continue
    const k = i * 4, [r, g, b, a] = [d[k]!, d[k + 1]!, d[k + 2]!, d[k + 3]!]
    if (a < 255) c.half.push(i)
    if (g > 90 && g > 1.3 * r && g > 1.3 * b) c.green.push(i)
    if (!same(d, first, i) && !known.has((r << 16) | (g << 8) | b)) c.fresh.push(i)
    if (seen[i]) continue
    const piece = [i]
    seen[i] = 1
    for (let n = 0; n < piece.length; n++) {
      const x = piece[n]! % SIZE, y = Math.floor(piece[n]! / SIZE)
      for (let Y = Math.max(0, y - 1); Y <= Math.min(SIZE - 1, y + 1); Y++) for (let X = Math.max(0, x - 1); X <= Math.min(SIZE - 1, x + 1); X++) { const j = Y * SIZE + X; if (!seen[j] && there(d, j)) { seen[j] = 1; piece.push(j) } }
    }
    if (piece.length < 14) c.loose.push(...piece)
  }
  return c
}
