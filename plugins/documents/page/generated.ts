export type Desk = { id: number; person: string; folder: string; name: string; tags: boolean }
export type NewDesk = { person: string; folder: string; name: string; tags?: boolean }
export type Document = { id: number; mark: number | null; person: string; paper: number; place: number; run: number; added: string; lost: string | null; date: string | null; sender: number | null; kind: number | null; amount: number | null; currency: string | null; number: string | null; settled: string; guessed_sender: number | null; guessed_kind: number | null; guessed_tags: unknown | null; ruled: unknown | null; passed: string | null; changed: string | null; taught: string | null; is_stale: boolean; aside: boolean; before: unknown | null }
export type NewDocument = { mark?: number | null; person: string; paper: number; place: number; run: number; added: string; lost?: string | null; date?: string | null; sender?: number | null; kind?: number | null; amount?: number | null; currency?: string | null; number?: string | null; settled: string; guessed_sender?: number | null; guessed_kind?: number | null; guessed_tags?: unknown | null; ruled?: unknown | null; passed?: string | null; changed?: string | null; taught?: string | null; is_stale?: boolean; aside?: boolean; before?: unknown | null }
export type Filing = { id: number; person: string; folder: string; name: string; pattern: string; language: string }
export type NewFiling = { person: string; folder: string; name: string; pattern: string; language: string }
export type Followed = { id: number; document: number; rule: number; at: string; is_open: boolean }
export type NewFollowed = { document: number; rule: number; at: string; is_open?: boolean }
export type Label = { id: number; mark: number | null; person: string; sort: string; name: string; folded: string; code: string | null }
export type NewLabel = { mark?: number | null; person: string; sort: string; name: string; folded: string; code?: string | null }
export type Listener = { id: number; rule: number; person: string }
export type NewListener = { rule: number; person: string }
export type Marks = { id: number; person: string; last: number }
export type NewMarks = { person: string; last: number }
export type Paper = { id: number; file: string; version: string; name: string; folded: string; size: number; changed: string; state: string; reason: string | null; turn: number; due: string; tries: number; pages: number; print: string | null; picture: string | null; day: string | null; facts: unknown | null; traits: unknown | null; told: number; wordless: boolean }
export type NewPaper = { file: string; version: string; name: string; folded: string; size: number; changed: string; state: string; reason?: string | null; turn: number; due: string; tries: number; pages: number; print?: string | null; picture?: string | null; day?: string | null; facts?: unknown | null; traits?: unknown | null; told: number; wordless?: boolean }
export type Place = { id: number; source: number; person: string; folder: string; parent: string | null; name: string; run: number; listed: number; after: string | null; mixed: boolean; checked: string; others: number }
export type NewPlace = { source: number; person: string; folder: string; parent?: string | null; name: string; run: number; listed: number; after?: string | null; mixed?: boolean; checked: string; others: number }
export type Rule = { id: number; person: string; sender: number | null; words: string; kind: number | null; tag: number | null; moment: string; base: string; days: number; is_kind: number | null; has_tag: number | null; place: number | null; names: number | null; takes: number | null; tells_me: boolean; note: string; maker: string; made: string; zone: string; looked: string | null }
export type NewRule = { person: string; sender?: number | null; words: string; kind?: number | null; tag?: number | null; moment: string; base: string; days: number; is_kind?: number | null; has_tag?: number | null; place?: number | null; names?: number | null; takes?: number | null; tells_me?: boolean; note: string; maker: string; made: string; zone: string; looked?: string | null }
export type Sheet = { id: number; paper: number; number: number; state: string; text: string; folded: string; sure: unknown | null }
export type NewSheet = { paper: number; number: number; state: string; text: string; folded: string; sure?: unknown | null }
export type Source = { id: number; person: string; folder: string; name: string; run: number; is_open: boolean; due: string; walked: string | null; since: string | null }
export type NewSource = { person: string; folder: string; name: string; run: number; is_open?: boolean; due: string; walked?: string | null; since?: string | null }
export type Tagged = { id: number; document: number; label: number }
export type NewTagged = { document: number; label: number }
export type Telling = { id: number; rule: number; document: number; made: string }
export type NewTelling = { rule: number; document: number; made: string }
export type View = { id: number; mark: number | null; person: string; name: string; wanted: unknown }
export type NewView = { mark?: number | null; person: string; name: string; wanted: unknown }
export type Pointed = { file: string; name: string }
export type Shelf = { wanted: Wanted; rows: Array<Row>; total: number; shown: number; state: State; checking: boolean; folders: Array<Folder>; senders: Array<Named>; kinds: Array<Named>; tags: Array<Named>; views: Array<Kept>; rules: Array<Workflow>; desk: Inbox | null; filing: SetUp | null }
export type Wanted = { words: string; sender: number | null; kind: number | null; class: Class | null; tag: number | null; place: number | null; from: string | null; to: string | null; show: Show | null; order: Order | null; part: number | null; one: number | null }
export type Row = { id: number; file: string; version: string; name: string; look: Look; date: string; state: string; reason: string | null; pages: number; sender: number | null; kind: number | null; tags: Array<number>; about: About; copies: number; passage: Passage | null; filing: Proposal | null }
export type State = { all: number; waiting: number; unread: number; twice: number; open: number; aside: number; looking: boolean; ordering: boolean }
export type Folder = { id: number; source: number; name: string; root: boolean }
export type Named = { id: number; name: string; code: Class | null }
export type Kept = { id: number; name: string; wanted: Wanted }
export type Workflow = { id: number; moment: Moment; base: Base; days: number; sender: number | null; words: string; is_kind: number | null; has_tag: number | null; place: number | null; names: number | null; kind: number | null; tag: number | null; takes: number | null; tells_me: boolean; people: Array<Somebody>; note: string }
export type Inbox = { name: string; place: number | null; tags: boolean; others: number }
export type SetUp = { name: string; pattern: string }
export type Class = "invoice" | "reminder" | "contract" | "notice" | "offer" | "termination" | "statement" | "payslip" | "policy" | "receipt" | "certificate" | "letter"
export type Show = "all" | "open" | "unread" | "twice" | "aside"
export type Order = "newest" | "oldest" | "name" | "added"
export type Look = "pages" | "picture" | "words"
export type About = { amount: number | null; currency: string | null; number: string | null; named: string | null; class: Class | null; maybe: Array<number>; proposed: Array<Field>; doubted: Array<Field>; checked: boolean; dated: boolean }
export type Passage = { before: string; word: string; after: string; page: number }
export type Proposal = { standing: Standing; folders: Array<string>; name: string; missing: Array<Field>; open: Array<Field> }
export type Moment = "fits" | "changed" | "day"
export type Base = "date" | "added"
export type Somebody = { id: string; name: string }
export type Field = "date" | "sender" | "kind" | "amount" | "number" | "tags"
export type Standing = "ready" | "there" | "missing" | "locked"

export type GetPath = '/' | `/documents/${string}/text` | '/filing/folder' | '/filing/tried' | '/people' | '/rules/tried' | `/told/${string}`
export type PostPath = '/aside' | '/brought' | '/confirmed' | '/desk' | '/fields' | '/filing' | '/folders' | '/reopened' | '/rules' | '/tags' | '/views'
export type PutPath = '/desk' | `/labels/${string}` | `/rules/${string}`
export type DeletePath = '/filing' | `/folders/${string}` | `/labels/${string}` | `/rules/${string}` | `/views/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
