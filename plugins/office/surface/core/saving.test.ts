import { expect, test } from 'vitest'
import { earliest } from './saving.ts'

const MINUTE = 60_000

test('the first saves of an hour follow each pause at once', () => {
  expect(earliest([], 0)).toBe(0)
  expect(earliest([1, 2, 3], 10_000)).toBe(0)
})

test('an hour of steady typing stays below forty saves', () => {
  let kept: number[] = []
  let now = 100 * MINUTE
  const end = now + 60 * MINUTE
  while (now < end) {
    now += Math.max(1500, earliest(kept, now))
    kept = [...kept, now]
  }
  expect(kept.length).toBeLessThan(40)
})
