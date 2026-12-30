import { expect, test } from 'vitest'
import { turnedTo } from '../pdf/turning.ts'

test('keys turn the pages and stop at both ends', () => {
  expect(['ArrowRight', 'PageDown', ' ', 'ArrowLeft', 'PageUp', 'Home', 'End'].map((key) => turnedTo(key, 2, 9))).toEqual([3, 3, 3, 1, 1, 1, 9])
  expect([turnedTo('ArrowRight', 9, 9), turnedTo('ArrowLeft', 1, 9), turnedTo('x', 2, 9)]).toEqual([9, 1, null])
})
