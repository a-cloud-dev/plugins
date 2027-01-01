export type Habit = { id: number; person: string; kind: string; settings: string }
export type NewHabit = { person: string; kind: string; settings: string }
export type Opened = { id: number; person: string; file: string; name: string; seen: string; pinned: boolean; page: number | null; lost: string | null }
export type NewOpened = { person: string; file: string; name: string; seen: string; pinned?: boolean; page?: number | null; lost?: string | null }
export type Place = { id: number; person: string; folder: string; lost: string | null }
export type NewPlace = { person: string; folder: string; lost?: string | null }
export type Signature = { id: number; person: string; drawing: string }
export type NewSignature = { person: string; drawing: string }
export type Stamp = { id: number; person: string; name: string; picture: string; width: number; height: number; made: string }
export type NewStamp = { person: string; name: string; picture: string; width: number; height: number; made: string }
export type Editor = { file: string; name: string; version: string; size: number; page: number; writable: boolean; person: string; signature: string | null; stamps: Array<OwnStamp>; habits: Record<string, string>; added: Added | null; tool: Tool | null }
export type Start = { recent: Array<Recent>; words: string; pinned: boolean }
export type OwnStamp = { name: string; picture: string; width: number; height: number }
export type Added = { file: string; name: string }
export type Tool = "combine" | "scan"
export type Recent = { file: string; name: string; seen: string; pinned: boolean }

export type GetPath = '/' | `/edit/${string}` | `/edit/${string}/with/${string}` | '/pinned'
export type PostPath = '/bring' | `/edit/${string}/export` | `/edit/${string}/place` | `/edit/${string}/save` | `/edit/${string}/seen` | '/habits' | '/new' | '/open' | `/recent/${string}/pin` | '/signature' | '/stamps' | '/stamps/forget'
export type DeletePath = `/recent/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const remove = (path: DeletePath): DeletePath => path
