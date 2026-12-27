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
  expect(inBar).toEqual(['Status', 'Assignee', 'Sprint', 'More'])
  const more = page.all('Menu').find((node) => node.props.items.some(({ id }) => id === 'addLabel'))
  expect(more?.props.items.at(-1)).toMatchObject({ id: 'delete', danger: true })
  await page.fire(page.find('SelectionBar'), 'clear', null)
  expect(page.all('SelectionBar')).toHaveLength(0)
  page.close()
})

test('people are given at once and undo gives everyone back who had it', async () => {
  const page = await choosing(['1', '2'])
  await page.fire(page.find('Menu', 'Assignee'), 'choose', 'ada')
  expect(sent(page)).toEqual([{ bulk: { ids: [1, 2], patch: { assigneeId: 'ada' } } }])
  expect(page.find('Toast').props).toMatchObject({ message: '2 issues changed', action: 'Undo' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page).slice(1)).toEqual([{ bulk: { ids: [1], patch: { assigneeId: 'maya' } } }, { bulk: { ids: [2], patch: { assigneeId: null } } }])
  expect(page.find('Toast').props).toEqual({ message: 'Undone' })
  page.close()
})

test('a finished issue that is opened again offers no undo, as its result would be lost', async () => {
  const page = await choosing(['1', '3'])
  await page.fire(page.find('Menu', 'Status'), 'choose', '10')
  expect(page.find('Toast').props).toEqual({ message: '2 issues changed' })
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
  expect(sent(page)).toEqual([{ bulk: { ids: [1], sprintId: 7 } }, { bulk: { ids: [1], sprintId: null } }])
  page.close()
})

test('a value that does not fit is told again after one that did', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: issues, visit: all })
  await page.change(page.find('ToggleChip', 'Edit in place'), true)
  const type = (text: string) => page.fire(page.find('Table', 'Issues'), 'edit', { row: '1', column: 'points', text })
  await type('nonsense')
  expect(page.all('Toast')).toHaveLength(1)
  await type('3')
  expect(page.all('Toast')).toHaveLength(0)
  page.close()
})
