export type Ballot = { id: number; file: string; author: string; question: string; each: number; things: unknown; started_at: string; ended_at: string | null; results: unknown; people: number }
export type NewBallot = { file: string; author: string; question: string; each: number; things: unknown; started_at: string; ended_at?: string | null; results: unknown; people: number }
export type Clock = { id: number; file: string; ends_at: string | null; left_seconds: number }
export type NewClock = { file: string; ends_at?: string | null; left_seconds: number }
export type Gone = { id: number; file: string; since: string }
export type NewGone = { file: string; since: string }
export type Opened = { id: number; person: string; file: string; name: string; seen: string; pinned: boolean }
export type NewOpened = { person: string; file: string; name: string; seen: string; pinned?: boolean }
export type Picture = { id: number; file: string; key: string; blob: string; sent_at: string; spare_at: string | null }
export type NewPicture = { file: string; key: string; blob: string; sent_at: string; spare_at?: string | null }
export type Place = { id: number; person: string; folder: string }
export type NewPlace = { person: string; folder: string }
export type Reaction = { id: number; remark: number; person: string; sign: string }
export type NewReaction = { remark: number; person: string; sign: string }
export type Remark = { id: number; file: string; parent: number | null; author: string; body: unknown; spot: unknown; created_at: string; edited_at: string | null; done_at: string | null; deleted_at: string | null; deleted_by: string | null }
export type NewRemark = { file: string; parent?: number | null; author: string; body: unknown; spot: unknown; created_at: string; edited_at?: string | null; done_at?: string | null; deleted_at?: string | null; deleted_by?: string | null }
export type Vote = { id: number; ballot: number; person: string; thing: string; count: number }
export type NewVote = { ballot: number; person: string; thing: string; count: number }
export type Editor = { file: string; name: string; version: string; writable: boolean; person: string; me: string; pictures: Array<string>; added: Added | null; remarks: Array<Shown>; older: boolean; thread: number | null; voting: Voting | null; clock: Left | null; template: string | null }
export type Start = { recent: Array<Recent>; words: string; pinned: boolean }
export type Added = { file: string; name: string }
export type Shown = { id: number; parent: number | null; author: string | null; mine: boolean; body: unknown; spot: Spot; created_at: string; edited: boolean; done: boolean; reactions: Array<Given> }
export type Voting = { id: number; question: string; each: number; things: Array<string>; mine: Array<Counted>; ended: string | null; results: Array<Counted>; people: number }
export type Left = { left: number; runs: boolean }
export type Recent = { file: string; name: string; seen: string; pinned: boolean }
export type Spot = { x: number; y: number; thing: string | null; across: number; down: number }
export type Given = { sign: string; count: number; mine: boolean; people: Array<string> }
export type Counted = { thing: string; count: number }

export type GetPath = '/' | `/edit/${string}` | `/edit/${string}/as/${string}` | `/edit/${string}/talk/${string}` | `/edit/${string}/with/${string}` | '/people' | '/pinned'
export type PostPath = '/bring' | `/edit/${string}/export` | `/edit/${string}/pictures` | `/edit/${string}/remarks` | `/edit/${string}/save` | `/edit/${string}/seen` | `/edit/${string}/votings` | '/new' | '/open' | `/recent/${string}/pin` | `/remarks/${string}/back` | `/votings/${string}/end`
export type PutPath = `/edit/${string}/clock` | `/remarks/${string}` | `/remarks/${string}/done` | `/remarks/${string}/reaction` | `/votings/${string}/vote`
export type DeletePath = `/edit/${string}/clock` | `/recent/${string}` | `/remarks/${string}` | `/votings/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
