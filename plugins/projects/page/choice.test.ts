import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { colourOf } from './board-model.ts'
import { choiceOf, writtenOf } from './board-choice.ts'
import type { IssueRow } from './types.ts'
import { readQuery, writeQuery } from './narrowing.ts'

const project = { id: 1, key: 'WEB', name: 'Website', color: '#4f5bd5', kind: 'scrum', archived: false, role: 3, rights: {}, leadId: null }
const frame = { me: 'maya', projects: [project], filters: [] }
const types = [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1 }, { id: 2, name: 'Bug', icon: 'bug_report', color: '#d33', level: 1 }]
const config = { types, statuses: [{ id: 10, name: 'To Do', category: 'todo', position: 0 }], components: [], versions: [], fields: [], transitions: [], members: [], sprints: [], security: [] }
const issue = (id: number, changes: object) => ({ id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', createdAt: 0, summary: `Issue ${id}`, typeId: 1, statusId: 10, priority: 3, assigneeId: null, assigneeName: null, dueDate: null, startDate: null, points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, resolved: false, flagged: false, updatedAt: 0, ...changes })
const issues = [
  issue(1, { assigneeId: 'maya', assigneeName: 'Maya', labels: ['a', 'b', 'c', 'd'] }),
  issue(2, { assigneeId: 'jonas', assigneeName: 'Jonas', typeId: 2 }),
  issue(3, { assigneeId: 'aiko', assigneeName: 'Aiko' }),
  issue(4, {}),
]
const setup = { id: 5, name: 'Website', kind: 'kanban', query: '', settings: { everywhere: false, swimlane: 'none', cardFields: ['labels'], quickFilters: [], lanes: [], colourBy: 'none', colours: [] } }
const data = { frame, project, config, boards: [{ id: 5, name: 'Website', kind: 'kanban' }], quick: [], only: '', panel: null, board: { setup, types: [], placed: [], since: [], columns: [{ id: 100, name: 'To Do', position: 0, wipLimit: null, statusIds: [10] }], issues, sprints: [] } }

type Page = Awaited<ReturnType<typeof openPage>>
const cards = (page: Page) => page.find('Board', 'Website').props.cards.map((card) => card.id)

test('several people narrow the board together and the address keeps the choice', async () => {
  const page = await openPage({ view: 'ProjectBoard', data })

  await page.change(page.find('ToggleChip', 'Jonas'), true)
  await page.change(page.find('ToggleChip', 'Aiko'), true)

  expect(cards(page)).toEqual(['2', '3'])
  expect(page.visits.at(-1)?.path).toBe(`/WEB/board?only=${encodeURIComponent('u:jonas,u:aiko')}`)
  await page.fire(page.find('MultiSelectField', 'Type'), 'change', ['Bug'])
  expect(cards(page)).toEqual(['2'])
  await page.press(page.find('Button', 'Clear filters'))
  expect(cards(page)).toHaveLength(4)
  page.close()
})

test('a shared address narrows the board and a card shows two labels and the number of the rest', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...data, only: 'l:c' } })

  const [card] = page.find('Board', 'Website').props.cards
  expect(cards(page)).toEqual(['1'])
  expect(card?.marks?.map((mark) => 'text' in mark && mark.text)).toEqual([false, 'WEB-1', '#a', '#b', '+2', false])
  expect(choiceOf(writtenOf({ ...choiceOf(''), labels: ['x,y:z'], people: [''] }))).toMatchObject({ labels: ['x,y:z'], people: [''] })
  page.close()
})

