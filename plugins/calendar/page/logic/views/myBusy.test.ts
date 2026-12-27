import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { CalendarInfo } from '../engine/model'
import { myBusy } from './myBusy'

const at = (day: number, hour: number) => Date.UTC(2027, 2, day, hour)
const loaded = { fromMs: at(1, 0), toMs: at(8, 0) }
const calendars = [{ id: 'home', owner: null }, { id: 'shared', owner: 'ben' }] as CalendarInfo[]
const event = (id: string, calendarId: string, start: string) => expandEvent(makeEvent(id, { title: id, calendarId, start, timeZone: 'UTC' }), loaded.fromMs, loaded.toMs, { displayZone: 'UTC', myAddresses: [] })

test('events of others in a shared calendar do not make me busy', () => {
  const all = [...event('Dentist', 'home', '2027-03-02T09:00:00'), ...event('Customer call', 'shared', '2027-03-02T11:00:00')]
  expect(myBusy(all, calendars, [], loaded).map(({ start }) => start)).toEqual([at(2, 9)])
})

test('beyond the loaded days the server is asked, within them the page knows better', () => {
  const told = [{ start: at(3, 9), end: at(3, 10), status: 'busy' as const }, { start: at(12, 9), end: at(12, 10), status: 'busy' as const }]
  expect(myBusy(event('Dentist', 'home', '2027-03-02T09:00:00'), calendars, told, loaded).map(({ start }) => start)).toEqual([at(2, 9), at(12, 9)])
})
