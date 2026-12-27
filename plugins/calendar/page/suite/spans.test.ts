import { expect, test } from 'vitest'
import { gapsIn, holds, joined, widened } from './spans.ts'

test('spans that touch or overlap become one, empty ones go', () => {
  expect(joined([{ from: 5, to: 9 }, { from: 1, to: 5 }, { from: 7, to: 8 }, { from: 20, to: 20 }, { from: 12, to: 14 }])).toEqual([{ from: 1, to: 9 }, { from: 12, to: 14 }])
})

test('only what is missing is asked for', () => {
  const loaded = [{ from: 10, to: 20 }, { from: 30, to: 40 }]
  expect(gapsIn(loaded, { from: 5, to: 45 })).toEqual([{ from: 5, to: 10 }, { from: 20, to: 30 }, { from: 40, to: 45 }])
  expect(gapsIn(loaded, { from: 12, to: 18 })).toEqual([])
  expect(gapsIn([], { from: 1, to: 2 })).toEqual([{ from: 1, to: 2 }])
})

test('a week next to the loaded one is not held, a week inside is', () => {
  expect(holds([{ from: 0, to: 14 }], { from: 7, to: 14 })).toBe(true)
  expect(holds([{ from: 0, to: 14 }], widened({ from: 7, to: 14 }, 1))).toBe(false)
})
