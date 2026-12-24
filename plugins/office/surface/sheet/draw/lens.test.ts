import { expect, test } from 'vitest'
import type { Window } from '../types.ts'
import { contrast, DARK, fillFor, inkFor, LIGHT } from './colours.ts'
import { frameOf, frozenLines, hitAt, type Lens, quarters, shownX, shownY } from './lens.ts'

const lines = (from: number, count: number, size: number) => Array.from({ length: count }, (_, at) => [from + at, (from + at) * size, size] as const)
const window = { rows: [...lines(0, 2, 20), ...lines(100, 40, 20)], cols: [...lines(0, 1, 64), ...lines(5, 20, 64)], frozen: [40, 64] } as unknown as Window
const lens: Lens = { window, zoom: 1.5, scroll: [256, 1960], size: [900, 600], heads: [48, 22] }

test('a point on the screen names the cell drawn there, scrolled and frozen', () => {
  for (const [row, col] of [[0, 0], [1, 7], [105, 0], [110, 9]] as const) {
    const [x, y] = frameOf(window, [row, col, row, col]) ?? [0, 0]
    expect(hitAt(lens, shownX(lens, x) + 5, shownY(lens, y) + 5)).toMatchObject({ row, col, head: null })
  }
})

test('the edges are heads and the corner belongs to the whole sheet', () => {
  expect(hitAt(lens, 10, 10).head).toBe('corner')
  expect(hitAt(lens, 10, 200).head).toBe('row')
  expect(hitAt(lens, 300, 10).head).toBe('col')
})

test('frozen lines split the sheet into four parts that fill it', () => {
  const parts = quarters(lens)
  expect(parts).toHaveLength(4)
  expect(parts.reduce((sum, { clip }) => sum + clip[2] * clip[3], 0)).toBeCloseTo((900 - 48) * (600 - 22))
})

test('the line of what is frozen passes below a cell merged across it, as long as both sides belong together', () => {
  const merges = [[0, 0, 0, 3, 0, 0, 256, 20]]
  const still: Lens = { window: { ...window, merges } as unknown as Window, zoom: 1, scroll: [0, 0], size: [900, 600], heads: [48, 22] }
  expect(frozenLines(still)).toEqual([[48, 61, 852, 1], [111, 41, 1, 559]])
  expect(frozenLines({ ...still, scroll: [64, 0] })).toEqual([[48, 61, 852, 1], [111, 22, 1, 578]])
})

test('text stays readable on every fill of a dark sheet', () => {
  for (const colour of ['#ffffff', '#ffc7ce', '#5b5fc7', '#ffff00', '#111111', '#92d050']) {
    const fill = fillFor(DARK, colour)
    for (const ink of [null, '#000000', '#9c0006', '#ffffff', '#1f2023']) expect(contrast(inkFor(DARK, ink, fill), fill)).toBeGreaterThanOrEqual(4.4)
  }
  expect(inkFor(LIGHT, '#9c0006', '#ffc7ce')).toBe('#9c0006')
})
