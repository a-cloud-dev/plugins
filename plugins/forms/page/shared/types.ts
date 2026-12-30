export const KINDS = ['short', 'long', 'one', 'many', 'drop', 'scale', 'stars', 'grid', 'number', 'date', 'time', 'address', 'file', 'text', 'picture', 'section'] as const
export type Kind = (typeof KINDS)[number]

export type Choice = { id: string; text: string; places: number | null; goto: string }
export type Line = { id: string; text: string }
export type Check = { low: string; high: string; whole: boolean; like: string; mask: string; words: string }
export type When = { item: string; any: string[] }

export type Item = {
  id: string
  kind: Kind
  title: string
  hint: string
  needed: boolean
  options: Choice[]
  other: boolean
  mixed: boolean
  rows: Line[]
  many: boolean
  low: number
  high: number
  low_words: string
  high_words: string
  check: Check
  when: When
  next: string
  points: number
  right: string[]
  praise: string
  correction: string
  picture: number | null
}

export type Head = { title: string; intro: string; colour: string; picture: number | null; position: number; logo: number | null }
export type Dress = { id: number; colour: string; logo: boolean; picture: boolean; closing: string }
export type Sheets = { rev: number; head: Head; items: Item[] }
export type State = 'draft' | 'open' | 'closed'
export type FrameData = { id: number; title: string; state: State; edit: boolean; share: boolean; answers: boolean; owner: boolean }

export type Rules = {
  names: boolean
  once: boolean
  change: boolean
  from: string | null
  until: string | null
  most: number | null
  closed: string
  thanks: string
  progress: boolean
  quiz: boolean
  marks_now: boolean
  approval: boolean
}

export const NO_CHECK: Check = { low: '', high: '', whole: false, like: '', mask: '', words: '' }

export const BLANK: Item = {
  id: '',
  kind: 'short',
  title: '',
  hint: '',
  needed: false,
  options: [],
  other: false,
  mixed: false,
  rows: [],
  many: false,
  low: 1,
  high: 5,
  low_words: '',
  high_words: '',
  check: NO_CHECK,
  when: { item: '', any: [] },
  next: '',
  points: 0,
  right: [],
  praise: '',
  correction: '',
  picture: null,
}

export const isAsked = (kind: Kind): boolean => kind !== 'text' && kind !== 'picture' && kind !== 'section'
export const hasOptions = (kind: Kind): boolean => kind === 'one' || kind === 'many' || kind === 'drop'

const LETTERS = 'abcdefghijkmnpqrstuvwxyz23456789'

export const newId = (): string => Array.from({ length: 8 }, () => LETTERS[Math.floor(Math.random() * LETTERS.length)]).join('')
