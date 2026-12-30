import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { linkedIn, type Chosen } from '../surface/talk/useWriting.ts'
import { writingEntries } from '../surface/talk/entries.ts'
import './index.tsx'
import type { FileView, Frame, MessageView, RoomLine } from './generated.ts'
import { nameOf, wordsOf } from './shared/carried.ts'
import { closes } from './shared/closed.ts'
import { railOf } from './shared/rail.ts'

const room: RoomLine = { id: 'r', name: 'Ben', topic: '', kind: 'direct', listed: false, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, carries: true, team: null, general: false, posts: false, entering: false, hidden: false, level: '', mates: [], said: '', by: 'Ben Ode', at: null }
const frame: Frame = { me: '1', name: 'Ada', rooms: [room], status: { emoji: '', words: '', until: null, presence: '' }, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }
const head = { id: 'r', topic: '', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, members: [], bookmarks: [], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const file: FileView = { address: '41-7', name: 'Tides.pdf', media_type: 'application/pdf', size: 900, ready: true, node: '41', way: 'https://cloud.example.com/files/search?q=Tides.pdf&open=41', hidden: false }
const unseen: FileView = { address: '42', name: '', media_type: '', size: 0, ready: false, node: '42', way: '', hidden: true }
const message = (id: string, carried: FileView): MessageView => ({ id, room: 'r', kind: 'file', person: '2', name: 'Ben Ode', about: '', at: '2026-05-04T09:00:00Z', text: '', mine: false, edited: false, file: carried, reactions: [], replies: 0, thread: null, quote: null, saved: false, pinned: false, to_me: false, level: '', origin: null, sealed: null, change: null, poll: null, cursor: 1, key: '' })
const messages = [message('seen', file), message('unseen', unseen)]
const talk = { frame, room, head, messages, older: null, newer: null, at: null, panel: null, resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: null, call: null, meeting: null, planned_by_me: false }
const open = (more: object = {}, visit?: Parameters<typeof openPage>[0]['visit']) => openPage({ view: 'Talk', data: JSON.parse(JSON.stringify({ ...talk, ...more })), ...(visit && { visit }) })
const say = (key: string) => (key === 'file.hidden' ? 'A file you cannot see' : key)
closes([])

test('a file one may not see has no name, and says so', () => {
  expect([nameOf(file, say), nameOf(unseen, say)]).toEqual(['Tides.pdf', 'A file you cannot see'])
  expect(messages.map((one) => wordsOf(one, say))).toEqual(['Tides.pdf', 'A file you cannot see'])
  expect(railOf(frame, 'chat', 'You', undefined, 'File').groups.flatMap((group) => group.rows.map((row) => row.words))).toEqual(['Ben: File'])
})

test('a chosen file is a link until a copy is wanted', () => {
  const chosen = (node: string | undefined, copied = false): Chosen => ({ key: `${node}`, name: 'x', id: null, held: null, failed: false, node, copied })
  expect(linkedIn([chosen('1'), chosen(undefined), chosen('2', true)])).toEqual({ nodes: ['1'], copies: ['2'] })
})

test('a phone finds files in the menu, an encrypted chat nowhere', () => {
  const ids = (more: object) => writingEntries({ asks: false, asPost: false, isLarge: false, level: '', ...more }, say).map((entry) => entry.id)
  expect(ids({ isNarrow: true })).toContain('files')
  expect(ids({})).not.toContain('files')
  expect(ids({ isNarrow: true, isSealed: true })).not.toContain('files')
})

test('a file chosen in Files goes to the box that asked for it', async () => {
  const page = await open({}, (asked) => (asked.path === '/files/chosen' ? { value: { id: '41', name: 'Tides.pdf', size: 900 } } : {}))
  const surface = page.all('Surface').at(-1)
  if (!surface) throw new Error('no surface')
  await page.fire(surface, 'message', { type: 'fromFiles', data: 'root' })
  const picker = page.all('FilePicker').find((one) => one.props.open)
  if (!picker) throw new Error('no picker')
  await page.fire(picker, 'choose', { id: 41, write: false })
  expect(page.surfaced).toContainEqual(expect.objectContaining({ type: 'chosen', data: { into: 'root', file: { id: '41', name: 'Tides.pdf', size: 900 } } }))
  await page.fire(surface, 'message', { type: 'share', data: [{ id: '41', name: 'Tides.pdf', size: 900 }] })
  expect(page.find('FileActions').props).toMatchObject({ node: '41', actions: ['share'] })
})

test('the list of files opens a linked file in Files and never names an unseen one', async () => {
  const files = { folder: null, folders: [], messages, sort: 'when', down: true, skip: 0, total: 2 }
  const page = await open({ files, messages: [], panel: 'files' })
  const table = page.find('Table')
  expect(JSON.stringify(table.props.rows[1])).toContain('A file you cannot see')
  await page.fire(table, 'press', 'seen')
  expect(page.find('FileLink').props).toMatchObject({ node: 41, name: 'Tides.pdf' })
})
