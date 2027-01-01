import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea, SurfaceMessage } from '@a-cloud/ui/surface'
import { vi } from 'vitest'
import { isRecord } from '../core/fields.ts'
import type { Entry } from '../core/given.ts'
import { Workspace } from '../core/workspace.ts'
import { Cloud } from './cloud.ts'

type Dialog = { title: string; fields?: object; errors?: object }
type Filled = { values: Record<string, string>; changed: string[] } | null
type Wanted = { role: string; main?: string; files: Record<string, string>; more?: Entry[]; blobs?: Record<string, BlobPart>; refuses?: string; answer?: (type: string, wish: Record<string, unknown>) => Json; hasDoi?: boolean; fills?: (dialog: Dialog) => Filled }

const none = () => () => undefined
const nothing = () => Promise.resolve(null)
const refused = () => Promise.reject(new Error('not on this desk'))
const newer = { preview: refused }

export async function deskOf({ role, main, files, more = [], blobs = {}, refuses = '', answer, hasDoi = false, fills = () => null }: Wanted) {
  vi.stubGlobal('document', { addEventListener: () => undefined, hidden: false })
  vi.stubGlobal('window', globalThis)
  const sent: { type: string; data: Json }[] = []
  const paths = Object.keys(files)
  const cloud = new Cloud(JSON.stringify({ files: Object.fromEntries(paths.map((path, at) => [String(at + 1), files[path]])) }), undefined, role === 'edit')
  const brought: [string, Blob][] = []
  const saved = new Map<string, Blob>()
  let hear = (_: SurfaceMessage): void => undefined
  const surface: SurfaceArea = {
    ...newer,
    data: { id: '1', title: 'Quay', main: main ?? paths[0] ?? '', program: 'pdflatex', language: 'en', role, me: 'me', isRich: false, isPages: false, hasDoi, goal: '', remarks: [], entries: [...paths.map((path, at) => ({ id: String(at + 1), path, kind: 'text', size: 1, blob: null, linked: null })), ...more] },
    theme: { dark: false, locale: 'en', tokens: {} },
    files: [],
    assets: '',
    onData: none,
    onTheme: none,
    onFiles: none,
    onMessage: (listener) => ((hear = listener), () => undefined),
    onFocus: none,
    onStay: none,
    onHold: none,
    send: (type, data = null) => {
      sent.push({ type, data })
      if (answer && isRecord(data) && typeof data.key === 'string') hear({ type: 'answer', data: { key: data.key, done: true, data: answer(type, data) } })
    },
    read: (name) => (blobs[name] === undefined ? refused() : new Blob([blobs[name]]).arrayBuffer()),
    upload: (name, content) => (name === refuses ? refused() : (brought.push([name, content]), Promise.resolve(`up-${name}`))),
    print: () => undefined,
    open: refused,
    download: (name, blob) => Promise.resolve(void (blob && saved.set(name, blob))),
    menu: nothing,
    emoji: nothing,
    dialog: (dialog: Dialog) => Promise.resolve(JSON.parse(JSON.stringify(fills(dialog)))),
    live: cloud.live,
    store: { get: refused, keys: refused, change: refused, lock: refused, beforeSignOut: refused, clear: refused },
  }
  const work = new Workspace(surface)
  await work.start()
  const told: string[] = []
  const around = { work, tell: (words: string) => void told.push(words) }
  return { cloud, work, around, sent, told, saved, brought, words: (path: string) => String(work.text(work.at(path)?.id ?? '')) }
}
