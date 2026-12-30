import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { checked, knownIn, type Known } from '../editor/checking.ts'
import { factsOf } from '../editor/scan.ts'

const NONE: Known = { labels: null, sources: null, raws: new Set<string>() }
const said = (source: string, known = NONE): string[] => checked(source, known).map(({ from, to, words }) => `${source.slice(from, to)}: ${words[0]}`)

test('what is opened and never closed is told where it opens', () => {
  expect(said('\\begin{center}\n\\textbf{pier\n\\end{center}')).toEqual(['{: “{” is never closed.'])
  expect(said('\\begin{itemize}\n\\item a\n')).toEqual(['\\begin{itemize}: “\\begin{itemize}” is never closed.'])
  expect(said('A $x + 1 is.\n\nB $y$.')).toEqual(['$: “$” is never closed.'])
  expect(said('\\[ x \\]\n\\( y\n\nz')).toEqual(['\\(: “\\(” is never closed.'])
})

test('what closes nothing is told too', () => {
  expect(said('pier} \\end{figure}')).toEqual(['}: “}” closes nothing.', '\\end{figure}: “\\end{figure}” closes nothing.'])
})

test('comments, words for the machine and definitions are left alone', () => {
  const sources = ['a % { $\nb', '\\{ \\$ \\% {$x$}', '\\verb|{$| and \\lstinline[style=a]!}!', '\\begin{verbatim}\n{ $ \\begin{a}\n\\end{verbatim}', '\\url{https://a.b/%7Bx}', '\\newcommand{\\be}{\\begin{equation}}\n\\newenvironment{two}[1]\n  {\\begin{center}}\n  {\\end{center}}', '\\def\\a#1{\\begin{b}#1}', 'a \\\\[2pt] b', '$$x$$', '\\begin{document} a \\end{document} }}', '\\newenvironment{b}{%\n  \\begin{c}\n}% end\n{\\end{c}}', '\\textbf{\\lstinline{green}}\\footnote{a}']
  for (const source of sources) expect(said(source)).toEqual([])
})

test('sources and labels that are nowhere are told, if all files are here', () => {
  const doc = Text.of(['\\label{one}'])
  const bib = Text.of(['@book{knuth, title={A}}'])
  const facts = [factsOf('main.tex', doc), factsOf('refs.bib', bib)]
  const source = '\\ref{one} \\cref{one, two} \\cite[p.~1]{knuth,lamport} \\verb|\\cite{none}| % \\cite{none}'
  expect(said(source, knownIn(facts, true))).toEqual(['lamport: There is no source “lamport” in the .bib files.', 'two: Nothing here has the label “two”.'])
  expect(said(source, knownIn(facts, false))).toEqual([])
})

test('a broken or strange file of a million signs is told of at most 200 times', () => {
  const million = (words: string) => words.repeat(Math.ceil(1_000_000 / words.length))
  const known = { labels: new Set(['a']), sources: new Set(['a']), raws: new Set<string>() }
  for (const words of ['}', '{', '\\url{', '\\def\\a{', '\\cite[', '\\cite{b}', '\\verb', '\\begin{verbatim}', '\\begin{document}', '\\begin{a}', '\\end{a}', '% a']) expect(checked(million(words), known).length).toBeLessThanOrEqual(200)
  expect(checked(`\\${million('cite')}`, known)).toEqual([])
  expect(checked(million('}'), known)).toHaveLength(200)
})
