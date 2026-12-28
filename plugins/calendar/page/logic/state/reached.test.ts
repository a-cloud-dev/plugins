import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import type { Participant } from '../engine/model'
import { guestsLeft, guestsReached, isLedBy } from './reached'

const person = (email: string, more: Partial<Participant> = {}): Participant => ({ name: email, email, roles: ['attendee'], participationStatus: 'accepted', kind: 'individual', ...more })
const me = person('mara', { roles: ['owner'] })
const meeting = (participants: Participant[]) => makeEvent('a', { title: 'Regatta', start: '2026-12-30T10:00:00', participants: Object.fromEntries(participants.map((one) => [one.email, one])) })
const moved = (participants: Participant[], more = {}) => {
  const before = meeting(participants)
  return [{ id: before.id, before, after: { ...before, start: '2026-12-30T12:00:00', ...more } }]
}

test('a changed meeting goes to everyone but oneself', () => {
  expect(guestsReached(moved([me, person('oskar'), person('priya')]), ['mara'], false)).toBe(2)
  expect(guestsReached(moved([me]), ['mara'], false)).toBe(0)
})

test('a guest outside counts only where a mail can be sent', () => {
  const guests = [me, person('oskar'), person('dan@example.org')]
  expect(guestsReached(moved(guests), ['mara'], true)).toBe(2)
  expect(guestsReached(moved(guests), ['mara'], false)).toBe(1)
  expect(guestsReached(moved([person('mara'), person('oskar', { roles: ['owner'] }), person('dan@example.org'), person('priya')]), ['mara'], true)).toBe(1)
  expect(guestsReached(moved([me, person('jo@example.org', { isHere: true })]), ['mara'], false)).toBe(1)
})

test('what only concerns oneself, or is new or gone, is told to nobody as a change', () => {
  const event = meeting([me, person('oskar')])
  expect(guestsReached([{ id: 'a', before: event, after: { ...event, color: '#ff0000', alerts: [{ minutesBefore: 5 }] } }], ['mara'], true)).toBe(0)
  expect(guestsReached([{ id: 'a', before: null, after: event }], ['mara'], true)).toBe(0)
  expect(guestsReached([{ id: 'a', before: event, after: null }], ['mara'], true)).toBe(0)
})

test('a meeting is led by whoever invited', () => {
  expect([isLedBy(meeting([me, person('oskar')]), ['mara']), isLedBy(meeting([person('mara'), person('oskar', { roles: ['owner'] })]), ['mara']), isLedBy(meeting([]), ['mara'])]).toEqual([true, false, false])
})

test('a deleted meeting is called off for its guests, a declined one of somebody else is not', () => {
  const gone = (participants: Participant[]) => [{ id: 'a', before: meeting(participants), after: null }]
  expect(guestsLeft(gone([me, person('oskar'), person('dan@example.org')]), ['mara'], true)).toBe(2)
  expect(guestsLeft(gone([me, person('oskar'), person('dan@example.org')]), ['mara'], false)).toBe(1)
  expect(guestsLeft(gone([person('mara'), person('oskar', { roles: ['owner'] }), person('priya')]), ['mara'], true)).toBe(0)
})
