import { expect, test } from 'vitest'
import { isWhole, mended, shownWords, writtenWords } from '../rich/field.ts'
import { cellChange, columnBeside, gridOf, movedTo, rowBelow, withoutColumn, withoutRow, type Change, type Grid } from '../rich/table.ts'

const TABLE = '\\begin{tabular}{l|r}\n\\hline\nShips & 1\\,000 \\\\\n\\hline\nTea \\& milk & $x & y$ \\\\\n\\hline\n\\end{tabular}'.replace('$x & y$', '{x}')
const read = (source: string): Grid => {
  const grid = gridOf(source)
  if (!grid) throw new Error('no table')
  return grid
}
const after = (source: string, changes: readonly Change[]): string => changes.toSorted((one, other) => other.from - one.from).reduce((now, { from, to, insert }) => now.slice(0, from) + insert + now.slice(to), source)
const cells = (source: string) => read(source).rows.map((row) => row.map((cell) => cell.source))

test('rows, cells and columns are read, lines are not', () => {
  expect(cells(TABLE)).toEqual([['Ships', '1\\,000'], ['Tea \\& milk', '{x}']])
  expect(read(TABLE).columns).toEqual(['l|', 'r'])
  expect(cells('\\begin{tabularx}{\\textwidth}{lX}a & b\\end{tabularx}')).toEqual([['a', 'b']])
})

test('a cell is written as it is meant', () => {
  const cell = read(TABLE).rows[0]?.[0]
  if (!cell) throw new Error('no cell')
  expect(cells(after(TABLE, [cellChange(cell, writtenWords('50 % & more', false))]))[0]?.[0]).toBe('50 \\% \\& more')
})

test('rows and columns come and go, the rest stays as it was', () => {
  const one = after(TABLE, rowBelow(read(TABLE), 0))
  expect(cells(one)).toEqual([['Ships', '1\\,000'], ['', ''], ['Tea \\& milk', '{x}']])
  expect(cells(after(TABLE, withoutRow(read(TABLE), 0)))).toEqual([['Tea \\& milk', '{x}']])
  const wide = after(TABLE, columnBeside(read(TABLE), 0))
  expect(cells(wide)).toEqual([['Ships', '', '1\\,000'], ['Tea \\& milk', '', '{x}']])
  expect(read(wide).columns).toEqual(['l|', 'l', 'r'])
  expect(cells(after(TABLE, withoutColumn(TABLE, read(TABLE), 1)))).toEqual([['Ships'], ['Tea \\& milk']])
  expect(cells(after(TABLE, withoutColumn(TABLE, read(TABLE), 0)))).toEqual([['1\\,000'], ['{x}']])
})

test('what is no plain table stays source', () => {
  expect(gridOf('\\begin{tabular}{l}\\begin{tabular}{l}a\\end{tabular}\\end{tabular}')).toBeNull()
  expect(gridOf('\\begin{tabular}{l')).toBeNull()
})

test('an empty cell is filled with room around the words', () => {
  const source = '\\begin{tabular}{lll}\n\\hline\n &  & \\\\\n\\hline&&\\\\\n\\end{tabular}'
  const all = [0, 1].flatMap((row) => [0, 1, 2].map((at) => read(source).rows[row]?.[at])).flatMap((cell, at) => (cell ? [cellChange(cell, String(at))] : []))
  const filled = after(source, all)
  expect(filled).toContain('0 & 1 & 2 \\\\')
  expect(filled).toContain('\\hline 3 & 4 & 5 \\\\')
})

test('words are written for LaTeX and shown as they were typed', () => {
  for (const words of ['50 % & more', 'a_b #1 {x} 3 $', '2^8 ~ 256']) expect(shownWords(writtenWords(words, false))).toBe(words)
  expect(writtenWords('$x^2$', false)).toBe('$x^2$')
  expect(writtenWords('5$ to 10$', false)).toBe('5\\$ to 10\\$')
  expect(writtenWords('\\textbf{a} & 5\\%', true)).toBe('\\textbf{a} \\& 5\\%')
})

test('half a command never reaches the table', () => {
  expect(isWhole('\\textbf{a')).toBe(false)
  expect(mended('\\textbf{a')).toBe('\\textbf{a}')
  expect(mended('a} b\\')).toBe('a b')
  expect(mended('a \\{ b')).toBe('a \\{ b')
})

test('the place in a table follows the rows of others', () => {
  expect(movedTo(['a', 'b'], ['a', 'b', 'c'], 1)).toBe(1)
  expect(movedTo(['a', 'b'], ['new', 'a', 'b'], 1)).toBe(2)
  expect(movedTo(['a', 'b'], ['a', 'new', 'b'], 1)).toBe(2)
  expect(movedTo(['a', 'b'], ['b'], 1)).toBe(0)
})
