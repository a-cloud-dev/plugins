import { expect, test } from 'vitest'
import { makeEvent } from './build'
import { byNearness, nearest } from './nearest'

const ctx = { displayZone: 'Europe/Berlin', myAddresses: [] }
const NOW = Date.UTC(2026, 5, 10, 12)
const at = (id: string, start: string, more = {}) => makeEvent(id, { start, timeZone: 'Europe/Berlin', duration: 'PT1H', ...more })

test('a series is found at its occurrence closest to now', () => {
  const weekly = at('w', '2026-01-05T09:00:00', { recurrenceRules: [{ frequency: 'weekly' }] })
  expect(new Date(nearest(weekly, NOW, ctx)?.startMs ?? 0).toISOString()).toBe('2026-06-08T07:00:00.000Z')
})

test('an event many years ago is found, and the closest one stands first', () => {
  const found = byNearness([at('old', '1996-01-05T09:00:00'), at('soon', '2026-06-11T09:00:00'), at('late', '2026-07-11T09:00:00')], NOW, ctx)
  expect(found.map((one) => one.source.id)).toEqual(['soon', 'late', 'old'])
})
