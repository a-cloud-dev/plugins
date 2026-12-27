import { createContext, use } from 'react'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { OpenFile } from '../core/file.ts'
import type { Saving } from '../core/saving.ts'
import type { Together } from '../core/together.ts'
import { isNarrow } from '../core/narrow.ts'
import { Store, useStore } from '../core/store.ts'
import { turned, type Fit, type Side } from './layout.ts'
import type { Allows, Box, Change, FieldKind, Goal, Hit, Look, Piece, Tool, Link } from './model.ts'
import type { Session, State } from './session.ts'
import type { Habits } from './habits.ts'
import type { Path } from './measuring.ts'
import type { PlaceKeeper } from './place.ts'
import type { OwnStamp } from './stamps.ts'
import type { RemarkKind } from './remark.ts'
import type { SignPlace } from './signing.ts'

export type Panel = 'all' | 'comment' | 'edit' | 'pages' | 'sign' | 'form' | 'combine' | 'export' | 'compress' | 'protect' | 'redact' | 'compare' | 'access' | 'press' | 'scan' | 'measure'
export type Rail = 'comments' | 'bookmarks' | 'pages' | 'attachments' | null
export type Looks = Record<'highlight' | 'underline' | 'strike' | 'draw' | 'shape' | 'text' | 'type' | 'sign' | 'measure', Look>
export type Resume = { page: number; nth: number; quiet?: boolean } | null
export type Searching = { open: boolean; words: string; exact: boolean; whole: boolean; hits: Hit[]; at: number; done: number; running: boolean; replacing: boolean; put: string; resume: Resume }
export type Signature = { strokes: [number, number][][]; wide: number; high: number } | { text: string } | null
export type Writer = { tool: Tool; page: number; box: Box; link?: Link } | null
export type Frame = {
  tool: Tool
  panel: Panel | null
  rail: Rail
  zoom: number
  fit: Fit
  side: Side
  reading: { fit: Fit; zoom: number } | null
  page: number
  looks: Looks
  size: number
  comment: { page: number; index: number } | null
  writing: RemarkKind | null
  dialog: string | null
  printing: { done: number; of: number; stop: () => void } | null
  search: Searching
  signature: Signature
  signing: SignPlace | null
  stamps: readonly OwnStamp[]
  habits: Habits
  stamp: { name: string; color: string; own?: OwnStamp | undefined }
  sheets: ReadonlySet<number>
  field: string | null
  told: string | null
  writer: Writer
  piece: Piece | null
  path: Path | null
  everywhere: boolean
  kind: FieldKind
  changes: Change[]
  change: number
}

const FIRST: Frame = {
  tool: 'select',
  panel: null,
  rail: null,
  zoom: 1,
  fit: 'width',
  side: 'one',
  reading: null,
  page: 0,
  looks: {
    highlight: { color: '#ffd84d', opacity: 1 },
    underline: { color: '#1f9d55', opacity: 1 },
    strike: { color: '#d92d20', opacity: 1 },
    draw: { color: '#1855ee', width: 2, opacity: 1 },
    shape: { color: '#d92d20', width: 2, opacity: 1, fill: null },
    text: { color: '#1d2433' },
    type: { color: '#1d2433' },
    sign: { color: '#10246b', width: 1.6 },
    measure: { color: '#d92d20', width: 1, opacity: 1 },
  },
  size: 12,
  comment: null,
  writing: null,
  dialog: null,
  printing: null,
  search: { open: false, words: '', exact: false, whole: false, hits: [], at: -1, done: 0, running: false, replacing: false, put: '', resume: null },
  signature: null,
  signing: null,
  stamps: [],
  habits: {},
  stamp: { name: 'Approved', color: '#1f9d55' },
  sheets: new Set(),
  field: null,
  told: null,
  writer: null,
  piece: null,
  path: null,
  everywhere: false,
  kind: 'text',
  changes: [],
  change: -1,
}

export type Host = {
  surface: SurfaceArea<OpenFile>
  file: OpenFile
  session: Session
  saving: Saving
  live: Together
  frame: Store<Frame>
  place: PlaceKeeper
  go: (to: { page: number; y?: number; box?: readonly number[] }) => void
  follow: (to: Goal | null) => void
  print: () => void
}

export const HostContext = createContext<Host | null>(null)

export const newFrame = (kept: Pick<Frame, 'signature' | 'stamps' | 'habits' | 'page'>, tool: Panel | null = null): Store<Frame> => new Store<Frame>({ ...FIRST, ...kept, panel: tool ?? (innerWidth >= 1100 ? 'all' : null) })

export function useHost(): Host {
  const host = use(HostContext)
  if (!host) throw new Error('no file is open')
  return host
}

export const useFrame = <Part>(pick: (frame: Frame) => Part): Part => useStore(useHost().frame, pick)
export const useSession = <Part>(pick: (state: State) => Part): Part => useStore(useHost().session.store, pick)

export function useMay(what: keyof Allows): boolean {
  const host = useHost()
  return useSession(() => mayNow(host, what))
}

export const mayNow = ({ file, session }: Host, what: keyof Allows): boolean => {
  const { state } = session.store.get().view
  return file.writable && (state?.allows[what] ?? true) && !state?.readOnly
}

export function takeTool(host: Host, tool: Tool): void {
  host.session.clear()
  host.frame.set({ tool, comment: null, writer: null, piece: null, path: null })
  if (tool !== 'select' && tool !== 'hand') void host.session.ready()
}

export function openRail(host: Host, rail: Rail): void {
  host.frame.set({ rail, ...(isNarrow() ? { panel: null } : {}) })
}

export function turnTo(host: Host, way: 1 | -1): void {
  const { page, side } = host.frame.get()
  const to = turned(side, page, way, host.session.store.get().view.pages.length - 1)
  if (to !== page) host.go({ page: to })
}

export function readIn(host: Host, reading: boolean): void {
  const now = host.frame.get()
  if (reading && !now.reading) {
    takeTool(host, 'select')
    host.frame.set({ reading: { fit: now.fit, zoom: now.zoom }, fit: 'page' })
  } else if (!reading && now.reading) host.frame.set({ reading: null, ...now.reading })
  document.querySelector<HTMLElement>('.pages')?.focus({ preventScroll: true })
}

const FIRST_TOOL: Partial<Record<Panel, Tool>> = { edit: 'content', redact: 'cover', measure: 'distance' }

const ALONE: ReadonlySet<Tool> = new Set<Tool>(['note', 'highlight', 'underline', 'strike', 'text', 'draw', 'erase', 'line', 'arrow', 'rectangle', 'oval', 'distance', 'perimeter', 'area', 'gauge'])

export function pickTool(host: Host, tool: Tool): void {
  takeTool(host, tool)
  if (isNarrow() && ALONE.has(tool)) host.frame.set({ panel: null })
}

export function openPanel(host: Host, panel: Panel | null): void {
  const own = panel ? FIRST_TOOL[panel] : undefined
  if (own || panel === 'form') void host.session.ready()
  const { tool } = host.frame.get()
  const kept = panel === null && isNarrow() && ALONE.has(tool) ? tool : 'select'
  host.frame.set({ panel, tool: own ?? kept, piece: null, path: null, field: null, comment: null, ...(isNarrow() ? { rail: null } : {}) })
}
