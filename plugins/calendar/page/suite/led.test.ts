import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import { FULL_RIGHTS, type CalendarEvent, type CalendarInfo, type Participant } from '@/engine/model'
import { meetingsLed } from './led.ts'

const person = (email: string, role: 'owner' | 'attendee'): Participant => ({ name: email, email, roles: [role], participationStatus: 'accepted', kind: 'individual' })
const home = (id: string, owner: string | null, isVisible = true): CalendarInfo => ({ id, name: id, color: '#3b7bd4', kind: 'personal', rights: FULL_RIGHTS, isVisible, owner, leavable: false, timeZone: null })
const meeting = (calendarId: string, leader: string, more: Partial<CalendarEvent> = {}) => makeEvent(`${calendarId}/a`, { calendarId, uid: 'a', title: 'Regatta', start: '2026-12-30T10:00:00', participants: { a: person(leader, 'owner'), b: person(leader === 'mara' ? 'oskar' : 'mara', 'attendee') }, ...more })
const led = (events: CalendarEvent[], deleted: CalendarEvent[] = [], isShown = true) => {
  const undoStack = deleted.length > 0 ? [{ changes: deleted.map((before) => ({ id: before.id, before, after: null })) }] : []
  const homes = new Map([home('own', null, isShown), home('oskar', 'oskar')].map((one) => [one.id, one]))
  return [...meetingsLed({ events: new Map(events.map((event) => [event.id, event])), undoStack }, homes, ['mara'])]
}

test('a meeting somebody leads is led while its own calendar is shown', () => {
  expect(led([meeting('own', 'mara'), meeting('oskar', 'mara')])).toEqual(['a'])
  expect(led([meeting('own', 'mara'), meeting('oskar', 'mara')], [], false)).toEqual([])
  expect(led([meeting('own', 'oskar')])).toEqual([])
})

test('a deleted meeting stays away from the calendars of the guests, before and after they are told', () => {
  expect(led([meeting('oskar', 'mara')], [meeting('own', 'mara')])).toEqual(['a'])
  expect(led([meeting('oskar', 'mara', { status: 'cancelled' })])).toEqual(['a'])
})

test('a meeting of somebody else, or one that only stands in a shared calendar, stays', () => {
  expect(led([meeting('oskar', 'oskar', { status: 'cancelled' })], [meeting('own', 'oskar')])).toEqual([])
  expect(led([meeting('oskar', 'mara')])).toEqual([])
  expect(led([meeting('own', 'mara', { status: 'cancelled' }), meeting('oskar', 'mara', { status: 'cancelled' })], [], false)).toEqual([])
})
