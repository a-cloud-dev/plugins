export type Album = { id: number; owner: string; name: string }
export type NewAlbum = { owner: string; name: string }
export type Kept = { id: number; album: number; photo: number }
export type NewKept = { album: number; photo: number }
export type Photo = { id: number; person: string; file: string; version: string; name: string; media_type: string; size: number; state: string; tries: number; due: string; taken: number; width: number; height: number; seconds: number; camera: string; lens: string; exposure: string; latitude: number | null; longitude: number | null; glance: string; favourite: boolean; archived: boolean }
export type NewPhoto = { person: string; file: string; version: string; name: string; media_type: string; size: number; state: string; tries: number; due: string; taken: number; width: number; height: number; seconds: number; camera: string; lens: string; exposure: string; latitude?: number | null; longitude?: number | null; glance: string; favourite?: boolean; archived?: boolean }
export type Sight = { id: number; person: string; start: number; most: number; whole: unknown; album: number | null }
export type NewSight = { person: string; start: number; most: number; whole: unknown; album?: number | null }
export type Source = { id: number; person: string; folder: string; name: string; round: number; again: string | null; walked: boolean }
export type NewSource = { person: string; folder: string; name: string; round: number; again?: string | null; walked?: boolean }
export type Walk = { id: number; source: number; folder: string; after: string | null; round: number; due: string }
export type NewWalk = { source: number; folder: string; after?: string | null; round: number; due: string }
export type Within = { id: number; photo: number; source: number; round: number }
export type NewWithin = { photo: number; source: number; round: number }
export type Timeline = { lens: Lens; days: Array<number>; total: number; more: boolean; start: number; cells: Array<Cell>; whole: Array<number>; sources: Array<Place>; work: Work; albums: Array<AlbumRow>; album: AlbumRow | null }
export type Lens = "all" | "favourites" | "archive" | "memories" | "album"
export type Cell = { id: number; file: string; version: string; name: string; media: string; seconds: number; taken: number; favourite: boolean; glance: string }
export type Place = { id: number; name: string; walked: boolean }
export type Work = { waiting: number; odd: number; looking: boolean }
export type AlbumRow = { id: number; name: string; owner: string; mine: boolean; editable: boolean }

export type GetPath = '/' | `/albums/${string}` | `/albums/${string}/folders` | `/albums/${string}/shares` | '/archive' | '/favourites' | '/memories' | '/parties' | `/photos/${string}`
export type PostPath = '/albums' | `/albums/${string}/leave` | `/albums/${string}/pictures` | `/albums/${string}/shares` | `/albums/${string}/without` | '/favourite' | '/folders' | '/hide' | '/named' | '/range' | '/sight'
export type PutPath = `/albums/${string}`
export type DeletePath = `/albums/${string}` | `/albums/${string}/shares/${string}` | `/folders/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
