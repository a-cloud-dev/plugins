import { expect, test } from 'vitest'
import { intervalOfSpan, spanOfInterval } from '@/schedule/items'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { CalendarEvent } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { editOccurrence, type EntityChange, type Scope } from '../engine/series'
import { zoneTable } from '../engine/time'
import { intervalToPatch } from './commit'

const BERLIN = 'Europe/Berlin'
const NEW_YORK = 'America/New_York'
const HOUR = 3_600_000
const weekly = (start: string, more: Partial<CalendarEvent> = {}) => makeEvent('row', { title: 'Rowing', start, duration: 'PT1H', timeZone: BERLIN, recurrenceRules: [{ frequency: 'weekly', count: 4 }], ...more })
const datesOf = (event: CalendarEvent, displayZone = BERLIN) => expandEvent(event, Date.UTC(2027, 0, 1), Date.UTC(2028, 0, 1), { displayZone, myAddresses: [] })
const wall = (ms: number) => new Date(zoneTable(BERLIN).instantToLocal(ms)).toISOString().slice(5, 16)
const drawn = (events: readonly CalendarEvent[]) => events.flatMap((event) => datesOf(event)).sort((a, b) => a.startMs - b.startMs).map(({ startMs, endMs }) => `${wall(startMs)} ${(endMs - startMs) / HOUR}`)
const left = (changes: readonly EntityChange[]) => changes.flatMap(({ after }) => (after ? [after] : []))

function dragged(event: CalendarEvent, at: number, scope: Scope, byStart: number, byEnd: number, displayZone = BERLIN) {
  const occurrence: Occurrence | undefined = datesOf(event, displayZone)[at]
  if (!occurrence) throw new Error('no such date')
  const iso = (ms: number) => new Date(ms).toISOString()
  const interval = intervalOfSpan({ start: iso(occurrence.startMs + byStart), end: iso(occurrence.endMs + byEnd), allDay: false }, displayZone)
  return drawn(left(editOccurrence(event, occurrence.recurrenceId, intervalToPatch(occurrence, interval, displayZone), scope, () => 'tail')))
}

test.each([
  ['spring', '2027-03-21T09:00:00', ['03-21', '03-28', '04-04', '04-11']],
  ['autumn', '2027-10-24T09:00:00', ['10-24', '10-31', '11-07', '11-14']],
])('moved or made longer on the day the clocks change, every date keeps its hour: %s', (_season, start, days) => {
  const series = weekly(start)
  expect(dragged(series, 1, 'all', HOUR, HOUR)).toEqual(days.map((day) => `${day}T10:00 1`))
  expect(dragged(series, 0, 'all', HOUR, HOUR)).toEqual(days.map((day) => `${day}T10:00 1`))
  expect(dragged(series, 1, 'all', 0, HOUR)).toEqual(days.map((day) => `${day}T09:00 2`))
  expect(dragged(series, 1, 'this', HOUR, HOUR)).toEqual(days.map((day, at) => `${day}T${at === 1 ? '10' : '09'}:00 1`))
  expect(dragged(series, 1, 'following', HOUR, 2 * HOUR)).toEqual(days.map((day, at) => `${day}T${at === 0 ? '09:00 1' : '10:00 2'}`))
})

test.each([
  ['spring', '2027-03-21T09:00:00', ['03-21', '03-28', '04-04', '04-11']],
  ['autumn', '2027-10-24T09:00:00', ['10-24', '10-31', '11-07', '11-14']],
])('somebody who looks on from New York moves the series by the hours of its own zone: %s', (_season, start, days) => {
  expect(dragged(weekly(start), 1, 'all', HOUR, HOUR, NEW_YORK)).toEqual(days.map((day) => `${day}T10:00 1`))
})

test('an event across the hour that is left out or comes twice keeps its real length when it is moved', () => {
  expect(dragged(weekly('2027-03-28T01:30:00', { recurrenceRules: [] }), 0, 'all', -HOUR, -HOUR)).toEqual(['03-28T00:30 1'])
  expect(dragged(weekly('2027-03-28T01:30:00', { recurrenceRules: [] }), 0, 'all', 0, HOUR)).toEqual(['03-28T01:30 2'])
  expect(dragged(weekly('2027-10-31T01:30:00', { recurrenceRules: [], duration: 'PT2H' }), 0, 'all', 0, HOUR)).toEqual(['10-31T01:30 3'])
})

test('days without hours stay days over the change', () => {
  const trip = weekly('2027-03-27T00:00:00', { duration: 'P3D', showWithoutTime: true, timeZone: null, recurrenceRules: [] })
  const [occurrence] = datesOf(trip)
  if (!occurrence) throw new Error('no trip')
  const span = spanOfInterval({ start: (occurrence.startDay + 1) * 1440, end: (occurrence.startDay + 4) * 1440, allDay: true }, BERLIN)
  const [moved] = left(editOccurrence(trip, null, intervalToPatch(occurrence, intervalOfSpan(span, BERLIN), BERLIN), 'all', () => 'tail'))
  expect([moved?.start, moved?.duration]).toEqual(['2027-03-28T00:00:00', 'P3D'])
})
