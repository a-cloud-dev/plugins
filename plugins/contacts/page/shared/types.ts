export type Labeled = { label: string; value: string }
export type Address = { label: string; street: string; extended: string; city: string; region: string; code: string; country: string }

export type Fields = {
  name: string
  prefix: string
  given: string
  middle: string
  family: string
  suffix: string
  phonetic_given: string
  phonetic_family: string
  nickname: string
  file_as: string
  company: string
  department: string
  job: string
  emails: Labeled[]
  phones: Labeled[]
  addresses: Address[]
  sites: Labeled[]
  chats: Labeled[]
  birthday: string
  dates: Labeled[]
  relations: Labeled[]
  custom: Labeled[]
  notes: string
  labels: string[]
  starred: boolean
}

type Role = 'view' | 'edit' | 'manage' | 'owner'
export type Share = { id: string; kind: 'user' | 'group' | 'everyone' | 'unknown'; party: string; name: string; role: Role | 'unknown' }
export type Book = { id: string; name: string; description: string; colour: string; role: Role; owner: string; usual: boolean; count: number; shares: Share[] }
export type Label = { name: string; count: number }
export type Prefs = { sort: 'first' | 'last'; columns: string[] }
export type Undo = { step: string; action: string; count: number; name: string }
export type FrameData = { books: Book[]; labels: Label[]; prefs: Prefs; total: number; undo: Undo | null; has_written: boolean }

export type Query = { q: string; label: string; book: string; view: string; page: number }
export type Row = {
  id: number
  name: string
  company: string
  job: string
  email: string
  phone: string
  city: string
  labels: string[]
  starred: boolean
  book: string
  birthday: string
  photo: boolean
}
export type Found = { rows: Row[]; total: number; page: number; pages: number; letters: { letter: string; page: number }[] }

export type Person = {
  id: number
  version: string
  book: string
  book_name: string
  can_write: boolean
  fields: Fields
  photo: boolean
  updated_at: string
  reference: string
  damaged: boolean
  hidden: boolean
}

export type Event = { id: number; card: number | null; name: string; kind: 'created' | 'changed' | 'removed'; action: string; who: string | null; mine: boolean; at: string; book: string; restorable: boolean }
export type Events = { rows: Event[]; page: number; pages: number; total: number }
export type Deed = { id: number; step: string; action: string; kind: Event['kind']; count: number; name: string; card: number | null; who: string | null; mine: boolean; at: string; book: string; undone: boolean; writable: boolean }
export type Deeds = { rows: Deed[]; page: number; pages: number; total: number }
export type Outcome = { restored: number; skipped: number }

export type Seen = { place: number; name: string; company: string; email: string; phone: string; state: string; like: number | null; like_name: string }
export type Report = {
  id: number
  name: string
  book: string
  book_name: string
  label: string
  begun: boolean
  looked: number
  fresh: number
  same: number
  place: number
  total: number
  created: number
  skipped: number
  failed: string[]
  step: string
  done: boolean
  undone: boolean
  alike: number
  sight: { rows: Seen[]; page: number; pages: number } | null
}

export type Member = { id: number; name: string; email: string; phone: string; company: string; book: string; fields: Fields; photo: boolean }
export type Group = { sure: boolean; reason: string; shared: string; members: Member[]; result: Fields }

export const NOTHING: Fields = {
  name: '',
  prefix: '',
  given: '',
  middle: '',
  family: '',
  suffix: '',
  phonetic_given: '',
  phonetic_family: '',
  nickname: '',
  file_as: '',
  company: '',
  department: '',
  job: '',
  emails: [],
  phones: [],
  addresses: [],
  sites: [],
  chats: [],
  birthday: '',
  dates: [],
  relations: [],
  custom: [],
  notes: '',
  labels: [],
  starred: false,
}

const WRITING: Role[] = ['edit', 'manage', 'owner']

export const canWrite = (book: Book | undefined): boolean => book !== undefined && WRITING.includes(book.role)
export const canManage = (book: Book): boolean => book.role === 'manage' || book.role === 'owner'
export const bookTitle = (book: Book): string => (book.role === 'owner' || book.owner === '' ? book.name : `${book.name} · ${book.owner}`)
export const usual = (books: Book[]): Book | undefined => books.find((book) => book.usual && book.role === 'owner') ?? books.find(canWrite)

export type Colleague = { id: string; name: string; account: string }
export type ColleagueCard = { colleague: Colleague; time_zone: string; saved: { id: number; name: string }[]; books: { id: string; name: string; is_theirs: boolean }[]; is_me: boolean }

export type Mailed = { contact: number | null; name: string; address: string; count: number; last: string; suits: { id: number; name: string } | null; photo: boolean }
export type Circle = { people: Mailed[] }
