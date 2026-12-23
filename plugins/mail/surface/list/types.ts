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
  muted: boolean
  snoozed: boolean
  when: string
  full: string
  spoken: string
  section: string
}

export type Action = 'archive' | 'trash' | 'delete' | 'read' | 'snooze' | 'inbox' | 'unsnooze'

export type ListWords = Record<'choose' | 'star' | 'unstar' | 'read' | 'unread' | 'files' | 'muted' | 'loading' | Exclude<Action, 'read'>, string>

export type ListData = {
  rows: ListRow[]
  chosen: string[]
  current: string
  open: string
  more: boolean
  previews: boolean
  density: string
  sections: Record<string, string>
  acts: Action[]
  swipe: Action | ''
  selectable: boolean
  words: ListWords
}

export type Tell = (type: string, data?: string | { id: string; shift?: boolean; act?: string }) => void

export type Tile = { key: string; name: string; size: string; kind: string }

export type TilesData = { tiles: Tile[] }
