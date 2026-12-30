import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { count, flow, sections } from '../core/counting.ts'

const files = (texts: Record<string, string>) => (path: string) => (texts[path] === undefined ? undefined : Text.of(texts[path].split('\n')))

test('words of the text, headings, captions and notes are told apart', () => {
  const source = '\\documentclass{article}\n\\begin{document}\n\\section{Two words}\nWe count \\emph{ship}s, don\'t we?\\footnote{Only here} % not this\n\\begin{figure}\\includegraphics{a.png}\\caption{The old pier}\\end{figure}\nSee \\cite{knuth} and $a+b$.\n\\end{document}'
  expect(count(source)).toMatchObject({ text: 7, headings: 2, captions: 3, notes: 2, formulas: 1 })
})

test('cells of a table count, its lines do not', () => {
  expect(count('\\begin{tabular}{ll}\\hline Ships & 12 \\\\ \\hline\\end{tabular}').text).toBe(2)
})

test('each section has its own count, across files, in the order of the pages', () => {
  const at = files({
    'main.tex': '\\documentclass{article}\n\\begin{document}\nBefore it.\n\\section{One}\none two\n\\input{next}\nthree\n\\section{Last}\nend\n\\end{document}',
    'next.tex': 'from the file\n\\subsection{Deeper}\nmore words here\n\\input{main}',
  })
  expect(sections(flow('main.tex', at)).map(({ title, count }) => [title, count.text, count.headings])).toEqual([['', 2, 0], ['One', 9, 2], ['Last', 1, 1]])
})

test('what is marked to be left out is not counted, and a commented input is none', () => {
  const at = files({ 'main.tex': 'one\n%TC:ignore\ntwo three\n%TC:endignore\nfour\n% \\input{next}\nfive % \\input{next}', 'next.tex': 'six' })
  expect(sections(flow('main.tex', at)).map(({ count }) => count.text)).toEqual([3])
})

test('a document without headings is one part', () => {
  expect(sections('Only words').map(({ title }) => title)).toEqual([''])
})
