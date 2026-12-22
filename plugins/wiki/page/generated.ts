export type Attachment = { id: number; page: number; owner: string; name: string; media_type: string; size: number; blob: string; created_at: string }
export type NewAttachment = { page: number; owner: string; name: string; media_type: string; size: number; blob: string; created_at: string }
export type Comment = { id: number; page: number; parent: number | null; author: string; body: unknown; quote: string | null; resolved_at: string | null; resolved_by: string | null; created_at: string; edited_at: string | null }
export type NewComment = { page: number; parent?: number | null; author: string; body: unknown; quote?: string | null; resolved_at?: string | null; resolved_by?: string | null; created_at: string; edited_at?: string | null }
export type Draft = { id: number; page: number; person: string; title: string; doc: unknown; base_number: number; updated_at: string }
export type NewDraft = { page: number; person: string; title: string; doc: unknown; base_number: number; updated_at: string }
export type Guard = { id: number; page: number; restriction: number; kind: string }
export type NewGuard = { page: number; restriction: number; kind: string }
export type PageLabel = { id: number; page: number; label: string }
export type NewPageLabel = { page: number; label: string }
export type PageLink = { id: number; source: number; target: number }
export type NewPageLink = { source: number; target: number }
export type PageMark = { id: number; page: number; person: string; kind: string; created_at: string }
export type NewPageMark = { page: number; person: string; kind: string; created_at: string }
export type PageText = { id: number; page: number; title_words: unknown; words: unknown; body: string }
export type NewPageText = { page: number; title_words: unknown; words: unknown; body: string }
export type PageVersion = { id: number; page: number; number: number; title: string; doc: unknown; author: string; created_at: string; summary: string }
export type NewPageVersion = { page: number; number: number; title: string; doc: unknown; author: string; created_at: string; summary: string }
export type Reaction = { id: number; page: number; person: string; emoji: string }
export type NewReaction = { page: number; person: string; emoji: string }
export type Restriction = { id: number; page: number; kind: string }
export type NewRestriction = { page: number; kind: string }
export type RestrictionMember = { id: number; restriction: number; grantee_kind: string; grantee: string }
export type NewRestrictionMember = { restriction: number; grantee_kind: string; grantee: string }
export type Space = { id: number; key: string; name: string; description: string; emoji: string; colour: string; kind: string; owner: string; default_role: number | null; home_page: number | null; archived_at: string | null; created_at: string }
export type NewSpace = { key: string; name: string; description: string; emoji: string; colour: string; kind: string; owner: string; default_role?: number | null; home_page?: number | null; archived_at?: string | null; created_at: string }
export type SpaceMark = { id: number; space: number; person: string; kind: string; created_at: string }
export type NewSpaceMark = { space: number; person: string; kind: string; created_at: string }
export type Template = { id: number; space: number; owner: string; title: string; emoji: string; description: string; doc: unknown; created_at: string }
export type NewTemplate = { space: number; owner: string; title: string; emoji: string; description: string; doc: unknown; created_at: string }
export type Visit = { id: number; page: number; person: string; visited_at: string; visits: number }
export type NewVisit = { page: number; person: string; visited_at: string; visits: number }
export type WikiPage = { id: number; space: number; parent: number | null; position: number; title: string; emoji: string; cover: string; owner: string; state: string; state_at: string | null; published: number | null; excerpt: string; editor: string | null; edited_at: string | null; created_at: string }
export type NewWikiPage = { space: number; parent?: number | null; position: number; title: string; emoji: string; cover: string; owner: string; state: string; state_at?: string | null; published?: number | null; excerpt: string; editor?: string | null; edited_at?: string | null; created_at: string }
export type Word = { id: number; text: string }
export type NewWord = { text: string }

export type GetPath = '/' | '/find/pages' | '/find/people' | `/pages/${string}` | `/pages/${string}/edit` | `/pages/${string}/export` | `/pages/${string}/history` | `/pages/${string}/restrictions` | '/search' | '/spaces' | `/spaces/${string}` | `/spaces/${string}/children/${string}` | `/spaces/${string}/export` | `/spaces/${string}/pages` | `/spaces/${string}/settings` | `/spaces/${string}/templates` | `/spaces/${string}/trash`
export type PostPath = '/pages' | `/pages/${string}/attachments` | `/pages/${string}/comments` | `/pages/${string}/copy` | `/pages/${string}/move` | `/pages/${string}/publish` | `/pages/${string}/template` | `/pages/${string}/versions/${string}/restore` | '/personal' | '/spaces'
export type PutPath = `/comments/${string}` | `/comments/${string}/resolved` | `/pages/${string}/draft` | `/pages/${string}/home` | `/pages/${string}/labels` | `/pages/${string}/look` | `/pages/${string}/marks/${string}` | `/pages/${string}/reaction` | `/pages/${string}/restrictions` | `/pages/${string}/state` | `/spaces/${string}` | `/spaces/${string}/archived` | `/spaces/${string}/grants` | `/spaces/${string}/marks/${string}` | `/spaces/${string}/templates/${string}`
export type DeletePath = `/attachments/${string}` | `/comments/${string}` | `/pages/${string}` | `/pages/${string}/draft` | `/spaces/${string}` | `/spaces/${string}/templates/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
