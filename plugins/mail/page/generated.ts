export type Binned = { id: number; person: string; message: string; since: string }
export type NewBinned = { person: string; message: string; since: string }
export type Filter = { id: number; person: string; conditions: unknown; actions: unknown; enabled: boolean; made_at: string }
export type NewFilter = { person: string; conditions: unknown; actions: unknown; enabled?: boolean; made_at: string }
export type Label = { id: number; person: string; keyword: string; name: string; colour: string; hidden: boolean }
export type NewLabel = { person: string; keyword: string; name: string; colour: string; hidden?: boolean }
export type Lesson = { id: number; person: string; message: string; address: string; words: string; spam: boolean }
export type NewLesson = { person: string; message: string; address: string; words: string; spam?: boolean }
export type Mute = { id: number; person: string; thread: string; made_at: string }
export type NewMute = { person: string; thread: string; made_at: string }
export type Outgoing = { id: number; person: string; submission: string; draft: string; send_at: string; scheduled: boolean }
export type NewOutgoing = { person: string; submission: string; draft: string; send_at: string; scheduled?: boolean }
export type Preference = { id: number; person: string; undo_seconds: number; pane: string; after: string; reply_all: boolean; previews: boolean; layout: string; categories: string; density: string; binned_at: number; token: string; swept: number; index_token: string; index_place: string; indexed_all: boolean }
export type NewPreference = { person: string; undo_seconds: number; pane: string; after: string; reply_all?: boolean; previews?: boolean; layout: string; categories: string; density: string; binned_at: number; token: string; swept: number; index_token: string; index_place: string; indexed_all?: boolean }
export type Searched = { id: number; person: string; words: string }
export type NewSearched = { person: string; words: string }
export type Sender = { id: number; person: string; address: string; category: string }
export type NewSender = { person: string; address: string; category: string }
export type Shown = { id: number; person: string; message: string; part: number; blob: string; seen_at: string }
export type NewShown = { person: string; message: string; part: number; blob: string; seen_at: string }
export type Signature = { id: number; person: string; name: string; body: unknown; for_new: boolean; for_replies: boolean }
export type NewSignature = { person: string; name: string; body: unknown; for_new?: boolean; for_replies?: boolean }
export type Snooze = { id: number; person: string; thread: string; messages: unknown; subject: string; sender: string; until: string; told: boolean }
export type NewSnooze = { person: string; thread: string; messages: unknown; subject: string; sender: string; until: string; told?: boolean }
export type Subscription = { id: number; person: string; address: string; name: string; link: string; last_at: string; recent: string }
export type NewSubscription = { person: string; address: string; name: string; link: string; last_at: string; recent: string }
export type Template = { id: number; person: string; name: string; subject: string; body: unknown }
export type NewTemplate = { person: string; name: string; subject: string; body: unknown }
export type Weight = { id: number; person: string; address: string; important: boolean }
export type NewWeight = { person: string; address: string; important?: boolean }
export type Writing = { id: number; person: string; message: string; body: unknown; quote: unknown; gone_at: string | null; line: string }
export type NewWriting = { person: string; message: string; body: unknown; quote: unknown; gone_at?: string | null; line: string }
export type Mail = { frame: Frame; place: string; query: string; searched: Array<string>; marked: Array<string>; unread: boolean; tabs: Array<Tab>; list: Listing; open: Conversation | null; gone: boolean; compose: string }
export type Original = { id: string; talk: string; subject: string; message_id: string; from: Contact; at: string; text: string; cut: boolean }
export type Setup = { frame: Frame; tab: string; filters: Array<FilterRow>; absence: Absence; templates: Array<TemplateRow>; subscriptions: Array<SubscriptionRow> }
export type Frame = { person: string; folders: Array<Folder>; labels: Array<LabelRow>; identities: Array<Identity>; signatures: Array<SignatureRow>; prefs: Prefs; scheduled: number; snoozed: number; away: boolean; troubles: Array<Trouble> }
export type Tab = { name: string; unread: number }
export type Listing = { rows: Array<Row>; next: string | null }
export type Conversation = { id: string; subject: string; labels: Array<string>; category: string; messages: Array<Message>; hidden: number; muted: boolean; until: string | null; inbox: boolean; away: Kind | null; with_files: boolean }
export type Contact = { name: string; address: string }
export type FilterRow = { id: number; conditions: Conditions; actions: Actions; enabled: boolean; query: string; at_once: boolean }
export type Absence = { enabled: boolean; subject: string; text: string; start: string | null; end: string | null }
export type TemplateRow = { id: number; name: string; subject: string; body: unknown }
export type SubscriptionRow = { address: string; name: string; link: string; last_at: string; blocked: boolean; count: number }
export type Folder = { id: string; name: string; kind: Kind; total: number; unread: number }
export type LabelRow = { id: number | null; keyword: string; name: string; colour: string; hidden: boolean }
export type Identity = { address: string; name: string; default: boolean }
export type SignatureRow = { id: number; name: string; body: unknown; for_new: boolean; for_replies: boolean }
export type Prefs = { undo_seconds: number; pane: string; after: string; reply_all: boolean; previews: boolean; layout: string; categories: Array<string>; density: string }
export type Trouble = { id: number; subject: string; people: Array<string>; reason: string }
export type Row = { id: string; message: string; people: Array<string>; address: string; to: boolean; drafts: number; subject: string; preview: string; section: string; labels: Array<string>; count: number; unread: boolean; starred: boolean; files: boolean; inbox: boolean; muted: boolean; at: string; until: string | null; submission: string; trouble: string }
export type Message = { id: string; from: Contact; to: Array<Contact>; cc: Array<Contact>; mine: boolean; at: string; read: boolean; starred: boolean; draft: boolean; leaving: boolean; kind: Kind; preview: string; files: boolean; labels: Array<string>; blocked: boolean; twin: string; body: Body | null }
export type Kind = "inbox" | "drafts" | "sent" | "archive" | "spam" | "trash" | "folder"
export type Conditions = { from: string; to: string; subject: string; words: string; without: string; files: boolean; larger: number | null }
export type Actions = { archive: boolean; read: boolean; star: boolean; trash: boolean; spam: boolean; never_spam: boolean; labels: Array<string>; folder: string }
export type Body = { files: Array<Attached>; reply_to: Array<Contact>; bcc: Array<Contact>; unsubscribe: string | null; message_id: string; invitation: number | null }
export type Attached = { index: number; name: string; media_type: string; size: number; picture: boolean; readable: boolean; key: string }

export type GetPath = '/' | `/drafts/${string}` | '/invitation' | '/more' | `/original/${string}` | '/settings' | '/suggest' | '/templates'
export type PostPath = '/block' | '/cancel' | '/do' | '/drafts' | '/empty' | '/everything' | '/filters' | `/filters/${string}/apply` | '/folders' | '/index' | '/invitation' | '/keep' | '/labels' | '/peek' | '/searched' | '/send' | '/signatures' | '/templates' | '/undo'
export type PutPath = '/absence' | `/filters/${string}` | `/folders/${string}` | `/labels/${string}` | '/prefs' | `/signatures/${string}` | `/templates/${string}`
export type DeletePath = `/drafts/${string}` | `/filters/${string}` | `/folders/${string}` | `/labels/${string}` | '/searched' | `/signatures/${string}` | `/templates/${string}` | `/troubles/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
