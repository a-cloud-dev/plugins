export type Document = { id: number; person: string; paper: number; place: number; run: number; added: string; lost: string | null; date: string | null; sender: number | null; kind: number | null }
export type NewDocument = { person: string; paper: number; place: number; run: number; added: string; lost?: string | null; date?: string | null; sender?: number | null; kind?: number | null }
export type Label = { id: number; person: string; sort: string; name: string; folded: string }
export type NewLabel = { person: string; sort: string; name: string; folded: string }
export type Paper = { id: number; file: string; version: string; name: string; folded: string; size: number; changed: string; state: string; reason: string | null; turn: number; due: string; tries: number; pages: number; print: string | null; picture: string | null }
export type NewPaper = { file: string; version: string; name: string; folded: string; size: number; changed: string; state: string; reason?: string | null; turn: number; due: string; tries: number; pages: number; print?: string | null; picture?: string | null }
export type Place = { id: number; source: number; person: string; folder: string; parent: string | null; name: string; run: number; listed: number; after: string | null; mixed: boolean; checked: string }
export type NewPlace = { source: number; person: string; folder: string; parent?: string | null; name: string; run: number; listed: number; after?: string | null; mixed?: boolean; checked: string }
export type Sheet = { id: number; paper: number; number: number; state: string; text: string; folded: string; sure: unknown | null }
export type NewSheet = { paper: number; number: number; state: string; text: string; folded: string; sure?: unknown | null }
export type Source = { id: number; person: string; folder: string; name: string; run: number; is_open: boolean; due: string; walked: string | null }
export type NewSource = { person: string; folder: string; name: string; run: number; is_open?: boolean; due: string; walked?: string | null }
export type Tagged = { id: number; document: number; label: number }
export type NewTagged = { document: number; label: number }
export type View = { id: number; person: string; name: string; wanted: unknown }
export type NewView = { person: string; name: string; wanted: unknown }
export type Shelf = { wanted: Wanted; rows: Array<Row>; total: number; shown: number; state: State; checking: boolean; folders: Array<Folder>; senders: Array<Named>; kinds: Array<Named>; tags: Array<Named>; views: Array<Kept> }
export type Wanted = { words: string; sender: number | null; kind: number | null; tag: number | null; place: number | null; from: string | null; to: string | null; show: Show | null; order: Order | null; part: number | null }
export type Row = { id: number; file: string; version: string; name: string; date: string; state: string; reason: string | null; pages: number; sender: number | null; kind: number | null; tags: Array<number>; copies: number; passage: Passage | null }
export type State = { all: number; waiting: number; unread: number; twice: number; looking: boolean }
export type Folder = { id: number; source: number; name: string; root: boolean }
export type Named = { id: number; name: string }
export type Kept = { id: number; name: string; wanted: Wanted }
export type Show = "all" | "unread" | "twice"
export type Order = "newest" | "oldest" | "name" | "added"
export type Passage = { before: string; word: string; after: string; page: number }

export type GetPath = '/' | `/documents/${string}/text`
export type PostPath = '/fields' | '/folders' | '/tags' | '/views'
export type PutPath = `/labels/${string}`
export type DeletePath = `/folders/${string}` | `/labels/${string}` | `/views/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
