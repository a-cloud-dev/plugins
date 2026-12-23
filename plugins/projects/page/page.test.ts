import { ordered, suggest } from './suggest.ts'
import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { main as de } from './messages/de.ts'
import { setup as deSetup } from './messages/deSetup.ts'
import { tools as deTools } from './messages/deTools.ts'
import { main as en } from './messages/en.ts'
import { missingIn, NO_EXTRA, sentWith } from './needed-fields.tsx'
import { setup as enSetup } from './messages/enSetup.ts'
import { tools as enTools } from './messages/enTools.ts'

const project = { id: 1, key: 'WEB', name: 'Website', leadName: 'Maya', color: '#4f5bd5', kind: 'kanban', archived: false, starred: false, role: 3, openIssues: 2, description: '', leadId: 'maya' }
const frame = { me: 'maya', projects: [project], filters: [] }
const config = {
  types: [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1 }],
  statuses: [
    { id: 10, name: 'To Do', category: 'todo', position: 0 },
    { id: 11, name: 'Done', category: 'done', position: 1 },
  ],
  columns: [
    { id: 100, name: 'To Do', position: 0, wipLimit: null, statusIds: [10] },
    { id: 101, name: 'Done', position: 1, wipLimit: 2, statusIds: [11] },
  ],
  components: [],
  versions: [],
  fields: [],
  transitions: [],
  members: [],
  sprints: [],
}
const issue = (id: number, statusId: number, assigneeId: string | null) => ({
  id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', createdAt: 0, summary: `Issue ${id}`, typeId: 1, statusId, priority: 3, assigneeId, assigneeName: assigneeId, dueDate: null, startDate: null,
  points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, resolved: false, flagged: false, updatedAt: 0,
})
const setup = { id: 5, name: 'Website', kind: 'kanban', query: '', settings: { everywhere: false, swimlane: 'none', cardFields: ['priority', 'points'], quickFilters: [{ name: 'Urgent', query: 'priority = Highest' }], lanes: [] } }
const board = { frame, project, config, boards: [{ id: 5, name: 'Website', kind: 'kanban' }], quick: [], board: { setup, types: [], placed: [], columns: config.columns, issues: [issue(1, 10, 'maya'), issue(2, 10, null), issue(3, 11, null)], sprints: [] }, panel: null }

test('a dropped card moves to the status of its column, between its neighbours', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })

  await page.fire(page.find('Board', 'Website'), 'move', { card: '1', column: '101', index: 0 })

  expect(page.visits.filter((entry) => entry.method === 'post')).toEqual([{ method: 'post', path: '/issues/1/move', data: { to: { columnId: 101, beforeId: 3 }, back: '/WEB/board' } }])
  page.close()
})

test('the quick filter keeps only my issues', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })

  await page.change(page.find('ToggleChip', 'My issues'), true)

  expect(page.find('Board', 'Website').props.cards.map((card) => card.id)).toEqual(['1'])
  page.close()
})

test('the directory says so when there is no project', async () => {
  const page = await openPage({ view: 'Directory', data: { frame: { ...frame, projects: [] }, found: [], q: '', archived: false } })

  expect(page.all('Empty').map((empty) => empty.props.title)).toEqual(['No projects yet'])
  page.close()
})

test('a new issue can be an epic and is sent to its project', async () => {
  const types = [...config.types, { id: 2, name: 'Epic', icon: 'bolt', color: '#9334e6', level: 0 }]
  const page = await openPage({ view: 'ProjectBoard', data: board, visit: (visit): Reply => (visit.method === 'get' ? { value: { types, people: [] } } : { value: { key: 'WEB-9' } }) })

  await page.press(page.find('NavAction', 'Create issue'))

  expect(page.find('Select', 'Type').props.options.map((option) => option.label)).toEqual(['Task', 'Epic'])
  await page.change(page.find('TextField', 'Summary'), 'Launch')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.slice(-2)).toMatchObject([
    { method: 'post', path: '/WEB/issues', data: { issue: { typeId: 1, summary: 'Launch' } } },
    { method: 'get', path: '/WEB/board' },
  ])
  expect(page.find('Toast').props.message).toBe('WEB-9 created')
  page.close()
})

test('a planned sprint starts with the dates of the dialog', async () => {
  const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
  const data = { frame, project: { ...project, kind: 'scrum' }, config, backlog: { issues: [{ ...issue(1, 10, null), sprintId: 7 }], sprints: [sprint], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }, people: [], panel: null }
  const page = await openPage({ view: 'ProjectBacklog', data })

  await page.press(page.find('Button', 'Start sprint'))
  await page.change(page.find('DateField', 'Start date'), '2027-03-01')
  await page.change(page.find('DateField', 'End date'), '2027-03-15')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)

  expect(page.visits).toEqual([
    { method: 'post', path: '/WEB/sprints', data: { sprint: { op: 'start', id: 7, name: 'Sprint 1', goal: '', startsAt: 1803891600, endsAt: 1805101200 }, back: '/WEB/backlog' } },
  ])
  page.close()
})

