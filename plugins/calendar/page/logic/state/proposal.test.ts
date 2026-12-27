import { expect, test } from 'vitest'
import type { Occurrence } from '../engine/occurrence'
import { canPropose, daysOf, intervalOf, isStanding, proposedAt, reachOf, wishOf } from './proposal'

const at = (text: string) => Date.parse(text)
const occurrence = (more = {}) => ({ allDay: false, startMs: at('2027-03-02T08:00:00Z'), endMs: at('2027-03-02T09:30:00Z'), source: { recurrenceRules: [] }, ...more }) as unknown as Occurrence
const BERLIN = 'Europe/Berlin'

test('a proposal keeps the length and is meant in the zone that is shown', () => {
  const event = occurrence()
  expect(wishOf(event, BERLIN)).toEqual({ date: '2027-03-02', minutes: 540 })
  const proposed = proposedAt({ date: '2027-03-30', minutes: 14 * 60 }, event, BERLIN)
  expect(proposed).toEqual({ start: at('2027-03-30T12:00:00Z') / 1000, end: at('2027-03-30T13:30:00Z') / 1000 })
  const interval = proposed && intervalOf(proposed, BERLIN, false)
  expect(interval && { ...interval, start: interval.start % 1440, end: interval.end % 1440 }).toEqual({ start: 840, end: 930, allDay: false })
})

test('the time that stands is no proposal, and one taken over is no longer offered', () => {
  const event = occurrence()
  expect(proposedAt(wishOf(event, BERLIN), event, BERLIN)).toBeNull()
  expect(proposedAt({ date: 'never', minutes: 0 }, event, BERLIN)).toBeNull()
  expect(isStanding({ start: event.startMs / 1000, end: event.endMs / 1000 }, event)).toBe(true)
  expect(isStanding({ start: event.startMs / 1000, end: event.endMs / 1000 + 60 }, event)).toBe(false)
})

test('whole days are proposed as days, the same in every zone', () => {
  const day = at('2027-03-02T00:00:00Z') / 86_400_000
  for (const zone of [BERLIN, 'Pacific/Auckland', 'America/Los_Angeles']) {
    const event = occurrence({ allDay: true, startDay: day, endDay: day + 2 })
    expect(wishOf(event, zone)).toEqual({ date: '2027-03-02', minutes: 0 })
    expect(proposedAt(wishOf(event, zone), event, zone)).toBeNull()
    const proposed = { start: at('2027-03-04T00:00:00Z') / 1000, end: at('2027-03-06T00:00:00Z') / 1000 }
    expect(proposedAt({ date: '2027-03-04', minutes: 0 }, event, zone)).toEqual(proposed)
    expect(daysOf(proposed)).toEqual({ startDay: day + 2, endDay: day + 4 })
    expect(intervalOf(proposed, zone, true)).toEqual({ start: (day + 2) * 1440, end: (day + 4) * 1440, allDay: true })
    expect(isStanding(proposed, event)).toBe(false)
    expect(isStanding(proposed, occurrence({ allDay: true, startDay: day + 2, endDay: day + 4 }))).toBe(true)
  }
})

test('one date of a series can be proposed, more days than the server takes cannot', () => {
  expect(canPropose(occurrence({ source: { recurrenceRules: [{}] } }))).toBe(true)
  expect(canPropose(occurrence({ allDay: true, startDay: 1, endDay: 32 }))).toBe(true)
  expect(canPropose(occurrence({ allDay: true, startDay: 1, endDay: 33 }))).toBe(false)
})

test('an answer to a series asks for how many dates it is meant, another time never does', () => {
  const guest = (proposed: object | null) => ({ participants: { ben: { email: 'ben', roles: ['attendee'], proposed } } })
  const single = { recurrenceId: null, fields: guest(null) }
  const day = { recurrenceId: '2027-03-02T09:00:00', source: { recurrenceRules: [{}] }, fields: guest(null) }
  const isMine = (email: string) => email === 'ben'
  const no = { status: 'declined', note: '', proposed: null } as const
  const other = { status: 'tentative', note: '', proposed: { start: 1, end: 2 } } as const
  expect(reachOf(no, occurrence(single), isMine)).toBe('all')
  expect(reachOf(no, occurrence(day), isMine)).toBe('ask')
  expect(reachOf(other, occurrence(day), isMine)).toBe('this')
  expect(reachOf(no, occurrence({ ...day, fields: guest({ start: 1, end: 2 }) }), isMine)).toBe('this')
})
