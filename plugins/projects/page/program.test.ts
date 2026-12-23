import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { iterationsOf } from './program-board.ts'
import { config, frame, issue, project } from './samples.ts'

const DAY = 86_400
const NOON = 1_800_000_000
const sprint = (id: number, projectId: number, from: number | null, days = 14) => ({ id, projectId, name: `Sprint ${id}`, state: 'planned', startsAt: from === null ? null : NOON + from * DAY, endsAt: from === null ? null : NOON + (from + days) * DAY, points: 0, unsizedIssues: 0, capacity: null, usual: null })
const other = { ...project, id: 2, key: 'OPS', name: 'Operations' }

test('sprints that share most of their time stand in one column', () => {
  const found = iterationsOf([sprint(1, 1, 0), sprint(2, 1, 14), sprint(3, 2, 3), sprint(4, 2, 20), sprint(5, 1, null), sprint(6, 2, null)])
  expect(found.map(({ sprints }) => sprints.map(({ id }) => id))).toEqual([[1, 3], [2, 4], [5, 6]])
})

test('sprints of one project never share a column', () => {
  expect(iterationsOf([sprint(1, 1, 0), sprint(2, 1, 0), sprint(3, 1, null), sprint(4, 1, null)])).toHaveLength(4)
})

const placed = (id: number, projectId: number, sprintId: number) => ({ ...issue(id, 10, null), projectId, sprintId })
const program = {
  sprints: [sprint(1, 1, 0), sprint(2, 1, 14), sprint(3, 2, 0)],
  issues: [placed(1, 1, 1), placed(2, 1, 2), placed(3, 2, 3), placed(4, 1, 1)],
  cut: false,
  blockers: [{ issue: 3, by: 2, key: 'WEB-2', sprintId: 2 }, { issue: 1, by: 9, key: 'OPS-9', sprintId: null }, { issue: 2, by: 1, key: 'WEB-1', sprintId: 1 }],
}
const open = () => openPage({ view: 'PlanProgram', data: { frame: { ...frame, projects: [project, other] }, projects: [1, 2], asked: '', plans: [], config, program, panel: null }, visit: () => ({}) })

test('the board says which issue waits for something that comes later', async () => {
  const page = await open()
  const cards = () => page.find('Board', 'Sprints').props.cards
  const told = (id: string) => cards().find((card) => card.id === id)
  expect(told('3')).toMatchObject({ column: 's1', lane: '2', signal: 'red', marks: [{ text: 'WEB-2 comes later', tone: 'danger' }] })
  expect(told('1')?.marks).toMatchObject([{ text: 'OPS-9 is not planned' }])
  expect(told('2')?.marks).toMatchObject([{ text: 'after WEB-1', tone: 'muted' }])
  expect(page.all('Text').map((text) => text.children.join(''))).toContain('2 issues wait for something that comes later')
  await page.change(page.find('ToggleChip', 'Only with dependencies'), true)
  expect(cards().map((card) => card.id)).toEqual(['1', '2', '3'])
  page.close()
})

test('a card moves to the sprint of its own project', async () => {
  const page = await open()
  const board = page.find('Board', 'Sprints')
  await page.fire(board, 'move', { card: '1', column: 's2', lane: '1', index: 0 })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/1/move', data: { to: { sprintId: 2 }, back: '/plan/program' } })
  const before = page.visits.length
  await page.fire(board, 'move', { card: '3', column: 's2', lane: '2', index: 0 })
  expect(page.visits).toHaveLength(before)
  expect(page.find('Callout').children.join('')).toBe('Operations has no sprint at that time.')
  page.close()
})
