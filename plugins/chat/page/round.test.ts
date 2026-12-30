import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { Frame, RoomLine } from './generated.ts'

const room: RoomLine = { id: 'r', name: 'Berths', topic: '', kind: 'channel', listed: true, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, carries: false, team: 7, general: false, posts: true, entering: false, hidden: false, level: '', mates: [], said: '', by: '', at: null }
const frame: Frame = { me: '1', name: 'Ada', rooms: [room], status: { emoji: '', words: '', until: null, presence: '' }, more_rooms: false, shelves: [], due: 0, news: 0, teams: [{ id: 7, name: 'Harbour', about: '', owner: true, shut: false }], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }
const head = { id: 'r', topic: '', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, people: 0, members: [], bookmarks: [], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const talk = { frame, room, head, messages: [], older: null, newer: null, at: null, panel: null, resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: null, call: null, meeting: null, planned_by_me: false }

const open = (view: string, data: unknown, narrow = false) => openPage({ view, narrow, data: JSON.parse(JSON.stringify(data)) })
const round = async (view: string, data: unknown, narrow = false) => (await open(view, data, narrow)).all('NavAction').map((one) => one.props.label)

test('on a phone the round button does what the area is for', async () => {
  expect(await round('Home', { frame }, true)).toEqual(['New message'])
  expect(await round('Calls', { frame, calls: [] }, true)).toEqual(['Call somebody'])
  expect(await round('Meetings', { frame, meetings: null, live: [], from: '2026-01-01T00:00:00Z' }, true)).toEqual(['Meet now'])
})

test('on a phone there is no round button where nothing fits', async () => {
  expect(await round('Activity', { frame, notices: [] }, true)).toEqual([])
  expect(await round('Talk', talk, true)).toEqual([])
  expect(await round('Talk', { ...talk, resting: true }, true)).toEqual([])
})

test('on a wide screen the button always stays, so the areas do not jump', async () => {
  expect(await round('Activity', { frame, notices: [] })).toEqual(['New message'])
  expect(await round('Talk', talk)).toEqual(['New post'])
  expect(await round('Talk', { ...talk, head: { ...head, can_begin: false } })).toEqual(['New message'])
})

test('call somebody reaches the list of the surface', async () => {
  const calls = await open('Calls', { frame, calls: [] })
  await calls.press(calls.find('NavAction'))
  expect(JSON.stringify(calls.surfaced)).toContain('dial')
  expect(calls.focused).toHaveLength(1)
})
