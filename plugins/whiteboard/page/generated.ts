export type Opened = { id: number; person: string; file: string; name: string; seen: string; pinned: boolean }
export type NewOpened = { person: string; file: string; name: string; seen: string; pinned?: boolean }
export type Picture = { id: number; file: string; key: string; blob: string; sent_at: string }
export type NewPicture = { file: string; key: string; blob: string; sent_at: string }
export type Place = { id: number; person: string; folder: string }
export type NewPlace = { person: string; folder: string }
export type Editor = { file: string; name: string; version: string; writable: boolean; person: string; me: string; pictures: Array<string>; added: Added | null }
export type Start = { recent: Array<Recent>; words: string; pinned: boolean }
export type Added = { file: string; name: string }
export type Recent = { file: string; name: string; seen: string; pinned: boolean }

export type GetPath = '/' | `/edit/${string}` | `/edit/${string}/with/${string}` | '/pinned'
export type PostPath = '/bring' | `/edit/${string}/pictures` | `/edit/${string}/save` | `/edit/${string}/seen` | '/new' | '/open' | `/recent/${string}/pin`
export type DeletePath = `/recent/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const remove = (path: DeletePath): DeletePath => path
