import { expect, test } from 'vitest'
import { nextAfter } from '../pdf/finding.ts'
import { onlyAt, outcome, timesIn } from '../pdf/replacing.ts'

const hit = (page: number, x: number) => ({ page, before: '', words: 'roof', after: '', boxes: [[x, 10, 20, 8] as const] })
const hits = [hit(0, 10), hit(1, 10), hit(1, 60), hit(3, 10)]

test('one place is named by its number on the page', () => {
  expect(onlyAt(hits, 2)).toEqual({ page: 1, spots: [[11, 14], [61, 14]], nth: 1 })
  expect(onlyAt(hits, -1)).toBeNull()
})

test('the next place comes after what was put in, even when that holds the word again', () => {
  expect(timesIn('Roof and roofing', 'roof', false, false)).toBe(2)
  expect(timesIn('Roof and roofing', 'roof', false, true)).toBe(1)
  expect(timesIn('Roof and roofing', 'roof', true, false)).toBe(1)
  expect(timesIn('Dachträger', 'dach', false, true)).toBe(0)
  expect(timesIn('1.5 (net)', '(net)', false, false)).toBe(1)

  expect(nextAfter(hits, { page: 1, nth: 0 })).toBe(1)
  expect(nextAfter(hits, { page: 1, nth: 1 })).toBe(2)
  expect(nextAfter(hits, { page: 1, nth: 2 })).toBe(3)
  expect(nextAfter(hits, { page: 3, nth: 1 })).toBe(-1)
})

test('what stayed as it was is said', () => {
  expect(outcome(12, 0)[0]).toBe('12 replaced.')
  expect(outcome(12, 3)[0]).toContain('3 stayed')
  expect(outcome(0, 3)[1]).toContain('nichts ersetzen')
})