test('a new issue takes sprint, epic and labels from the further fields', async () => {
  const options = { me: 'maya', types, people: [], epics: [{ id: 40, key: 'WEB-40', summary: 'Launch' }], labels: ['design'], sprints: [{ id: 7, name: 'Sprint 7' }] }
  const page = await openPage({ view: 'Goals', data: { frame, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => ({ value: visit.method === 'get' ? options : { key: 'WEB-9' } }) })

  await page.press(page.find('NavAction', 'Create issue'))
  expect(page.all('Select').some((select) => select.props.label === 'Sprint')).toBe(false)
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Button', 'More fields'))
  await page.change(page.find('Select', 'Sprint'), '7')
  await page.change(page.find('Select', 'Epic'), '40')
  await page.fire(page.find('MultiSelectField', 'Labels'), 'change', ['design'])
  await page.press(page.find('Hotkey', 'Create'))

  expect(page.visits.find((visit) => visit.method === 'post')).toMatchObject({ path: '/WEB/issues', data: { issue: { sprintId: 7, parentId: 40, labels: ['design'] } } })
  page.close()
})

test('the further fields hold every field of the project that the type does not hide', async () => {
  const layout = { needs: ['components'], hidden: ['originalEstimate'], template: null }
  const versions = [{ id: 5, name: '1.0', archived: false }, { id: 6, name: '0.9', archived: true }]
  const options = { me: 'maya', types: [{ ...types[0]!, layout }], people: [], components: [{ id: 3, name: 'Quay' }], versions, fields: [{ id: 2, name: 'Berth', kind: 'text', options: [] }] }
  const page = await openPage({ view: 'Goals', data: { frame, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => ({ value: visit.method === 'get' ? options : { key: 'WEB-9' } }) })
  await page.press(page.find('NavAction', 'Create issue'))
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.fire(page.find('MultiSelectField', 'Components'), 'change', ['3'])
  await page.press(page.find('Button', 'More fields'))
  expect(page.all('TextField').some((field) => field.props.label === 'Estimate')).toBe(false)
  expect(page.all('MultiSelectField').filter((field) => field.props.label === 'Components')).toHaveLength(1)
  await page.change(page.find('DateField', 'Start date'), '2027-01-04')
  await page.fire(page.find('MultiSelectField', 'Affected versions'), 'change', ['5'])
  await page.change(page.find('TextField', 'Berth'), 'North')
  await page.press(page.find('Hotkey', 'Create'))
  const issue = { startDate: '2027-01-04', componentIds: [3], affectedIds: [5], versionIds: [], values: { 2: 'North' } }
  expect(page.visits.find((visit) => visit.method === 'post')).toMatchObject({ path: '/WEB/issues', data: { issue } })
  page.close()
})

test('an empty dashboard is filled with one press', async () => {
  const names = { projects: [], statuses: [], types: [], people: {} }
  const page = await openPage({ view: 'Dashboard', data: { frame, names, gadgets: [], dashboards: [], chosen: null, wall: false } })

  await page.press(page.find('Button', 'Start with a ready dashboard'))

  const sent = page.visits.at(-1)?.data as unknown as { change: { action: string; gadgets: { kind: string }[] } }
  expect(sent.change.action).toBe('addGadgets')
  expect(sent.change.gadgets.map((gadget) => gadget.kind)).toEqual(['list', 'sprint', 'list', 'count'])
  page.close()
})

const known = { project: ['WEB'], status: ['To Do', 'Done'], kind: ['Task'], sprint: [], labels: ['night'], people: ['Jonas Brandt'] }
const foundBy = (q: string) => ({ q, offset: 0, page: { issues: [], total: 0 }, error: null, exported: '' })
const search = (q: string) => openPage({ view: 'Search', data: { frame, names: { types: [], statuses: [] }, found: foundBy(q) }, visit: (): Reply => ({ value: known }) })
const bar = (page: Page) => page.all('Page')[0]!
const written = (page: Page) => bar(page).props.search?.value
const take = (page: Page, name: string) => page.fire(bar(page), 'command', bar(page).props.search!.commands!.find((command) => command.label.startsWith(`${name} · `))!.id)
const asked = (page: Page) => decodeURIComponent(page.visits.at(-1)?.path ?? '')

test('menus narrow the search, one tick each, and keep the words and the order', async () => {
  const page = await search('text ~ "lamp" AND status = "To Do" ORDER BY priority DESC')
  const tick = (label: string) => page.find('Checkbox', label)

  expect(written(page)).toBe('lamp')
  expect(tick('To Do').props.checked).toBe(true)
  await page.change(tick('Done'), true)
  expect(asked(page)).toBe('/search?q=text ~ "lamp" AND status IN ("To Do", Done) ORDER BY priority DESC')
  await page.change(tick('Me'), true)
  expect(asked(page)).toBe('/search?q=text ~ "lamp" AND status = "To Do" AND assignee = currentUser() ORDER BY priority DESC')
  await page.fire(bar(page), 'search', 'buoy')
  expect(asked(page)).toBe('/search?q=text ~ "buoy" AND status = "To Do" ORDER BY priority DESC')
  page.close()
})

test('a written query is still written, with the names of values it knows', async () => {
  const page = await search('')

  await page.fire(bar(page), 'searchchange', 'labels = ')
  await take(page, 'night')
  expect(written(page)).toBe('labels = night ')
  await page.fire(bar(page), 'searchchange', 'assignee = jon')
  await take(page, 'Jonas Brandt')
  expect(written(page)).toBe('assignee = "Jonas Brandt" ')
  page.close()
})

test('a query is read into choices, words and what no menu can show', () => {
  const back = (query: string) => writeQuery(readQuery(query))
  expect(readQuery('light and dark').words).toBe('light and dark')
  expect(readQuery('stock in the harbour').words).toBe('stock in the harbour')
  expect(readQuery('assignee IN (currentUser(), EMPTY)').chosen.assignee).toEqual(['currentUser()', 'EMPTY'])
  expect(readQuery('status = Done OR type = Bug')).toMatchObject({ rest: '(status = Done OR type = Bug)', chosen: { status: [] } })
  expect(readQuery('status != Done AND type = Bug')).toMatchObject({ rest: 'status != Done', chosen: { type: ['Bug'] } })
  expect(back('labels = "say \\"hi\\"" ORDER BY due ASC')).toBe('labels = "say \\"hi\\"" ORDER BY due ASC')
  expect(back('due <= 7d AND (type = Bug OR type = Task) AND priority IN (high, highest)')).toBe('due <= 7d AND (type = Bug OR type = Task) AND priority IN (high, highest)')
})

test('the start value of an own field stands in the dialog and can be taken away', async () => {
  const fields = [{ id: 4, name: 'Berth', kind: 'text', options: [] }, { id: 5, name: 'Sea', kind: 'select', options: ['Calm', 'Rough'] }]
  const layout = { start: { priority: null, assignee: null, labels: [], values: { 4: 'North', 5: 'Calm' } }, needs: [], hidden: [], template: null }
  const page = await openPage({ view: 'Goals', data: { frame, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => ({ value: visit.method === 'get' ? { types: [{ ...types[0], layout }], fields } : { key: 'WEB-9' } }) })

  await page.press(page.find('NavAction', 'Create issue'))
  await page.press(page.find('Button', 'More fields'))
  expect(page.find('TextField', 'Berth').props.value).toBe('North')
  await page.change(page.find('TextField', 'Berth'), '')
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))

  expect(page.visits.find((visit) => visit.method === 'post')).toMatchObject({ data: { issue: { values: { 4: null, 5: 'Calm' } } } })
  page.close()
})

test('a card takes its colour from the chosen rule', () => {
  const placed = new Map([[2, { issue: 2, column: null, lane: null, colour: 'Ours' }]])
  const by = (colourBy: string, at: number) => colourOf({ types, placed, setup: { ...setup, settings: { ...setup.settings, colourBy, colours: [{ name: 'Ours', query: 'x', signal: 'teal' }] } } }, issues[at]! as unknown as IssueRow)

  expect(by('none', 0)).toBeUndefined()
  expect(by('query', 1)).toBe('teal')
  expect(by('query', 0)).toBeUndefined()
  expect(by('priority', 0)).toBe('amber')
  expect(by('assignee', 3)).toBeUndefined()
  expect(by('type', 0)).not.toBe(by('type', 1))
})

test('gadgets show ages, releases, changes and a text', async () => {
  const names = { projects: [], statuses: [], types: [], people: {} }
  const blank = { total: 3, issues: [], buckets: [], columns: [], lines: [], weeks: [], sprints: [], burndown: [], days: [], stays: [], ahead: [], changes: [], error: null }
  const gadget = (id: number, kind: string, more: object, query = '') => ({ ...blank, gadget: { id, title: kind, kind, query, groupBy: null, across: null }, ...more })
  const change = { id: 4, actorName: 'Maya', field: 'priority', oldValue: '3', newValue: '4', at: 5 }
  const gadgets = [
    gadget(1, 'age', { days: [{ at: 1_800_000_000, issues: 3, days: 4.5 }, { at: 1_800_604_800, issues: 0, days: null }] }),
    gadget(2, 'releases', { ahead: [{ id: 7, name: 'Summer', project: 'Harbour', projectKey: 'WEB', date: '2027-02-01', issues: 4, done: 1 }] }),
    gadget(3, 'activity', { changes: [{ key: 'WEB-3', summary: 'Sail', kind: 1, priority: 3, person: '', change }] }),
    gadget(5, 'stays', { stays: [{ status: 'In Review', issues: 3, days: 2.5 }] }),
    gadget(4, 'note', {}, 'Stand-up at nine\n\nQuay 4'),
  ]
  const page = await openPage({ view: 'Dashboard', data: { frame, names, gadgets, dashboards: [], chosen: null, wall: false } })
  expect(page.find('Chart', 'age').props.series[0]?.values).toEqual([4.5, null])
  expect(page.find('Chart', 'stays').props.series[0]?.values).toEqual([2.5])
  await page.fire(page.find('Chart', 'stays'), 'press', { series: 'days', at: 0 })
  expect(decodeURIComponent(page.visits.at(-1)?.path ?? '')).toContain('status = "In Review"')
  expect(page.find('ListItem', 'Summer').props).toMatchObject({ to: '/WEB/releases', trailing: [{ value: 0.25 }] })
  expect(page.find('ListItem', 'WEB-3 Sail').props.to).toBe('/WEB/issues/WEB-3')
  expect(page.find('ListItem', 'WEB-3 Sail').props.description).toBe('Maya changed the priority from Medium to High')
  expect(page.all('Text').map((text) => text.children.join(''))).toEqual(expect.arrayContaining(['Stand-up at nine', 'Quay 4']))

  await page.press(page.find('Button', 'Edit'))
  await page.press(page.find('Button', 'Add tile'))
  expect(page.find('Select', 'Shows').props.options?.map(({ label }) => label)).toEqual(['Issue list', 'Issue count', 'Issue count as a ring', 'Issue count by two fields', 'Created and resolved per week', 'Progress of running sprints', 'Burndown of a running sprint', 'Releases ahead', 'What happened last', 'Average age of open issues', 'Average time to resolve', 'Time in status', 'Text'])
  await page.change(page.all('TextField').find(({ props }) => props.label === 'Title' && props.maxLength !== 255)!, 'Where')
  await page.change(page.find('Select', 'Shows'), 'age')
  expect(page.find('TextField', 'Query').props.value).toBe('statusCategory != Done')
  await page.change(page.find('Select', 'Shows'), 'note')
  await page.change(page.find('TextField', 'Text'), 'Quay 5')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { gadget: { title: 'Where', kind: 'note', query: 'Quay 5' } } })
  page.close()
})

