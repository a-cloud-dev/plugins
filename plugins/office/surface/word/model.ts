import type { Action } from '../ui/ribbon.ts'
import type { Begun } from '../ui/begun.ts'
import type { Edges } from '../ui/crop.ts'
import type { Ink } from './ink.ts'
import type { WordSession, WordState } from './session.ts'

export type Style = {
  id: string
  name: string
  kind: 'paragraph' | 'character' | 'table'
  quick: boolean
  hidden: boolean
  builtin: boolean
  next: string | null
  look: { font: string; size: number; bold: boolean; italic: boolean; underline: string; color: string | null; caps: boolean; smallCaps: boolean }
  lines: { align: string; before: number; after: number; lineSpacing: { rule: string; value: number } }
}

export type Pane = 'find' | 'replace' | 'comments' | 'changes' | 'spelling' | 'accessibility' | 'styles' | 'altText' | 'protect'

export type Cropping = { crop: Edges; size: readonly [width: number, height: number]; turned: boolean; flipped: readonly [across: boolean, down: boolean] }

export type FrameState = { pane: Pane | null; navigation: boolean; ruler: boolean; zoom: number; fit: 'width' | 'page' | null; white: boolean; ink: Ink; cropping: Cropping | null; before: { zoom: number; fit: FrameState['fit'] } | null; remark: Begun | null }

export type Section = {
  landscape: boolean
  pageW: number
  pageH: number
  marginTop: number
  marginBottom: number
  marginLeft: number
  marginRight: number
  gutter: number
  header: number
  footer: number
  columns: { count: number; space: number; separator: boolean }
  titlePage: boolean
  pageNumFormat: string
  pageNumStart: number | null
  valign: string
}

export type TableState = {
  align: string | null
  indent: number | null
  width: number | null
  widthPct: number | null
  columnWidth: number
  style: string | null
  wrapping: string
  look: Record<string, boolean>
  row: { height: number | null; heightRule: string; header: boolean; cantSplit: boolean } | null
}

export type Shown = { mode: string; tableGridlines: boolean }

export type Model = {
  session: WordSession
  state: WordState
  styles: readonly Style[]
  fonts: readonly string[]
  themes: readonly string[]
  frame: FrameState
  dark: boolean
  setFrame: (change: Partial<FrameState>) => void
  run: (action: Action) => void
  keep: (part: string, extension: string, bytes: Uint8Array<ArrayBuffer>) => Promise<void>
}

export const FONT_PAIRS = [
  ['Inter', 'Inter'],
  ['Source Sans 3', 'Source Sans 3'],
  ['Source Serif 4', 'Source Serif 4'],
  ['Source Serif 4', 'Source Sans 3'],
  ['Inter', 'Source Serif 4'],
] as const

export const looks = (model: Model, key: string) => () => model.state.look[key] === true

export const aligned = (model: Model, value: string) => () => (model.state.status.paragraph?.align ?? 'left') === value
