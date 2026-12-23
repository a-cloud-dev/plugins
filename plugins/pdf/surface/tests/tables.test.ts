import { expect, test } from 'vitest'
import { marksOf, numberOf } from '../core/numbers.ts'
import { gridOf, type Placed } from '../core/tables.ts'

const at = (text: string, left: number, top: number, width: number, height = 12): Placed => ({ text, box: [left, top, width, height], bold: false, turned: 0 })
const texts = (blocks: Placed[]) => gridOf(blocks).rows.map((row) => row.map(({ column, text }) => `${column}:${text}`))

test('cells of one column stand below each other, also when one is missing', () => {
  const blocks = [at('Work', 72, 100, 30), at('Weeks', 300, 100, 34), at('Cost', 420, 101, 24), at('Roof', 72, 120, 26), at('18,400', 412, 120, 34), at('Gates', 72, 140, 30), at('2', 326, 140, 6), at('7,250', 418, 140, 28)]

  expect(texts(blocks)).toEqual([['0:Work', '1:Weeks', '2:Cost'], ['0:Roof', '2:18,400'], ['0:Gates', '1:2', '2:7,250']])
})

test('a headline does not widen the columns, and a line stuck to it finds its row', () => {
  const grid = gridOf([at('What it costs in all\nWork', 72, 60, 160, 46), at('Cost', 420, 88, 24, 12), at('Roof', 72, 112, 26), at('900', 424, 112, 20)])

  expect(grid.rows.map((row) => row.map(({ text }) => text))).toEqual([['What it costs in all'], ['Work', 'Cost'], ['Roof', '900']])
})

test('a row with a single cell does not cut a table in two', () => {
  const blocks = [at('Work', 72, 100, 60), at('Weeks', 200, 100, 34), at('Cost', 420, 100, 24), at('Outside', 72, 120, 40), at('Roof', 72, 140, 26), at('900', 424, 140, 20)]

  expect(texts(blocks).slice(1)).toEqual([['0:Outside'], ['0:Roof', '2:900']])
})

test('words between two tables keep them apart', () => {
  const chart = [at('Spring', 100, 80, 30), at('Summer', 210, 80, 40), at('Autumn', 330, 80, 40), at('Outings in 2026', 72, 98, 90), at('What it costs', 72, 118, 80)]

  expect(texts([...chart, at('Work', 72, 138, 30), at('Cost', 420, 138, 24)]).at(-1)).toEqual(['0:Work', '1:Cost'])
})

test('a page on its side is read as if it stood upright', () => {
  const side = (text: string, left: number, top: number, height: number): Placed => ({ text, box: [left, top, 12, height], bold: false, turned: 90 })
  const blocks = [side('Work', 500, 72, 30), side('Cost', 500, 420, 24), side('Roof', 480, 72, 26), side('900', 480, 424, 20), { ...at('DRAFT', 100, 100, 300, 300), turned: 315 }]

  expect(texts(blocks)).toEqual([['0:Work', '1:Cost'], ['0:Roof', '1:900'], ['0:DRAFT']])
})

test('two tables on a page have columns of their own', () => {
  const blocks = [at('A', 72, 100, 10), at('B', 200, 100, 10), at('1', 72, 116, 10), at('2', 200, 116, 10), at('C', 72, 300, 150), at('D', 300, 300, 10), at('3', 72, 316, 10), at('4', 300, 316, 10)]

  expect(texts(blocks).slice(2)).toEqual([['0:C', '1:D'], ['0:3', '1:4']])
})

test.each([
  [['18,400', '7,250'], '18,400', 18400, '#,##0'],
  [['1.234,50', '12'], '1.234,50', 1234.5, '#,##0.00'],
  [['12,5', '1.234'], '1.234', 1234, '#,##0'],
  [['0.250', '1.234'], '1.234', 1.234, '0.000'],
  [['62 %'], '62 %', 0.62, '0%'],
  [['19,99 €'], '19,99 €', 19.99, '0.00 "€"'],
  [['$1,250.00'], '$1,250.00', 1250, '"$"#,##0.00'],
  [['−4'], '−4', -4, 'General'],
])('in a file with %j, %s is a number', (all, text, value, format) => {
  expect(numberOf(text, marksOf(all))).toEqual({ value, format })
})

test.each(['0171 5550', '007', '1.5.2026', '12-14', 'Roof', '1234567890123456', '', '$5%'])('%s stays text', (text) => {
  expect(numberOf(text, marksOf([text]))).toBeNull()
})
