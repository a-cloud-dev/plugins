import { expect, test } from 'vitest'
import { waitFrom } from './clock.ts'

test('the clock looks often enough that a computer that slept is right within seconds, and just after each full minute', () => {
  expect(waitFrom(0)).toBe(10_000)
  expect(waitFrom(57_000)).toBe(3_020)
  expect(waitFrom(59_999)).toBe(21)
})
