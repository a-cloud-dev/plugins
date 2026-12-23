import { ordered, suggest } from './suggest.ts'
import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { chartOf, rolling, weekly } from './report-charts.ts'
import { missingIn, NO_EXTRA, sentWith } from './needed-fields.tsx'
import { de, en } from './messages/index.ts'

const project = { id: 1, key: 'WEB', name: 'Website', leadName: 'Maya', color: '#4f5bd5', kind: 'kanban', archived: false, starred: false, role: 3, rights: { comment: 2, sprints: 3, archive: 3, remove: 3 }, openIssues: 2, description: '', leadId: 'maya' }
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
  security: [{ id: 3, name: 'Board only', standard: false, least: 3, people: [] }],
}
const issue = (id: number, statusId: number, assigneeId: string | null) => ({
  id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', createdAt: 0, summary: `Issue ${id}`, typeId: 1, statusId, priority: 3, assigneeId, assigneeName: assigneeId, dueDate: null, startDate: null,
  points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, securityId: null, resolved: false, flagged: false, archived: false, updatedAt: 0,
})
const OWN = { from: null, key: null, with: [], hidden: 0 }
const setup = { id: 5, name: 'Website', kind: 'kanban', query: '', settings: { everywhere: false, swimlane: 'none', cardFields: ['priority', 'points'], quickFilters: [{ name: 'Urgent', query: 'priority = Highest' }], lanes: [] } }
const board = { frame, project, config, boards: [{ id: 5, name: 'Website', kind: 'kanban' }], quick: [], board: { setup, types: [], placed: [], since: [], columns: config.columns, issues: [issue(1, 10, 'maya'), issue(2, 10, null), issue(3, 11, null)], sprints: [] }, panel: null }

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

test('a line typed at the foot of a column becomes an issue there, and a refusal is said', async () => {
  let refused = true
  const page = await openPage({ view: 'ProjectBoard', data: board, visit: ({ method }): Reply => (method === 'get' ? {} : refused ? { errors: { summary: 'Too long.' } } : { value: { key: 'WEB-9' } }) })
  const type = () => page.fire(page.find('Board'), 'quickadd', { column: '100', title: ' Lamp ' })

  await type()
  expect(page.find('Callout').props.tone).toBe('danger')
  refused = false
  await type()
  expect(page.visits.slice(-2)).toMatchObject([
    { method: 'post', path: '/WEB/issues', data: { issue: { typeId: 1, summary: 'Lamp', statusId: 10 } } },
    { method: 'get', path: '/WEB/board' },
  ])
  expect(page.all('Callout')).toHaveLength(0)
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

  await page.fire(page.find('Section', 'Sprint 1'), 'action', 'start')
  await page.change(page.find('DateField', 'Start date'), '2027-03-01')
  await page.change(page.find('DateField', 'End date'), '2027-03-15')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)

  expect(page.visits).toEqual([
    { method: 'post', path: '/WEB/sprints', data: { sprint: { op: 'start', id: 7, name: 'Sprint 1', goal: '', startsAt: 1803891600, endsAt: 1805101200 }, back: '/WEB/backlog' } },
  ])
  page.close()
})

const detail = {
  issue: issue(1, 10, null), description: null, originalEstimate: null, remainingEstimate: null, timeSpent: 0, goals: [], sprintName: null, worklogs: [], componentIds: [], versionIds: [], values: {},
  links: [], watchers: [], watching: false, votes: 0, voted: false, attachments: [], subtasks: [], comments: [], activity: [], transitions: [], mayEdit: true, reporterName: 'Maya',
}
const picks = { labels: ['harbour'], parents: [{ id: 4, key: 'WEB-4', summary: 'Launch' }] }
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

  expect(page.find('Section', 'Sprint 1').props.actions).toMatchObject([{ id: 'edit' }, { id: 'start', disabled: true }])
  await page.fire(page.find('List', 'Sprint 1'), 'move', { items: ['1'], list: '7', before: null })

  expect(page.visits).toMatchObject([{ method: 'post', path: '/issues/1/move', data: { to: { sprintId: 7 } } }])
  page.close()
})

