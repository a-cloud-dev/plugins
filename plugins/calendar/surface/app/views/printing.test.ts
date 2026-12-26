import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import { dayOfIso } from '../engine/time'
import { eventsOfDay, weeksOf } from './printing'

test('a range is cut into weeks', () => {
  expect(weeksOf({ fromDay: 10, toDay: 24 }).map((week) => [week[0], week.length])).toEqual([[10, 7], [17, 7]])
  expect(weeksOf({ fromDay: 10, toDay: 13 })).toEqual([[10, 11, 12]])
})

test('whole days come first, longer events on every day of theirs', () => {
  const context = { displayZone: 'UTC', myAddresses: [] }
  const events = [
    makeEvent('late', { title: 'Lunch', start: '2027-03-02T12:00:00', timeZone: 'UTC' }),
    makeEvent('early', { title: 'Team meeting', start: '2027-03-02T09:00:00', timeZone: 'UTC' }),
    makeEvent('trip', { title: 'Trip', start: '2027-03-01T00:00:00', duration: 'P2D', showWithoutTime: true }),
  ]
  const all = events.flatMap((event) => expandEvent(event, Date.UTC(2027, 2, 1), Date.UTC(2027, 2, 8), context))
  const titles = (date: string) => eventsOfDay(all, dayOfIso(date)).map(({ title }) => title)
  expect(titles('2027-03-01')).toEqual(['Trip'])
  expect(titles('2027-03-02')).toEqual(['Trip', 'Team meeting', 'Lunch'])
  expect(titles('2027-03-03')).toEqual([])
})

test('what was cancelled is neither printed nor busy', () => {
  const event = { ...makeEvent('off', { title: 'Lunch', start: '2027-03-02T12:00:00', timeZone: 'UTC' }), status: 'cancelled' as const }
  const all = expandEvent(event, Date.UTC(2027, 2, 1), Date.UTC(2027, 2, 8), { displayZone: 'UTC', myAddresses: [] })
  expect(all.map((found) => found.busy)).toEqual([false])
  expect(eventsOfDay(all, dayOfIso('2027-03-02'))).toEqual([])
})
