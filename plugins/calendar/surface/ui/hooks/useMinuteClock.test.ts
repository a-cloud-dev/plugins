import { expect, test } from 'vitest'
import { untilNextMinute } from './useMinuteClock'

test('the clock ticks on the full minute, and never at once again', () => {
  expect(untilNextMinute(Date.parse('2027-01-14T09:59:58.500Z'))).toBe(1500)
  expect(untilNextMinute(Date.parse('2027-01-14T10:00:00.000Z'))).toBe(60_000)
})
