import type { IconName } from '@a-cloud/ui/surface'

export type ListRow = {
  id: string
  face: string
  who: string
  drafts: string
  count: number
  subject: string
  preview: string
  labels: { name: string; colour: string }[]
  unread: boolean
  starred: boolean
  files: boolean
  tiles: { key: string; name: string }[]
  further: number
  muted: boolean
  leave: boolean
  snoozed: boolean
  when: string
  full: string
  spoken: string
  section: string
}

export type Action = 'archive' | 'trash' | 'delete' | 'read' | 'snooze' | 'inbox' | 'unsnooze'

type ListWords = Record<'choose' | 'star' | 'unstar' | 'read' | 'unread' | 'muted' | 'loading' | 'leave' | Exclude<Action, 'read'>, string>

export type MenuEntry = { id: string; label: string; icon: IconName; keys?: string; danger?: boolean; group: number; for: '' | 'unread' | 'seen' | 'muted' | 'heard' | 'news' }

export type ListData = {
  order: string[]
  rows: ListRow[]
  chosen: string[]
  current: string
  led: boolean
  open: string
  stand: { id: string; top: number } | null
  marked: Sought
  more: boolean
  previews: boolean
  density: string
  sections: Record<string, string>
  acts: Action[]
  menu: MenuEntry[]
  swipe: Action | ''
  selectable: boolean
  words: ListWords
}

export type Sought = { text: string[]; subject: string[]; people: string[] }

export type Tell = (type: string, data?: string | { id: string; shift?: boolean; act?: string } | { id: string; top: number }) => void

export type Tile = { key: string; name: string; size: string; kind: string }

export type TilesData = { tiles: Tile[] }

export type ClosedLetter = { id: string; face: string; name: string; draft: string; preview: string; when: string; files: boolean; starred: boolean; spoken: string }

export type LetterHead = { face: string; name: string; address: string; when: string; to: string; open: boolean; leaving: string; starred: boolean; star: string; answer: string; leave: { word: string; link: string; how: 'page' | 'ask' | 'said' } | null }

export type LettersData = { closed: ClosedLetter[]; head: LetterHead | null; line: '' | 'above' | 'below'; marked: string[] }
