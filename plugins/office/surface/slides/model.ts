import type { RefObject } from 'react'
import type { Words } from '../core/words.ts'
import type { Begun } from '../ui/begun.ts'
import type { Aim } from '../ui/Fold.tsx'
import type { Action } from '../ui/ribbon.ts'
import type { SlidesSession, SlidesState } from './session.ts'
import type { Outline } from './types.ts'

export type Pane = 'format' | 'selection' | 'animations' | 'comments' | 'find' | 'replace' | 'ideas' | 'accessibility' | 'spelling' | 'reuse' | 'background' | 'diagram' | 'altText'
type Mode = 'normal' | 'outline' | 'sorter' | 'reading'
export type Presenting = { from: number | null; presenter: boolean; window: boolean; preview?: boolean; rehearsal?: boolean; after?: string | null }

export type FrameState = {
  pane: Pane | null
  mode: Mode
  list: boolean
  notes: boolean
  ruler: boolean
  gridlines: boolean
  guides: boolean
  fit: boolean
  zoom: number
  tint: string
  presenting: Presenting | null
  presenterView: boolean
  effect: number | null
  cropping: boolean
  point: number | null
  reuse: { name: string; data: string } | null
  told: Words | null
  remark: Begun | null
  aim: Aim | null
}

export type Named = { id: string; label: string; options: readonly string[]; category?: string; class?: string; duration?: number }

export type Lists = {
  outline: Outline
  fonts: readonly string[]
  transitions: readonly Named[]
  animations: readonly Named[]
  effects: readonly Effect[]
  items: readonly Thing[]
  designs: Designs | null
}

export type Thing = { id: number; name: string; kind: string; placeholder?: string; text?: string; hidden?: boolean; locked?: boolean; altText?: string }

export type Designs = {
  themes: readonly { name: string; colors: readonly string[]; major: string; minor: string }[]
  colorSchemes: readonly string[]
  fontSchemes: readonly { name: string; major: string; minor: string }[]
  effectSchemes: readonly string[]
  variants: readonly unknown[]
  variant: number
}

export type Effect = { index: number; shape: number; name: string; effect: string; class: string; start: string; duration: number; delay: number; option: string | null }

export type Model = Lists & {
  session: SlidesSession
  state: SlidesState
  frame: FrameState
  readOnly: boolean
  dark: boolean
  field: RefObject<HTMLTextAreaElement | null>
  run: (action: Action) => void
  change: (part: Partial<FrameState>) => void
  tell: (words: Words) => void
  focus: () => void
}
