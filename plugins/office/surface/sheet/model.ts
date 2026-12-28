import type { Words } from '../core/words.ts'
import type { Aim } from '../ui/Fold.tsx'
import type { Action } from '../ui/ribbon.ts'
import type { Ringed, Scene } from './draw/painter.ts'
import type { Editing } from './editing.ts'
import type { SheetSession, SheetState } from './session.ts'
import type { Writing } from './remark.ts'
import type { PageSetup } from './types.ts'

export type Pane = 'find' | 'replace' | 'comments' | 'names' | 'functions' | 'pivot' | 'rules' | 'watched' | 'spelling' | 'format' | 'accessibility' | 'altText'

export type FrameState = {
  pane: Pane | null
  bar: number
  formulaBar: boolean
  white: boolean
  painter: boolean
  menu: { x: number; y: number } | null
  filter: { col: number; row: number } | null
  list: boolean
  renaming: number | null
  arrows: Scene['arrows']
  rings: readonly Ringed[]
  writing: { id: number; sheet: number; typed: string } | null
  told: Words | null
  remark: Writing | null
  aim: Aim | null
}

type Part = Partial<FrameState>
export type Change = (part: Part | ((held: FrameState) => Part)) => void

export type Known = { name: string; english?: string; signature: string; category: string; description: string }

export type Model = {
  session: SheetSession
  state: SheetState
  editing: Editing
  functions: readonly Known[]
  recent: readonly string[]
  setup: PageSetup | null
  frame: FrameState
  dark: boolean
  readOnly: boolean
  zoom: number
  run: (action: Action) => void
  change: Change
  setZoom: (zoom: number | 'selection') => void
  ringsAt: (cells: readonly string[]) => readonly Ringed[]
  tell: (words: Words) => void
  focus: () => void
  drop: (files: readonly File[]) => void
}
