export type Album = { id: number; owner: string; name: string }
export type NewAlbum = { owner: string; name: string }
export type Apart = { id: number; one: number; other: number }
export type NewApart = { one: number; other: number }
export type Audit = { id: number; person: string; after: number; due: string }
export type NewAudit = { person: string; after: number; due: string }
export type Consent = { id: number; person: string; since: string; zone: string; last: number }
export type NewConsent = { person: string; since: string; zone: string; last: number }
export type Face = { id: number; photo: number; someone: number; left: number; top: number; width: number; height: number; traits: number[] }
export type NewFace = { photo: number; someone: number; left: number; top: number; width: number; height: number; traits: number[] }
export type Kept = { id: number; album: number; photo: number }
export type NewKept = { album: number; photo: number }
export type Looked = { id: number; photo: number; version: string; tries: number; due: string | null }
export type NewLooked = { photo: number; version: string; tries: number; due?: string | null }
export type Parted = { id: number; one: number; other: number }
export type NewParted = { one: number; other: number }
export type Photo = { id: number; person: string; file: string; version: string; name: string; media_type: string; size: number; state: string; tries: number; due: string; taken: number; width: number; height: number; seconds: number; camera: string; lens: string; exposure: string; latitude: number | null; longitude: number | null; title: string; place: string; place_de: string; words: string; glance: string; favourite: boolean; archived: boolean; single: boolean; gone: string | null; compared: boolean; print: number[]; sum: string }
export type NewPhoto = { person: string; file: string; version: string; name: string; media_type: string; size: number; state: string; tries: number; due: string; taken: number; width: number; height: number; seconds: number; camera: string; lens: string; exposure: string; latitude?: number | null; longitude?: number | null; title: string; place: string; place_de: string; words: string; glance: string; favourite?: boolean; archived?: boolean; single?: boolean; gone?: string | null; compared?: boolean; print: number[]; sum: string }
export type Sight = { id: number; person: string; view: string; touched: string; start: number; most: number; whole: unknown; album: number | null; frame: unknown | null }
export type NewSight = { person: string; view: string; touched: string; start: number; most: number; whole: unknown; album?: number | null; frame?: unknown | null }
export type Someone = { id: number; owner: string; name: string; hidden: boolean; count: number; middle: number[] }
export type NewSomeone = { owner: string; name: string; hidden?: boolean; count: number; middle: number[] }
export type Source = { id: number; person: string; folder: string; name: string; round: number; again: string | null; walked: boolean; gone: string | null; used: string | null; begun: string | null }
export type NewSource = { person: string; folder: string; name: string; round: number; again?: string | null; walked?: boolean; gone?: string | null; used?: string | null; begun?: string | null }
export type Walk = { id: number; source: number; folder: string; after: string | null; round: number; due: string }
export type NewWalk = { source: number; folder: string; after?: string | null; round: number; due: string }
export type Within = { id: number; photo: number; source: number; round: number }
export type NewWithin = { photo: number; source: number; round: number }
export type Duplicates = { groups: Array<Twins>; total: number; copies: number; waiting: number; sources: Array<Place>; albums: Array<AlbumRow>; faces: boolean }
export type Map = { frame: Frame | null; all: Frame | null; spots: Array<Spot>; towns: Array<Town>; here: number; unplaced: number; sources: Array<Place>; albums: Array<AlbumRow>; faces: boolean; view: string }
export type People = { on: boolean; every: boolean; waiting: number; nightly: boolean; people: Array<PersonRow>; alike: Alike | null; sources: Array<Place> }
export type Timeline = { lens: Lens; days: Array<number>; total: number; more: boolean; start: number; cells: Array<Cell>; whole: Array<number>; correctable: Array<number>; sources: Array<Place>; work: Work; albums: Array<AlbumRow>; album: AlbumRow | null; person: PersonRow | null; others: Array<Known>; folder: Place | null; faces: boolean; query: string; around: Around | null; view: string }
export type Twins = { exact: boolean; pictures: Array<Twin> }
export type Place = { id: number; name: string; walked: boolean; folder: string; writable: boolean; recent: boolean }
export type AlbumRow = { id: number; name: string; owner: string; mine: boolean; editable: boolean }
export type Frame = { south: number; west: number; north: number; east: number; zoom: number }
export type Spot = { photo: number; file: string; version: string; count: number; latitude: number; longitude: number; south: number; west: number; north: number; east: number }
export type Town = { english: string; german: string; latitude: number; longitude: number; size: number }
export type PersonRow = { id: number; name: string; hidden: boolean; count: number; photo: number; file: string; version: string; left: number; top: number; width: number; height: number }
export type Alike = { one: PersonRow; other: PersonRow }
export type Lens = "all" | "favourites" | "archive" | "memories" | "album" | "person" | "folder" | "search" | "area"
export type Cell = { id: number; file: string; version: string; name: string; media: string; seconds: number; taken: number; favourite: boolean; glance: string }
export type Work = { waiting: number; odd: number; looking: boolean }
export type Known = { id: number; name: string }
export type Around = { english: string; german: string }
export type Twin = { id: number; file: string; version: string; name: string; size: number; taken: number; width: number; height: number; favourite: boolean }

export type GetPath = '/' | `/albums/${string}` | `/albums/${string}/folders` | `/albums/${string}/shares` | '/archive' | '/duplicates' | '/favourites' | `/folders/${string}` | '/map' | '/map/pictures' | '/memories' | '/parties' | '/people' | '/people/everybody' | `/people/${string}` | `/photos/${string}` | '/search'
export type PostPath = '/albums' | `/albums/${string}/leave` | `/albums/${string}/pictures` | `/albums/${string}/shares` | `/albums/${string}/without` | '/duplicates/part' | '/duplicates/tidy' | '/favourite' | '/folders' | '/hide' | '/hints' | '/map' | '/named' | '/people/off' | '/people/on' | '/people/same' | `/people/${string}/hide` | `/people/${string}/join` | `/people/${string}/name` | `/people/${string}/without` | `/photos/${string}/check` | `/photos/${string}/correct` | `/photos/${string}/preview` | `/photos/${string}/store` | '/pictures' | '/range' | '/sight'
export type PutPath = `/albums/${string}`
export type DeletePath = `/albums/${string}` | `/albums/${string}/shares/${string}` | `/folders/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
