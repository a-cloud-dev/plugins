import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { afterChange, dayIn, daysOf, monthBeside, movedTo, weekOf } from './calendar-days.ts'
import './index.tsx'

const rights = { comment: 1, sprints: 3, archive: 3, remove: 3 }
const project = { id: 1, key: 'WEB', name: 'Website', description: '', leadId: null, leadName: null, color: '#1a73e8', kind: 'kanban', archived: false, starred: false, role: 3, rights, openIssues: 1 }
const statuses = [{ id: 1, projectId: 1, name: 'To Do', category: 'todo', position: 1 }, { id: 2, projectId: 1, name: 'Done', category: 'done', position: 2 }]
const config = { types: [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1 }], statuses, transitions: [], columns: [], components: [], versions: [], members: [], fields: [], sprints: [], security: [] }
const frame = { me: 'maya', projects: [project], filters: [] }
const issue = (id: number, startDate: string | null, dueDate: string | null) => ({ id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', summary: `Issue ${id}`, typeId: 1, statusId: 1, priority: 3, assigneeId: null, assigneeName: null, reporterId: null, startDate, dueDate, points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, securityId: null, resolved: false, flagged: false, archived: false, createdAt: 0, updatedAt: 0 })
const calendar = { view: 'week', day: '2026-03-18', issues: [issue(1, '2026-03-16', '2026-03-17')], cut: false, undated: [issue(2, null, null)], undatedTotal: 1, sprints: [], releases: [] }

test('a week begins on the chosen day and a month has neighbours', () => {
  expect(weekOf('2026-03-18', 6)[0]).toBe('2026-03-14')
  expect([monthBeside('2026-01-31', 1), monthBeside('2026-01-31', -1)]).toEqual(['2026-02-01', '2025-12-01'])
  expect([daysOf('2026-02-10').length, daysOf('2026-12-24').at(-1)]).toEqual([28, '2026-12-31'])
})

test('a bar moved keeps the dates it had, a bar stretched has both', () => {
  expect(afterChange({ startDate: null, dueDate: '2026-03-17' }, '2026-03-20', '2026-03-21', 'move')).toEqual({ startDate: null, dueDate: '2026-03-20' })
  expect(afterChange({ startDate: '2026-03-16', dueDate: '2026-03-17' }, '2026-03-20', '2026-03-22', 'move')).toEqual({ startDate: '2026-03-20', dueDate: '2026-03-21' })
  expect(afterChange({ startDate: null, dueDate: '2026-03-17' }, '2026-03-17', '2026-03-20', 'resize')).toEqual({ startDate: '2026-03-17', dueDate: '2026-03-19' })
})

test('the month moves, stretches and creates issues in place', async () => {
  const sprint = { id: 4, name: 'Sprint 4', goal: '', state: 'active', startsAt: 1773619200, endsAt: 1774569600, completedAt: null }
  const month = { ...calendar, view: 'month', issues: [issue(1, '2026-03-16', '2026-03-17'), issue(3, '2026-03-22', '2026-03-20')], sprints: [sprint], releases: [{ id: 2, name: '1.0', date: '2026-03-27', released: false }] }
  const page = await openPage({ view: 'ProjectCalendar', data: { frame, project, config, calendar: month, panel: null } })
  const shown = () => page.find('Calendar', 'Calendar')
  expect(shown().props.entries.map(({ id, start, end, editable }) => [id, start, end, editable])).toEqual([
    ['sprint-4', '2026-03-16', '2026-03-28', false],
    ['release-2', '2026-03-27', '2026-03-28', false],
    ['1', '2026-03-16', '2026-03-18', true],
    ['3', '2026-03-20', '2026-03-23', true],
  ])
  await page.fire(shown(), 'change', { id: '1', start: '2026-03-18', end: '2026-03-20', allDay: true, kind: 'move', copy: false })
  expect(page.visits.at(-1)).toMatchObject({ path: '/issues/1', data: { patch: { startDate: '2026-03-18', dueDate: '2026-03-19' } } })
  await page.fire(shown(), 'open', '1')
  expect(page.visits.at(-1)?.path).toContain('issue=WEB-1')
  await page.fire(shown(), 'create', { start: '2026-03-23', end: '2026-03-26', allDay: true })
  const title = page.all('TextField').find((field) => field.props.label.includes('Mar 23'))!
  await page.change(title, 'Paint the pier')
  void page.fire(page.all('Form').at(-1)!, 'submit', null)
  await expect.poll(() => page.visits.find(({ method }) => method === 'post')?.data).toEqual({ issue: { typeId: 1, summary: 'Paint the pier', startDate: '2026-03-23', dueDate: '2026-03-25' } })
  page.close()
})

test('moving keeps the length, and an issue without dates only gets a due date', () => {
  expect(movedTo({ startDate: '2026-03-16', dueDate: '2026-03-17' }, '2026-03-17', '2026-03-20')).toEqual({ startDate: '2026-03-19', dueDate: '2026-03-20' })
  expect(movedTo({ startDate: null, dueDate: null }, null, '2026-03-20')).toEqual({ startDate: null, dueDate: '2026-03-20' })
  expect(movedTo({ startDate: '2026-03-16', dueDate: null }, '2026-03-16', null)).toEqual({ startDate: null, dueDate: null })
  expect(dayIn({ startDate: '2026-03-01', dueDate: '2026-04-01' }, weekOf('2026-03-18', 1))).toBe('2026-03-16')
})

test('a card dropped on another day of the week moves its dates', async () => {
  const page = await openPage({ view: 'ProjectCalendar', data: { frame, project, config, calendar, panel: null } })
  await page.change(page.find('ToggleChip', '1 without a date'), true)
  const board = page.find('Board', 'Calendar')
  expect(board.props.cards.map(({ id, column }) => [id, column])).toEqual([['1', '2026-03-17'], ['2', 'none']])

  await page.fire(board, 'move', { card: '1', column: '2026-03-19', index: 0 })
  expect(page.visits.at(-1)).toEqual({ method: 'patch', path: '/issues/1', data: { patch: { startDate: '2026-03-18', dueDate: '2026-03-19' }, back: '/WEB/calendar?view=week&day=2026-03-18' } })
  await page.fire(page.find('Board', 'Calendar'), 'move', { card: '2', column: '2026-03-20', index: 0 })
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { startDate: null, dueDate: '2026-03-20' } })
  page.close()
})

