import { CompletionContext } from '@codemirror/autocomplete'
import { EditorState, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { sourcesFor, completing } from '../editor/completing.ts'
import { factsOf } from '../editor/scan.ts'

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
