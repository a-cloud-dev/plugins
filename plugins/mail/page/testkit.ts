import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import './index.tsx'

export const NOTHING = { text: [], subject: [], people: [] }
export const folder = (id: string, kind: string, name = '', unread = 0) => ({ id, kind, name, total: 4, unread })
export const frame = {
  person: '1',
  folders: [folder('1', 'inbox', '', 2), folder('2', 'archive'), folder('3', 'spam'), folder('4', 'trash'), folder('9', 'folder', 'Receipts')],
  labels: [{ id: 1, keyword: 'l-trips', name: 'Trips', colour: 'teal', hidden: false }],
  identities: [{ address: 'ada@example.org', name: 'Ada Berg', default: true }],
  signatures: [],
  prefs: { undo_seconds: 10, pane: 'none', after: 'list', reply_all: false, previews: true, layout: 'tabs', categories: ['promotions'], density: 'normal', notices: 'main', reminders: true },
  scheduled: 0,
  snoozed: 0,
  away: false,
  troubles: [],
  stuck: 0,
  on_the_way: 0,
  forwards: [],
  mailboxes: [],
  may_connect: false,
  alarm: { unsigned: [], silent: false, waiting: false },
}
export const row = (id: string, subject: string, changes: object = {}) => ({ id, message: `m${id}`, hits: [], people: ['Lena Park'], face: 'Lena Park', address: 'lena@example.com', to: false, drafts: 0, subject, preview: 'In the shed.', section: '', labels: [], count: 1, unread: true, starred: false, files: false, tiles: [], further: 0, inbox: true, muted: false, leave: null, at: '2026-12-23T08:00:00Z', until: null, submission: '', trouble: '', ...changes })
export const list = { rows: [row('5', 'Boat keys'), row('6', 'Dinner')], next: null, unsure: false }
export const doc = (text: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] })
export const lena = { name: 'Lena Park', address: 'lena@example.com' }
export const ada = { name: 'Ada Berg', address: 'ada@example.org' }
export const tom = { name: 'Tom Fischer', address: 'tom@example.net' }
export const body = { files: [], reply_to: [], bcc: [], unsubscribe: null, message_id: '<a@example.com>', invitation: null, origin: null, blocks: [{ kind: 'paragraph', spans: [{ text: 'We leave at nine.' }] }], hidden: 0, cut: false }
export const message = { id: 'm5', from: lena, to: [ada, tom], cc: [], mine: false, at: '2026-12-23T08:00:00Z', read: true, starred: false, draft: false, leaving: false, kind: 'inbox', preview: 'In the shed.', files: false, labels: [], blocked: false, twin: '', body }
export const open = { id: '5', subject: 'Boat keys', labels: [], category: 'primary', messages: [message], hidden: 0, muted: false, until: null, inbox: true, away: null, with_files: false }

export const mail = (changes: object = {}, answer?: (visit: Visit) => Reply, locale = 'en', remembered: Record<string, string> = {}) =>
  openPage({ view: 'Mail', data: JSON.parse(JSON.stringify({ frame, place: 'inbox', query: '', searched: ['harbour'], marked: NOTHING, unread: false, tabs: [], list, open: null, gone: false, kept: 0, compose: '', unanswered: [], ...changes })), visit: answer, locale, remembered })
export const found = (visits: Visit[], path: string) => visits.filter((visit) => visit.path === path && visit.method === 'post')
