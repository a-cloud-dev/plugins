export type ListRow = {
  id: string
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
  more: string
  muted: boolean
  snoozed: boolean
  when: string
  full: string
  spoken: string
  section: string
}

export type Action = 'archive' | 'trash' | 'delete' | 'read' | 'snooze' | 'inbox' | 'unsnooze'

type ListWords = Record<'choose' | 'star' | 'unstar' | 'read' | 'unread' | 'files' | 'muted' | 'loading' | Exclude<Action, 'read'>, string>

export type MenuEntry = { id: string; label: string; group: number; for: '' | 'unread' | 'seen' | 'muted' | 'heard' }

export type ListData = {
  order: string[]
  rows: ListRow[]
  chosen: string[]
  current: string
  open: string
  marked: string[]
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

export type Tell = (type: string, data?: string | { id: string; shift?: boolean; act?: string }) => void

export type Tile = { key: string; name: string; size: string; kind: string }

export type TilesData = { tiles: Tile[] }

export type LettersTop = { subject: string; labels: { name: string; colour: string }[]; at: string; previous: boolean; next: boolean; words: Record<'back' | 'previous' | 'next', string> }

export type ClosedLetter = { id: string; face: string; name: string; draft: string; preview: string; when: string; files: boolean; starred: boolean; spoken: string }

export type LetterHead = { face: string; name: string; address: string; when: string; to: string; open: boolean; leaving: string; starred: boolean; star: string; answer: string; leave: { word: string; link: string; how: 'page' | 'ask' | 'said' } | null }

export type LettersData = { top: LettersTop | null; closed: ClosedLetter[]; head: LetterHead | null; line: '' | 'above' | 'below'; marked: string[] }
