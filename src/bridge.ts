/** Everything the window asks of the engine. In a plain browser, a pretend engine answers instead. */
import { convertFileSrc, invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open, save } from '@tauri-apps/plugin-dialog'
import { whose } from './who'

/** `comfy` is ComfyUI on this PC. */
export type Provider = 'google' | 'openrouter' | 'comfy'
/** How far down her legs the clothes go. */
export type Legs = 'bare' | 'knees' | 'covered' | 'all'
export type JobState = 'sending' | 'unsure' | 'waiting' | 'running' | 'done' | 'failed' | 'cancelled' | 'expired'

export interface Pic { path: string; name: string; width: number; height: number }

export interface Order {
  name: string
  provider: Provider
  when: 'batch' | 'now'
  model: string
  prompt: string
  outfit: string | null
  frames: string[]
  rolls: number
  size: '1K' | '2K' | '4K'
  /** Width to height, such as `3:4`. Nothing is the shape of the frame. */
  shape: string
  background: 'green' | 'clear'
  thinking: 'MINIMAL' | 'MEDIUM' | 'HIGH'
  png: boolean
  /** For this PC: the clothes in words, and the color of the cloth on her legs. */
  clothes: string
  legs: Legs
  color: string
  /** The color of the socks, when the clothes cover her feet. */
  socks: string
  /** What to call it when it's one new frame, so it isn't taken for the one it was made from. */
  title: string
  /** Whose frames it's for, such as `Lunaris/Star`. */
  at: string
}

export interface Shot { key: string; name: string; frame: string | null; roll: number; files: string[]; error: string | null }

export interface Job {
  id: string; made: number; order: Order; state: JobState; remote: string | null; folder: string; shots: Shot[]
  done: number; failed: number; error: string | null; cost: number | null; kept: Record<string, string>; checked: number
  /** What it's called on the Dots page, once the studio has put it there by itself. */
  dots: string | null
}

export interface Settings { out: string; minutes: number; theme: 'blue' | 'light'; /** No glow and no small loops. */ calm: boolean; /** Whose frames are open. */ at: string; table: unknown }

export interface Framed { key: string; name: string; optional?: boolean; look?: [string, [number, number]][] }
export interface Scene { name: string; frames: Framed[]; steps: [string, number][] }
/** One set of frames. docs/characters.md says what everything is. */
export interface FrameSet { name: string; own: string; dots: number; finish: 'lunaris' | 'general'; recipe?: [string, string]; guide?: string; optional?: string; face?: [number, number]; scenes: Scene[]; order?: string[] }
export type Words = 'she' | 'he' | 'they' | 'it'
export interface Character { name: string; words: Words | ''; sets: FrameSet[]; built: boolean }
export interface People { all: Character[]; wrong: string[]; faces: Record<string, string>; /** Plain bodies for somebody new to start from. */ poses: FrameSet | null }
/** Whose poses those are, for `guide`. */
export const POSES = '~Poses/Sitting'

const real = isTauri()
const pretend = !real && import.meta.env.DEV ? await import('./pretend') : null

/** Says whose frames it's about. Something that may ask later, when somebody else could be open, says `at` itself. */
export function call<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  const all = { at: whose(), ...args }
  return pretend ? (pretend.answer(name, all) as Promise<T>) : invoke<T>(name, all)
}

export const picture = (path: string) => (pretend ? pretend.picture(path) : convertFileSrc(path))

export function onJobs(f: () => void) {
  if (pretend) return pretend.onJobs(f)
  const off = listen('jobs', f)
  return () => void off.then((o) => o())
}

/** Files dragged over the window (`null` once they leave) and dropped on it, in CSS pixels. */
export function onDrop(over: (at: { x: number; y: number } | null) => void, drop: (paths: string[], at: { x: number; y: number }) => void) {
  if (!real) return () => {}
  const at = (p: { x: number; y: number }) => ({ x: p.x / devicePixelRatio, y: p.y / devicePixelRatio })
  const off = getCurrentWebview().onDragDropEvent(({ payload: p }) => {
    if (p.type === 'leave') over(null)
    else if (p.type === 'drop') { over(null); drop(p.paths, at(p.position)) }
    else over(at(p.position))
  })
  return () => void off.then((o) => o())
}

const kinds = [{ name: 'Pictures', extensions: ['png', 'jpg', 'jpeg', 'webp'] }]

export async function pickPictures(many: boolean): Promise<string[]> {
  if (pretend) return pretend.pick(many)
  const got = await open({ multiple: many, filters: kinds })
  return got === null ? [] : Array.isArray(got) ? got : [got]
}

/** Somebody in one file. */
export const PACK = 'animapack'
const packs = [{ name: 'Packs', extensions: [PACK] }]
export const pickPack = async () => (pretend ? 'C:\\Pretend\\Mika.animapack' : ((await open({ filters: packs })) as string | null))
export const savePack = async (name: string) => (pretend ? `C:\\Pretend\\${name}.animapack` : save({ defaultPath: `${name}.${PACK}`, filters: packs }))

export const pickFolder = async () => (pretend ? 'C:\\Pretend' : ((await open({ directory: true })) as string | null))

export const win = {
  minimize: () => real && void getCurrentWindow().minimize(),
  maximize: () => real && void getCurrentWindow().toggleMaximize(),
  close: () => real && void getCurrentWindow().close(),
}
