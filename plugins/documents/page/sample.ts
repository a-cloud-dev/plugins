import type { OwnField, Row, Shelf } from './generated.ts'
import { NOTHING } from './screens/wanted.ts'

export const ABOUT = { amount: null, currency: null, number: null, named: null, class: null, maybe: [], proposed: [], doubted: [], checked: false, dated: true }

export const FIELDS: OwnField[] = [
  { id: 21, name: 'Cost', sort: 'number', choices: [], is_column: true },
  { id: 22, name: 'Paid', sort: 'truth', choices: [], is_column: true },
  { id: 23, name: 'Belongs to', sort: 'link', choices: [], is_column: false },
]

export const row = (id: number, more: Partial<Row> = {}): Row => ({ id, file: String(id + 100), version: 'v1', name: `Letter ${id}.pdf`, look: 'pages', date: '2026-03-01', state: 'read', reason: null, pages: 2, sender: null, kind: null, tags: [], about: ABOUT, copies: 1, passage: null, filing: null, own: [], archived: null, due: null, notes: 0, ...more })

export const shelf = (more: Partial<Shelf> = {}): Shelf => ({
  wanted: NOTHING,
  cut: false,
  rows: [row(1), row(2)],
  total: 2,
  shown: 50,
  state: { all: 2, waiting: 0, unread: 0, twice: 0, open: 0, aside: 0, due: 0, away: 0, looking: false, ordering: false },
  checking: false,
  full: false,
  outdated: null,
  reach: 'off',
  folders: [{ id: 5, source: 9, name: 'Post', root: true, reach: false }],
  senders: [{ id: 3, name: 'Hafenwerk', code: null, parent: null, colour: null, is_inbox: false }],
  kinds: [],
  tags: [{ id: 4, name: 'Tax', code: null, parent: null, colour: null, is_inbox: false }, { id: 6, name: 'House', code: null, parent: null, colour: null, is_inbox: false }],
  fields: [],
  views: [],
  rules: [],
  desk: null,
  filing: null,
  archive: null,
  ...more,
})
