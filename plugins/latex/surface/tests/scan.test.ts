import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { factsOf } from '../editor/scan.ts'

const tex = Text.of([
  '\\documentclass{article} \\usepackage{amsmath, tikz}',
  '\\newcommand{\\ship}[2]{#1 #2} \\newtheorem{claim}{Claim}',
  '\\section{A \\emph{first} part}\\label{sec:first} % \\label{no}',
  '\\subsection*{Within {braces}} 100\\% \\label{sec:second}',
  '\\input{chapters/method}',
])

test('labels, headings, commands and packages are found, comments are not', () => {
  const facts = factsOf('main.tex', tex)
  expect(facts.labels.map(({ name, line }) => [name, line])).toEqual([['sec:first', 3], ['sec:second', 4]])
  expect(facts.headings).toEqual([{ level: 2, title: 'A first part', line: 3 }, { level: 3, title: 'Within braces', line: 4 }])
  expect(facts.commands).toEqual([{ name: 'ship', arguments: 2 }])
  expect(facts.environments).toEqual(['claim'])
  expect(facts.packages).toEqual(['article', 'amsmath', 'tikz'])
  expect(facts.inputs).toEqual([{ name: 'chapters/method', line: 5 }])
})

test('a heading shows its signs, not how LaTeX writes them', () => {
  const { headings } = factsOf('main.tex', Text.of(['\\section{Reviewer \\#1 \\& 50\\,\\% of $a_1$~\\LaTeX\\ users}']))
  expect(headings[0]?.title).toBe('Reviewer #1 & 50 % of a_1 LaTeX users')
})

test('sources have their key, title, author and year', () => {
  const bib = Text.of(['@article{berg2019,', '  author = {Berg, Lea},', '  title = {Counting {Ships}},', '  date = {2019-05},', '}', '@comment{x,', '}'])
  expect(factsOf('sources.bib', bib).sources).toEqual([{ key: 'berg2019', title: 'Counting Ships', author: 'Berg, Lea', year: '2019', path: 'sources.bib', line: 1 }])
})

test('a title of a source is shown without its signs for TeX', () => {
  expect(factsOf('a.bib', Text.of(['@book{a,', '  title = {{Ports} \\& Piers 5\\%},', '}'])).sources[0]?.title).toBe('Ports & Piers 5%')
})
