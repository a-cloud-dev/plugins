import { CompletionContext } from '@codemirror/autocomplete'
import { EditorState, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { choose, completing, sourcesFor } from '../editor/completing.ts'
import { factsOf } from '../editor/scan.ts'
import { begun } from './typing.ts'

const bib = Text.of(['@book{knuth1984,', '  title = {The TeXbook},', '}'])
const tex = Text.of(['\\label{sec:one}', '\\newcommand{\\ship}[1]{#1}'])
const entry = (path: string, kind = 'text') => ({ id: path, path, kind, size: 1, blob: null, linked: null })
const source = completing({ facts: () => [factsOf('a.tex', tex), factsOf('b.bib', bib)], entries: () => [entry('a.tex'), entry('b.bib'), entry('figures', 'folder'), entry('figures/quay.png', 'file')] })

async function offered(typed: string): Promise<string[]> {
  const found = await source(new CompletionContext(EditorState.create({ doc: typed }), typed.length, false))
  return found?.options.map(({ label }) => label) ?? []
}

test('names of the project are offered where they belong', async () => {
  expect(await offered('see \\ref{')).toEqual(['sec:one'])
  expect(await offered('see \\autocite[12]{x, ')).toEqual(['knuth1984'])
  expect(await offered('\\includegraphics[width=2cm]{')).toEqual(['figures/quay.png'])
  expect(await offered('\\input{')).toEqual(['a'])
  expect(await offered('\\addbibresource{')).toEqual(['b.bib'])
  expect(await offered('\\sh')).toContain('\\ship')
  expect(await offered('\\begin{enum')).toContain('enumerate')
})

test('the environment that is open is offered to be closed first', async () => {
  expect(await offered('\\begin{document}\n\\begin{itemize}\n\\end{')).toEqual(['itemize', 'document'])
})

test('nothing is offered in plain words or behind a line break', async () => {
  expect(await offered('plain')).toEqual([])
  expect(await offered('end \\\\')).toEqual([])
})

test('a source is found by its key, author, title or year, its key first', () => {
  const source = (key: string, author: string, title: string, year: string) => ({ key, author, title, year, path: 'a.bib', line: 1 })
  const sources = [source('m1', 'Müller, Eva', 'Tides', '2023'), source('tides', 'Berg, Lea', 'Ships by Hand', '2019')]
  const keys = (typed: string) => sourcesFor(typed, sources).map(({ label }) => label)
  expect([keys('muller'), keys('ships berg'), keys('tides'), keys('2019'), keys(''), keys('whale')]).toEqual([['m1'], ['tides'], ['tides', 'm1'], ['tides'], ['m1', 'tides'], []])
})

test('what is chosen ends with one brace', async () => {
  const chosen = async (before: string, after: string): Promise<string> => {
    const { view, shown } = begun(`${before}|${after}`, [])
    const found = await source(new CompletionContext(view.state, before.length, false))
    const [option] = found?.options ?? []
    if (found && option) choose(view, option, option.label, found.from, before.length)
    return shown().replace('|', '')
  }
  expect(await chosen('\\cite{knu', ' find that both ways')).toBe('\\cite{knuth1984} find that both ways')
  expect(await chosen('\\cite{knu', '}, and more')).toBe('\\cite{knuth1984}, and more')
  expect(await chosen('\\cite{knu', ', other}')).toBe('\\cite{knuth1984, other}')
  expect(await chosen('\\footnote{See \\ref{sec', ' and more}')).toBe('\\footnote{See \\ref{sec:one} and more}')
  expect(await chosen('\\input{', '')).toBe('\\input{a}')
})

test('a line with many commas and no brace is read once', async () => {
  const words = ', '.repeat(200)
  const { view, shown } = begun(`\\cite{knu|${words}`, [])
  choose(view, { label: 'knuth1984' }, 'knuth1984', 6, 9)
  expect(shown()).toBe(`\\cite{knuth1984}|${words}`)
})
