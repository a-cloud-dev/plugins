export type Attached = { id: number; key: string; person: string; blob: string; name: string; looked: number }
export type NewAttached = { key: string; person: string; blob: string; name: string; looked: number }
export type Calendar = { id: number; owner: string; name: string; title: string; description: string; color: string; timezone: string; components: unknown; seq: number; forgotten: number; offered: boolean; fed: boolean }
export type NewCalendar = { owner: string; name: string; title: string; description: string; color: string; timezone: string; components: unknown; seq: number; forgotten: number; offered?: boolean; fed?: boolean }
export type Colour = { id: number; person: string; calendar: number; color: string }
export type NewColour = { person: string; calendar: number; color: string }
export type Event = { id: number; calendar: number; name: string; uid: string; kind: string; class: string; title: string; starts: number; ends: number; repeats: boolean; floats: boolean; size: number; seq: number; changed: number; rings: number; data: string; own: string; words: string; reading: number }
export type NewEvent = { calendar: number; name: string; uid: string; kind: string; class: string; title: string; starts: number; ends: number; repeats?: boolean; floats?: boolean; size: number; seq: number; changed: number; rings: number; data: string; own: string; words: string; reading: number }
export type Export = { id: number; person: string; at: number; state: unknown }
export type NewExport = { person: string; at: number; state: unknown }
export type Feed = { id: number; calendar: number; address: string; language: string; body: string; place: number; failed: string; read: number; due: number }
export type NewFeed = { calendar: number; address: string; language: string; body: string; place: number; failed: string; read: number; due: number }
export type Gone = { id: number; calendar: number; name: string; seq: number; at: number }
export type NewGone = { calendar: number; name: string; seq: number; at: number }
export type Invited = { id: number; person: string; address: string; name: string; at: number }
export type NewInvited = { person: string; address: string; name: string; at: number }
export type Listed = { id: number; person: string; calendar: number }
export type NewListed = { person: string; calendar: number }
export type Message = { id: number; person: string; name: string; method: string; uid: string; data: string; at: number }
export type NewMessage = { person: string; name: string; method: string; uid: string; data: string; at: number }
export type Orphan = { id: number; calendar: number; grantee: string }
export type NewOrphan = { calendar: number; grantee: string }
export type Preference = { id: number; person: string; settings: unknown; hidden: unknown }
export type NewPreference = { person: string; settings: unknown; hidden: unknown }
export type Reached = { id: number; person: string; addresses: unknown }
export type NewReached = { person: string; addresses: unknown }
export type Searched = { id: number; calendar: number; seq: number; event: number; gone: number; gone_name: string }
export type NewSearched = { calendar: number; seq: number; event: number; gone: number; gone_name: string }
export type Signer = { id: number; person: string; key: string }
export type NewSigner = { person: string; key: string }
export type Trash = { id: number; calendar: number; uid: string; class: string; size: number; data: string; at: number }
export type NewTrash = { calendar: number; uid: string; class: string; size: number; data: string; at: number }
export type Trusted = { id: number; person: string; uid: string; proof: string; sender: string }
export type NewTrusted = { person: string; uid: string; proof: string; sender: string }
export type Undo = { id: number; person: string; steps: unknown; mails: unknown }
export type NewUndo = { person: string; steps: unknown; mails: unknown }
export type Watch = { id: number; person: string; calendar: number; added: boolean; changed: boolean; removed: boolean; answered: boolean }
export type NewWatch = { person: string; calendar: number; added?: boolean; changed?: boolean; removed?: boolean; answered?: boolean }
export type BeginEvent = { me: unknown; calendars: Array<unknown>; settings: unknown }
export type BeginTask = { lists: Array<unknown>; settings: unknown }

export type GetPath = '/' | '/begin/event' | '/begin/names' | '/begin/task' | '/busy' | '/calendars' | `/calendars/${string}/shares` | `/calendars/${string}/watched` | '/days' | '/events' | `/exports/${string}` | '/feeds/regions' | `/files/${string}` | '/guests' | '/members' | '/offers' | '/people' | '/search' | '/tasks' | '/tasks/lists' | '/trash'
export type PostPath = '/begin/event' | '/begin/task' | '/calendars' | `/calendars/${string}/import` | `/calendars/${string}/import/part` | `/calendars/${string}/import/plan` | `/calendars/${string}/leave` | '/events' | '/events/answer' | '/events/delete' | '/events/forward' | '/events/message' | '/events/undo' | '/exports' | `/exports/${string}` | '/feeds' | `/feeds/${string}/read` | '/files' | '/files/chosen' | '/files/rows' | '/files/save' | '/import/text' | '/tasks' | '/tasks/clear' | '/tasks/delete' | '/tasks/lists' | '/tasks/unclear' | `/trash/${string}/restore`
export type PutPath = `/calendars/${string}` | `/calendars/${string}/listed` | `/calendars/${string}/shares` | `/calendars/${string}/shown` | `/calendars/${string}/watched` | '/events' | '/settings' | '/tasks' | '/tasks/place'
export type DeletePath = `/calendars/${string}` | `/calendars/${string}/shares/${string}` | '/trash' | `/trash/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