const detail = {
  issue: issue(1, 10, null), description: null, originalEstimate: null, remainingEstimate: null, timeSpent: 0, worklogs: [], componentIds: [], versionIds: [], values: {},
  links: [], watching: false, votes: 0, voted: false, attachments: [], subtasks: [], comments: [], activity: [], transitions: [], mayEdit: true, reporterName: 'Maya',
}
const panel = { me: 'maya', detail, project, config, people: [] }

test('a quick filter narrows the board and stacks with the others', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })

  await page.change(page.find('ToggleChip', 'Urgent'), true)

  expect(page.visits).toMatchObject([{ method: 'get', path: '/WEB/board?quick=0' }])
  page.close()
})

test('subtasks stand in the lane of their story', async () => {
  const types = [...config.types, { id: 2, name: 'Subtask', icon: 'subdirectory_arrow_right', color: '#1a73e8', level: 2 }]
  const child = { ...issue(4, 10, null), typeId: 2, parentId: 1, parentKey: 'WEB-1', parentSummary: 'Issue 1' }
  const lanes = { ...setup, settings: { ...setup.settings, swimlane: 'parent' } }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, config: { ...config, types }, board: { ...board.board, setup: lanes, issues: [...board.board.issues, child] } } })

  const shown = page.find('Board', 'Website').props as { lanes: { title: string }[]; cards: { id: string; lane: string }[] }

  expect(shown.lanes.map((lane) => lane.title)).toEqual(['WEB-1 Issue 1', 'Without subtasks'])
  expect(shown.cards.filter((card) => card.lane === 'i1').map((card) => card.id)).toEqual(['1', '4'])
  page.close()
})

test('a long backlog shows its real size and loads the next portion', async () => {
  const backlog = { issues: [issue(1, 10, null)], sprints: [], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 950, points: 1200 }
  const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null } })

  await page.press(page.find('Button', 'Show more'))

  expect(page.visits).toMatchObject([{ method: 'get', path: '/WEB/backlog?shown=101' }])
  page.close()
})

test('a sprint without issues cannot start and a row moves into it', async () => {
  const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
  const backlog = { issues: [issue(1, 10, null)], sprints: [sprint], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 1, points: 0 }
  const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null } })

  expect(page.find('Button', 'Start sprint').props.disabled).toBe(true)
  await page.fire(page.find('Table', 'Backlog'), 'action', { row: '1', action: 'move' })
  await page.fire(page.all('CommandPicker').at(-1)!, 'choose', '7')

  expect(page.visits).toMatchObject([{ method: 'post', path: '/issues/1/move', data: { to: { sprintId: 7 } } }])
  page.close()
})

test('a picked file is attached to the issue', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })

  await page.fire(page.find('Menu', 'Add'), 'choose', 'files')
  await page.fire(page.find('FileField', 'Attach a file'), 'change', [{ id: 'up-1', name: 'plan.pdf', size: 9 }])

  expect(page.visits).toEqual([{ method: 'post', path: '/issues/1/attachments', data: { back: '/WEB/issues/WEB-1' }, files: ['up-1'] }])
  page.close()
})

test('an issue is cloned from its menu and the copy opens', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, visit: (): Reply => ({ value: { key: 'WEB-9' } }) })

  await page.fire(page.find('Menu', 'More'), 'choose', 'clone')
  await page.press(page.find('Button', 'Clone'))

  expect(page.visits).toMatchObject([
    { method: 'post', path: '/issues/1/copy', data: { summary: 'CLONE - Issue 1', subtasks: false, links: false } },
    { method: 'get', path: '/WEB/issues/WEB-9' },
  ])
  page.close()
})

test('every main screen shows its tab and its data', async () => {
  const names = { types: config.types, statuses: config.statuses }
  const found = { q: '', offset: 0, error: null, exported: false, page: { issues: [issue(1, 10, 'maya')], total: 1 } }
  const screens = {
    ProjectIssues: { frame, project, config, people: [], found, panel: null },
    ProjectRoadmap: { frame, project, config, roadmap: { epics: [{ ...issue(4, 10, null), dueDate: '2027-02-10' }], progress: [{ epicId: 4, done: 1, total: 2 }] }, panel: null },
    ProjectReleases: { frame, project, releases: [] },
    ProjectReports: { frame, project, names, kind: 'flow', sprints: [], days: 30, report: { outcome: null, cycle: null, stays: [], loads: [], tracked: [], gathered: null, sprint: null, burndown: [], velocity: [], flow: [{ at: 1803891600, todo: 3, progress: 1, done: 2 }], throughput: [], sprintDone: 0, sprintOpen: 0 } },
    ProjectBoardSetup: { frame, project, config, board: setup, isMain: true },
    ProjectSettings: { frame, project, config, boards: board.boards, rules: [], runs: [], people: [] },
  }
  for (const [view, data] of Object.entries(screens)) {
    const page = await openPage({ view, data })
    expect(page.all('AppHeader').length, view).toBe(1)
    page.close()
  }
  const search = await openPage({ view: 'Search', data: { frame, names, found } })
  expect(search.find('Table').props.rows.map((row) => row.id)).toEqual(['1'])
  search.close()
})

