import { expect, test } from 'vitest'
import { makeFormatter } from './format'

const at = (text: string) => Date.parse(`2026-06-17T${text}:00Z`)
const plain = (text: string) => text.replace(/\s/g, ' ')

test('a range names the half of the day once when both ends share it', () => {
  const { timeRange } = makeFormatter('en', 'UTC')
  expect(plain(timeRange(at('09:00'), at('10:00')))).toBe('9:00 – 10:00 AM')
  expect(plain(timeRange(at('11:00'), at('13:00')))).toBe('11:00 AM – 1:00 PM')
})

test('a range over midnight shows no dates', () => {
  const { timeRange } = makeFormatter('de', 'UTC')
  expect(plain(timeRange(at('22:00'), at('22:00') + 4 * 3_600_000))).not.toMatch(/17|18/)
})
