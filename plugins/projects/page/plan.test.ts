import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { sprintSignal } from './plan-summary.tsx'
import { config, frame, issue, project } from './samples.ts'

const other = { ...project, id: 2, key: 'OPS', name: 'Operations', role: 1 }
const both = { ...frame, projects: [project, other] }
const release = (id: number, projectId: number, name: string, released = false) => ({ id, projectId, name, startDate: null, releaseDate: '2027-06-14', description: '', released, archived: false, total: 4, done: projectId, driverId: null, driver: null, approvers: [], links: [] })

test('versions with one name stand together and tell how far they are', async () => {
  const releases = [release(1, 1, 'Summer'), release(2, 2, 'summer'), release(3, 2, 'Quay'), release(4, 1, 'Spring', true)]
  const page = await openPage({ view: 'PlanReleases', data: { frame: both, projects: [1, 2], asked: 'WEB,OPS', plans: [], releases }, visit: () => ({}) })
  expect(page.find('Section', 'Summer').props.hint).toMatch(/^3 of 8 done · the last on /)
  expect(page.find('Section', 'In one project')).toBeTruthy()
  const titles = () => page.all('ListItem').map((item) => item.props.title)
  expect(titles()).not.toContain('Spring')
  expect([...titles()].sort()).toEqual(['Operations', 'Quay', 'Website'])
  await page.change(page.find('ToggleChip', 'Unreleased only'), false)
  expect(titles()).toContain('Spring')
  await page.change(page.find('Tabs', 'Plan'), 'calendar')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/plan/calendar?projects=WEB,OPS' })
  page.close()
})

test('the calendar of a plan moves only what I may change', async () => {
  const dated = (id: number, projectId: number) => ({ ...issue(id, 10, null), projectId, dueDate: '2027-06-10' })
  const sprints = [{ id: 7, projectId: 2, name: 'Sprint 7', goal: '', state: 'active', startsAt: 1_812_000_000, endsAt: 1_813_000_000 }]
  const calendar = { view: 'month', day: '2027-06-01', issues: [dated(1, 1), dated(2, 2)], cut: false, undated: [], undatedTotal: 0, sprints, releases: [] }
  const page = await openPage({ view: 'PlanCalendar', data: { frame: both, projects: [1, 2], asked: '', plans: [], config, calendar, panel: null }, visit: () => ({}) })
  const month = page.find('Calendar', 'Calendar')
  expect(month.props.entries.map((entry) => [entry.id, entry.editable])).toEqual([['sprint-7', false], ['1', true], ['2', false]])
  expect(month.props.entries[0]?.title).toBe('OPS Sprint 7')
  await page.fire(month, 'change', { id: '1', start: '2027-06-15', end: '2027-06-16', kind: 'move', allDay: true, copy: false })
  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', path: '/issues/1', data: { patch: { dueDate: '2027-06-15' }, back: '/plan/calendar?day=2027-06-01' } })
  await page.press(page.find('Button', 'Next'))
  expect(page.visits.at(-1)?.path).toBe('/plan/calendar?day=2027-07-01')
  page.close()
})

test('a saved plan is chosen, renamed only by its owner, and keeps its address', async () => {
  const plans = [{ id: 7, name: 'Season', mine: true, ownerName: '', partial: false }, { id: 8, name: 'Harbour', mine: false, ownerName: 'Jonas', partial: true }]
  const open = (asked: string) => openPage({ view: 'PlanReleases', data: { frame: both, projects: [1, 2], asked, plans, releases: [] }, visit: () => ({}) })
  const page = await open('7')
  expect(page.find('Menu', 'More about the plan').props.items.map((item) => item.id)).toEqual(['new', 'rename', 'share', 'remove'])
  await page.change(page.find('MultiSelectField', 'Projects'), ['WEB'])
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/plan/saved/7', data: { plan: { projects: 'WEB' }, back: '/plan/releases?plan=7' } })
  await page.change(page.find('Select', 'Plan'), '8')
  expect(page.visits.at(-1)?.path).toBe('/plan/releases?plan=8')
  page.close()
  const foreign = await open('8')
  expect(foreign.find('Menu', 'More about the plan').props.items.map((item) => item.id)).toEqual(['new'])
  expect(foreign.all('Text').map((text) => text.children.join(''))).toContain('This plan holds projects that you may not open.')
  await foreign.change(foreign.find('MultiSelectField', 'Projects'), ['WEB'])
  expect(foreign.visits.at(-1)).toMatchObject({ method: 'get', path: '/plan/releases?projects=WEB' })
  foreign.close()
})

test('the summary of a plan leads from every number to its issues', async () => {
  const counts = { projectId: 1, open: 4, resolved: 1, created: 3, overdue: 2, flagged: 0 }
  const sprint = { id: 5, projectId: 1, name: 'Sprint 5', startsAt: 1_000_000, endsAt: 2_000_000, total: 4, done: 1 }
  const data = { frame: both, projects: [1, 2], asked: 'WEB,OPS', plans: [], standing: { projects: [counts], sprints: [sprint] }, releases: [release(1, 1, 'Summer')] }
  const page = await openPage({ view: 'PlanSummary', data, visit: () => ({}) })
  const [website, operations] = page.find('Table').props.rows
  expect(website?.cells[4]).toMatchObject({ text: '2', tone: 'danger' })
  expect(JSON.stringify(website?.cells[4])).toContain('/WEB/issues?q=due')
  expect(page.find('ListItem', 'Summer').props).toMatchObject({ to: '/WEB/releases/1' })
  expect(page.find('ListItem', 'Sprint 5').props).toMatchObject({ to: '/WEB/board', trailing: [{ value: 0.25 }, { signal: 'red' }] })
  expect(operations?.cells[1]).toMatchObject({ text: '–' })
  expect(page.find('Callout').props.tone).toBe('warning')
  expect([500_000, 1_800_000, 3_000_000].map((now) => sprintSignal(sprint, now))).toEqual(['blue', 'amber', 'red'])
  page.close()
})
