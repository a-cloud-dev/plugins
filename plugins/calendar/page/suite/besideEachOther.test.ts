import { expect, test } from 'vitest'
import { makeEvent } from '@/app/engine/build'
import { expandEvent } from '@/app/engine/expand'
import { FULL_RIGHTS, type CalendarInfo } from '@/app/engine/model'
import { besideEachOther } from './entries.ts'

const home = (id: string, owner: string | null): CalendarInfo => ({ id, name: id, color: '#3b7bd4', kind: 'personal', rights: FULL_RIGHTS, isVisible: true, owner, leavable: false, timeZone: null })
const from = Date.UTC(2026, 11, 28)
const occurrenceIn = (calendarId: string) => {
  const [first] = expandEvent(makeEvent(`${calendarId}/a`, { calendarId, uid: 'a', title: 'Planning', start: '2026-12-28T10:00:00', timeZone: 'UTC' }), from, from + 86_400_000, { displayZone: 'UTC', myAddresses: [] })
  if (!first) throw new Error('no occurrence')
  return first
}
const entry = { id: 'a', title: 'Planning', start: '2026-12-28T10:00:00Z', end: '2026-12-28T11:00:00Z' }
const homes = [home('own', null), home('second', null), home('oskar', 'oskar')]

test('a meeting stands with each person who has it, once for two calendars of one person', () => {
  const meetings = new Map([['a', { main: occurrenceIn('own'), others: [occurrenceIn('second'), occurrenceIn('oskar')] }]])
  expect(besideEachOther([entry], meetings, homes)).toEqual([{ ...entry, lanes: ['me', 'oskar'] }])
})

test('what belongs to nobody else, like a task, stands with the person who looks', () => {
  expect(besideEachOther([entry], new Map(), homes)).toEqual([{ ...entry, lanes: ['me'] }])
})
