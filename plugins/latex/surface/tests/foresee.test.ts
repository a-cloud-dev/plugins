import { expect, test } from 'vitest'
import { askedIn, Foresight } from '../../engine/worker/foresee.ts'
import { Shelves } from '../../engine/worker/shelves.ts'
import { loadingOf } from '../tex/loading.ts'

const encoded = (text: string) => new TextEncoder().encode(text)

test('what a source asks for is named as files, comments ask for nothing', () => {
  const source = '\\documentclass[a4paper]{article}\n\\usepackage{amsmath, tikz}\n% \\usepackage{lost}\n\\usetikzlibrary{calc}\\usetheme{Madrid}\\input{part}\\input{other.tex}\\usepackage{\\name}'
  expect(askedIn(source)).toEqual(['article.cls', 'amsmath.sty', 'tikz.sty', 'tikzlibrarycalc.code.tex', 'beamerthemeMadrid.sty', 'part.tex', 'other.tex'])
})

test('packages of packages come too, each shelf once', async () => {
  const texts = ['\\RequirePackage{b}', '\\RequirePackage{c}\\RequirePackage{a}', 'c', 'never']
  const index = ['a', 'b', 'c', 'd'].map((name, at) => ({ tex: [[`${name}.sty`, 0, texts[at]?.length ?? 0]] satisfies [string, number, number][] }))
  const asked: number[] = []
  const atOnce: number[] = []
  const shelves = new Shelves(index, (shelf) => (atOnce.push(shelf), encoded(texts[shelf] ?? '')))
  const foresight = new Foresight(shelves, async (shelf) => (asked.push(shelf), encoded(texts[shelf] ?? '')))
  const project = new Map([['main.tex', encoded('\\usepackage{a}\\usepackage{b}')]])
  await foresight.look(project)
  await foresight.look(project)
  expect([asked.toSorted(), atOnce]).toEqual([[0, 1, 2], []])
})

test('a shelf that does not come does not stop the others', async () => {
  const shelves = new Shelves([{ tex: [['a.sty', 0, 1]] }], () => encoded('a'))
  const foresight = new Foresight(shelves, () => Promise.reject(new Error('unloaded')))
  await expect(foresight.look(new Map([['main.tex', encoded('\\usepackage{a}')]]))).resolves.toBeUndefined()
})

test('how much is loaded is said in megabytes', () => {
  expect(loadingOf({ loaded: 3_140_000, total: 12_000_000 }, 'de')).toEqual(['Loading, 3,1 of 12,0 MB', 'Wird geladen, 3,1 von 12,0 MB'])
})
