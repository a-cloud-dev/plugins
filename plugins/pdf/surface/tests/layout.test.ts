import { expect, test } from 'vitest'
import { arrange, fitted, ranges, sheetAt, stepped, visible } from '../pdf/layout.ts'

const pages = Array.from({ length: 1000 }, () => ({ width: 600, height: 800, label: null, turned: 0 }))

test('pages lie below each other and are found again', () => {
  const layout = arrange(pages, 0.75)

  expect(layout.sheets[1]).toEqual({ top: 16 + 800 + 12, width: 600, height: 800 })
  expect(sheetAt(layout, layout.sheets[731]!.top + 5)).toBe(731)
  expect(visible(layout, 0, 900)).toEqual([0, 1])
})

test('fitting uses the widest page or the current one', () => {
  expect(fitted('width', pages[0], 600, [832, 500])).toBeCloseTo(1)
  expect(fitted('page', pages[0], 600, [5000, 832])).toBeCloseTo(0.75)
})

test('zoom goes from step to step', () => {
  expect([stepped(1, 1), stepped(1, -1), stepped(0.72, 1), stepped(6.4, 1)]).toEqual([1.1, 0.9, 0.75, 6.4])
})

test('written page ranges become pages', () => {
  expect(ranges('1-3, 8', 10)).toEqual([0, 1, 2, 7])
  expect(ranges('9-', 10)).toEqual([8, 9])
  expect(ranges('4', 3)).toBeNull()
  expect(ranges('a', 3)).toBeNull()
})
