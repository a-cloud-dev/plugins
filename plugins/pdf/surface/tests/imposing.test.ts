import { expect, test } from 'vitest'
import { imposed } from '../pdf/imposing.ts'

const pages = (count: number) => Array.from({ length: count }, (_, page) => ({ page, width: 600, height: 800 }))
const orderOf = (sheets: ReturnType<typeof imposed>) => sheets.map(({ placed }) => placed.map(({ page }) => page + 1))

test('two pages lie side by side on paper turned on its side', () => {
  const [sheet, last] = imposed(pages(3), 'two')

  expect(sheet?.paper).toEqual({ width: 800, height: 600 })
  expect(sheet?.placed.map(({ left, width }) => left + width / 2)).toEqual([200, 600])
  expect(last?.placed).toHaveLength(1)
})

test('four pages keep the direction of the paper', () => {
  const [sheet] = imposed(pages(4), 'four')

  expect(sheet?.paper).toEqual({ width: 600, height: 800 })
  expect(sheet?.placed.map(({ left, top }) => [left > 300, top > 400])).toEqual([
    [false, false],
    [true, false],
    [false, true],
    [true, true],
  ])
})

test('a booklet can be folded and read in order', () => {
  expect(orderOf(imposed(pages(8), 'booklet'))).toEqual([
    [8, 1],
    [2, 7],
    [6, 3],
    [4, 5],
  ])
  expect(orderOf(imposed(pages(5), 'booklet'))).toEqual([[1], [2], [3], [4, 5]])
})
