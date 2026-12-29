import { openPage } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import './index.tsx'
import type { FilesView, Frame, RoomHead, RoomLine } from './generated.ts'
import { closes } from './shared/closed.ts'

const status = { emoji: '', words: '', until: null, presence: 'available' }
const room: RoomLine = JSON.parse('{"id":"r","kind":"group","name":"Festival","mates":[],"unread":0}')
const frame: Frame = { me: '1', name: 'Ada', rooms: [], status, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false }
const head: RoomHead = { id: 'r', topic: '', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, members: [], bookmarks: [], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const view: FilesView = { folder: null, folders: [], messages: [], sort: 'when', down: true, skip: 0, total: 0 }

test('no file can be chosen before it is known that the chat is open, nor in a closed one', async () => {
  const page = await openPage({ view: 'Talk', data: JSON.parse(JSON.stringify({ frame, room, head, messages: [], older: null, newer: null, at: null, panel: 'files', resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: view, call: null, meeting: null, planned_by_me: false })) })
  expect(page.all('FileField')).toHaveLength(0)
  expect(page.all('DropArea')).toHaveLength(0)
  closes(null)
  await vi.waitFor(() => expect(page.all('Button').map((one) => one.children.join())).toContain('Open chat'))
  closes([])
  await vi.waitFor(() => expect(page.all('FileField')).toHaveLength(1))
  closes(['r'])
  await vi.waitFor(() => expect(page.all('FileField')).toHaveLength(0))
})
