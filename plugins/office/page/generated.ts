export type Opened = { id: number; person: string; file: string; name: string; kind: string; seen: string; pinned: boolean; lost: string | null }
export type NewOpened = { person: string; file: string; name: string; kind: string; seen: string; pinned?: boolean; lost?: string | null }
export type Options = { id: number; person: string; kind: string; content: string }
export type NewOptions = { person: string; kind: string; content: string }
export type Place = { id: number; person: string; folder: string; lost: string | null }
export type NewPlace = { person: string; folder: string; lost?: string | null }
export type Editor = { file: string; name: string; kind: string; version: string; size: number; writable: boolean; person: string; options: string; words: string; at: string }
export type Start = { kind: string | null; recent: Array<Recent>; more: boolean; folder: Folder | null }
export type Recent = { file: string; name: string; kind: string; seen: string; pinned: boolean }
export type Folder = { id: string; name: string }

export type GetPath = '/' | '/documents' | `/edit/${string}` | `/edit/${string}/now` | '/recent' | '/sheets' | '/slides'
export type PostPath = `/edit/${string}/copy` | `/edit/${string}/export` | `/edit/${string}/save` | `/edit/${string}/seen` | '/new' | '/open' | '/options' | '/place' | `/recent/${string}/pin` | '/words'
export type DeletePath = `/recent/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const remove = (path: DeletePath): DeletePath => path