test('an issue is created with files, a day and points, and can be opened from the message', async () => {
  const page = await openPage({ view: 'Goals', data: { frame, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => (visit.path === '/WEB/issues' ? { value: { id: 9, key: 'WEB-9' } } : { value: visit.method === 'get' ? { types } : null }) })
  await page.press(page.find('NavAction', 'Create issue'))
  await page.press(page.find('Button', 'More fields'))
  await page.change(page.find('DateField', 'Due date'), '2027-01-08')
  await page.change(page.find('TextField', 'Story points'), '5')
  await page.fire(page.all('FileField')[0]!, 'change', [{ id: 'f1', name: 'deck.txt', size: 4, type: 'text/plain' }])
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))

  const posts = page.visits.filter((visit) => visit.method === 'post')
  expect(posts[0]).toMatchObject({ path: '/WEB/issues', data: { issue: { dueDate: '2027-01-08', points: 5 } } })
  expect(posts[1]).toMatchObject({ path: '/issues/9/attachments', data: { back: '/goals' } })
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.at(-1)?.path).toBe('/WEB/issues/WEB-9')
  page.close()
})

test('a part of a ring or a bar leads to its issues, also by two fields and without a person', async () => {
  const blank = { total: 3, issues: [], buckets: [], columns: [], lines: [], weeks: [], sprints: [], burndown: [], days: [], ahead: [], changes: [], error: null }
  const gadget = (id: number, kind: string, query: string, groupBy: string, across: string | null) => ({ id, title: kind, kind, query, groupBy, across })
  const gadgets = [
    { ...blank, gadget: gadget(1, 'ring', 'project = WEB OR project = OPS ORDER BY due ASC', 'priority', null), buckets: [{ label: '4', count: 2 }, { label: '3', count: 1 }] },
    { ...blank, gadget: gadget(2, 'matrix', 'pier lamp', 'assignee', 'status'), columns: ['In Progress', 'Done'], lines: [{ label: '', total: 3, counts: [1, 2] }] },
  ]
  const page = await openPage({ view: 'Dashboard', data: { frame, names: { projects: [], statuses: [], types: [], people: {} }, gadgets, dashboards: [], chosen: null, wall: false } })
  const ring = page.find('Chart', 'ring')
  expect(ring.props).toMatchObject({ kind: 'ring', x: { values: ['High', 'Medium'], signals: ['orange', 'amber'] } })
  const asked = () => decodeURIComponent(page.visits.at(-1)?.path ?? '')
  await page.fire(ring, 'press', { series: 'issues', at: 0 })
  expect(asked()).toBe('/search?q=(project = WEB OR project = OPS) AND priority = high ORDER BY due ASC')
  await page.fire(page.find('Chart', 'matrix'), 'press', { series: 'In Progress', at: 0 })
  expect(asked()).toBe('/search?q=text ~ "pier lamp" AND assignee is empty AND status = "In Progress"')
  page.close()
})