test('the status of a subtask changes in the list of its issue', async () => {
  const data = { ...panel, detail: { ...detail, subtasks: [issue(2, 10, null)] } }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: data } })

  await page.fire(page.find('ListItem', 'Issue 2'), 'action', 'status')
  await page.fire(page.all('CommandPicker').find((picker) => picker.props.placeholder === 'WEB-2')!, 'choose', '20')

  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/2/move', data: { to: { statusId: 20 } } })
  page.close()
})

test('a picked file is attached to the issue', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })

  await page.fire(page.find('Menu', 'Add file, subtask, link …'), 'choose', 'files')
  await page.fire(page.find('FileField', 'Attach a file'), 'change', [{ id: 'up-1', name: 'plan.pdf', size: 9 }])

  expect(page.visits.filter((visit) => visit.method !== 'get')).toEqual([{ method: 'post', path: '/issues/1/attachments', data: { back: '/WEB/issues/WEB-1' }, files: ['up-1'] }])
  page.close()
})

test('an issue is cloned from its menu and the copy opens', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, visit: ({ path }): Reply => ({ value: path.endsWith('/picks') ? picks : { key: 'WEB-9' } }) })

  await page.fire(page.find('Menu', 'More'), 'choose', 'clone')
  await page.press(page.find('Button', 'Clone'))

  expect(page.visits.filter((visit) => !visit.path.endsWith('/picks'))).toMatchObject([
    { method: 'post', path: '/issues/1/copy', data: { summary: 'CLONE - Issue 1', subtasks: false, links: false } },
    { method: 'get', path: '/WEB/issues/WEB-9' },
  ])
  page.close()
})

test('parent, label, watcher and reporter change in place and one stream tells what happened', async () => {
  const activity = [
    { id: 9, actorId: 'maya', actorName: 'Maya', at: 1803891630, field: 'priority', oldValue: '3', newValue: '4' },
    { id: 8, actorId: 'maya', actorName: 'Maya', at: 1803891600, field: 'flag', oldValue: null, newValue: 'on' },
  ]
  const comments = [{ id: 3, authorId: 'maya', authorName: 'Maya', body: null, bodyText: '', createdAt: 1803891700, editedAt: null, audience: null }]
  const people = [{ id: 'maya', name: 'Maya' }, { id: 'jonas', name: 'Jonas' }]
  const data = { frame, project, panel: { ...panel, people, detail: { ...panel.detail, activity, comments } } }
  const page = await openPage({ view: 'ProjectIssue', data, visit: (): Reply => ({ value: picks }) })

  await page.fire(page.find('Select', 'Parent'), 'change', '4')
  await page.fire(page.find('Select', 'Reporter'), 'change', 'jonas')
  await page.press(page.all('Button').find((button) => JSON.stringify(button).includes('More fields (')) ?? page.find('Button', 'More fields'))
  await page.fire(page.find('MultiSelectField', 'Watchers'), 'change', ['jonas'])
  await page.fire(page.find('MultiSelectField', 'Labels'), 'change', [' new'])
  await page.fire(page.find('TextField', 'New label…'), 'commit', 'deck  night')

  const back = '/WEB/issues/WEB-1'
  expect(page.visits.filter((visit) => visit.method !== 'get')).toMatchObject([
    { method: 'patch', path: '/issues/1', data: { patch: { parentId: 4 }, back } },
    { method: 'patch', path: '/issues/1', data: { patch: { reporterId: 'jonas' }, back } },
    { method: 'put', path: '/issues/1/watch', data: { person: 'jonas', watching: true, back } },
    { method: 'patch', path: '/issues/1', data: { patch: { labels: ['deck', 'night'] }, back } },
  ])
  const said = () => page.all('Text').map((text) => text.children?.join('') ?? '')
  expect(said().some((text) => text.startsWith('Maya flagged the issue, changed the priority from 3 to 4 · '))).toBe(true)
  page.close()
})

