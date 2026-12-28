import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const scrum = { ...project, kind: 'scrum' }
const people = [{ id: 'maya', name: 'Maya' }, { id: 'ada', name: 'Ada' }]
const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
const first = { ...issue(1, 10, 'maya'), dueDate: '2026-05-04', points: 3 }
const second = issue(2, 10, null)
const asked = { text: '', mine: false, epic: '', version: 0, shown: 100 }
const backlog = { issues: [first, second, { ...issue(3, 10, null), sprintId: 7 }], sprints: [sprint], epics: [], asked, total: 2, points: 3 }
const keeping = { kept: [], staying: [], offers: [{ to: [11], issues: [1, 3] }, { to: [], issues: [2] }] }
const data = { frame, project: scrum, config, backlog, keeping, people, panel: null }

type Page = Awaited<ReturnType<typeof openPage>>
type Asked = { method: string; path: string; data?: unknown }

const changed = ({ path }: Asked): Reply => (path === '/bulk' ? { value: { changed: 1, failed: 0 } } : {})
const row = (page: Page, id: number) => page.all('ListItem').find(({ props }) => props.id === String(id))!
const mark = (page: Page, id: number, key: string) => row(page, id).props.trailing?.find((entry) => 'key' in entry && entry.key === key)
const list = (page: Page, label = 'Backlog') => page.find('List', label)
const edit = (page: Page, item: string, key: string, text: string, label?: string) => page.fire(list(page, label), 'edit', { item, key, text })
const sent = (page: Page) => page.visits.filter(({ path }) => path === '/bulk').map(({ data: told }) => told)
const keysOf = (page: Page, id: number) => row(page, id).props.trailing?.flatMap((entry) => ('key' in entry ? [entry.key] : []))

test('status, due day, points and assignee of a row are changed where they stand', async () => {
  const page = await openPage({ view: 'ProjectBacklog', data, visit: changed })
  expect(keysOf(page, 1)).toEqual(['status', 'due', 'points', 'assignee'])
  expect(mark(page, 1, 'status')).toMatchObject({ value: '10' })
  expect(mark(page, 1, 'due')).toMatchObject({ day: '2026-05-04' })
  expect(mark(page, 1, 'points')).toMatchObject({ text: '3', edit: true })
  expect(mark(page, 1, 'assignee')).toMatchObject({ value: 'maya', marks: [{ kind: 'avatar', name: 'maya' }] })
  const offered = new Map(list(page).props.choices?.map(({ key, choices }) => [key, choices?.map(({ value }) => value)]))
  expect(offered.get('status')).toEqual(['10', '11'])
  expect(offered.get('assignee')).toEqual(['', 'maya', 'ada'])
  for (const [key, text] of [['status', '11'], ['assignee', 'ada'], ['due', ''], ['points', '5'], ['points', '3']] as const) await edit(page, '1', key, text)
  expect(sent(page)).toEqual([{ statusId: 11 }, { patch: { assigneeId: 'ada' } }, { patch: { dueDate: null } }, { patch: { points: 5 } }].map((change) => ({ bulk: { ids: [1], ...change } })))
  page.close()
})

test('a row in a sprint is changed the same way, and undo gives back what stood there', async () => {
  const page = await openPage({ view: 'ProjectBacklog', data, visit: changed })
  await page.press(page.find('ListItem', 'Sprint 1'))
  await edit(page, '3', 'assignee', 'ada', 'Sprint 1')
  expect(page.find('Toast').props).toMatchObject({ message: '1 issue changed', action: 'Undo' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page).at(-1)).toEqual({ bulk: { ids: [3], patch: { assigneeId: null }, given: { patch: { assigneeId: 'ada' } } } })
  page.close()
})

test('a status without a permitted step is only read, and so is all of it for who may not change it', async () => {
  const page = await openPage({ view: 'ProjectBacklog', data })
  expect(keysOf(page, 2)).toEqual(['due', 'points', 'assignee'])
  expect(row(page, 2).props.trailing).toContainEqual(expect.objectContaining({ kind: 'chip', label: 'To Do' }))
  page.close()
  const reading = await openPage({ view: 'ProjectBacklog', data: { ...data, project: { ...scrum, role: 1 }, keeping: { ...keeping, offers: [] } } })
  expect(keysOf(reading, 1)).toEqual([])
  expect(list(reading).props.choices).toBeUndefined()
  expect(JSON.stringify(row(reading, 1).props.trailing)).toContain('May 4')
  reading.close()
})

