import { openPage } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import './index.tsx'
import { frame, panel, picks } from './samples.ts'
import { proposed } from './schedule.ts'
import { loadsOf, weeksFrom } from './team-load.ts'
import type { Bar, Team } from './types.ts'

const bar = (id: number, more: Partial<Bar> = {}): Bar => ({ id, key: `WEB-${id}`, projectId: 1, summary: `Issue ${id}`, startDate: null, dueDate: null, parentId: 9, sprintId: null, resolved: false, started: false, points: 5, ...more })
const epic = bar(9, { parentId: null, teamId: 1 })
const crew: Team = { id: 1, name: 'Harbour crew', people: [{ id: 'maya', name: 'Maya' }], pace: 10, mine: true }
const others: Team = { id: 2, name: 'Pier crew', people: [], pace: 5, mine: false }
const paces = [{ projectId: 1, pointsADay: 1, daysOff: { weekdays: [5, 6], dates: [] } }]
const roadmap = (children: Bar[]) => ({ epics: [epic], children, progress: [], links: [], milestones: [] })
const today = '2027-01-06'
const long = { startDate: '2027-01-04', dueDate: '2027-01-15' }

test('the weeks of a team hold the points of its issues, on working days', () => {
  const children = [bar(1, { ...long, points: 8 }), bar(2, { teamId: 2, startDate: '2027-01-11', dueDate: '2027-01-11' }), bar(3), bar(4, { startDate: '2026-12-01', dueDate: '2026-12-02', points: 3 })]
  const loads = loadsOf({ roadmap: roadmap(children), paces, sprints: [], today })
  expect(weeksFrom(today).slice(0, 2)).toEqual(['2027-01-04', '2027-01-11'])
  expect(loads.find((load) => load.team === 1)).toEqual({ team: 1, weeks: [6, 5, 0, 0], undated: 5, later: 0 })
  expect(loads.find((load) => load.team === 2)?.weeks.slice(0, 2)).toEqual([0, 5])
})

test('suggested dates let teams work side by side, each at its own pace', () => {
  const asked = { roadmap: roadmap([bar(1), bar(2), bar(3, { teamId: 2 })]), paces, sprints: [], today: '2027-01-04', everything: false, teams: [crew, others] }
  const spans = Object.fromEntries(proposed(asked).shifts.map(({ id, start, end }) => [id, `${start.slice(5)} ${end.slice(5)}`]))
  expect(spans).toMatchObject({ 1: '01-04 01-06', 2: '01-06 01-08', 3: '01-04 01-08' })
})

const planOf = (teams: Team[]) => ({ projects: [1], roadmap: roadmap([bar(1, { startDate: '2030-01-07', dueDate: '2030-01-08' })]), sprints: [], people: [], scenarios: [], paces, teams })
const open = (teams: Team[]) => openPage({ view: 'PlanTeams', data: { frame, plan: planOf(teams), asked: '', plans: [], people: [{ id: 'jonas', name: 'Jonas' }], panel: null }, visit: () => ({}) })

test('a team is made on the empty page and changed from its row', async () => {
  const empty = await open([])
  await empty.press(empty.find('Button', 'New team'))
  await empty.change(empty.all('TextField').findLast((field) => field.props.label === 'Name')!, 'Harbour crew')
  await empty.change(empty.find('TextField', 'Points a week'), '12')
  await empty.press(empty.find('Button', 'Save'))
  expect(empty.visits.at(-1)).toMatchObject({ method: 'post', path: '/teams', data: { team: { name: 'Harbour crew', people: [], pace: 12 } } })
  const page = await open([crew, others])
  expect(page.find('Timeline', 'Work of the teams').props.rows).toHaveLength(2)
  await page.fire(page.find('Table', 'Load'), 'press', '2')
  expect(page.all('Dialog').some((dialog) => dialog.props.open)).toBe(false)
  await page.fire(page.find('Table', 'Load'), 'press', '1')
  await page.press(page.find('Button', 'Delete team'))
  await page.press(page.find('Button', 'Delete'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/teams/1' })
})

test('a phone gets a line for each team instead of a wide table', async () => {
  vi.stubGlobal('navigator', { userAgent: 'Mobile Mobi' })
  const page = await open([crew])
  vi.unstubAllGlobals()
  expect(page.all('Table')).toHaveLength(0)
  expect(page.all('ListItem').map((item) => item.props.title)).toContain('Harbour crew')
})

test('an issue is given to a team in its panel', async () => {
  const { project, detail } = panel
  const data = { ...panel, detail: { ...detail, issue: { ...detail.issue, teamId: 1, teamName: 'Harbour crew' } } }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: data }, visit: (request) => (request.path.endsWith('/picks') ? { value: { ...picks, teams: [crew, others] } } : {}) })
  await page.change(page.find('Select', 'Team'), '2')
  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', data: { patch: { teamId: 2 } } })
})
