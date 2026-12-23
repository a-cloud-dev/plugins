import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const other = { ...project, id: 2, key: 'OPS', name: 'Operations', role: 1 }
const both = { ...frame, projects: [project, other] }
const release = (id: number, projectId: number, name: string, released = false) => ({ id, projectId, name, startDate: null, releaseDate: '2027-06-14', description: '', released, archived: false, total: 4, done: projectId, driverId: null, driver: null, approvers: [], links: [] })

test('versions with one name stand together and tell how far they are', async () => {
  const releases = [release(1, 1, 'Summer'), release(2, 2, 'summer'), release(3, 2, 'Quay'), release(4, 1, 'Spring', true)]
  const page = await openPage({ view: 'PlanReleases', data: { frame: both, projects: [1, 2], asked: 'WEB,OPS', releases }, visit: () => ({}) })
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
  const page = await openPage({ view: 'PlanCalendar', data: { frame: both, projects: [1, 2], asked: '', config, calendar, panel: null }, visit: () => ({}) })
  const month = page.find('Calendar', 'Calendar')
  expect(month.props.entries.map((entry) => [entry.id, entry.editable])).toEqual([['sprint-7', false], ['1', true], ['2', false]])
  expect(month.props.entries[0]?.title).toBe('OPS Sprint 7')
  await page.fire(month, 'change', { id: '1', start: '2027-06-15', end: '2027-06-16', kind: 'move', allDay: true, copy: false })
  expect(page.visits.at(-1)).toMatchObject({ method: 'patch', path: '/issues/1', data: { patch: { dueDate: '2027-06-15' }, back: '/plan/calendar?day=2027-06-01' } })
  await page.press(page.find('Button', 'Next'))
  expect(page.visits.at(-1)?.path).toBe('/plan/calendar?day=2027-07-01')
  page.close()
})