test('an issue that is done keeps its place in the backlog until something else is asked', async () => {
  const done = { ...first, statusId: 11, resolved: true }
  const after = { ...data, backlog: { ...backlog, issues: backlog.issues.slice(1), total: 1 }, keeping: { kept: [1], staying: [done], offers: [{ to: [10], issues: [1] }] } }
  const page = await openPage({ view: 'ProjectBacklog', data, visit: (told) => (told.method === 'get' && told.path.includes('keep=1') ? { data: after } : changed(told)) })
  await edit(page, '1', 'status', '11')
  expect(page.visits.at(-1)?.path).toBe('/WEB/backlog?keep=1')
  const shown = () => list(page).children.map((child) => page.all('ListItem').find(({ id }) => id === child)?.props.id)
  expect(shown()).toEqual(['1', '2'])
  expect(row(page, 1).props.trailing).toContainEqual({ kind: 'tag', label: 'No longer fits', hideOnNarrow: true })
  expect(JSON.stringify(row(page, 2).props.trailing)).not.toContain('No longer')
  expect(page.find('Toast').props.action).toBe('Undo')
  await page.fire(row(page, 2), 'press', null)
  expect(page.visits.at(-1)?.path).toBe('/WEB/backlog?issue=WEB-2&keep=1')
  await page.fire(list(page), 'move', { items: ['2'], list: 'backlog', before: '1' })
  expect(page.visits.at(-1)).toMatchObject({ path: '/issues/2/move', data: { back: '/WEB/backlog' } })
  page.close()
})

test('given to somebody else, an issue stays among mine until the filter changes', async () => {
  const given = { ...first, assigneeId: 'ada', assigneeName: 'ada' }
  const after = { ...data, backlog: { ...backlog, issues: [given, ...backlog.issues.slice(1)] }, keeping: { ...keeping, kept: [1] } }
  const page = await openPage({ view: 'ProjectBacklog', data, visit: (told) => (told.method === 'get' && told.path.includes('keep=1') ? { data: after } : changed(told)) })
  const mine = () => page.find('ToggleChip', 'My issues')
  await page.change(mine(), true)
  await edit(page, '1', 'assignee', 'ada')
  expect(JSON.stringify(row(page, 1).props.trailing)).toContain('No longer fits')
  await page.change(mine(), false)
  expect(JSON.stringify(row(page, 1).props.trailing)).not.toContain('No longer fits')
  page.close()
})

test('on a phone the title has the room: only the picture of the assignee stands beside it and is chosen there', async () => {
  const page = await openPage({ view: 'ProjectBacklog', data, visit: changed, narrow: true })
  expect(row(page, 1).props.trailing).toEqual([{ key: 'assignee', value: 'maya', marks: [{ kind: 'avatar', name: 'maya' }] }])
  await edit(page, '1', 'assignee', 'ada')
  page.close()
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [first, second], total: 2 }, offers: keeping.offers }
  const issues = await openPage({ view: 'ProjectIssues', data: { ...data, found }, visit: changed, narrow: true })
  expect(row(issues, 1).props.trailing).toEqual([{ key: 'assignee', value: 'maya', marks: [{ kind: 'avatar', name: 'maya' }] }])
  await edit(issues, '1', 'assignee', '', 'Issues')
  expect([...sent(page), ...sent(issues)]).toEqual([{ bulk: { ids: [1], patch: { assigneeId: 'ada' } } }, { bulk: { ids: [1], patch: { assigneeId: null } } }])
  issues.close()
})

test('choosing and dragging rows stay as they were', async () => {
  const page = await openPage({ view: 'ProjectBacklog', data, visit: changed })
  await page.fire(list(page), 'select', ['1', '2'])
  expect(page.find('SelectionBar').props.count).toBe(2)
  await edit(page, '1', 'assignee', 'ada')
  expect(page.find('SelectionBar').props.count).toBe(2)
  await page.fire(list(page), 'move', { items: ['2'], list: 'backlog', before: '1' })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/2/move', data: { to: { sprintId: null, beforeId: 1 }, back: '/WEB/backlog' } })
  page.close()
})
