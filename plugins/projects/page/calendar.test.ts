import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { dayIn, layOut, monthBeside, monthOf, movedTo, weekOf } from './calendar-days.ts'
import './index.tsx'

const rights = { comment: 1, sprints: 3, archive: 3, remove: 3 }
const project = { id: 1, key: 'WEB', name: 'Website', description: '', leadId: null, leadName: null, color: '#1a73e8', kind: 'kanban', archived: false, starred: false, role: 3, rights, openIssues: 1 }
const statuses = [{ id: 1, projectId: 1, name: 'To Do', category: 'todo', position: 1 }, { id: 2, projectId: 1, name: 'Done', category: 'done', position: 2 }]
const config = { types: [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1 }], statuses, transitions: [], columns: [], components: [], versions: [], members: [], fields: [], sprints: [], security: [] }
const frame = { me: 'maya', projects: [project], filters: [] }
const issue = (id: number, startDate: string | null, dueDate: string | null) => ({ id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', summary: `Issue ${id}`, typeId: 1, statusId: 1, priority: 3, assigneeId: null, assigneeName: null, reporterId: null, startDate, dueDate, points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, securityId: null, resolved: false, flagged: false, archived: false, createdAt: 0, updatedAt: 0 })
const calendar = { view: 'week', day: '2026-03-18', issues: [issue(1, '2026-03-16', '2026-03-17')], cut: false, undated: [issue(2, null, null)], undatedTotal: 1, sprints: [], releases: [] }

test('a month has whole weeks from the chosen first day', () => {
  expect(monthOf('2026-03-18', 1).map((week) => week[0])).toEqual(['2026-02-23', '2026-03-02', '2026-03-09', '2026-03-16', '2026-03-23', '2026-03-30'])
  expect(monthOf('2026-02-10', 0)).toHaveLength(4)
  expect(weekOf('2026-03-18', 6)[0]).toBe('2026-03-14')
  expect([monthBeside('2026-01-31', 1), monthBeside('2026-01-31', -1)]).toEqual(['2026-02-01', '2025-12-01'])
})

test('entries keep one line through a week and what does not fit is counted', () => {
  const days = weekOf('2026-03-18', 1)
  const entries = [{ from: '2026-03-01', until: '2026-03-17', what: 'long' }, { from: '2026-03-17', until: '2026-03-17', what: 'one' }, { from: '2026-03-18', until: '2026-03-30', what: 'next' }]
  const all = layOut(entries, days, 5)
  expect(all.lines.map((line) => line.map((slot) => (slot ? `${slot.what} ${slot.part}` : '')))).toEqual([
    ['long start', 'long end', 'next start', 'next middle', 'next middle', 'next middle', 'next middle'],
    ['', 'one whole', '', '', '', '', ''],
  ])
  expect(layOut(entries, days, 1).more).toEqual([0, 1, 0, 0, 0, 0, 0])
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
  const overview = { components: [{ name: 'Pier', lead: 'Maya', open: 2, total: 3 }], cells: [cell(1, '', null, 3), cell(1, 'maya', 'Maya', 1), cell(2, 'maya', 'Maya', 4)], epics: [], changes: [] }
  const page = await openPage({ view: 'ProjectSummary', data: { frame, project, config, overview } })

  const row = (title: string) => page.all('ListItem').find((item) => item.props.title === title)!
  const bars = (label: string) => page.all('Chart').find((chart) => chart.props.label === label)!
  expect(row('Unassigned').props.meta).toBe('3 · 75 %')
  const shown = page.find('Surface', 'Summary')
  expect(shown.props.data).toMatchObject({ numbers: [{ id: 'completed', count: 0 }, { count: 8 }, { count: 0 }, { count: 0 }], parts: [{ name: 'To Do', count: 4, share: '50 %', signal: 'gray' }, { name: 'Done', count: 4, signal: 'green' }] })
  expect(bars('Priorities').props.series[0]!.values).toEqual([4])
  await page.fire(shown, 'message', { type: 'open', data: 'due' })
  expect(page.visits.at(-1)?.path).toContain(encodeURIComponent('due >= 0d'))
  await page.fire(shown, 'message', { type: 'open', data: '1' })
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('status = "To Do"')}`)
  await page.press(row('Maya'))
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('assignee = "Maya" AND resolved is empty')}`)
  expect(row('Pier').props.meta).toBe('2 open of 3')
  await page.change(page.find('MultiSelectField', 'Assignee'), ['-'])
  expect(page.find('Surface', 'Summary').props.data).toMatchObject({ numbers: [{ count: 0 }, { count: 3 }, { count: 0 }, { count: 0 }] })
  await page.press(row('Unassigned'))
  expect(page.visits.at(-1)?.path).toBe(`/WEB/issues?q=${encodeURIComponent('assignee is empty AND resolved is empty AND assignee in (EMPTY)')}`)
  page.close()
})