test('every main screen shows its tab and its data', async () => {
  const names = { types: config.types, statuses: config.statuses }
  const found = { q: '', offset: 0, error: null, exported: false, page: { issues: [issue(1, 10, 'maya')], total: 1 } }
  const screens = {
    ProjectIssues: { frame, project, config, people: [], found, panel: null },
    ProjectRoadmap: { frame, project, config, roadmap: { epics: [{ ...issue(4, 10, null), dueDate: '2027-02-10' }], progress: [{ epicId: 4, done: 1, total: 2 }], children: [], links: [], milestones: [] }, panel: null },
    ProjectReleases: { frame, project, releases: [] },
    ProjectReports: { frame, project, names, kind: 'flow', sprints: [], days: 30, report: { outcome: null, cycle: null, stays: [], loads: [], tracked: [], gathered: null, sprint: null, burndown: [], velocity: [], flow: [{ at: 1803891600, todo: 3, progress: 1, done: 2 }], throughput: [], sprintDone: 0, sprintOpen: 0 } },
    ProjectBoardSetup: { frame, project, config, board: setup, isMain: true },
    ProjectSettings: { frame, project, config, boards: board.boards, rules: [], runs: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] },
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

test('the roadmap shows epics with their issues, saves a moved bar and links two rows', async () => {
  const epic = { ...issue(4, 10, null), startDate: '2027-02-10', dueDate: '2027-02-20' }
  const child = { ...issue(5, 10, null), parentId: 4, sprintId: 7 }
  const sprints = [{ id: 7, name: 'Sprint 1', goal: '', state: 'active', startsAt: 1803891600, endsAt: 1805101200 }]
  const roadmap = { epics: [epic], progress: [{ epicId: 4, done: 1, total: 4 }], children: [child], links: [{ source: 4, target: 5 }, { source: 4, target: 99 }], milestones: [{ date: '2027-03-01', name: '1.0' }] }
  const page = await openPage({ view: 'ProjectRoadmap', data: { frame, project, config: { ...config, sprints }, roadmap, panel: null } })
  const timeline = page.find('Timeline', 'Roadmap')

  expect(timeline.props.rows).toMatchObject([{ id: '4', start: '2027-02-10', end: '2027-02-20', progress: 0.25 }, { id: '5', parent: '4', start: '2027-03-01', end: '2027-03-15' }])
  expect(timeline.props.links).toEqual([{ source: '4', target: '5' }])
  await page.fire(timeline, 'move', { id: '4', start: '2027-02-12', end: '2027-02-22' })
  await page.fire(timeline, 'link', { from: '5', to: '4' })

  expect(page.visits).toEqual([
    { method: 'patch', path: '/issues/4', data: { patch: { startDate: '2027-02-12', dueDate: '2027-02-22' }, back: '/WEB/roadmap' } },
    { method: 'post', path: '/issues/5/links', data: { issue: 'WEB-4', kind: 'blocks', back: '/WEB/roadmap' } },
  ])
  page.close()
})

test('issues dropped into a sprint are planned between their neighbours', async () => {
  const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
  const issues = [issue(1, 10, null), issue(3, 10, null), { ...issue(2, 10, null), sprintId: 7 }]
  const data = { frame, project: { ...project, kind: 'scrum' }, config, backlog: { issues, sprints: [sprint], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }, people: [], panel: null }
  const page = await openPage({ view: 'ProjectBacklog', data, visit: (visit): Reply => (visit.path === '/bulk' ? { value: { changed: 2, failed: 0 } } : {}) })

  await page.fire(page.find('List', 'Backlog'), 'move', { items: ['1'], list: '7', before: null })
  await page.fire(page.find('List', 'Sprint 1'), 'move', { items: ['1', '3'], list: '7', before: '2' })
  await page.fire(page.find('List', 'Sprint 1'), 'add', 'Paint the pier')

  expect(page.visits.filter((entry) => entry.method === 'post')).toMatchObject([
    { method: 'post', path: '/issues/1/move', data: { to: { sprintId: 7, afterId: 2 }, back: '/WEB/backlog' } },
    { method: 'post', path: '/bulk', data: { bulk: { ids: [1, 3], sprintId: 7, beforeId: 2 } } },
    { method: 'post', path: '/WEB/issues', data: { issue: { typeId: 1, summary: 'Paint the pier', sprintId: 7 } } },
  ])
  page.close()
})

test('a burndown is a line with its ideal and stops today', () => {
  const report = { burndown: [{ at: 1803891600, remaining: 8, ideal: 8, scope: 8, done: 0 }, { at: 1803978000, remaining: null, ideal: 4, scope: null, done: null }] }
  const chart = chartOf('burndown', report as never, (key) => key)

  expect(chart).toMatchObject({ kind: 'line', x: { values: ['2027-03-01', '2027-03-02'] }, series: [{ values: [8, null] }], target: { values: [8, 4] } })
  expect(rolling([1, 1, 4, 1, 1])).toEqual([2, 1.75, 1.6, 1.75, 2])
  expect(weekly(Array.from({ length: 90 }, (_, at) => ({ at, created: 1, resolved: 0 }))).reduce((sum, week) => sum + week.created, 0)).toBe(90)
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
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
})

test('the query field suggests own fields, relations and functions', () => {
  const own = { ...config, fields: [{ id: 1, name: 'Team size', kind: 'select', options: ['Small', 'Large'] }] }
  const labels = (text: string) => suggest(text, { config: own as never }).map((entry) => entry.label)
  expect(labels('status ')).toContain('WAS')
  expect(labels('status was ')).toEqual(own.statuses.map((status) => status.name).slice(0, 6))
  expect(labels('"Team size" = S')).toEqual(['Small'])
  expect(suggest('project = WEB AND "Team size" = S', { config: own as never })[0]?.text).toBe('project = WEB AND "Team size" = Small ')
  expect(labels('due < startOfM')).toEqual(['startOfMonth()'])
  expect(ordered('a = b order by "Team size" DESC', 'key ASC')).toBe('a = b ORDER BY key ASC')
})

test('a security level is set up in place and chosen for a new issue', async () => {
  const people = [{ id: 'maya', name: 'Maya' }]
  const settings = await openPage({ view: 'ProjectSettings', data: { frame, project, config, boards: [], rules: [], runs: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people }, visit: () => ({}) })
  await settings.fire(settings.find('Tabs', 'Settings'), 'change', 'members')
  await settings.press(settings.find('Button', 'Add security level'))
  await settings.change(settings.find('TextField', 'Level name'), 'Salaries')
  await settings.change(settings.find('MultiSelectField', 'People'), ['maya'])
  await settings.fire(settings.find('Form', 'Security levels'), 'submit', null)
  expect(settings.visits.at(-1)).toMatchObject({ method: 'post', path: '/WEB/config', data: { change: { action: 'setSecurity', level: { id: null, name: 'Salaries', least: null, people: ['maya'], standard: false } } } })
  settings.close()

  const secret = { ...issue(1, 10, null), securityId: 3 }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, board: { ...board.board, issues: [secret] } }, visit: ({ method }): Reply => (method === 'get' ? { value: { types: config.types, people, security: config.security } } : { value: { key: 'WEB-9' } }) })
  expect(page.find('Board', 'Website').props.cards[0]?.leading?.map((mark) => ('label' in mark ? mark.label : ''))).toContain('Not visible to everyone')
  await page.press(page.find('NavAction', 'Create issue'))
  await page.change(page.find('TextField', 'Summary'), 'Raise')
  await page.change(page.find('Select', 'Visible to'), '3')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.find((entry) => entry.method === 'post')).toMatchObject({ data: { issue: { summary: 'Raise', securityId: 3 } } })
  page.close()
})

