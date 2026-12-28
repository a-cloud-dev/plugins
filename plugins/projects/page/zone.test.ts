import { openPage } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import './index.tsx'
import { dueSignal, localDay } from './model.ts'
import { chartOf } from './report-charts.ts'
import { config, frame, project } from './samples.ts'

const WALLS = [
  ['New York at 22:00', 'America/New_York', '2027-01-15T03:00:00Z', '2027-01-14'],
  ['Auckland at 08:00', 'Pacific/Auckland', '2027-01-14T19:00:00Z', '2027-01-15'],
] as const

function stand(zone: string, at: string) {
  vi.stubEnv('TZ', zone)
  vi.useFakeTimers({ now: new Date(at), toFake: ['Date'] })
}

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllEnvs()
})

test.each([
  ['America/New_York', '2027-01-15T01:30:00Z', '2027-01-14'],
  ['Europe/Berlin', '2027-01-14T23:30:00Z', '2027-01-15'],
  ['Pacific/Auckland', '2027-01-14T11:30:00Z', '2027-01-15'],
  ['UTC', '2027-01-14T23:30:00Z', '2027-01-14'],
])('today is the day on the wall in %s', (zone, at, day) => {
  vi.stubEnv('TZ', zone)
  vi.useFakeTimers({ now: new Date(at) })

  expect(localDay()).toBe(day)
  expect(dueSignal({ dueDate: day, resolved: false })).toEqual({ signal: 'amber' })
})

test.each(WALLS)('the way back to today leads to the day of the device in %s', async (_, zone, at, day) => {
  stand(zone, at)
  const calendar = { view: 'week', day: '2026-03-18', issues: [], cut: false, undated: [], undatedTotal: 0, sprints: [], releases: [] }
  const month = await openPage({ view: 'ProjectCalendar', data: { frame, project, config, calendar, panel: null } })
  await month.press(month.find('Button', 'Today'))
  expect(month.visits.at(-1)?.path).toContain(`day=${day}`)
  month.close()

  const sheet = { from: '2026-03-02', everyone: false, person: 'maya', name: 'Maya', project: '', lines: [], days: [0, 0, 0, 0, 0, 0, 0] }
  const times = await openPage({ view: 'Timesheet', data: { frame, sheet, exported: false, panel: null } })
  await times.press(times.find('Button', 'This week'))
  expect(times.visits.at(-1)?.path).toContain(`week=${day}`)
  times.close()
})

test.each(WALLS)('a report marks the day on the wall as today in %s', (_, zone, at, day) => {
  stand(zone, at)
  const midnight = Date.parse(`${day}T00:00:00Z`) / 1000
  const flow = [midnight - 86_400, midnight].map((moment) => ({ at: moment, todo: 1, progress: 0, done: 0 }))
  expect(chartOf('flow', { flow } as never, (key) => key)?.x).toMatchObject({ values: [expect.any(String), day], notes: ['', 'prj.report.today'] })

  const issues = [{ id: 1, key: 'WEB-1', summary: 'Rope', at: Date.parse(at) / 1000, cycle: 60, lead: 60 }]
  expect(chartOf('cycle', { cycle: { count: 1, average: 60, median: 60, most: 60, issues } } as never, (key) => key)?.x).toMatchObject({ values: [day] })
})
