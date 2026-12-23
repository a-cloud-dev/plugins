export type Card = { id: number; mirror: number; uid: string; etag: string; round: number; name: string; first: string; last: string; letter_first: string; letter_last: string; company: string; department: string; job: string; email: string; phone: string; city: string; starred: boolean; photo: number | null; birthday: number | null; birth_year: number | null; labels: unknown; keys: unknown; haystack: string; updated_at: string }
export type NewCard = { mirror: number; uid: string; etag: string; round: number; name: string; first: string; last: string; letter_first: string; letter_last: string; company: string; department: string; job: string; email: string; phone: string; city: string; starred?: boolean; photo?: number | null; birthday?: number | null; birth_year?: number | null; labels: unknown; keys: unknown; haystack: string; updated_at: string }
export type CardKey = { id: number; mirror: number; card: number; key: string }
export type NewCardKey = { mirror: number; card: number; key: string }
export type CardText = { id: number; card: number; data: string }
export type NewCardText = { card: number; data: string }
export type Change = { id: number; mirror: number; uid: string; name: string; kind: string; before: string | null; before_etag: string; photo: number | null; etag: string; step: string; action: string; person: string; at: string; undone: boolean }
export type NewChange = { mirror: number; uid: string; name: string; kind: string; before?: string | null; before_etag: string; photo?: number | null; etag: string; step: string; action: string; person: string; at: string; undone?: boolean }
export type Dismissed = { id: number; person: string; pair: string }
export type NewDismissed = { person: string; pair: string }
export type Export = { id: number; person: string; format: string; cards: unknown; place: number; count: number; parts: unknown; blob: string; made_at: string }
export type NewExport = { person: string; format: string; cards: unknown; place: number; count: number; parts: unknown; blob: string; made_at: string }
export type Import = { id: number; person: string; name: string; blob: string; collection: string; label: string; place: number; total: number; created: number; skipped: number; failed: unknown; step: string; done: boolean; made_at: string }
export type NewImport = { person: string; name: string; blob: string; collection: string; label: string; place: number; total: number; created: number; skipped: number; failed: unknown; step: string; done?: boolean; made_at: string }
export type Label = { id: number; person: string; name: string }
export type NewLabel = { person: string; name: string }
export type Mirror = { id: number; collection: string; view: string; token: string; complete: boolean; round: number; seen_at: string }
export type NewMirror = { collection: string; view: string; token: string; complete?: boolean; round: number; seen_at: string }
export type Photo = { id: number; hash: string; blob: string; media_type: string; made_at: string }
export type NewPhoto = { hash: string; blob: string; media_type: string; made_at: string }
export type Preference = { id: number; person: string; sort: string; columns: unknown }
export type NewPreference = { person: string; sort: string; columns: unknown }
export type Tally = { id: number; mirror: number; kind: string; name: string; place: string; count: number }
export type NewTally = { mirror: number; kind: string; name: string; place: string; count: number }
export type AddressBooks = { frame: Frame }
export type Bin = { frame: Frame; events: Events }
export type EditPerson = { frame: Frame; person: Shown | null; label: string; book: string; name: string }
export type Exchange = { frame: Frame; label: string; book: string }
export type Exported = { frame: Frame; state: State }
export type History = { frame: Frame; deeds: Deeds }
export type Importing = { frame: Frame; report: Report }
export type Merge = { frame: Frame; suggestions: Groups }
export type MergeChosen = { frame: Frame; group: Group }
export type Often = { frame: Frame; circle: Circle }
export type Others = { frame: Frame; circle: Circle }
export type People = { frame: Frame; query: unknown; found: Found }
export type Person = { frame: Frame; person: Shown }
export type Frame = { books: Array<BookRow>; labels: Array<LabelRow>; prefs: Prefs; loading: boolean; total: number; undo: Undo | null }
export type Events = { rows: Array<Event>; page: number; pages: number; total: number }
export type Shown = { id: number; version: string; book: string; book_name: string; can_write: boolean; fields: unknown; photo: boolean; updated_at: string; reference: string; damaged: boolean }
export type State = { id: number; format: string; place: number; total: number; count: number; done: boolean }
export type Deeds = { rows: Array<Deed>; page: number; pages: number; total: number }
export type Report = { id: number; name: string; book: string; label: string; place: number; total: number; created: number; skipped: number; failed: Array<string>; step: string; done: boolean }
export type Groups = { groups: Array<Group>; total: number; page: number; pages: number }
export type Group = { reason: string; shared: string; members: Array<Member>; result: unknown }
export type Circle = { known: boolean; people: Array<Mailed> }
export type Found = { rows: Array<Row>; total: number; page: number; pages: number; letters: Array<unknown> }
export type BookRow = { id: string; name: string; description: string; colour: string; role: string; owner: string; usual: boolean; count: number; shares: Array<ShareRow> }
export type LabelRow = { name: string; count: number }
export type Prefs = { sort: string; columns: Array<string> }
export type Undo = { step: string; action: string; count: number; name: string }
export type Event = { id: number; card: number | null; name: string; kind: string; action: string; who: string | null; mine: boolean; at: string; book: string; restorable: boolean }
export type Deed = { id: number; step: string; action: string; kind: string; count: number; name: string; card: number | null; who: string | null; mine: boolean; at: string; book: string; undone: boolean; writable: boolean }
export type Member = { id: number; name: string; email: string; phone: string; company: string; book: string; fields: unknown; photo: boolean }
export type Mailed = { contact: number | null; name: string; address: string; count: number; last: string }
export type Row = { id: number; name: string; company: string; job: string; email: string; phone: string; city: string; labels: Array<string>; starred: boolean; book: string; birthday: string; photo: boolean }
export type ShareRow = { id: string; kind: string; party: string; name: string; role: string }

export type GetPath = '/' | '/addresses' | '/bin' | '/books' | `/c/${string}` | `/c/${string}/edit` | `/c/${string}/history` | `/c/${string}/mail` | '/exchange' | `/export/${string}` | '/history' | `/history/${string}` | '/ids' | `/import/${string}` | '/merge' | '/merge/chosen' | '/new' | '/often' | '/others' | '/parties' | '/person'
export type PostPath = '/books' | `/books/${string}/leave` | `/books/${string}/shares` | '/c' | '/delete' | '/export' | `/export/${string}/next` | '/import' | `/import/${string}/next` | '/labels' | '/many' | '/merge' | '/merge/all' | '/merge/chosen' | '/merge/dismiss' | '/move' | '/restore' | '/restore/time' | '/undo'
export type PutPath = `/books/${string}` | `/c/${string}` | '/labels' | '/labels/apply' | '/prefs' | '/star'
export type DeletePath = '/bin' | `/books/${string}` | `/books/${string}/shares/${string}` | '/labels' | '/merge/dismiss'

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
