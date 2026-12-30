import type { Doc } from '@a-cloud/ui'
import type { Block } from '../../surface/mail/types.ts'
import type * as made from '../generated.ts'

type Swap<Whole, Part> = Omit<Whole, keyof Part> & Part

export type Contact = { name: string; address: string }
export type Kind = 'inbox' | 'drafts' | 'sent' | 'archive' | 'spam' | 'trash' | 'folder'
export type Folder = Swap<made.Folder, { kind: Kind }>
export type SignatureRow = Swap<made.SignatureRow, { body: Doc }>
export type TemplateRow = Swap<made.TemplateRow, { body: Doc }>
export type Frame = Swap<made.Frame, { folders: Folder[]; signatures: SignatureRow[] }>
export type Attached = made.Attached
export type Leave = made.Leave
export type Body = Swap<made.Body, { reply_to: Contact[]; bcc: Contact[]; blocks: Block[] }>
export type Message = Swap<made.Message, { from: Contact; to: Contact[]; cc: Contact[]; kind: Kind; body: Body | null }>
export type Conversation = Swap<made.Conversation, { messages: Message[]; away: Kind | null }>
export type Mail = Swap<made.Mail, { frame: Frame; open: Conversation | null }>
export type Original = Swap<made.Original, { from: Contact }>
export type Conditions = { from: string; to: string; subject: string; words: string; without: string; files: boolean; larger: number | null }
export type Actions = { archive: boolean; read: boolean; star: boolean; trash: boolean; spam: boolean; never_spam: boolean; labels: string[]; folder: string; forward: string }
export type FilterRow = Swap<made.FilterRow, { conditions: Conditions; actions: Actions }>
export type Setup = Swap<made.Setup, { frame: Frame; filters: FilterRow[]; templates: TemplateRow[] }>
export type { Absence, AccountRow, ForwardRow, ImportRow, LabelRow, Listing, MailboxRow, Prefs, Row, SubscriptionRow, Tab, Trouble } from '../generated.ts'

export type Act =
  | 'archive' | 'trash' | 'delete' | 'spam' | 'inbox' | 'read' | 'unread' | 'star' | 'unstar'
  | 'label' | 'category' | 'move' | 'mute' | 'unmute' | 'snooze' | 'unsnooze' | 'important' | 'unimportant'
export type Quote = { message: string; forward: boolean; answers: string }
export type Kept = { message: string; index: number; name: string; size: number }
export type Draft = { draft: string; line: string; from: string; to: Contact[]; cc: Contact[]; bcc: Contact[]; subject: string; body: Doc; quote: Quote; files: Kept[]; talk: string }
export type Sent = { submission: string; undo_seconds: number; send_at: string; scheduled: boolean }
export type Reply = 'yes' | 'maybe' | 'no'
export type Meeting = { title: string; start: string; end: string; whole_day: boolean; repeats: boolean; place: string; organizer: string; address: string; is_guest: boolean; answer: Reply | ''; called_off: boolean; outdated: boolean; clashes: { title: string; start: string; end: string }[] }
export type Facts = Pick<Meeting, 'title' | 'start' | 'end' | 'whole_day' | 'repeats' | 'place' | 'organizer' | 'address' | 'called_off'> & { zone: string }
export type Invitation = { missing: boolean; event: Meeting | null; facts: Facts | null }
export type Peek = { text: string; cut: boolean }
export type KeptFiles = { failed: string[]; count: number; name: string; folder: string; way: string }
export type ChosenFile = { outside: boolean; id: string; name: string; way: string }
