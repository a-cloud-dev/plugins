import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { CalendarInfo } from '../engine/model'
import { dismissed, dueNow, mine, snoozed } from './due'

const at = (hour: number, minute = 0) => Date.UTC(2027, 2, 2, hour, minute)
const context = { displayZone: 'UTC', myAddresses: [] }
const expand = (event: ReturnType<typeof makeEvent>) => expandEvent(event, at(0), at(24), context)
const meeting = expand(makeEvent('m', { title: 'Team meeting', start: '2027-03-02T10:00:00', timeZone: 'UTC', alerts: [{ minutesBefore: 30 }, { minutesBefore: 10 }] }))
const titles = (now: number, handled = new Map<string, number>(), since = at(8)) => dueNow(meeting, handled, since, now).map(({ atMs }) => atMs)

test('a reminder shows from its time until the event ends, the latest one only', () => {
  expect(titles(at(9, 29))).toEqual([])
  expect(titles(at(9, 30))).toEqual([at(9, 30)])
  expect(titles(at(9, 55))).toEqual([at(9, 50)])
  expect(titles(at(11))).toEqual([])
})

test('what was due before the page opened stays in the bell', () => {
  expect(titles(at(9, 40), new Map(), at(9, 35))).toEqual([])
})

test('a dismissed reminder is gone, a later one still comes; a snoozed one returns', () => {
  const key = dueNow(meeting, new Map(), at(8), at(9, 30))[0]?.key ?? ''
  expect(titles(at(9, 31), new Map(dismissed(new Map(), key)))).toEqual([])
  expect(titles(at(9, 50), new Map(dismissed(new Map(), key)))).toEqual([at(9, 50)])
  const later = new Map(snoozed(new Map(), key, at(9, 35)))
  expect(titles(at(9, 34), later)).toEqual([])
  expect(titles(at(9, 35), later)).toEqual([at(9, 30)])
})

test('a whole day reminds in its morning, calendars of others not at all', () => {
  const day = expand(makeEvent('t', { title: 'Company trip', start: '2027-03-02T00:00:00', duration: 'P1D', showWithoutTime: true, alerts: [{ minutesBefore: -540 }] }))
  expect(dueNow(day, new Map(), at(8), at(9)).length).toBe(1)
  const owner = (name: string | null) => [{ id: meeting[0]?.calendarId, owner: name }] as CalendarInfo[]
  expect([mine(meeting, owner(null)).length, mine(meeting, owner('ben')).length]).toEqual([1, 0])
})
