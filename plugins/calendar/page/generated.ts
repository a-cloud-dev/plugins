export type Mailbox = { id: number; person: string; token: string }
export type NewMailbox = { person: string; token: string }
export type Preference = { id: number; person: string; settings: unknown; hidden: unknown }
export type NewPreference = { person: string; settings: unknown; hidden: unknown }
export type Undo = { id: number; person: string; steps: unknown; mails: unknown }
export type NewUndo = { person: string; steps: unknown; mails: unknown }
export type Calendar = { me: Me; calendars: Array<unknown>; settings: unknown; asked: unknown; exported: boolean; seen: number; mailed: number }
export type Me = { id: string; name: string; addresses: Array<string>; mail: string | null }

export type GetPath = '/' | '/busy' | '/calendars' | `/calendars/${string}/export` | `/calendars/${string}/shares` | '/days' | '/events' | '/export' | '/guests' | '/people' | '/search'
export type PostPath = '/answers' | '/calendars' | `/calendars/${string}/import` | `/calendars/${string}/leave` | '/events' | '/events/answer' | '/events/delete' | '/events/undo'
export type PutPath = `/calendars/${string}` | `/calendars/${string}/shares` | `/calendars/${string}/shown` | '/events' | '/settings'
export type DeletePath = `/calendars/${string}` | `/calendars/${string}/shares/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
