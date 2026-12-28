import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const scrum = { ...project, kind: 'scrum' }
const sprint = { id: 7, name: 'Sprint 1', goal: '', state: 'planned', startsAt: null, endsAt: null }
const people = [{ id: 'maya', name: 'Maya' }, { id: 'ada', name: 'Ada' }]
const rows = [issue(1, 10, 'maya'), issue(2, 10, null), { ...issue(3, 11, null), resolved: true }]
const found = { q: '', offset: 0, error: null, exported: '', page: { issues: rows, total: 3 } }
const issues = { frame, project: scrum, config: { ...config, sprints: [sprint] }, people, found, panel: null }

type Page = Awaited<ReturnType<typeof openPage>>

const all = ({ path, data }: { path: string; data?: unknown }): Reply => {
  if (path !== '/bulk') return {}
  const asked = JSON.parse(JSON.stringify(data))
  return { value: { changed: asked.bulk.ids.length, failed: 0 } }
}

const sent = (page: Page) => page.visits.filter(({ path }) => path === '/bulk').map(({ data }) => data)

async function choosing(ids: string[], visit = all) {
  const page = await openPage({ view: 'ProjectIssues', data: issues, visit })
  await page.fire(page.find('Table', 'Issues'), 'select', ids)
  return page
}

test('three changes stand in the bar, the rest and deleting last behind more', async () => {
  const page = await choosing(['1', '2'])
  expect(page.find('SelectionBar').props.count).toBe(2)
  const inBar = page.find('SelectionBar').children.map((child) => page.all('Menu').find(({ id }) => id === child)?.props.label)
  expect(inBar.slice(0, 4)).toEqual(['Status', 'Assignee', 'Sprint', 'More'])
  const more = page.all('Menu').find((node) => node.props.items.some(({ id }) => id === 'addLabel'))
  expect(more?.props.items.at(-1)).toMatchObject({ id: 'delete', danger: true })
  await page.fire(page.find('SelectionBar'), 'clear', null)
  expect(page.find('SelectionBar').props.count).toBe(0)
  page.close()
})

test('people are given at once and undo gives everyone back who had it', async () => {
  const page = await choosing(['1', '2'])
  await page.fire(page.find('Menu', 'Assignee'), 'choose', 'ada')
  expect(sent(page)).toEqual([{ bulk: { ids: [1, 2], patch: { assigneeId: 'ada' } } }])
  expect(page.find('Toast').props).toMatchObject({ message: '2 issues changed', action: 'Undo' })
  await page.fire(page.find('Toast'), 'action', null)
  const given = { patch: { assigneeId: 'ada' } }
  expect(sent(page).slice(1)).toEqual([{ bulk: { ids: [1], patch: { assigneeId: 'maya' }, given } }, { bulk: { ids: [2], patch: { assigneeId: null }, given } }])
  expect(page.find('Toast').props).toEqual({ message: 'Undone' })
  page.close()
})

test('undo says how many stayed because somebody changed them since', async () => {
  const page = await choosing(['1', '2'], (visit) => (visit.path === '/bulk' && JSON.stringify(visit.data).includes('"ids":[2],') ? { value: { changed: 0, failed: 0, stayed: 1 } } : all(visit)))
  await page.fire(page.find('Menu', 'Assignee'), 'choose', 'ada')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.find('Toast').props).toEqual({ message: '1 undone, 1 has been changed since' })
  page.close()
})

test('opening finished issues again asks nothing, as undo brings their result back', async () => {
  const page = await choosing(['1', '3'])
  await page.fire(page.find('Menu', 'Status'), 'choose', '10')
  expect(sent(page)).toEqual([{ bulk: { ids: [1, 3], statusId: 10 } }])
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page).at(-1)).toEqual({ bulk: { ids: [3], statusId: 11, given: { statusId: 10 } } })
  page.close()
})

test('a refused undo says why', async () => {
  let asked = 0
  const page = await choosing(['1'], (visit) => (visit.path === '/bulk' && ++asked > 1 ? { value: { changed: 0, failed: 1, reason: 'Not allowed.' } } : all(visit)))
  await page.fire(page.find('Menu', 'Assignee'), 'choose', 'ada')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.find('Toast').props).toEqual({ message: '0 changed, 1 failed. Not allowed.' })
  page.close()
})

test('deleting still asks and cannot be undone', async () => {
  const page = await choosing(['1'])
  const more = page.all('Menu').find((node) => node.props.items.some(({ id }) => id === 'delete'))
  await page.fire(more!, 'choose', 'delete')
  expect(sent(page)).toEqual([])
  await page.press(page.find('Button', 'Delete'))
  expect(sent(page)).toEqual([{ bulk: { ids: [1], delete: true } }])
  expect(page.find('Toast').props).toEqual({ message: '1 issue deleted' })
  page.close()
})

test('a sprint chosen in the backlog can be undone', async () => {
  const backlog = { issues: [rows[0], { ...rows[1], sprintId: 7 }], sprints: [sprint], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }
  const page = await openPage({ view: 'ProjectBacklog', data: { ...issues, backlog: JSON.parse(JSON.stringify(backlog)) }, visit: all })
  await page.fire(page.find('List', 'Backlog'), 'select', ['1'])
  await page.fire(page.find('Menu', 'Sprint'), 'choose', '7')
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page)).toEqual([{ bulk: { ids: [1], sprintId: 7 } }, { bulk: { ids: [1], sprintId: null, given: { sprintId: 7 } } }])
  page.close()
})

test('a value that does not fit is told again after one that did', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: issues, visit: all })
  const type = (text: string) => page.fire(page.find('Table', 'Issues'), 'edit', { row: '1', column: 'points', text })
  const told = () => page.find('Toast').props.message
  for (const [text, message] of [['nonsense', 'This does not fit, nothing was changed.'], ['3', '1 issue changed'], ['nonsense', 'This does not fit, nothing was changed.']] as const) {
    await type(text)
    expect(told()).toBe(message)
  }
  page.close()
})

test('due date, labels and priority are changed for all chosen rows at once and undone per issue', async () => {
  const lists = [{ view: 'ProjectIssues', data: issues, at: ['Table', 'Issues'] }, { view: 'ProjectBacklog', data: { ...issues, backlog: JSON.parse(JSON.stringify({ issues: rows.slice(0, 2), sprints: [], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 })) }, at: ['List', 'Backlog'] }] as const
  for (const { view, data, at } of lists) {
    const page = await openPage({ view, data, visit: all })
    await page.fire(page.find(at[0], at[1]), 'select', ['1', '2'])
    await page.fire(page.all('Menu').find((menu) => menu.props.items.some(({ id }) => id === 'fields'))!, 'choose', 'fields')
    await page.change(page.find('MultiSelectField', 'Fields to change'), ['priority', 'dueDate', 'labels'])
    expect(page.find('Button', 'Apply').props.disabled).toBe(true)
    await page.change(page.all('Select').findLast(({ props }) => props.label === 'Priority')!, '5')
    await page.change(page.find('DateField', 'Due date'), '2026-06-01')
    await page.fire(page.all('Form').at(-1)!, 'submit', null)
    const patch = { priority: 5, dueDate: '2026-06-01', labels: [] }
    expect(sent(page)).toEqual([{ bulk: { ids: [1, 2], patch } }])
    await page.fire(page.find('Toast'), 'action', null)
    expect(sent(page).at(-1)).toEqual({ bulk: { ids: [1, 2], patch: { priority: 3, dueDate: null, labels: [] }, given: { patch } } })
    page.close()
  }
})
