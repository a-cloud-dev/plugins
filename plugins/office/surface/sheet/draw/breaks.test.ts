import { expect, test } from 'vitest'
import type { Line, Page, Window } from '../types.ts'
import { breakAt, lineNear, placeOf } from './breaks.ts'
import { hitAt, type Lens } from './lens.ts'

const rows: Line[] = [
  [0, 0, 20],
  [1, 20, 20],
  [2, 40, 20],
  [3, 60, 20],
]
const cols: Line[] = [
  [0, 0, 60],
  [1, 60, 60],
  [2, 120, 60],
]
const pages: Page[] = [
  [0, 0, 120, 40, 0, 0],
  [0, 40, 120, 20, 1, 0],
]
const lens = { window: { rows, cols, pages, frozen: [0, 0] } as unknown as Window, zoom: 1, scroll: [0, 0], size: [400, 300], heads: [40, 20] } as unknown as Lens
const at = (left: number, top: number) => breakAt(lens, left, top, hitAt(lens, left, top))

test('a place belongs to the line whose edge is nearer', () => {
  expect(lineNear(rows, 29)).toBe(1)
  expect(lineNear(rows, 31)).toBe(2)
  expect(lineNear(rows, 79)).toBe(4)
  expect(placeOf(rows, 2)).toBe(40)
  expect(placeOf(rows, 4)).toBe(80)
  expect(placeOf(rows, 9)).toBeNull()
})

test('the lines between and around the pages can be taken', () => {
  expect(at(80, 61)).toEqual({ rows: true, line: 2, at: 40 })
  expect(at(80, 79)).toEqual({ rows: true, line: 3, at: 60 })
  expect(at(159, 50)).toEqual({ rows: false, line: 2, at: 120 })
  expect(at(80, 50)).toBeNull()
  expect(at(200, 60)).toBeNull()
})
