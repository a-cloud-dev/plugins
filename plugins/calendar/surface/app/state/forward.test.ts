import { expect, test } from 'vitest'
import type { CalendarInfo, Participant } from '../engine/model'
import { canPassOn, canWrite, isFromOutside, mayChange } from './forward'

const person = (email: string, roles: Participant['roles']): Participant => ({ name: email, email, roles, participationStatus: 'accepted', kind: 'individual' })
const calendar = (id: string, owner: string | null) => ({ id, owner }) as CalendarInfo
const CALENDARS = [calendar('mine', null), calendar('theirs', 'Anna Berg')]
const invited = (organizer: string, change: Partial<Parameters<typeof canPassOn>[0]> = {}) => ({
  isInvitation: true,
  status: 'confirmed' as const,
  calendarId: 'mine',
  fields: { guestsMayInvite: true, participants: { a: person(organizer, ['owner']), b: person('ben', ['attendee']) } },
  ...change,
})

test('a guest passes on an invitation from someone on this a.cloud', () => {
  expect(canPassOn(invited('anna'), CALENDARS)).toBe(true)
})

test('nothing is passed on that the server would refuse', () => {
  const kept = invited('anna')
  expect(canPassOn({ ...kept, fields: { ...kept.fields, guestsMayInvite: false } }, CALENDARS)).toBe(false)
  expect(canPassOn(invited('eve@outside.example'), CALENDARS)).toBe(false)
  expect(canPassOn(invited('anna', { isInvitation: false }), CALENDARS)).toBe(false)
  expect(canPassOn(invited('anna', { status: 'cancelled' }), CALENDARS)).toBe(false)
  expect(canPassOn(invited('anna', { calendarId: 'theirs' }), CALENDARS)).toBe(false)
})

test('only an organizer here can be answered from one date on', () => {
  expect(isFromOutside(invited('anna').fields)).toBe(false)
  expect(isFromOutside(invited('eve@outside.example').fields)).toBe(true)
  expect(isFromOutside({ participants: {} })).toBe(true)
})

test('a guest changes an event only with leave, and only from an organizer here', () => {
  const asked = (organizer: string, guestsMayChange: boolean) => ({ ...invited(organizer), fields: { ...invited(organizer).fields, guestsMayChange } })
  expect(mayChange(asked('anna', true))).toBe(true)
  expect(mayChange(asked('anna', false))).toBe(false)
  expect(mayChange(asked('eve@outside.example', true))).toBe(false)
  expect(mayChange({ ...asked('anna', true), status: 'cancelled' })).toBe(false)
  expect(mayChange({ ...asked('anna', false), isInvitation: false })).toBe(true)
})

test('whoever is on the list writes to the others, and nobody writes to themselves', () => {
  const both = invited('anna')
  expect(canWrite(both, CALENDARS, ['ben'])).toBe(true)
  expect(canWrite(both, CALENDARS, ['anna'])).toBe(true)
  expect(canWrite(both, CALENDARS, ['mia'])).toBe(false)
  expect(canWrite({ ...both, calendarId: 'theirs' }, CALENDARS, ['ben'])).toBe(false)
  expect(canWrite({ ...both, fields: { participants: { a: person('anna', ['owner']) } } }, CALENDARS, ['anna'])).toBe(false)
})
