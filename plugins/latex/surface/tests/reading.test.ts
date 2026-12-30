import { expect, test } from 'vitest'
import { read, type Part } from '../rich/reading.ts'
import { tongueOf } from '../rich/tongue.ts'

const kinds = (source: string): string[] => read(source).map((part) => `${part.kind}:${source.slice(part.from, part.to)}`)
const only = <Kind extends Part['kind']>(source: string, kind: Kind) => read(source).filter((part): part is Extract<Part, { kind: Kind }> => part.kind === kind)

test('a heading knows its level and its words', () => {
  const source = '\\subsection*[Short]{A \\emph{new} day}\nText'
  const [heading] = only(source, 'heading')
  expect(heading?.level).toBe(3)
  expect(source.slice(heading?.inner[0], heading?.inner[1])).toBe('A \\emph{new} day')
  expect(only(source, 'mark').map(({ style }) => style)).toEqual(['italic'])
})

test('formulas in the line and on their own', () => {
  const source = 'So $a_1$ and \\(b\\) but \\$5.\n\\[ c \\]\n\\begin{align}\na &= b \\\\\nc &= d\n\\end{align}\n$$e$$'
  expect(only(source, 'formula').map(({ body, isBlock }) => [body.trim(), isBlock])).toEqual([
    ['a_1', false],
    ['b', false],
    ['c', true],
    ['\\begin{align}\na &= b \\\\\nc &= d\n\\end{align}', true],
    ['e', true],
  ])
})

test('items know their depth and their number', () => {
  const source = '\\begin{enumerate}\n\\item One\n\\item Two\n\\begin{itemize}\n\\item Deep\n\\end{itemize}\n\\item Three\n\\end{enumerate}'
  expect(only(source, 'item').map(({ depth, number }) => [depth, number])).toEqual([[1, 1], [1, 2], [2, null], [1, 3]])
})

test('steps of slides and titles of slides', () => {
  const source = '\\begin{frame}<1->[t]{The way}\n\\begin{itemize}\n\\item<2-> One\n\\end{itemize}\n\\end{frame}'
  const [heading] = only(source, 'heading')
  expect(source.slice(heading?.inner[0], heading?.inner[1])).toBe('The way')
  expect(kinds(source)).toContain('item:\\item<2-> ')
})

test('a picture, a caption, a citation, a table', () => {
  const source = '\\begin{figure}[ht]\n\\centering\n\\includegraphics[width=3cm]{a/b.png}\n\\caption{Both \\textbf{sides}}\\label{fig:b}\n\\end{figure}\nSee \\cite[p.~3]{knuth,lamport}.\n\\begin{tabular}{ll}\na & b \\\\\n\\end{tabular}'
  expect(only(source, 'picture').map(({ path }) => path)).toEqual(['a/b.png'])
  expect(only(source, 'caption')).toHaveLength(1)
  expect(only(source, 'chip').map(({ of, value }) => [of, value])).toEqual([['label', 'fig:b'], ['cite', 'knuth,lamport']])
  expect(only(source, 'table').map(({ from, to }) => source.slice(from, to))).toEqual([source.slice(source.indexOf('\\begin{tabular}'))])
})

test('what is before the text is one part, comments and listings are left alone', () => {
  const source = '\\documentclass{article}\n\\newcommand{\\R}{\\mathbb{R}}\n\\begin{document}\nHello % \\section{No}\n\\begin{verbatim}\n\\section{No} $x\n\\end{verbatim}\n\\verb|$a$| done\n\\end{document}'
  expect(only(source, 'front')).toHaveLength(1)
  expect(only(source, 'heading')).toEqual([])
  expect(only(source, 'formula')).toEqual([])
  expect(kinds(source)).toContain('comment:% \\section{No}')
})

test('what is not finished yet does no harm', () => {
  for (const source of ['\\section{A', 'a $x+', '\\begin{itemize}\n\\item a', '} b {', '\\textbf', '\\', '\\begin{', '\\item', '$$', '\\end{x}', '\\begin{tabular}{l}\na']) {
    for (const { from, to } of read(source)) expect(0 <= from && from <= to && to <= source.length).toBe(true)
  }
  expect(only('a $x+\n\nnew \\textbf{b}', 'mark')).toHaveLength(1)
})

test('the language of the document is told to the spell check', () => {
  expect(tongueOf('\\usepackage[english,ngerman]{babel}')).toBe('de')
  expect(tongueOf('\\usepackage[main=british, french]{babel}')).toBe('en-GB')
  expect(tongueOf('\\setmainlanguage{french}')).toBe('fr')
  expect(tongueOf('\\usepackage{amsmath}')).toBe('')
})

test('a link shows its words and not its address', () => {
  const source = 'See \\href{https://a.example/x\\#1}{the \\emph{quay}} and \\href{https://b.example}'
  const [link, soft] = only(source, 'mark')
  expect([link?.style, soft?.style, source.slice(link?.inner[0], link?.inner[1])]).toEqual(['link', 'italic', 'the \\emph{quay}'])
  expect(only(source, 'chip').map(({ value }) => value)).toEqual(['https://b.example'])
})
