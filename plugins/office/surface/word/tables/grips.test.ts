import { describe, expect, test } from 'vitest'
import { gripAt, sameGrip, startOf, strokeAt, type Grid, type Kind } from './grips.ts'

const GRID: Grid = {
  tables: [
    { cols: [70, 170, 270], rows: [[0, 100, 120], [1, 120, 140]], rtl: false, deep: 1 },
    { cols: [170, 220], rows: [[0, 100, 110]], rtl: false, deep: 3 },
  ],
  grips: [
    [167, 100, 6, 40, 'column', 1, 0],
    [70, 117, 200, 6, 'row', 0, 0],
    [167, 100, 4, 10, 'column', 0, 1],
    [70, 94, 100, 7.5, 'takeColumn', 0, 0],
  ],
}
const LINES = new Set<Kind>(['column', 'row'])

describe('the lines of a table', () => {
  test('the nearest line is taken, and that of the inner table where two lie on each other', () => {
    expect(gripAt(GRID, LINES, 168, 119.5)?.[4]).toBe('row')
    expect(gripAt(GRID, LINES, 170, 130)?.[4]).toBe('column')
    expect(gripAt(GRID, LINES, 169, 105)?.[6]).toBe(1)
    expect(gripAt(GRID, LINES, 120, 130)).toBeNull()
  })

  test('a finger takes a line from farther away than a mouse', () => {
    expect(gripAt(GRID, LINES, 180, 130)).toBeNull()
    expect(gripAt(GRID, LINES, 180, 130, 9)?.[4]).toBe('column')
  })

  test('only what is asked for is found', () => {
    expect(gripAt(GRID, LINES, 100, 96)).toBeNull()
    expect(gripAt(GRID, new Set<Kind>(['takeColumn']), 100, 96)?.[5]).toBe(0)
  })

  test('a drag begins on the line itself', () => {
    expect(startOf(GRID, GRID.grips[0]!, 130, 172)).toEqual([170, 130])
    expect(startOf(GRID, GRID.grips[1]!, 118, 90)).toEqual([90, 120])
  })

  test('the drawn line stops where the next column or the row above would vanish', () => {
    expect(strokeAt(GRID, GRID.grips[0]!, 30, 0, false)).toEqual({ x: 200, y: 100, width: 0, height: 40 })
    expect(strokeAt(GRID, GRID.grips[0]!, 500, 0, false)?.x).toBe(264)
    expect(strokeAt(GRID, GRID.grips[0]!, 500, 0, true)?.x).toBe(670)
    expect(strokeAt(GRID, GRID.grips[1]!, 0, -90, false)).toEqual({ x: 70, y: 104, width: 200, height: 0 })
  })

  test('a line that somebody else took away is not found again', () => {
    expect(sameGrip({ ...GRID, grips: GRID.grips.slice(1) }, GRID.grips[0]!)).toBeNull()
  })
})