test('a type gets its own workflow and new steps belong to it', async () => {
  const ways = [{ id: 20, typeId: null, name: 'Done', fromStatusId: null, toStatusId: 11, gate: null }]
  const show = (transitions: { id: number; typeId: number | null; name: string; fromStatusId: null; toStatusId: number; gate: null }[]) => openPage({ view: 'ProjectSettings', data: { frame, project, config: { ...config, transitions }, boards: [], rules: [], runs: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }, visit: () => ({}) })
  const shared = await show(ways)
  await shared.fire(shared.find('Tabs', 'Settings'), 'change', 'workflow')
  await shared.change(shared.find('Select', 'Workflow of'), '1')
  await shared.press(shared.find('Button', 'Give it its own workflow'))
  expect(shared.visits.at(-1)?.data).toMatchObject({ change: { action: 'ownWorkflow', typeId: 1, own: true } })
  shared.close()

  const own = await show([...ways, { id: 21, typeId: 1, name: 'Done', fromStatusId: null, toStatusId: 11, gate: null }])
  await own.fire(own.find('Tabs', 'Settings'), 'change', 'workflow')
  await own.change(own.find('Select', 'Workflow of'), '1')
  const graph = own.find('Graph', 'Drawing of the workflow')
  expect(graph.props.edges).toEqual([{ source: 'any', target: '11' }])
  await own.fire(graph, 'connect', { from: '10', to: '11' })
  const added = { change: { action: 'addTransition', typeId: 1, fromStatusId: 10, toStatusId: 11 } }
  expect(own.visits.at(-1)?.data).toMatchObject(added)
  await own.fire(graph, 'move', { id: 'any', x: 40, y: -8 })
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'placeStatus', id: null, at: [40, -8] } })
  await own.fire(graph, 'disconnect', { from: 'any', to: '11' })
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'removeTransition', id: 21 } })
  await own.fire(graph, 'add', { x: 5, y: 6 })
  await own.change(own.find('TextField', 'Name of the status'), 'Review')
  await own.press(own.all('Button').filter((button) => button.props.type === 'submit' && !button.props.disabled).at(-1)!)
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'addStatus', name: 'Review', at: [5, 6] } })
  await own.fire(graph, 'open', '10')
  expect(own.find('TextField', 'Status: To Do')).toBeDefined()

  await own.change(own.find('ToggleChip', 'As a drawing'), false)
  await own.change(own.find('MultiSelectField', 'From To Do to'), ['11'])
  expect(own.visits.at(-1)?.data).toMatchObject(added)
  own.close()
})

