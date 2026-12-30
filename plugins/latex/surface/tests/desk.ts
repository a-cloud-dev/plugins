import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { vi } from 'vitest'
import { Workspace } from '../core/workspace.ts'
import { Cloud } from './cloud.ts'

type Wanted = { role: string; files: Record<string, string> }

const none = () => () => undefined
const nothing = () => Promise.resolve(null)
const refused = () => Promise.reject(new Error('not on this desk'))

export async function deskOf({ role, files }: Wanted) {
  vi.stubGlobal('document', { addEventListener: () => undefined, hidden: false })
  vi.stubGlobal('window', globalThis)
  const sent: { type: string; data: Json }[] = []
  const paths = Object.keys(files)
  const cloud = new Cloud(JSON.stringify({ files: Object.fromEntries(paths.map((path, at) => [String(at + 1), files[path]])) }), undefined, role === 'edit')
  const surface: SurfaceArea = {
    data: { id: '1', title: 'Quay', main: paths[0] ?? '', program: 'pdflatex', language: 'en', role, me: 'me', isRich: false, isPages: false, goal: '', remarks: [], entries: paths.map((path, at) => ({ id: String(at + 1), path, kind: 'text', size: 1, blob: null, linked: null })) },
    theme: { dark: false, locale: 'en', tokens: {} },
    files: [],
    assets: '',
    onData: none,
    onTheme: none,
    onFiles: none,
    onMessage: none,
    onFocus: none,
    onStay: none,
    onHold: none,
    send: (type, data = null) => void sent.push({ type, data }),
    read: refused,
    upload: refused,
    print: () => undefined,
    open: refused,
    download: refused,
    menu: nothing,
    emoji: nothing,
    dialog: nothing,
    live: cloud.live,
    store: { get: refused, keys: refused, change: refused, lock: refused, beforeSignOut: refused, clear: refused },
  }
  const work = new Workspace(surface)
  await work.start()
  const told: string[] = []
  const around = { work, tell: (words: string) => void told.push(words) }
  return { cloud, work, around, sent, told, words: (path: string) => String(work.text(work.at(path)?.id ?? '')) }
}
