import { expect, test } from 'vitest'
import { heldPage, arrange, fitted, ranges, rowOf, sheetAt, stepped, turned, visible } from '../pdf/layout.ts'

const pages = Array.from({ length: 1000 }, () => ({ width: 600, height: 800, label: null, turned: 0 }))

test('pages lie below each other and are found again', () => {
  const layout = arrange(pages, 0.75)

  expect(layout.sheets[1]).toEqual({ top: 16 + 800 + 12, left: 16, width: 600, height: 800 })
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

test('two pages lie side by side, with the first one alone when wanted', () => {
  const two = arrange(pages, 0.75, 'two')
  const cover = arrange(pages, 0.75, 'cover')

  expect(two.sheets.slice(0, 3).map(({ top, left }) => [top, left])).toEqual([[16, 16], [16, 620], [828, 16]])
  expect(cover.sheets.slice(0, 3).map(({ top, left }) => [top, left])).toEqual([[16, 620], [828, 16], [828, 620]])
  expect([sheetAt(two, 830), sheetAt(cover, 830), visible(two, 0, 900)]).toEqual([2, 1, [0, 3]])
  expect(fitted('width', pages[0], 600, [832, 500], 'two')).toBeLessThan(0.51)
})

test('turning goes from pair to pair and stops at the ends', () => {
  expect([rowOf('two', 5), rowOf('cover', 5), rowOf('cover', 0), rowOf('cover', 6)]).toEqual([4, 5, 0, 5])
  expect([turned('one', 3, 1, 9), turned('two', 3, 1, 9), turned('cover', 0, 1, 9), turned('cover', 3, -1, 9)]).toEqual([4, 4, 1, 1])
  expect([turned('two', 9, 1, 9), turned('two', 1, -1, 9), turned('one', 9, 1, 9)]).toEqual([9, 0, 9])
})

test('a file that got shorter since the last time opens at its last page', () => {
  expect(heldPage(120, 12)).toBe(11)
  expect(heldPage(120, 1)).toBe(0)
  expect(heldPage(120, 200)).toBe(120)
  expect(heldPage(120, 0)).toBe(0)
})
