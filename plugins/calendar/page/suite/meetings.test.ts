import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import { expandEvent } from '@/engine/expand'
import { FULL_RIGHTS, type CalendarEvent, type CalendarInfo } from '@/engine/model'
import { meetingsOf } from './meetings.ts'

const home = (id: string, owner: string | null, mayReadItems = true): CalendarInfo => ({ id, name: id, color: '#3b7bd4', kind: 'personal', rights: { ...FULL_RIGHTS, mayReadItems }, isVisible: true, owner, leavable: false, timeZone: null })

const event = (calendarId: string, uid: string, more: Partial<CalendarEvent> = {}) => makeEvent(`${calendarId}/${uid}`, { calendarId, uid, title: 'Planning', start: '2026-12-28T10:00:00', timeZone: 'Europe/Berlin', ...more })

const shown = (events: readonly CalendarEvent[], homes: readonly CalendarInfo[], led: readonly string[] = []) => {
  const from = Date.UTC(2026, 11, 27)
  const occurrences = events.flatMap((one) => expandEvent(one, from, from + 14 * 86_400_000, { displayZone: 'Europe/Berlin', myAddresses: [] }))
  return meetingsOf(occurrences, new Map(homes.map((one) => [one.id, one])), new Set(led)).map(({ main, others }) => [main.calendarId, others.map(({ calendarId }) => calendarId)])
}

test('one meeting in three calendars is one entry, the own calendar first', () => {
  const homes = [home('oskar', 'oskar'), home('own', null), home('priya', 'priya')]
  expect(shown(['oskar', 'own', 'priya'].map((id) => event(id, 'a')), homes)).toEqual([['own', ['oskar', 'priya']]])
})

test('the same title at the same time is another meeting', () => {
  expect(shown([event('own', 'a'), event('oskar', 'b')], [home('own', null), home('oskar', 'oskar')])).toEqual([['own', []], ['oskar', []]])
})

test('a copy that was moved stands for itself', () => {
  expect(shown([event('own', 'a'), event('oskar', 'a', { start: '2026-12-28T11:00:00' })], [home('own', null), home('oskar', 'oskar')])).toEqual([['own', []], ['oskar', []]])
})

test('nothing tells that a hidden time is a meeting the person knows', () => {
  expect(shown([event('own', 'a'), event('oskar', 'a', { title: '' })], [home('own', null), home('oskar', 'oskar', false)])).toEqual([['own', []], ['oskar', []]])
  expect(shown([event('own', 'a'), event('oskar', 'a', { privacy: 'private' })], [home('own', null), home('oskar', 'oskar')])).toEqual([['own', []], ['oskar', []]])
})

test('each day of a series is joined with its own day', () => {
  const recurrenceRules = [{ frequency: 'weekly' as const, count: 2 }]
  expect(shown([event('own', 'a', { recurrenceRules }), event('oskar', 'a', { recurrenceRules })], [home('own', null), home('oskar', 'oskar')])).toEqual([['own', ['oskar']], ['own', ['oskar']]])
})

test('of a meeting somebody leads, a copy that lags behind never stands at the old time', () => {
  const homes = [home('own', null), home('oskar', 'oskar')]
  const late = event('oskar', 'a', { start: '2026-12-28T11:00:00' })
  expect(shown([event('own', 'a'), late], homes, ['a'])).toEqual([['own', ['oskar']]])
  expect(shown([event('own', 'a', { start: '2027-03-01T10:00:00' }), late], homes, ['a'])).toEqual([])
})
