import { expect, test } from 'vitest'
import { isTextAt, rowsWords, tabularWords, type Pasted } from '../editor/tabular.ts'

const cell = (words: string, across = 1) => ({ words, across })
const HARBOUR: Pasted = [[cell('Quay'), cell('Ships'), cell('Share')], [cell('North & South'), cell('1,204'), cell('45.5 %')], [cell('West_1'), cell('−3'), cell('')]]

test('a table from a spreadsheet becomes one in LaTeX, numbers stand on the right', () => {
  expect(tabularWords(HARBOUR)).toBe(
    ['\\begin{table}[ht]', '  \\centering', '  \\begin{tabular}{lrr}', '  \\hline', '  Quay & Ships & Share \\\\', '  \\hline', '  North \\& South & 1,204 & 45.5 \\% \\\\', '  West\\_1 & −3 &  \\\\', '  \\hline', '  \\end{tabular}', '\\end{table}'].join('\n'),
  )
})

test('signs with a meaning are written as signs', () => {
  expect(rowsWords([[cell('a\\b {c} ~ ^ # $ < >'), cell('two\n lines')]])).toBe('a\\textbackslash{}b \\{c\\} \\textasciitilde{} \\textasciicircum{} \\# \\$ $<$ $>$ & two lines \\\\')
})

test('a cell across several stays one, short rows are filled', () => {
  expect(rowsWords([[cell('Both', 2), cell('x')], [cell('a')]])).toBe('\\multicolumn{2}{c}{Both} & x \\\\\na &  &  \\\\')
})

test('a row that would begin with a bracket is no option of the line before', () => {
  expect(rowsWords([[cell('a')], [cell('[1]')], [cell('*')]])).toBe('a \\\\\n{}[1] \\\\\n{}* \\\\')
})

test('in code, comments and formulas the words come as they are', () => {
  const at = (source: string) => isTextAt(source)
  expect([at('Text '), at('% note '), at('\\% note '), at('\\begin{verbatim}\n'), at('\\begin{verbatim}x\\end{verbatim} '), at('so $a')]).toEqual([true, false, true, false, true, false])
})