test('a sprint starts for a number of weeks and its end leads to the report', async () => {
  const sprint = (id: number, state: string) => ({ id, name: `Sprint ${id}`, goal: '', state, startsAt: null, endsAt: null, capacity: null })
  const backlog = { issues: [{ ...issues[0]!, sprintId: 7, resolved: true }, { ...issues[1]!, sprintId: 7, resolved: false }, { ...issues[2]!, sprintId: 8 }], sprints: [sprint(7, 'active'), sprint(8, 'planned')], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }
  const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null }, visit: () => ({}) })
  await page.fire(page.find('ListItem', 'Sprint 8'), 'action', 'start')
  await page.change(page.find('DateField', 'Start date'), '2027-01-04')
  expect(page.find('DateField', 'End date').props.value).toBe('2027-01-18')
  await page.change(page.find('Select', 'Duration'), '3')
  expect(page.find('DateField', 'End date').props.value).toBe('2027-01-25')
  await page.change(page.find('DateField', 'End date'), '2027-01-22')
  expect(page.find('Select', 'Duration').props.value).toBe('')
  await page.press(page.all('Button').findLast((button) => button.children.includes('Cancel'))!)

  await page.fire(page.find('ListItem', 'Sprint 7'), 'action', 'complete')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ sprint: { op: 'complete', id: 7 } })
  await page.press(page.find('Button', 'Open sprint report'))
  expect(page.visits.at(-1)?.path).toBe('/WEB/reports?kind=sprint&sprint=7')
  page.close()
})

test('a sprint in the velocity chart leads to its report', async () => {
  const report = { outcome: null, cycle: null, stays: [], loads: [], tracked: [], gathered: null, sprint: null, burndown: [], velocity: [{ id: 5, sprint: 'Sprint 5', committed: 8, completed: 5 }], flow: [], throughput: [], sprintDone: 0, sprintOpen: 0, sprintEarly: { issues: 0, points: 0 } }
  const page = await openPage({ view: 'ProjectReports', data: { frame, project: { ...project, kind: 'scrum' }, names: { projects: [], statuses: [], types: [], people: {} }, kind: 'velocity', sprints: [], days: 30, report } })
  await page.fire(page.find('Chart'), 'press', { series: 'completed', at: 0 })
  expect(page.visits.at(-1)?.path).toBe('/WEB/reports?kind=sprint&days=30&sprint=5')
  page.close()
  const bare = await openPage({ view: 'ProjectReports', data: { frame, project: { ...project, kind: 'scrum' }, names: { projects: [], statuses: [], types: [], people: {} }, kind: 'burndown', sprints: [], days: 30, report: { ...report, velocity: [] } } })
  expect(bare.find('Empty').props.title).toBe('No sprint is running')
  bare.close()
})
