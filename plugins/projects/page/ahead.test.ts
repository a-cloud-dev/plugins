import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { linesOf } from './roadmap-lines.ts'

const frame = { me: 'maya', projects: [{ id: 1, key: 'WEB', name: 'Website', kind: 'kanban', color: '#2563eb', role: 'admin', archived: false }], filters: [] }
const sheet = { from: '2026-03-02', everyone: false, person: 'maya', name: 'Maya', project: '', lines: [{ id: '7', key: 'WEB-1', title: 'Site', days: [90, 0, 0, 0, 0, 0, 0] }], days: [90, 0, 0, 0, 0, 0, 0] }
const goal = { id: 4, name: 'Be found', description: '', state: 'onTrack', ownerId: 'maya', ownerName: 'Maya', dueDate: null, done: 1, total: 2, mayEdit: true }

function ready(page: Awaited<ReturnType<typeof openPage>>) {
  const found = page.all('Button').filter((button) => button.props.type === 'submit' && !button.props.disabled)
  return found.at(-1)!
}

test('the time sheet hides an empty weekend and is filled by typing into its days', async () => {
  const page = await openPage({ view: 'Timesheet', data: { frame, sheet, exported: false, panel: null } })
  const table = page.find('Table', 'Time sheet')
  const day = (text: string) => ({ text, edit: true })
  expect(table.props.rows.map((row) => row.cells)).toEqual([['WEB-1  Site', day('1h 30m'), day(''), day(''), day(''), day(''), '1h 30m'], ['Total', '1h 30m', '', '', '', '', '1h 30m']])
  await page.change(page.find('ToggleChip', 'Weekend'), true)
  expect(page.find('Table', 'Time sheet').props.columns).toHaveLength(8)
  await page.fire(page.find('Table', 'Time sheet'), 'edit', { row: 'WEB-1', column: '2026-03-03', text: '45m' })
  expect(page.visits.at(-1)).toEqual({ method: 'put', path: '/timesheet', data: { issue: 'WEB-1', entry: { minutes: 45, workedOn: '2026-03-03', note: '' }, back: '/timesheet?week=2026-03-02' } })
  const before = page.visits.length
  await page.fire(page.find('Table', 'Time sheet'), 'edit', { row: 'WEB-1', column: '2026-03-02', text: '1,5' })
  await page.fire(page.find('Table', 'Time sheet'), 'edit', { row: 'WEB-1', column: '2026-03-02', text: 'much' })
  expect(page.visits).toHaveLength(before)
  expect(page.all('Callout')).toHaveLength(1)
  page.close()
})

test('on a phone a pressed issue opens a line with its days', async () => {
  const page = await openPage({ view: 'Timesheet', data: { frame, sheet, exported: false, panel: null }, narrow: true })
  const rows = page.find('Table', 'Time sheet').props.rows
  expect(rows.map((row) => row.cells[0])).toEqual([{ text: 'WEB-1  Site', below: '2 Mon: 1h 30m' }, { text: 'Total', below: '2 Mon: 1h 30m' }])
  await page.fire(page.find('Table', 'Time sheet'), 'press', 'WEB-1')
  await page.fire(page.all('TextField').find((field) => String(field.props.label).includes('Tue'))!, 'commit', '45m')
  expect(page.visits.at(-1)).toEqual({ method: 'post', path: '/timesheet', data: { issue: 'WEB-1', entry: { minutes: 45, workedOn: '2026-03-03', note: '' }, back: '/timesheet?week=2026-03-02' } })
  page.close()
})

test('an update to a goal sends its state with the note', async () => {
  const page = await openPage({ view: 'Goals', data: { frame, goals: [goal], closed: false, people: [], detail: { goal, work: [], notes: [] } } })

  await page.press(page.find('Button', 'Post update'))
  await page.change(page.find('TextField', 'What has changed?'), 'Late')
  await page.change(page.find('Select', 'Status'), 'atRisk')
  await page.press(ready(page))

  expect(page.visits.at(-1)).toEqual({ method: 'post', path: '/goals', data: { change: { op: 'report', id: 4, state: 'atRisk', note: 'Late' }, back: '/goals?goal=4' } })
  page.close()
})

const bar = (id: number, startDate: string | null, dueDate: string | null, resolved = false) => ({ id, key: `WEB-${id}`, projectId: 1, summary: `Issue ${id}`, startDate, dueDate, parentId: id === 1 ? null : 1, sprintId: null, resolved })

