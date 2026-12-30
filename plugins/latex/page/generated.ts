export type Content = { id: number; project: number; digest: string; body: string }
export type NewContent = { project: number; digest: string; body: string }
export type Entry = { id: number; project: number; path: string; kind: string; body: string; blob: string | null; linked: string | null; media_type: string; size: number; changed_at: string }
export type NewEntry = { project: number; path: string; kind: string; body: string; blob?: string | null; linked?: string | null; media_type: string; size: number; changed_at: string }
export type Findable = { id: number; project: number; entry: number | null; title: string; changed_at: string; pieces: number }
export type NewFindable = { project: number; entry?: number | null; title: string; changed_at: string; pieces: number }
export type Habit = { id: number; person: string; is_rich: boolean }
export type NewHabit = { person: string; is_rich?: boolean }
export type KeptPdf = { id: number; project: number; person: string; file: string; name: string }
export type NewKeptPdf = { project: number; person: string; file: string; name: string }
export type Library = { id: number; project: number; source: string; name: string; at: string }
export type NewLibrary = { project: number; source: string; name: string; at: string }
export type Mentioned = { id: number; remark: number; person: string }
export type NewMentioned = { remark: number; person: string }
export type Mirror = { id: number; project: number; kind: string; page: string; branch: string; head: string; at: string | null }
export type NewMirror = { project: number; kind: string; page: string; branch: string; head: string; at?: string | null }
export type Mirrored = { id: number; project: number; path: string; theirs: string; ours: string; content: number | null }
export type NewMirrored = { project: number; path: string; theirs: string; ours: string; content?: number | null }
export type Project = { id: number; title: string; main: string; program: string; language: string; owner: string; created_at: string; changed_at: string; changed_by: string; trashed_at: string | null; saved: number; writers: unknown; is_template: boolean | null }
export type NewProject = { title: string; main: string; program: string; language: string; owner: string; created_at: string; changed_at: string; changed_by: string; trashed_at?: string | null; saved: number; writers: unknown; is_template?: boolean | null }
export type Remark = { id: number; project: number; entry: number | null; parent: number | null; gone_from: string | null; kind: string; author: string; body: string; put: string; quote: string; from_at: number; to_at: number; state: string; closed_by: string | null; created_at: string; changed_at: string | null }
export type NewRemark = { project: number; entry?: number | null; parent?: number | null; gone_from?: string | null; kind: string; author: string; body: string; put: string; quote: string; from_at: number; to_at: number; state: string; closed_by?: string | null; created_at: string; changed_at?: string | null }
export type Shelf = { id: number; person: string; project: number; starred: boolean; archived: boolean | null; tags: unknown | null; opened_at: string | null }
export type NewShelf = { person: string; project: number; starred?: boolean; archived?: boolean | null; tags?: unknown | null; opened_at?: string | null }
export type Stored = { id: number; blob: string }
export type NewStored = { blob: string }
export type Version = { id: number; project: number; number: number; label: string; reason: string; people: unknown; made_at: string; main: string; program: string; kept: unknown }
export type NewVersion = { project: number; number: number; label: string; reason: string; people: unknown; made_at: string; main: string; program: string; kept: unknown }
export type Wish = { id: number; project: number; person: string; at: string }
export type NewWish = { project: number; person: string; at: string }
export type Desk = { id: number; title: string; main: string; program: string; language: string; trashed: boolean; role: Role; me: string; saved: number; left_out: number; is_template: boolean; shares: boolean; unpack: number | null; fetches: boolean; has_doi: boolean; has_code: boolean; has_zotero: boolean; file: number | null; remark: number | null; kept_pdf: InFiles | null; is_rich: boolean; only_pages: boolean; past: Array<string>; entries: Array<Shown>; remarks: Array<Said>; sharing: Sharing | null }
export type Open = { file: string; name: string }
export type Projects = { query: string; has_code: boolean; projects: Array<Listed> }
export type Role = "view" | "comment" | "edit" | "owner"
export type InFiles = { file: string; name: string }
export type Shown = { id: number; path: string; kind: string; size: number; blob: string | null; linked: string | null; called: string | null }
export type Said = { id: number; entry: number; parent: number | null; kind: string; author: string; name: string; body: string; put: string; quote: string; from: number; to: number; state: string; created_at: string; edited: boolean }
export type Sharing = { owner: Named; entries: Array<Named> }
export type Listed = { id: number; title: string; owner: string; is_mine: boolean; role: Role; starred: boolean; archived: boolean; tags: Array<string>; changed_at: string; changed_by: string; trashed: boolean; is_template: boolean }
export type Named = { id: string; title: string; group: boolean; role: Role | null }

export type GetPath = '/' | `/open/${string}` | '/people' | `/projects/${string}` | `/projects/${string}/code` | `/projects/${string}/code/change` | `/projects/${string}/contents/${string}/${string}` | `/projects/${string}/doi` | `/projects/${string}/entries/${string}` | `/projects/${string}/people` | `/projects/${string}/sources` | `/projects/${string}/versions` | `/projects/${string}/versions/${string}` | `/projects/${string}/versions/${string}/changes` | `/projects/${string}/versions/${string}/text` | `/projects/${string}/zip/${string}` | `/projects/${string}/zotero`
export type PostPath = '/projects' | '/projects/code' | '/projects/from-files' | '/projects/zip' | `/projects/${string}/code/fetch` | `/projects/${string}/code/send` | `/projects/${string}/copy` | `/projects/${string}/entries` | `/projects/${string}/entries/${string}/bring` | `/projects/${string}/entries/${string}/own` | `/projects/${string}/files` | `/projects/${string}/from-files` | `/projects/${string}/keep` | `/projects/${string}/late` | `/projects/${string}/pdf` | `/projects/${string}/pictures` | `/projects/${string}/remarks` | `/projects/${string}/restore` | `/projects/${string}/save` | `/projects/${string}/versions` | `/projects/${string}/wish` | `/projects/${string}/zip/${string}` | `/projects/${string}/zotero`
export type PutPath = `/projects/${string}` | `/projects/${string}/archived` | `/projects/${string}/code` | `/projects/${string}/code/key` | `/projects/${string}/entries/${string}` | `/projects/${string}/owner` | `/projects/${string}/remarks/${string}` | `/projects/${string}/sharing` | `/projects/${string}/starred` | `/projects/${string}/tags` | `/projects/${string}/template` | `/projects/${string}/trashed` | `/projects/${string}/zotero` | '/rich'
export type DeletePath = `/projects/${string}` | `/projects/${string}/code` | `/projects/${string}/entries/${string}` | `/projects/${string}/remarks/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
