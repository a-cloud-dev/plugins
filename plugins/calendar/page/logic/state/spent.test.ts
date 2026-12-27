import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import { dayOfYmd } from '../engine/time'
import { covered, daysOf, spentIn, workIn } from './spent'

const at = (day: number, hour: number) => Date.UTC(2027, 2, day, hour)
const MINUTE = 60_000

test('time that overlaps counts once', () => {
  expect(covered([[0, 60 * MINUTE], [30 * MINUTE, 90 * MINUTE], [40 * MINUTE, 50 * MINUTE], [120 * MINUTE, 130 * MINUTE]])).toBe(100)
  expect(covered([])).toBe(0)
})

test('hours of a week by calendar, without whole days, free events and what lies outside', () => {
  const events = [
    makeEvent('a', { title: 'Team meeting', calendarId: 'work', start: '2027-03-01T09:00:00', duration: 'PT2H', timeZone: 'UTC', recurrenceRules: [{ frequency: 'daily', count: 2 }] }),
    makeEvent('b', { title: 'Dentist', calendarId: 'home', color: '#ff0000', start: '2027-03-01T10:00:00', duration: 'PT2H', timeZone: 'UTC' }),
    makeEvent('c', { title: 'Trip', calendarId: 'home', start: '2027-03-03T00:00:00', duration: 'P1D', showWithoutTime: true }),
    makeEvent('d', { title: 'Maybe gym', calendarId: 'home', start: '2027-03-04T10:00:00', timeZone: 'UTC', freeBusyStatus: 'free' }),
    makeEvent('e', { title: 'Night shift', calendarId: 'home', start: '2027-03-07T23:00:00', duration: 'PT2H', timeZone: 'UTC' }),
  ]
  const all = events.flatMap((event) => expandEvent(event, at(1, 0), at(9, 0), { displayZone: 'UTC', myAddresses: [] }))
  expect(spentIn(all, at(1, 0), at(8, 0), (found) => found.calendarId)).toEqual({ total: 360, withOthers: 0, groups: [{ id: 'work', minutes: 240 }, { id: 'home', minutes: 180 }] })
  expect(spentIn(all, at(1, 0), at(8, 0), (found) => found.color ?? 'own').groups).toEqual([{ id: 'own', minutes: 300 }, { id: '#ff0000', minutes: 120 }])
})

test('a week and a month have their days and their working hours', () => {
  const day = dayOfYmd(2027, 2, 17)
  expect(daysOf('week', day, 1)).toEqual([dayOfYmd(2027, 2, 15), dayOfYmd(2027, 2, 22)])
  expect(daysOf('month', day, 1)).toEqual([dayOfYmd(2027, 2, 1), dayOfYmd(2027, 3, 1)])
  const work = [{ day: 1, start: 540, end: 720 }, { day: 1, start: 780, end: 1020 }]
  expect(workIn(work, ...daysOf('week', day, 1))).toBe(420)
  expect(workIn(work, ...daysOf('month', day, 1))).toBe(1680)
})
