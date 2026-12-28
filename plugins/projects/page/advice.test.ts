import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'
import { adviceFor, sharesOfTypes } from './sprint-advice.ts'

const sprint = { id: 7, name: 'Sprint 7', goal: '', state: 'planned', startsAt: null, endsAt: null }
const usual = { low: 18, high: 24, sprints: 5 }
const sized = (id: number, points: number | null) => ({ ...issue(id, 10, null), sprintId: 7, points })

test('advice compares the next sprint with what the last ones finished', () => {
  const verdict = (...points: (number | null)[]) => adviceFor(sprint, points.map((each, at) => sized(at + 1, each)) as never, usual)
  expect(verdict(8, 5)).toBeNull()
  expect(verdict(18)).toBeNull()
  expect(verdict(24, null)).toBeNull()
  expect(verdict(20, 6.5)).toMatchObject({ by: 2.5, unsized: 0 })
  expect(verdict()).toBeNull()
  expect(adviceFor({ ...sprint, state: 'active' }, [], usual)).toBeNull()
  expect(adviceFor(sprint, [sized(1, 5)] as never, null)).toBeNull()
})

test('only the next planned sprint carries advice, in grey and once it is over', async () => {
  const asked = { text: '', mine: false, epic: '', version: 0, shown: 100 }
  const sprints = [sprint, { ...sprint, id: 8, name: 'Sprint 8' }]
  const issues = [sized(1, 30), sized(2, null), { ...sized(3, 30), sprintId: 8 }]
  const backlog = { issues, sprints, epics: [], asked, total: 0, points: 0, usual }
  const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null } })
  await page.press(page.find('ListItem', 'Sprint 7'))
  await page.press(page.find('ListItem', 'Sprint 8'))
  const told = page.all('Text').map((text) => text.children.join('')).filter((text) => text.startsWith('The last 5 sprints'))
  expect(told).toEqual(['The last 5 sprints finished 18 to 24 points. 30 points are 6 more than the best of them. 1 issue has no points and is not counted.'])
  expect(page.all('Text').filter((text) => text.props.tone === 'danger')).toEqual([])
  page.close()
})

test('the shares of the types are told largest first, and not for one type', () => {
  const types = [{ id: 1, name: 'Task' }, { id: 2, name: 'Bug' }, { id: 3, name: 'Story' }] as never
  const rows = (...kinds: number[]) => kinds.map((typeId, at) => ({ ...issue(at + 1, 10, null), typeId })) as never
  expect(sharesOfTypes(rows(1, 2, 2), types)).toBe('Bug 67 % · Task 33 %')
  expect(sharesOfTypes(rows(1, 1), types)).toBe('')
})
