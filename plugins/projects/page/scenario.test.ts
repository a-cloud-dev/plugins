import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { scenarioOf } from './plan-scenarios.tsx'
import { frame } from './samples.ts'

const bar = (id: number, startDate: string, dueDate: string) => ({ id, key: `WEB-${id}`, projectId: 1, summary: `Epic ${id}`, startDate, dueDate, parentId: null, sprintId: null, resolved: false })
const roadmap = { epics: [bar(1, '2027-01-04', '2027-01-20'), bar(2, '2027-01-10', '2027-02-01')], progress: [], children: [], links: [{ source: 1, target: 2 }], milestones: [] }
const scenarios = [{ id: 7, name: 'One after the other', mine: true, author: '', shifts: [{ id: 2, start: '2027-01-21', end: '2027-02-12' }] }]
const open = (held = scenarios) => openPage({ view: 'Plans', data: { frame, plan: { projects: [1], roadmap, sprints: [], people: [], scenarios: held, teams: [] }, asked: '', plans: [], panel: null }, visit: () => ({}) })

test('scenarios are compared by their end and by what does not fit', async () => {
  const page = await open()
  expect(page.find('ListItem', 'As planned now').props.meta).toMatch(/2027 · 1 issue starts too early$/)
  expect(page.find('ListItem', 'One after the other').props.meta).toMatch(/2027 · nothing starts too early · 1 issue moved$/)
  await page.press(page.find('ListItem', 'One after the other'))
  expect(page.find('Timeline', 'Plan').props.rows.find((row) => row.id === '2')).toMatchObject({ start: '2027-01-21', end: '2027-02-12' })
  void page.fire(page.find('Menu', 'More'), 'choose', 'remove')
  await expect.poll(() => page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/plan/scenarios/7' })
  page.close()
})

test('a tried plan is kept under a name', async () => {
  const page = await open([])
  await page.change(page.find('ToggleChip', 'Try out'), true)
  await page.fire(page.find('Timeline', 'Plan'), 'move', { id: '2', start: '2027-02-01', end: '2027-02-23' })
  await page.press(page.find('Button', 'Keep as scenario'))
  await page.change(page.find('TextField', 'Name of the scenario'), 'Later')
  await page.press(page.find('Button', 'Save'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/plan/scenarios', data: { scenario: { name: 'Later', projects: '', shifts: [{ id: 2, start: '2027-02-01', end: '2027-02-23' }] }, back: '/plan' } })
  page.close()
})

test('a link to an issue without dates draws no line that looks late', async () => {
  const child = { ...bar(3, '', ''), startDate: null, dueDate: null, parentId: 1 }
  const plan = { projects: [1], roadmap: { ...roadmap, children: [child], links: [{ source: 3, target: 2 }] }, sprints: [], people: [], scenarios: [], teams: [] }
  const page = await openPage({ view: 'Plans', data: { frame, plan, asked: '', plans: [], panel: null }, visit: () => ({}) })
  expect(page.find('Timeline', 'Plan').props.links).toEqual([])
  page.close()
})

test('what was just kept is the chosen scenario', () => {
  const shifts = [{ id: 2, start: '2027-03-01', end: '2027-03-09' }]
  const held = [...scenarios, { id: 8, name: 'Spring', mine: true, author: '', shifts }]
  expect(scenarioOf(held, 0, shifts)?.id).toBe(8)
  expect(scenarioOf(held, 7, shifts)?.id).toBe(8)
  expect(scenarioOf(scenarios, 7, shifts)?.id).toBe(7)
  expect(scenarioOf(held, 0, [])).toBeUndefined()
})
