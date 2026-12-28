import type { Doc } from '@a-cloud/ui'

export type Role = 'view' | 'comment' | 'edit' | 'admin'
export type Person = { id: string; name: string }
export type Party = { kind: string; id: string; name: string }

export const EVERYONE: Party = { kind: 'everyone', id: '', name: '' }

export type Space = {
  id: number
  key: string
  name: string
  description: string
  emoji: string
  colour: string
  personal: boolean
  archived: boolean
  home: number | null
  role: Role
  starred: boolean
  watching: boolean
}

export type Node = { id: number; parent: number | null; title: string; emoji: string; published: boolean; children: boolean }
export type Crumb = { label: string; path: string }
export type Shortcut = { id: number; page: number | null; title: string; emoji: string; address: string | null }
export type FrameData = { spaces: Space[]; space: Space | null; page: number | null; post: boolean; tree: Node[]; crumbs: Crumb[]; shortcuts: Shortcut[] }

export type Recent = { id: number; title: string; emoji: string; space: string; space_id: number; at: string; editor: string | null; seen: number | null; version: number; summary: string }

export type SpaceHome = { description: string; changed: Recent[]; keepers: string[] }

export type Status = { text: string; colour: string }
export type TaskRow = { id: number; page: number; title: string; space: string; version: number; item: number; text: string; person: Person | null; due: string | null; done: boolean; editable: boolean }

export type AskRow = { id: number; person: string; words: string; asked_at: string; space: string | null; pages: string[] }

export type PageInfo = {
  id: number
  title: string
  emoji: string
  cover: string
  cover_at: number | null
  state: 'current' | 'archived' | 'trashed'
  published: boolean
  version: number
  owner: Person
  editor: Person | null
  with: Person[]
  edited_at: string | null
  posted_at: string | null
  role: Role
  starred: boolean
  watching: boolean
  following: boolean | null
  restricted: boolean
  draft: boolean
  news_since: number | null
  status: Status | null
  me: Person
}

export type Passage = { quote: string; block: string | null }
export type Fill = { key: string; name: string; links: { title: string; path: string; note: string }[]; doc: Doc | null; is_there: boolean }
export type Offer = { key: string; name: string }
export type Picture = { src: string; file: string }
export type Reaction = { sign: string; count: number; mine: boolean; people: string[] }
export type Attachment = { id: number; name: string; media_type: string; size: number; blob: string; picture: boolean; person: Person; created_at: string; older: OlderFile[] }
export type OlderFile = { id: number; size: number; person: Person; created_at: string }

export type Remark = {
  id: number
  parent: number | null
  author: Person
  body: Doc
  quote: string | null
  block: string | null
  resolved_by: string | null
  resolved_at: string | null
  created_at: string
  edited: boolean
  mine: boolean
  origin: string | null
  reactions: Reaction[]
}

export type Version = { number: number; title: string; author: Person; with: Person[]; created_at: string; summary: string; restored: number | null; imported: boolean; origin: string | null }
export type TransferRow = { id: number; kind: string; form: string; title: string; state: string; created_at: string }
type Change = 'same' | 'added' | 'removed'
export type LookChange = { change: 'gained' | 'lost' | 'other'; what: string; text: string }
export type DiffLine = { kind: Change | 'changed' | 'skipped'; parts: { kind: Change | 'skipped'; text: string }[]; looks: LookChange[] }
export type TemplateRow = { id: string; group: string; title: string; emoji: string; description: string; custom: number | null; shared: boolean }
export type Grant = { kind: string; id: string; name: string; role: Role }
export type FoundPage = { id: number; title: string; above: string; space: string; space_id: number }

const RANK: Record<Role, number> = { view: 0, comment: 1, edit: 2, admin: 3 }

export const reaches = (role: Role | undefined, needed: Role): boolean => role !== undefined && RANK[role] >= RANK[needed]

export const hasPersonal = (spaces: Space[]): boolean => spaces.some((space) => space.personal && space.role === 'admin')
