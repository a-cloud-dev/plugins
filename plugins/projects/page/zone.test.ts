import { afterEach, expect, test, vi } from 'vitest'
import { dueSignal, localDay } from './model.ts'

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
