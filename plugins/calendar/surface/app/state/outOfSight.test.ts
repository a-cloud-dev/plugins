import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { dayOfIso } from '../engine/time'
import { outOfSight } from './outOfSight'

const week = { fromDay: dayOfIso('2026-12-21'), toDay: dayOfIso('2026-12-28') }
const at = (start: string, timeZone = 'Europe/Berlin') => ({ ...makeEvent('1', { start, timeZone, duration: 'PT30M' }), uid: 'a' })
const away = (before: ReturnType<typeof at> | null, after: ReturnType<typeof at> | null, seen: string[] = []) => outOfSight([{ id: '1', before, after }], week, new Set(seen), 'Europe/Berlin')

test('an event made or moved where nobody looks says on which day it is', () => {
  expect(away(null, at('2027-01-05T15:00:00'))?.day).toBe(dayOfIso('2027-01-05'))
  expect(away(at('2026-12-24T10:00:00'), at('2026-12-28T10:00:00'))?.day).toBe(dayOfIso('2026-12-28'))
})

test('nothing is said where the event is seen, was there before, or is gone', () => {
  expect(away(null, at('2026-12-27T23:00:00'))).toBeNull()
  expect(away(at('2027-01-05T15:00:00'), { ...at('2027-01-05T15:00:00'), title: 'New' })).toBeNull()
  expect(away(null, at('2026-11-02T09:00:00'), ['a'])).toBeNull()
  expect(away(at('2027-01-05T15:00:00'), null)).toBeNull()
})

test('the day is the one of the reader, not of the place', () => {
  expect(away(null, at('2026-12-27T20:00:00', 'America/Los_Angeles'))?.day).toBe(dayOfIso('2026-12-28'))
})