test('the summary adds up and leads to the issues behind a number', async () => {
  const cell = (status: number, person: string, name: string | null, count: number) => ({ status, kind: 1, priority: 4, person, name, count, completed: 0, updated: count, created: 0, due: 0 })
  const overview = { labels: ['ui'], components: [{ name: 'Pier', lead: 'Maya', open: 2, total: 3 }], cells: [cell(1, '', null, 3), cell(1, 'maya', 'Maya', 1), cell(2, 'maya', 'Maya', 4)], epics: [], changes: [] }
  const page = await openPage({ view: 'ProjectSummary', data: { frame, project, config, overview } })

  const row = (title: string) => page.all('ListItem').find((item) => item.props.title === title)!
  const bars = (label: string) => page.all('Chart').find((chart) => chart.props.label === label)!
  expect(row('Unassigned').props.meta).toBe('3 · 75 %')
  const shown = page.find('Surface', 'Summary')
  expect(shown.props.data).toMatchObject({ numbers: [{ id: 'completed', count: '0' }, { count: '8' }, { count: '0' }, { count: '0' }] })
  expect(bars('Status').props).toMatchObject({ kind: 'ring', x: { values: ['To Do', 'Done'], signals: ['gray', 'green'] }, series: [{ values: [4, 4] }] })
  expect(bars('Priorities').props.series[0]!.values).toEqual([4])
  await page.fire(shown, 'message', { type: 'open', data: 'due' })
  expect(page.visits.at(-1)?.path).toContain(encodeURIComponent('due >= 0d'))
  await page.fire(bars('Status'), 'press', { series: 'issues', at: 0 })
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('status = "To Do"')}`)
  await page.press(row('Maya'))
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('assignee = "Maya" AND resolved is empty')}`)
  expect(row('Pier').props.meta).toBe('2 open of 3')
  await page.change(page.find('MultiSelectField', 'Assignee'), ['-'])
  expect(page.find('Surface', 'Summary').props.data).toMatchObject({ numbers: [{ count: '0' }, { count: '3' }, { count: '0' }, { count: '0' }] })
  await page.press(row('Unassigned'))
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('assignee is empty AND resolved is empty AND assignee in (EMPTY)')}`)
  await page.change(page.find('MultiSelectField', 'Labels'), ['ui', 'a,b'])
  expect(page.visits.at(-1)?.path).toBe('/WEB/summary?labels=ui%20a%2Cb')
  page.close()
  const labelled = await openPage({ view: 'ProjectSummary', data: { frame, project, config, overview, labels: ['ui'] } })
  await labelled.fire(labelled.find('Chart', 'Status'), 'press', { series: 'issues', at: 0 })
  expect(labelled.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('status = "To Do" AND labels in ("ui")')}`)
  await labelled.press(labelled.find('Button', 'Clear filters'))
  expect(labelled.visits.at(-1)?.path).toBe('/WEB/summary')
  labelled.close()
})

test('the list is edited in its cells, also points and a day as written in German', async () => {
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [{ ...issue(1, null, null), points: 3, labels: ['pier'] }], total: 1 } }
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null } })
  await page.change(page.find('ToggleChip', 'Edit in place'), true)
  const table = () => page.find('Table', 'Issues')
  expect(table().props.columns.slice(0, 2).map(({ key }) => key)).toEqual(['key', 'summary'])
  expect(table().props.rows[0]!.cells[1]).toEqual({ text: 'Issue 1', edit: true })
  const type = async (column: string, text: string) => {
    const before = page.visits.length
    await page.fire(table(), 'edit', { row: '1', column, text })
    return page.visits.slice(before).map(({ data }) => (data as { patch: object }).patch)
  }
  expect(await type('summary', 'Issue 1')).toEqual([])
  expect(await type('summary', 'Paint the pier')).toEqual([{ summary: 'Paint the pier' }])
  expect(await type('points', '2,5')).toEqual([{ points: 2.5 }])
  expect(await type('points', 'many')).toEqual([])
  expect(await type('due', '3.4.2026')).toEqual([{ dueDate: '2026-04-03' }])
  expect(await type('labels', 'pier, paint')).toEqual([{ labels: ['pier', 'paint'] }])
  page.close()
})
