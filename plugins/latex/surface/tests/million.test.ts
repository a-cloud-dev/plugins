import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { count } from '../core/counting.ts'
import { loadsIn } from '../editor/preamble.ts'
import { factsOf } from '../editor/scan.ts'
import { macrosOf } from '../rich/formulas.ts'
import { read } from '../rich/reading.ts'
import { tongueOf } from '../rich/tongue.ts'

const PIECES = ['{', '\\url{', '\\cite[', '\\section{', '\\section[', '\\section{a}', '\\label{', '\\newcommand{\\a}[', '\\newcommand{\\a}{', '\\usepackage[', '\\usepackage{', '\\begin{frame}<', '\\begin{frame}[', '\\begin{verbatim}', '\\begin{a}', '\\begin{itemize}\\item ', '\\item ', '\\(', '\\[', '$x', '$$x', '\\verb', '\\verb|', '%']

test.each(PIECES)('a line of a million signs of %s is read to its end', (words) => {
  const source = words.repeat(Math.ceil(1_000_000 / words.length))
  const doc = Text.of([source])
  expect(read(source).every(({ to }) => to <= source.length)).toBe(true)
  expect(factsOf('a.tex', doc).packages.length).toBeLessThan(source.length)
  expect(count(source).text).toBeGreaterThanOrEqual(0)
  expect(loadsIn(source).length).toBeLessThan(source.length)
  expect(Object.keys(macrosOf(doc)).length).toBeLessThanOrEqual(1)
  expect(tongueOf(source)).toBe('')
})