test('settings from another project are shown as such and can be left', async () => {
  const props = { project, config, boards: [], rules: [], runs: [], people: [] }
  const other = { ...project, id: 2, key: 'OPS', name: 'Operations' }
  const own = await openPage({ view: 'ProjectSettings', data: { ...props, frame: { ...frame, projects: [project, other] }, shared: OWN }, visit: () => ({}) })
  const pick = own.all('Select').find((select) => select.props.label === 'Settings from' && select.props.options.length === 2)
  await own.change(pick!, 'OPS')
  await own.press(own.find('Button', 'Use these settings'))
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'follow', project: 'OPS' } })
  own.close()

  const page = await openPage({ view: 'ProjectSettings', data: { ...props, frame, shared: { from: 'Operations', key: 'OPS', with: [], hidden: 0 }, days_off: { weekdays: [], dates: [] }, drawing: {} }, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'workflow')
  expect(page.all('Select').some((select) => select.props.label === 'Workflow of')).toBe(false)
  await page.press(page.find('Button', 'Use own settings'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'follow', project: null } })
  page.close()
})

test('dates tried out in a plan stay with me until they are applied together', async () => {
  const other = { ...project, id: 2, key: 'OPS', name: 'Operations' }
  const epic = (id: number, projectId: number) => ({ id, projectId, key: `E-${id}`, summary: `Epic ${id}`, startDate: '2027-01-04', dueDate: '2027-01-08', parentId: null, sprintId: null, resolved: false })
  const roadmap = { epics: [epic(1, 1), epic(2, 2)], progress: [], children: [], links: [{ source: 1, target: 2 }], milestones: [] }
  const sprints = [{ id: 7, projectId: 1, name: 'Sprint 7', state: 'active', startsAt: null, endsAt: null, points: 18, unsizedIssues: 0, capacity: 15, usual: null }]
  const plan = { projects: [1, 2], roadmap, sprints, people: [] }
  const page = await openPage({ view: 'Plans', data: { frame: { ...frame, projects: [project, other] }, plan, asked: '', panel: null }, visit: () => ({}) })
  const rows = () => page.find('Timeline', 'Plan').props.rows
  expect(rows().map((row) => row.id)).toEqual(['p1', '1', 'p2', '2'])
  expect(page.find('ListItem', 'Sprint 7').props.meta).toBe('18 of 15 points · 3 points too many')

  await page.change(page.find('ToggleChip', 'Try out'), true)
  await page.fire(page.find('Timeline', 'Plan'), 'move', { id: '2', start: '2027-02-01', end: '2027-02-05' })
  expect(page.visits).toEqual([])
  expect(rows()[3]).toMatchObject({ start: '2027-02-01', end: '2027-02-05' })
  await page.fire(page.find('Timeline', 'Plan'), 'move', { id: 'p1', start: '2027-01-11', end: '2027-01-15' })
  expect(rows()[1]).toMatchObject({ start: '2027-01-11', end: '2027-01-15' })
  await page.press(page.find('Button', 'Apply'))
  expect(page.visits[0]).toMatchObject({ method: 'post', path: '/plan', data: { shifts: [{ id: 2, start: '2027-02-01', end: '2027-02-05' }, { id: 1, start: '2027-01-11', end: '2027-01-15' }], back: '/plan' } })
  page.close()
})
