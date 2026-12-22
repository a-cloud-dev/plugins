import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const project = { id: 1, key: 'WEB', name: 'Website', leadName: 'Maya', color: '#4f5bd5', kind: 'kanban', archived: false, starred: false, role: 3, openIssues: 2 }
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
  sprints: [],
}
const issue = (id: number, statusId: number, assigneeId: string | null) => ({
  id, key: `WEB-${id}`, summary: `Issue ${id}`, typeId: 1, statusId, priority: 3, assigneeId, assigneeName: assigneeId, dueDate: null, startDate: null,
  points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, resolved: false, updatedAt: 0,
})
const board = { frame, project, config, board: { columns: config.columns, issues: [issue(1, 10, 'maya'), issue(2, 10, null), issue(3, 11, null)], sprint: null }, panel: null }

test('a dropped card moves to the status of its column, between its neighbours', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })

  await page.fire(page.find('Board', 'Board'), 'move', { card: '1', column: '101', index: 0 })

  expect(page.visits).toEqual([{ method: 'post', path: '/issues/1/move', data: { to: { statusId: 11, beforeId: 3 }, back: '/WEB/board' } }])
  page.close()
})

test('the quick filter keeps only my issues', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })

  await page.change(page.find('ToggleChip', 'My issues'), true)

  expect(page.find('Board', 'Board').props.cards.map((card) => card.id)).toEqual(['1'])
  page.close()
})

test('the directory says so when there is no project', async () => {
  const page = await openPage({ view: 'Directory', data: { frame: { ...frame, projects: [] }, found: [], q: '', archived: false } })

  expect(page.all('Empty').map((empty) => empty.props.title)).toEqual(['No projects yet'])
  page.close()
})

test('a new issue can be an epic and is sent to its project', async () => {
  const types = [...config.types, { id: 2, name: 'Epic', icon: 'bolt', color: '#9334e6', level: 0 }]
  const page = await openPage({ view: 'ProjectBoard', data: board, visit: (visit) => ({ value: visit.method === 'get' ? types : { key: 'WEB-9' } }) })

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
  const data = { frame, project: { ...project, kind: 'scrum' }, config, backlog: { issues: [], sprints: [sprint] }, panel: null }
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

test('a picked file is attached to the issue', async () => {
  const detail = {
    issue: issue(1, 10, null), description: null, originalEstimate: null, remainingEstimate: null, timeSpent: 0, worklogs: [], componentIds: [], versionIds: [], values: {},
    links: [], watching: false, attachments: [], subtasks: [], comments: [], activity: [], transitions: [], mayEdit: true, reporterName: 'Maya',
  }
  const panel = { me: 'maya', detail, project, config, people: [] }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel } })

  await page.fire(page.find('FilePicker', 'Attach a file'), 'choose', { id: 42 })

  expect(page.visits).toEqual([{ method: 'post', path: '/issues/1/attachments', data: { file: 42, back: '/WEB/issues/WEB-1' } }])
  page.close()
})
