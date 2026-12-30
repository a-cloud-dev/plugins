import { openPage } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import './index.tsx'
import type { FilesView, Frame, MessageView, RoomHead, RoomLine } from './generated.ts'
import { closes } from './shared/closed.ts'

const status = { emoji: '', words: '', until: null, presence: 'available' }
const room: RoomLine = { id: 'r', name: 'Festival', topic: 'Lights and boats', kind: 'group', listed: false, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, carries: false, team: null, general: false, posts: false, entering: false, hidden: false, level: '', mates: [{ name: 'Ben', presence: 'busy' }], said: '', by: '', at: null }
const frame: Frame = { me: '1', name: 'Ada', rooms: [], status, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: '@1:x.org', has_keys: true, sealed_away: false }
const head: RoomHead = { id: 'r', topic: '', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, people: 0, members: [], bookmarks: [], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const view: FilesView = { folder: null, folders: [], messages: [], sort: 'when', down: true, skip: 0, total: 0, partly: false }

const message: MessageView = { id: 'm', room: 'r', kind: 'text', person: '2', name: 'Ben', about: '', at: '2026-05-04T09:00:00Z', text: 'At nine', mine: false, edited: false, file: null, reactions: [], replies: 0, thread: null, quote: null, saved: false, pinned: false, to_me: false, level: '', origin: null, sealed: null, change: null, poll: null, cursor: 1, key: '' }

const open = (files: FilesView | null, sealing: string | null, more: Partial<RoomLine> = {}) => openPage({
  view: 'Talk',
  narrow: true,
  data: JSON.parse(JSON.stringify({ frame: { ...frame, sealing, rooms: [room] }, room: { ...room, ...more }, head, messages: [message], older: null, newer: null, at: null, panel: files && 'files', resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files, call: null, meeting: null, planned_by_me: false })),
})

async function forwarding(sealing: string | null) {
  const page = await open(null, sealing)
  await page.fire(page.find('Surface'), 'message', { type: 'wish', data: { wish: 'forward', messages: ['m'] } })
  const chooses = () => page.all('Button').find((one) => one.children.join() === 'Choose a conversation')
  return { page, chooses }
}

test('while encrypted chats are off, a phone that opens the files directly takes files', async () => {
  const page = await open(view, null)
  expect(page.all('FileField')).toHaveLength(1)
  expect(page.all('DropArea')).toHaveLength(1)
})

test('an encrypted chat takes no file here, also while they are off', async () => {
  const page = await open(view, null, { encrypted: true })
  expect(page.all('FileField')).toHaveLength(0)
})

test('nothing is forwarded before it is known which chats are encrypted', async () => {
  const off = await forwarding(null)
  expect(off.chooses()?.props.disabled).toBeFalsy()
  const on = await forwarding('@1:x.org')
  expect(on.chooses()).toBeUndefined()
  expect(JSON.stringify(on.page.all('Text').map((one) => one.children))).toContain('which chats are encrypted')
})

test('no file can be chosen before it is known that the chat is open, nor in a closed one', async () => {
  const page = await open(view, '@1:x.org')
  expect(page.all('FileField')).toHaveLength(0)
  expect(page.all('DropArea')).toHaveLength(0)
  closes(null)
  await vi.waitFor(() => expect(page.all('Button').map((one) => one.children.join())).toContain('Open chat'))
  closes([])
  await vi.waitFor(() => expect(page.all('FileField')).toHaveLength(1))
  closes(['r'])
  await vi.waitFor(() => expect(page.all('FileField')).toHaveLength(0))
})

test('what this browser knows holds, whatever the server says about the switch', async () => {
  expect((await open(view, null)).all('FileField')).toHaveLength(0)
  expect((await forwarding('@1:x.org')).chooses()).toBeDefined()
})

test('a version without the keys says so where an encrypted chat would begin', async () => {
  const says = async (sealed_away: boolean) => {
    const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ frame: { ...frame, sealing: null, sealed_away }, to: [{ id: '2', name: 'Ben' }], met: null, talk: null })) })
    return JSON.stringify(page.all('Text').map((one) => one.children))
  }
  expect(await says(true)).toContain('not available in this version')
  expect(await says(false)).not.toContain('not available in this version')
})
