import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, project } from './samples.ts'

const DAY = 86_400
const first = 1_803_891_600
const point = (day: number, remaining: number | null) => ({ at: first + day * DAY, remaining, ideal: 8 - day * 4, scope: remaining === null ? null : 8, done: remaining === null ? null : 8 - remaining })
const sprint = { id: 7, name: 'Sprint 7', goal: '', state: 'active', startsAt: first, endsAt: first + 2 * DAY, capacity: null, completedAt: null, completedPoints: null, committedPoints: 13 }
const blank = { outcome: null, cycle: null, stays: [], loads: [], tracked: [], gathered: null, sprint: null, burndown: [], velocity: [], flow: [], throughput: [], sprintDone: 0, sprintOpen: 0, sprintEarly: { issues: 0, points: 0 } }
const names = { projects: [], statuses: config.statuses, types: config.types, people: {} }
const opened = (kind: string, more: object) => openPage({ view: 'ProjectReports', data: { frame, project: { ...project, kind: 'scrum' }, names, kind, sprints: [sprint], days: 30, report: { ...blank, ...more } } })
const words = (page: Awaited<ReturnType<typeof opened>>) => page.all('Text').map((text) => text.children.join(''))

test('the first day of a burndown is a bar one can see, and work from before the start is named', async () => {
  const page = await opened('burndown', { sprint, sprintDone: 2, sprintOpen: 1, sprintEarly: { issues: 2, points: 5 }, burndown: [point(0, 8), point(1, null), point(2, null)] })
  expect(page.find('Chart').props).toMatchObject({ kind: 'bar', series: [{ values: [8, null, null] }] })
  expect(words(page)).toContain('Done before the start, so not in the line: 2')
  expect(words(page)).toContain('Sprint 7: 2 done, 1 open, 5 of 13 points completed')
  expect(words(page).some((text) => text.includes('ideal line') && text.startsWith('Today'))).toBe(false)
  page.close()

  const later = await opened('burndown', { sprint, burndown: [point(0, 8), point(1, 6), point(2, null)] })
  expect(later.find('Chart').props.kind).toBe('line')
  expect(words(later)).toContain('Today 2 points behind the ideal line')
  later.close()
})

test('a sprint from an import says where its line begins', async () => {
  const page = await opened('burndown', { sprint: { ...sprint, state: 'closed', startsAt: null }, burndown: [point(0, 8), point(1, 0)] })
  expect(words(page)).toContain('No start is known, so the line begins with the first issue that was done.')
  page.close()
})

test('a column nobody filled is not shown', async () => {
  const load = { name: 'Maya', issues: 3, points: 5, minutes: 0 }
  const page = await opened('loads', { loads: [load] })
  expect(page.find('Table').props.columns.map((column) => column.title)).toEqual(['Person', 'Issues', 'Points'])
  page.close()
  const timed = await opened('loads', { loads: [{ ...load, minutes: 60 }] })
  expect(timed.find('Table').props.columns).toHaveLength(4)
  timed.close()
})

test('an empty report says what it waits for', async () => {
  for (const [kind, body] of [['cycle', 'An issue counts here once it went into progress and was done. An import does not say when work began.'], ['tracked', 'Log time on an issue or give it an estimate, and it stands here.'], ['flow', 'Reports fill up as issues are created and resolved.']]) {
    const page = await opened(kind!, {})
    expect(page.find('Empty').props.body).toBe(body)
    page.close()
  }
})

test('one sprint is no burndown of an epic yet', async () => {
  const step = (name: string) => ({ name, remaining: 5, done: 3, added: 0 })
  const gathered = (steps: object[]) => ({ chosen: 4, choices: [{ id: 4, name: 'Launch' }], totals: { issues: 4, done: 2, points: 8, pointsDone: 3, unestimated: 0, recent: 0 }, ready: null, steps, open: [], done: [] })
  const one = await opened('epic', { gathered: gathered([step('Sprint 1')]) })
  expect(one.all('Chart')).toHaveLength(0)
  one.close()
  const two = await opened('epic', { gathered: gathered([step('Sprint 1'), step('Sprint 2')]) })
  expect(two.all('Chart')).toHaveLength(1)
  two.close()
})
