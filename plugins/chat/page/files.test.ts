import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FilesView, Frame, MessageView, RoomHead, RoomLine } from './generated.ts'
import { closes } from './shared/closed.ts'
import { signOf } from './shared/kinds.ts'
import { sizeOf } from './shared/sizes.ts'

const status = { emoji: '', words: '', until: null, presence: 'available' }
const room: RoomLine = JSON.parse('{"id":"r","kind":"group","name":"Festival","mates":[],"unread":0}')
const frame: Frame = { me: '1', name: 'Ada', rooms: [], status, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }
const head: RoomHead = { id: 'r', topic: '', can_send: true, can_begin: true, led: false, can_invite: false, can_manage: false, notify: 'all', draft: '', drawn: '2026-01-01T00:00:00Z', lookout: false, people: 0, members: [], bookmarks: [], wishes: [], read_up_to: null, latest: null, flagged: null, tags: [], sealed: null }
const message = (id: string, name: string, media_type: string): MessageView => ({ id, room: 'r', kind: 'file', person: '2', name: 'Ben', about: '', at: '2026-05-04T09:00:00Z', text: name, mine: false, edited: false, file: { address: `a${id}`, name, media_type, size: 1500, ready: true, node: null, way: '', hidden: false }, reactions: [], replies: 0, thread: null, quote: null, saved: false, pinned: false, to_me: false, level: '', origin: null, sealed: null, change: null, poll: null, cursor: 1, key: '' })
const LONG = `${'very-long-name'.repeat(30)}.pdf`
const view: FilesView = { folder: null, folders: [{ id: 7, name: 'Plans', count: 2 }], messages: [message('1', LONG, 'application/pdf'), message('2', 'plan.csv', 'text/csv')], sort: 'when', down: true, skip: 0, total: 2, partly: false }

const open = (files: FilesView, narrow = false, can = true) => openPage({
  view: 'Talk',
  narrow,
  data: JSON.parse(JSON.stringify({ frame, room, head: { ...head, can_begin: can }, messages: [], older: null, newer: null, at: null, panel: 'files', resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files, call: null, meeting: null, planned_by_me: false })),
})
closes([])

const last = (visits: Visit[]) => visits.at(-1)

test('every kind of file has its own sign', () => {
  const kinds = [['image/png', 'a.png'], ['application/pdf', 'a.pdf'], ['text/csv', 'a.csv'], ['application/octet-stream', 'a.xlsx'], ['application/octet-stream', 'a.DOCX'], ['application/octet-stream', 'a.odp'], ['video/mp4', 'a.mp4'], ['application/zip', 'a.zip'], ['application/octet-stream', 'a']]
  expect(kinds.map(([type = '', name = '']) => signOf(type, name))).toEqual(['picture', 'pdf', 'spreadsheet', 'spreadsheet', 'document', 'presentation', 'media', 'package', 'file'])
})

test('sizes count by thousand and never break', () => {
  expect(sizeOf(1500, 'en')).toBe('1.5\u00a0kB')
  expect(sizeOf(20_000_000, 'de')).toBe('20\u00a0MB')
})

test('folders stand before the files, and a very long name does not stop the page', async () => {
  const page = await open(view)
  const table = page.find('Table')
  expect(table.props.rows.map((row) => row.id)).toEqual(['folder:7', '1', '2'])
  expect(JSON.stringify(table.props.rows[1])).toContain('"icon":"pdf"')
  expect(table.props.sort).toEqual({ column: 'when', descending: true })
})

test('a press on a folder opens it and a press on a file saves it', async () => {
  const page = await open(view)
  await page.fire(page.find('Table'), 'press', 'folder:7')
  expect(last(page.visits)?.path).toContain('folder=7')
  await page.fire(page.find('Table'), 'press', '2')
  expect(last(page.visits)).toMatchObject({ background: true, download: 'd:a2' })
})

test('a file is moved into a folder that is chosen from a list', async () => {
  const page = await open(view)
  await page.fire(page.find('Table'), 'action', { row: '2', action: 'move' })
  await page.fire(page.find('CommandPicker'), 'choose', '7')
  expect(page.visits.find((visit) => visit.path === '/c/r/filed')).toMatchObject({ data: { events: ['2'], folder: 7 } })
})

test('a list sorted by name says that it covers only the newest files', async () => {
  const said = async (partly: boolean) => JSON.stringify((await open({ ...view, sort: 'name', partly })).all('Text').map((one) => one.children))
  expect(await said(true)).toContain('Only the newest files are sorted')
  expect(await said(false)).not.toContain('Only the newest files are sorted')
})

test('who may not write here can neither add nor move', async () => {
  const page = await open(view, false, false)
  expect(page.all('FileField')).toEqual([])
  expect(page.all('DropArea')).toEqual([])
  expect(JSON.stringify(page.find('Table').props.rows)).not.toContain('"id":"move"')
})

test('files that are too large stay out, and the others are shared', async () => {
  const page = await open(view)
  await page.fire(page.find('FileField'), 'change', [{ id: 'big', name: 'film.mp4', size: 21 * 1024 * 1024 }, { id: 'small', name: 'a.txt', size: 5 }])
  expect(page.visits.find((visit) => visit.path === '/c/r/say')?.files).toEqual(['small'])
  expect(page.find('Toast').props.message).toBe('A file may have up to 20 MB.')
})

test('the day of a file has room beside its name on a phone', async () => {
  const columns = async (narrow: boolean) => (await open(view, narrow)).find('Table').props.columns
  expect((await columns(true))[0]).toMatchObject({ key: 'name', grow: 'small' })
  expect((await columns(false))[0]).toMatchObject({ key: 'name', grow: true })
})
