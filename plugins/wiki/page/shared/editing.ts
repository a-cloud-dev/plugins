import type { Doc, EditorHandle } from '@a-cloud/ui'
import type { Status as Saved } from './draft.ts'
import type { Fill, FrameData, Offer, Person, Picture, Status } from './types.ts'

export type EditData = {
  frame: FrameData
  id: number
  me: string
  room: number | null
  draft: { title: string; doc: Doc | null; base: number; version: number; saved_at: string | null; publish_at: string | null }
  with: Person[]
  old: { title: string; doc: Doc; updated_at: string } | null
  published: boolean
  status: Status | null
  images: Picture[]
  others: { person: string; updated_at: string }[]
  blocks: Fill[]
  offers: Offer[]
}

export type Writing = {
  title: string
  doc: Doc | null
  status: Saved
  reason: string
  savedAt: string | null
  editor: EditorHandle | undefined
  locked: boolean
  conflict: boolean
  newer: boolean
  keepMine: () => void
  takeOther: () => void
  change: (changes: { title?: string; doc?: Doc }) => void
  add: (file: string) => void
  save: () => Promise<boolean>
  complete: () => Promise<boolean>
  publish: (summary?: string, notify?: boolean) => Promise<void>
  overwrite: () => Promise<void>
  discard: () => Promise<void>
  enter: () => void
}