test('the issue list sorts by a column and moves checked rows together', async () => {
  const found = { q: 'labels = ports', offset: 0, error: null, exported: false, page: { issues: [issue(1, 10, 'maya'), issue(2, 10, null)], total: 120 } }
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null } })
  const table = page.find('Table', 'Issues')

  await page.fire(table, 'sort', { column: 'due', descending: true })
  await page.fire(table, 'page', 'next')
  await page.fire(table, 'select', ['1', '2'])

  expect(page.visits.filter((entry) => entry.path.includes('issues')).map((entry) => decodeURIComponent(entry.path.replaceAll('+', ' ')))).toEqual(['/WEB/issues?q=labels = ports ORDER BY due DESC', '/WEB/issues?q=labels = ports&offset=50'])
  expect(page.all('Text').flatMap((node) => node.children)).toContain('2 selected')
  page.close()
})

test('an epic keeps its length when its card moves to another month', async () => {
  const epic = { ...issue(4, 10, null), startDate: '2027-02-10', dueDate: '2027-02-20' }
  const data = { frame, project, config, roadmap: { epics: [epic], progress: [] }, panel: null }
  const page = await openPage({ view: 'ProjectRoadmap', data })
  const board = page.find('Board', 'Roadmap')
  const at = board.props.columns.findIndex((column) => column.id === board.props.cards[0]!.column)

  await page.fire(board, 'move', { card: '4', column: board.props.columns[at + 1]!.id, index: 0 })

  const { startDate, dueDate } = (page.visits[0]!.data as { patch: { startDate: string; dueDate: string } }).patch
  expect(Date.parse(dueDate) - Date.parse(startDate)).toBe(10 * 86_400_000)
  page.close()
})

test('an issue dropped into a sprint is planned between its neighbours', async () => {
  const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
  const issues = [issue(1, 10, null), { ...issue(2, 10, null), sprintId: 7 }]
  const data = { frame, project: { ...project, kind: 'scrum' }, config, backlog: { issues, sprints: [sprint], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }, people: [], panel: null }
  const page = await openPage({ view: 'ProjectBacklog', data })

  await page.change(page.find('Select', 'View'), 'plan')
  await page.fire(page.find('Board', 'Backlog'), 'move', { card: '1', column: '7', index: 1 })

  expect(page.visits).toEqual([{ method: 'post', path: '/issues/1/move', data: { to: { sprintId: 7, afterId: 2 }, back: '/WEB/backlog' } }])
  page.close()
})

test('what is typed into needed fields is sent in the form of the field', () => {
  const fields = [{ id: 4, name: 'Crew', kind: 'number', options: [] }, { id: 5, name: 'Tide', kind: 'multiselect', options: ['High', 'Low'] }]
  const typed = { ...NO_EXTRA, texts: { points: '2,5', originalEstimate: '1h 30m', labels: 'calm  sea', 'field:4': '3' }, values: { 5: ['Low'] } }
  expect(sentWith(typed, fields)).toMatchObject({ points: 2.5, originalEstimate: 90, labels: ['calm', 'sea'], values: { 4: 3, 5: ['Low'] } })
  const rest = { assigneeId: null, description: null }
  expect(missingIn(['assignee', 'points', 'dueDate', 'field:4', 'field:5'], { ...sentWith(typed, fields), ...rest })).toEqual(['assignee', 'dueDate'])
  expect(sentWith(NO_EXTRA, fields)).toMatchObject({ points: null, originalEstimate: null, dueDate: null, labels: [], values: {} })
})

test('both languages hold the same texts', () => {
  expect(Object.keys({ ...de, ...deSetup, ...deTools }).sort()).toEqual(Object.keys({ ...en, ...enSetup, ...enTools }).sort())
})

test('the query field suggests own fields, relations and functions', () => {
  const own = { ...config, fields: [{ id: 1, name: 'Team size', kind: 'select', options: ['Small', 'Large'] }] }
  const labels = (text: string) => suggest(text, own as never).map((entry) => entry.label)
  expect(labels('status ')).toContain('WAS')
  expect(labels('status was ')).toEqual(own.statuses.map((status) => status.name).slice(0, 6))
  expect(labels('"Team size" = S')).toEqual(['Small'])
  expect(suggest('project = WEB AND "Team size" = S', own as never)[0]?.text).toBe('project = WEB AND "Team size" = Small ')
  expect(labels('due < startOfM')).toEqual(['startOfMonth()'])
  expect(ordered('a = b order by "Team size" DESC', 'key ASC')).toBe('a = b ORDER BY key ASC')
})
