import { openPage } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import './index.tsx'
import type { Frame, MemberView, RoomHead, RoomLine } from './generated.ts'

const status = { emoji: '', words: '', until: null, presence: 'available' }
const member = (person: string, name: string): MemberView => JSON.parse(JSON.stringify({ person, name, membership: 'join', power: 0, status }))
const room: RoomLine = { id: 'r', name: 'Festival', topic: 'Lights and boats', kind: 'group', listed: false, encrypted: false, invited: false, unread: 0, mentions: 0, starred: false, muted: false, shelf: null, draft: false, carries: false, team: null, general: false, posts: false, entering: false, hidden: false, level: '', mates: [{ name: 'Ben', presence: 'busy' }], said: '', by: '', at: null }
const frame: Frame = { me: '1', name: 'Ada', rooms: [room], status, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }
const PLAN = 'https://example.org/plan'
const head: RoomHead = { id: 'r', topic: 'Lights and boats', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, people: 3, members: [member('1', 'Ada'), member('2', 'Ben'), member('3', 'Cleo')], bookmarks: [{ id: 1, title: 'Plan', address: PLAN }], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const files = { folder: null, folders: [], messages: [], sort: 'when', down: true, skip: 0, total: 0, partly: false }

const pages = (count: number) => Array.from({ length: count }, (_, at) => ({ id: at + 1, title: `Plan ${at + 1} of the harbour`, address: `${PLAN}/${at + 1}` }))
const call = { id: 1, video: false, started_at: '2026-01-01T00:00:00Z', seats: [{ person: '2', name: 'Ben', here: true }] }

const open = (panel: string | null, narrow = false, more = {}, added = head.bookmarks) => openPage({
  view: 'Talk',
  narrow,
  data: JSON.parse(JSON.stringify({ frame, room, head: { ...head, bookmarks: added }, messages: [], older: null, newer: null, at: null, panel, resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: panel === 'files' ? files : null, call: null, meeting: null, planned_by_me: false, ...more })),
})
const headOf = (page: Awaited<ReturnType<typeof open>>) => ({
  list: page.all('ListColumn').map((one) => one.props.label),
  title: page.find('AppHeader').props,
  faces: page.all('Avatar').map((one) => one.props),
  tabs: page.find('Tabs').props.items,
  buttons: page.all('Button').map((one) => one.props),
  tools: page.all('IconButton').map((one) => one.props),
  fill: page.find('Page').props.fill,
})

test('the head of a talk is the same on Chat and on Files', async () => {
  for (const narrow of [false, true]) {
    const [chat, shared] = [headOf(await open(null, narrow)), headOf(await open('files', narrow))]
    expect(shared).toEqual({ ...chat, buttons: shared.buttons })
    expect(shared.buttons).toEqual(expect.arrayContaining(chat.buttons))
    expect(chat.tabs.map((tab) => tab.id)).toEqual(['chat', 'files'])
    expect(chat.title.title).toBe('Festival')
  }
})

test('name, faces and tabs are one line on a wide screen, a phone keeps the name in the bar', async () => {
  const wide = await open(null)
  expect(wide.find('AppHeader').props.tabs).toBe('beside')
  expect((await open(null, true)).find('AppHeader').props.tabs).toBeUndefined()
})

test('beside the tools stands how the other person is, never a topic that takes the room of the name', async () => {
  const page = await open(null)
  expect(JSON.stringify(page.all('Text').map((one) => one.children))).not.toContain('Lights and boats')
})

test('a large chat tells how many are in it and that the list is a part', async () => {
  const page = await open('members', false, { head: { ...head, people: 2002 } })
  expect(page.all('IconButton').find((one) => one.props.icon === 'people')?.props.count).toBe(2002)
  expect(JSON.stringify(page.all('Text').map((one) => one.children))).toContain('3 of 2002')
})

test('faces and added pages stand beside the tabs', async () => {
  const page = await open(null)
  expect(page.all('Avatar').map((one) => one.props.name).toSorted()).toEqual(['Ben', 'Cleo'])
  expect(page.all('Button').find((one) => one.props.to === PLAN)).toBeDefined()
})

test('list and talk are two surfaces on a wide screen and one on a phone', async () => {
  const parts = (page: Awaited<ReturnType<typeof open>>) => page.all('Surface').map((one) => JSON.parse(JSON.stringify(one.props.data)).part).toSorted()
  expect(parts(await open(null))).toEqual(['list', 'room'])
  expect(parts(await open(null, true))).toEqual(['all'])
  expect(parts(await open('files'))).toEqual(['list'])
})

test('many added pages stay in one line: the first one and how many more', async () => {
  const page = await open(null, false, {}, pages(9))
  const more = page.all('Button').find((one) => one.children.join('') === '+8 pages')
  expect(page.all('Button').filter((one) => one.props.to).map((one) => one.props.to)).toEqual([`${PLAN}/1`])
  expect(more).toBeDefined()
  if (more) await page.press(more)
  expect(JSON.stringify(page.visits.at(-1))).toContain('panel=pins')
})

test('a phone keeps added pages behind the three dots', async () => {
  const page = await open(null, true, {}, pages(2))
  expect(page.all('Button')).toEqual([])
  expect(page.find('Menu').props.items.map((one) => one.id)).toContain('pins')
})

test('a running call takes the place of the faces on a phone', async () => {
  const page = await open(null, true, { call })
  expect(page.all('Avatar')).toEqual([])
  expect(page.all('Button').map((one) => one.children.join(''))).toEqual(['Join · 1'])
})

test('a member who is not shown is searched for on the server and can be made to lead or be removed', async () => {
  const kim = { ...member('9', 'Kim'), role: 'member' }
  const page = await openPage({
    view: 'Talk',
    data: JSON.parse(JSON.stringify({ frame, room, head: { ...head, people: 700, can_manage: true }, messages: [], older: null, newer: null, at: null, panel: 'members', find: null, resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: null, call: null, meeting: null, planned_by_me: false })),
    visit: ({ path }) => (path === '/c/r/find-members' ? { value: JSON.parse(JSON.stringify([kim])) } : {}),
  })
  await page.fire(page.find('SearchField'), 'change', 'Kim')
  await vi.waitFor(() => expect(page.all('ListItem').map((one) => one.props.title)).toEqual(['Kim']))
  const [found] = page.all('ListItem')
  expect(found?.props.actions?.map((one) => one.id)).toEqual(['talk', 'role', 'expel'])
})

test('namesakes from a command are already searched for when the members open', async () => {
  const page = await open('members', false, { find: 'Kim' })
  expect(page.find('SearchField').props.value).toBe('Kim')
  await vi.waitFor(() => expect(page.visits.some((visit) => visit.path === '/c/r/find-members')).toBe(true))
})
