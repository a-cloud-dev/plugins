import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { expandEvent } from '../engine/expand'
import type { CalendarInfo } from '../engine/model'
import { dayOfIso } from '../engine/time'
import { columnsOf, placed, type Block } from './personColumns'

const block = (key: string, start: number, end: number): Block => ({ key, start, end, tentative: false, occurrence: null })
const at = (hour: number) => new Date(Date.UTC(2027, 2, 2, hour)).toISOString()

test('events at the same time stand beside each other', () => {
  const found = placed([block('a', 540, 660), block('b', 600, 660), block('c', 660, 700)])
  expect(found.map(({ key, column, columns }) => [key, column, columns])).toEqual([['a', 0, 2], ['b', 1, 2], ['c', 0, 1]])
})

test('everybody has a column, with titles where I may read them', () => {
  const calendar = (id: string, owner: string | null) => ({ id, owner }) as CalendarInfo
  const events = [makeEvent('mine', { title: 'Dentist', calendarId: 'home', start: '2027-03-02T09:00:00', timeZone: 'UTC' }), makeEvent('theirs', { title: 'Planning', calendarId: 'shared', start: '2027-03-02T10:00:00', timeZone: 'UTC' })]
  const occurrences = events.flatMap((event) => expandEvent(event, Date.UTC(2027, 2, 2), Date.UTC(2027, 2, 3), { displayZone: 'UTC', myAddresses: [] }))
  const lane = (key: string, busy: Array<{ start: string; end: string }>) => ({ key, name: key, color: 'blue' as const, open: [{ start: at(9), end: at(17) }], busy: busy.map((span) => ({ ...span, tentative: false })) })
  const [me, ben, mia] = columnsOf({
    lanes: [lane('me', [{ start: at(9), end: at(10) }]), lane('ben', [{ start: at(10), end: at(11) }, { start: at(14), end: at(15) }]), lane('mia', [])],
    occurrences,
    calendars: [calendar('home', null), calendar('shared', 'ben')],
    known: new Set(['ben']),
    day: dayOfIso('2027-03-02'),
    zone: 'UTC',
  })
  expect(me?.blocks.map(({ occurrence, start }) => [occurrence?.title, start])).toEqual([['Dentist', 540]])
  expect(ben?.blocks.map(({ occurrence, start }) => [occurrence?.title, start])).toEqual([['Planning', 600], [undefined, 840]])
  expect(ben?.open).toEqual([[540, 1020]])
  expect([me?.isKnown, ben?.isKnown, mia?.isKnown]).toEqual([true, true, false])
})
