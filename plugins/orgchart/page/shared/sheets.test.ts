import { describe, expect, test } from 'vitest'
import { oneSheet, severalSheets, SMALLEST, type Book } from '../../surface/paper/sheets.ts'
import { chartOf, type Chart } from './chart.ts'

const A4 = { width: 786, height: 490 }

function made(leads: number[]): Chart {
  const none = leads.map(() => 0)
  return chartOf({ ids: leads.map((_, at) => at + 1), leads, seconds: leads.map(() => -1), names: leads.map((_, at) => `P${at}`), titles: none, departments: none, places: none, roles: none, words: [''], mine: [], total: leads.length, stamp: 0 })
}

const tree = (count: number, each: number) => made(Array.from({ length: count }, (_, at) => (at === 0 ? -1 : Math.floor((at - 1) / each))))

const shownIn = (book: Book) => new Set(book.sheets.flatMap(({ blocks }) => blocks.flatMap(({ drawing }) => drawing.places.map(({ seat }) => seat.id))))

const areWithin = (book: Book) =>
  book.sheets.every(({ blocks, scale }) => scale >= SMALLEST - 1e-9 && blocks.every(({ drawing, x, y }) => (x + drawing.width) * scale <= A4.width + 0.01 && (y + drawing.height) * scale <= A4.height + 0.01))

describe('sheets', () => {
  test('a small chart takes one page', () => {
    const book = severalSheets(tree(9, 4).tops, 0, A4)
    expect(book.sheets).toHaveLength(1)
    expect(shownIn(book).size).toBe(9)
  })

  test.each([60, 700, 5000])('everybody of %i is on a page, readable, and nothing runs over the edge', (count) => {
    const book = severalSheets(tree(count, 6).tops, 0, A4)
    expect(shownIn(book).size).toBe(count)
    expect(areWithin(book)).toBe(true)
  })

  test('a closed team says the page where it goes on, and that page is right', () => {
    const chart = tree(700, 6)
    const book = severalSheets(chart.tops, 0, A4)
    expect(book.cameFrom.size).toBeGreaterThan(0)
    for (const [id, from] of book.cameFrom) {
      const on = (page: number | undefined) => book.sheets[(page ?? 0) - 1]?.blocks.some(({ drawing }) => drawing.at.has(id))
      expect(on(from)).toBe(true)
      expect(on(book.pageOf.get(id))).toBe(true)
      expect(book.pageOf.get(id)).toBeGreaterThan(from)
    }
  })

  test('a very large team is shared among pages', () => {
    const book = severalSheets(tree(301, 300).tops, 0, A4)
    expect(shownIn(book).size).toBe(301)
    expect(areWithin(book)).toBe(true)
  })

  test('people without a lead fill the page in rows', () => {
    const book = severalSheets(made(Array.from({ length: 40 }, () => -1)).tops, 0, A4)
    expect(shownIn(book).size).toBe(40)
    expect(areWithin(book)).toBe(true)
    expect(book.sheets.length).toBeLessThan(4)
  })

  test('fewer levels leave out what is below', () => {
    const book = severalSheets(tree(700, 6).tops, 2, A4)
    expect(shownIn(book).size).toBe(7)
    expect(book.cameFrom.size).toBe(0)
  })

  test('one sheet holds all', () => {
    const { blocks, width, scale } = oneSheet(tree(700, 6).tops, 0, A4)
    expect(blocks.flatMap(({ drawing }) => drawing.places)).toHaveLength(700)
    expect(width * scale).toBeLessThanOrEqual(A4.width + 0.01)
  })
})
