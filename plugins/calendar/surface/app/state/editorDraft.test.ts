import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { EventFields, Participant } from '../engine/model'
import { copyOf, draftFromInterval, draftFromOccurrence, endAfter, fieldsOf, isBackwards, onlyChanged, participantsFor, withStart, zonesOf } from './editorDraft'

const BERLIN = 'Europe/Berlin'
const ANNA = { addresses: ['anna@a.cloud'], email: 'anna@a.cloud', name: 'Anna Berg' }
const person = (name: string, roles: Participant['roles']): Participant => ({ name, email: `${name}@a.cloud`, roles, participationStatus: 'accepted', kind: 'individual' })

function occurrenceOf(fields: Partial<EventFields>) {
  const event = makeEvent('a', { title: 'Team meeting', start: '2027-03-02T09:00:00', duration: 'PT1H', timeZone: BERLIN, ...fields })
  const [found] = expandEvent(event, Date.UTC(2027, 2, 1), Date.UTC(2027, 2, 8), { displayZone: BERLIN, myAddresses: ANNA.addresses })
  if (!found) throw new Error('no occurrence')
  return found
}

test('only what was changed is sent', () => {
  const draft = draftFromOccurrence(occurrenceOf({ location: 'Room 4' }), BERLIN)
  const fields = (of: typeof draft) => fieldsOf(of, BERLIN, {}, ANNA)
  expect(onlyChanged(fields(draft), fields(draft))).toEqual({})
  expect(onlyChanged(fields({ ...draft, title: 'Planning' }), fields(draft))).toEqual({ title: 'Planning' })
})

test('an event of another zone keeps its zone and its clock', () => {
  const draft = draftFromOccurrence(occurrenceOf({ timeZone: 'America/New_York' }), BERLIN)
  expect(draft).toMatchObject({ zone: 'America/New_York', startTime: '09:00', endTime: '10:00' })
  expect(fieldsOf(draft, BERLIN, {}, ANNA)).toMatchObject({ start: '2027-03-02T09:00:00', timeZone: 'America/New_York', duration: 'PT1H' })
})

test('a later start keeps the length, also past midnight', () => {
  const draft = draftFromOccurrence(occurrenceOf({ duration: 'PT2H' }), BERLIN)
  expect(withStart(draft, { startTime: '23:00' })).toMatchObject({ endDate: '2027-03-03', endTime: '01:00' })
})

test('a copy belongs to me and invites everybody else', () => {
  const occurrence = occurrenceOf({ participants: { b: person('ben', ['owner']), a: person('anna', ['attendee']), m: person('mia', ['optional']) } })
  const copy = copyOf(occurrence, BERLIN, 'home', ANNA.addresses)
  expect(copy).toMatchObject({ occurrenceId: null, calendarId: 'home', repeat: 'none', title: 'Team meeting' })
  expect(copy.guests.map(({ name, optional }) => [name, optional])).toEqual([['ben', false], ['mia', true]])
  expect(participantsFor(copy.guests, {}, ANNA)).toMatchObject({
    me: { roles: ['owner'], email: 'anna@a.cloud' },
    b: { roles: ['attendee'], participationStatus: 'needs-action' },
    m: { roles: ['optional'], participationStatus: 'needs-action' },
  })
})

test('a guest keeps the answer when somebody else is added', () => {
  const previous = { a: person('anna', ['owner']), b: person('ben', ['attendee']) }
  const guests = [{ id: 'x', name: 'ben', email: 'BEN@a.cloud' }, { id: 'm', name: 'mia', email: 'mia@a.cloud' }]
  const now = participantsFor(guests, previous, ANNA)
  expect(now['b']?.participationStatus).toBe('accepted')
  expect(now['m']?.participationStatus).toBe('needs-action')
})

test('an end before the start means the next day', () => {
  const draft = draftFromInterval({ start: 20_000 * 1440 + 22 * 60, end: 20_000 * 1440 + 23 * 60, allDay: false }, 'home', 'Night shift')
  expect(endAfter(draft, '02:00')).toEqual({ endTime: '02:00', endDate: '2024-10-05' })
  expect(endAfter(draft, '23:30')).toEqual({ endTime: '23:30' })
})

test('a flight ends in the zone it lands in', () => {
  const flight = occurrenceOf({ start: '2027-03-02T17:00:00', duration: 'PT10H', timeZone: 'Asia/Tokyo', endTimeZone: 'America/Los_Angeles' })
  const draft = draftFromOccurrence(flight, BERLIN)
  expect(draft).toMatchObject({ zone: 'Asia/Tokyo', endZone: 'America/Los_Angeles', startTime: '17:00', endDate: '2027-03-02', endTime: '10:00' })
  expect(isBackwards(draft)).toBe(false)
  expect(fieldsOf(draft, BERLIN, {}, ANNA)).toMatchObject({ start: '2027-03-02T17:00:00', duration: 'PT10H', timeZone: 'Asia/Tokyo', endTimeZone: 'America/Los_Angeles' })
  expect(withStart(draft, { startTime: '19:00' })).toMatchObject({ endDate: '2027-03-02', endTime: '12:00' })
  expect(isBackwards({ ...draft, endDate: '2027-03-01' })).toBe(true)
})

test('two zones that are the same are one', () => {
  expect(zonesOf(BERLIN, BERLIN, BERLIN)).toEqual({ zone: null, endZone: null })
  expect(zonesOf(BERLIN, 'Asia/Tokyo', BERLIN)).toEqual({ zone: BERLIN, endZone: 'Asia/Tokyo' })
  expect(zonesOf('Asia/Tokyo', null, BERLIN)).toEqual({ zone: 'Asia/Tokyo', endZone: null })
})
