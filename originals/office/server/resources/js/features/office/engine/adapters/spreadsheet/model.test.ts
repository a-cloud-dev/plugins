import { describe, expect, test } from 'vitest'
import { EMPTY_GRID } from './empty'
import type { GridView } from './types'
import { cellName, scaled, clampScroll, columnName, dragTarget, isTyping, navigation, parseCell, positionAt, rangeName, rectOf, revealed, spanOf, visibleCount } from './model'

describe('addresses', () => {
  test('column letters roll over after Z and ZZ', () => {
    expect([0, 25, 26, 51, 701, 702].map(columnName)).toEqual(['A', 'Z', 'AA', 'AZ', 'ZZ', 'AAA'])
    expect(cellName(0, 0)).toBe('A1')
    expect(cellName(13, 27)).toBe('AB14')
  })

  test('cells parse with or without dollars and reject anything else', () => {
    expect(parseCell('b3')).toEqual({ row: 2, col: 1 })
    expect(parseCell('$AA$10')).toEqual({ row: 9, col: 26 })
    expect(parseCell('A')).toBeNull()
    expect(parseCell('1A')).toBeNull()
  })

  test('a range names its top left and bottom right whichever way it was dragged', () => {
    expect(rangeName({ row: 3, col: 3 }, { row: 1, col: 0 })).toBe('A2:D4')
    expect(rangeName({ row: 1, col: 1 }, { row: 1, col: 1 })).toBe('B2')
  })
})

describe('geometry with frozen and hidden lines', () => {
  const columns = { index: [0, 1, 4, 5], sizes: [48, 64, 64, 80] }
  const rows = { index: [0, 7, 8], sizes: [20, 20, 40] }

  test('a span covers the shown lines inside the range only', () => {
    expect(spanOf(columns, 1, 4)).toEqual({ start: 48, size: 128 })
    expect(spanOf(columns, 2, 3)).toBeNull()
    expect(rectOf(columns, rows, { page: 0, x: 4, y: 7, w: 2, h: 2 })).toEqual({ left: 112, top: 20, width: 144, height: 60 })
  })

  test('a point finds the line under it, and none outside', () => {
    expect(positionAt(columns, 50)).toBe(1)
    expect(positionAt(columns, 112)).toBe(4)
    expect(positionAt(columns, 999)).toBeNull()
    expect(positionAt(rows, 25)).toBe(7)
  })

  test('the window is at least one line and one more than fits', () => {
    expect(visibleCount(0, 20)).toBe(1)
    expect(visibleCount(100, 20)).toBe(6)
  })
})

describe('scrolling', () => {
  const freeze = { rows: 2, cols: 1 }

  test('the scroll position never enters the frozen lines', () => {
    expect(clampScroll({ row: 0, col: 0 }, freeze)).toEqual({ row: 2, col: 1 })
    expect(clampScroll({ row: 5, col: 7 }, null)).toEqual({ row: 5, col: 7 })
  })

  test('the active cell is brought into view from either side but frozen lines stay put', () => {
    const shown = { rows: 10, cols: 5 }
    expect(revealed({ row: 10, col: 3 }, { row: 4, col: 0 }, shown, freeze)).toEqual({ row: 4, col: 3 })
    expect(revealed({ row: 2, col: 1 }, { row: 30, col: 2 }, shown, freeze)).toEqual({ row: 22, col: 1 })
    expect(revealed({ row: 2, col: 1 }, { row: 1, col: 0 }, shown, freeze)).toEqual({ row: 2, col: 1 })
  })
})

describe('keyboard', () => {
  test('arrows move and extend, Ctrl jumps to the edge of the data', () => {
    expect(navigation({ key: 'ArrowDown', shift: false, mod: false }, 20)).toEqual({ id: 'selection.move', params: { dr: 1, dc: 0, extend: false, jump: false } })
    expect(navigation({ key: 'ArrowLeft', shift: true, mod: true }, 20)).toEqual({ id: 'selection.move', params: { dr: 0, dc: -1, extend: true, jump: true } })
  })

  test('Enter and Tab walk the selection, Shift reverses', () => {
    expect(navigation({ key: 'Enter', shift: false, mod: false }, 20)?.params).toEqual({ dr: 1, dc: 0 })
    expect(navigation({ key: 'Tab', shift: true, mod: false }, 20)?.params).toEqual({ dr: 0, dc: -1 })
    expect(navigation({ key: 'PageUp', shift: false, mod: false }, 18)?.params).toMatchObject({ dr: -18 })
    expect(navigation({ key: 'x', shift: false, mod: false }, 20)).toBeNull()
  })

  test('only single printable characters without Ctrl or Alt start typing', () => {
    expect(isTyping({ key: 'a', mod: false, alt: false })).toBe(true)
    expect(isTyping({ key: 'a', mod: true, alt: false })).toBe(false)
    expect(isTyping({ key: 'Escape', mod: false, alt: false })).toBe(false)
  })
})

describe('the fill handle', () => {
  const source = { top: 1, left: 1, bottom: 2, right: 1 }

  test('dragging mostly down extends the rows and never shrinks the source', () => {
    expect(dragTarget(source, { row: 9, col: 1 })).toEqual({ top: 1, left: 1, bottom: 9, right: 1 })
    expect(dragTarget(source, { row: 0, col: 1 })).toEqual(source)
  })

  test('dragging mostly right extends the columns', () => {
    expect(dragTarget(source, { row: 2, col: 6 })).toEqual({ top: 1, left: 1, bottom: 2, right: 6 })
  })
})

describe('zoom', () => {
  test('line sizes follow the zoom and the view is untouched at 100 percent', () => {
    const view: GridView = { ...EMPTY_GRID, colWidths: [64, 32], rowHeights: [20] }
    expect(scaled(view, 1)).toBe(view)
    expect(scaled(view, 1.5)).toMatchObject({ colWidths: [96, 48], rowHeights: [30] })
  })
})
