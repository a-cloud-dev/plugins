import { expect, test } from 'vitest'
import { count } from '../core/counting.ts'

test('words of the text, headings, captions and notes are told apart', () => {
  const source = '\\documentclass{article}\n\\begin{document}\n\\section{Two words}\nWe count \\emph{ship}s, don\'t we?\\footnote{Only here} % not this\n\\begin{figure}\\includegraphics{a.png}\\caption{The old pier}\\end{figure}\nSee \\cite{knuth} and $a+b$.\n\\end{document}'
  expect(count(source)).toMatchObject({ text: 7, headings: 2, captions: 3, notes: 2, formulas: 1 })
})

test('cells of a table count, its lines do not', () => {
  expect(count('\\begin{tabular}{ll}\\hline Ships & 12 \\\\ \\hline\\end{tabular}').text).toBe(2)
})
