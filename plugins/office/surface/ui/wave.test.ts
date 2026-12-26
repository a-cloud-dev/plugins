import { expect, test } from 'vitest'
import { wave } from './wave.ts'

test('a wave runs from one end to the other and rises above its line', () => {
  expect(wave([0, 10], [7, 10])).toBe('M0.0 10.0L2.2 7.8L4.4 10.0L6.6 7.8')
})

test('a turned word has a turned wave', () => {
  expect(wave([5, 0], [5, 5])).toBe('M5.0 0.0L7.2 2.2L5.0 4.4')
})

test('nothing is drawn under no width', () => {
  expect(wave([3, 3], [3, 3])).toBe('')
})