test('open only hides done issues and a done one is never too early', () => {
  const roadmap = { epics: [bar(1, '2026-03-01', '2026-03-31')], progress: [], milestones: [], children: [bar(2, '2026-03-01', '2026-03-10'), bar(3, '2026-03-08', '2026-03-12'), bar(4, '2026-03-02', '2026-03-05', true), bar(5, null, null)], links: [{ source: 2, target: 3 }, { source: 2, target: 4 }] }

  const all = linesOf(roadmap, roadmap.epics, [])
  expect(all.links).toEqual([{ source: '2', target: '3' }])
  expect(all.overlaps.map(({ second, days }) => [second.key, days])).toEqual([['WEB-3', 3]])
  expect(linesOf(roadmap, roadmap.epics, [], true).rows.map((row) => row.id)).toEqual(['1', '2', '3', '5'])
})

test('an epic without days spans what is known of its issues, and only one without any is named', () => {
  const inside = (id: number, parentId: number, startDate: string | null, dueDate: string | null, sprintId: number | null = null) => ({ ...bar(id, startDate, dueDate), parentId, sprintId })
  const sprints = [{ id: 7, startsAt: Date.UTC(2026, 2, 16) / 1000, endsAt: Date.UTC(2026, 2, 29) / 1000 }]
  const roadmap = { epics: [bar(1, null, null), bar(8, null, null), bar(9, '2026-05-01', '2026-05-02')], progress: [], milestones: [], children: [inside(2, 1, null, '2026-03-04'), inside(3, 1, null, null, 7), inside(4, 1, null, null), inside(5, 8, null, null), inside(6, 9, '2026-06-01', '2026-06-09')], links: [] }

  const { rows, undated } = linesOf(roadmap, roadmap.epics, sprints)
  const span = (id: string) => rows.filter((row) => row.id === id).map(({ start, end }) => [start, end])[0]
  expect(span('1')).toEqual(['2026-03-04', '2026-03-29'])
  expect(span('8')).toEqual([undefined, undefined])
  expect(span('9')).toEqual(['2026-05-01', '2026-05-02'])
  expect(undated.map((issue) => issue.key)).toEqual(['WEB-8'])
})

test('a new issue shows the start values of its type and a person can take them away', async () => {
  const types = [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1, layout: { start: { priority: 4, assignee: 'me', labels: ['inbox'] }, needs: ['labels'], hidden: [], template: null } }]
  const people = [{ id: 'maya', name: 'Maya' }]
  const project = { id: 1, key: 'WEB', name: 'Website', color: '#1a73e8', role: 4, archived: false, leadId: null }
  const page = await openPage({ view: 'Goals', data: { frame: { ...frame, projects: [project] }, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => (visit.method === 'get' ? { value: { me: 'maya', types, people } } : { value: { key: 'WEB-9' } }) })

  await page.press(page.find('NavAction', 'Create issue'))
  await page.press(page.find('Button', 'More fields'))
  expect(page.find('Select', 'Priority').props.value).toBe('4')
  expect(page.find('PeopleField', 'Assignee').props.value).toEqual([{ id: 'maya', title: 'Maya' }])
  await page.fire(page.find('PeopleField', 'Assignee'), 'change', [])
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))

  expect(page.visits.find((visit) => visit.method === 'post')).toMatchObject({ path: '/WEB/issues', data: { issue: { priority: 4, assigneeId: null } } })
  page.close()
})

test('a wallboard turns its pages of four gadgets and is left with a key', async () => {
  const gadget = (id: number, title: string) => ({ gadget: { id, title, kind: 'list', query: '', groupBy: null, across: null }, total: 0, issues: [], buckets: [], columns: [], lines: [], weeks: [], sprints: [], burndown: [], days: [], ahead: [], changes: [], error: null })
  const page = await openPage({ view: 'Dashboard', data: { frame, names: { projects: [], statuses: [], types: [], people: {} }, gadgets: ['One', 'Two', 'Three', 'Four', 'Five'].map((title, at) => gadget(at, title)), dashboards: [{ id: 5, name: 'Team', mine: true, ownerName: 'Maya' }], chosen: 5, wall: true } })
  const titles = () => page.all('Section').map((section) => section.props.title).sort()

  expect(titles()).toEqual(['Four (0)', 'One (0)', 'Three (0)', 'Two (0)'])
  await page.press(page.find('Button', 'Next page'))
  expect(titles()).toEqual(['Five (0)'])
  await page.press(page.find('Hotkey', 'Leave wallboard'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/dashboard?id=5' })
  page.close()
})
