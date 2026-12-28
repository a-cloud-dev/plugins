import { describe, expect, test } from 'vitest'
import { cornerAt, gripAt, knobsAt, plusAt, sameGrip, startOf, strokeAt, type Grid, type Kind } from './grips.ts'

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

  test('a line may be taken from farther away', () => {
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

  test('the plus stands outside the table, with a line through all of it', () => {
    expect(plusAt(GRID, [165, 86, 7, 14, 'addColumn', 1, 0])).toEqual({ x: 170, y: 92, line: { x: 170, y: 100, width: 0, height: 40 } })
    expect(plusAt(GRID, [46, 117, 24, 7, 'addRow', 1, 0])).toEqual({ x: 62, y: 120, line: { x: 70, y: 120, width: 200, height: 0 } })
    expect(plusAt(GRID, [46, 97, 24, 7, 'addRow', 0, 0])?.y).toBe(100)
    expect(plusAt(GRID, GRID.grips[0]!)).toBeNull()
  })

  test('the columns of a table from right to left are counted from the right', () => {
    const mirrored = { ...GRID, tables: [{ cols: [70, 100, 270], rows: GRID.tables[0]!.rows, rtl: true, deep: 1 }] }
    expect(plusAt(mirrored, [265, 86, 7, 14, 'addColumn', 0, 0])?.x).toBe(270)
    expect(plusAt(mirrored, [95, 86, 7, 14, 'addColumn', 1, 0])?.x).toBe(100)
  })

  test('a line that somebody else took away is not found again', () => {
    expect(sameGrip({ ...GRID, grips: GRID.grips.slice(1) }, GRID.grips[0]!)).toBeNull()
  })

  test('the corner mark shows with the pointer on the table or on the way to the mark', () => {
    const whole = { ...GRID, grips: [...GRID.grips, [60, 90, 8, 8, 'whole', 0, 0] as const] }
    expect(cornerAt(whole, 100, 130)?.[4]).toBe('whole')
    expect(cornerAt(whole, 62, 92)?.[4]).toBe('whole')
    expect(cornerAt(whole, 100, 150)).toBeNull()
    expect(cornerAt(GRID, 100, 130)).toBeNull()
  })

  test('the knobs for a finger stand at the column and the row of the caret, in the inner table first', () => {
    const own = { ...GRID, grips: [...GRID.grips, [46, 117, 24, 7, 'addRow', 1, 0] as const] }
    expect(knobsAt(own, 90, 110).map(({ x, y, grip }) => [grip[4], x, y])).toEqual([['column', 170, 100], ['row', 270, 120], ['addRow', 70, 120]])
    expect(knobsAt(GRID, 180, 105).map(({ grip }) => grip[6])).toEqual([])
    expect(knobsAt(GRID, 20, 20)).toEqual([])
  })

  test('a row line held beside the table starts inside it, away from the lines of the columns', () => {
    expect(startOf(GRID, GRID.grips[1]!, 121, 290)).toEqual([220, 120])
    expect(startOf(GRID, GRID.grips[0]!, 80, 171)).toEqual([170, 100])
  })
})
