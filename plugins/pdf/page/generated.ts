export type Opened = { id: number; person: string; file: string; name: string; seen: string; pinned: boolean }
export type NewOpened = { person: string; file: string; name: string; seen: string; pinned?: boolean }
export type Place = { id: number; person: string; folder: string }
export type NewPlace = { person: string; folder: string }
export type Editor = { file: string; name: string; version: string; size: number; writable: boolean; person: string }
export type Start = { recent: Array<Recent> }
export type Recent = { file: string; name: string; seen: string; pinned: boolean }

export type GetPath = '/' | `/edit/${string}`
export type PostPath = `/edit/${string}/copy` | `/edit/${string}/export` | `/edit/${string}/save` | `/edit/${string}/seen` | '/open' | `/recent/${string}/pin`
export type DeletePath = `/recent/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const remove = (path: DeletePath): DeletePath => path
