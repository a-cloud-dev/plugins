import { ChangeSet } from '@codemirror/state'
import { expect, test } from 'vitest'
import { keyFor, keyOfDoi, tidied } from '../core/source.ts'
import { bringSource, fetchSource, sourcesElsewhere } from '../ui/sourcing.ts'
import { deskOf } from './desk.ts'

const WATSON = '@article{WATSON_1953, title={Molecular Structure of <i>Nucleic</i> Acids &amp; more: {DNA}}, volume={171}, url={http://dx.doi.org/10.1038/171737a0}, DOI={10.1038/171737a0}, author={WATSON, J. D. and Müller, F.}, year={1953}, month=Apr, pages={737–738} }'
const TIDY = '@article{watson1953,\n  title = {Molecular Structure of Nucleic Acids \\& more: {DNA}},\n  volume = {171},\n  doi = {10.1038/171737a0},\n  author = {WATSON, J. D. and Müller, F.},\n  year = {1953},\n  month = apr,\n  pages = {737–738},\n}\n'

test('an entry from outside is put in order', () => {
  expect(tidied(WATSON, [])).toEqual({ key: 'watson1953', words: TIDY })
  expect(tidied('no entry', [])).toBeNull()
  expect(tidied('@misc{x, title={never closed', [])).toBeNull()
})

test('a key is made of name and year and is new', () => {
  expect([keyFor('Müller-Lüdenscheidt, Eva', '2019', ''), keyFor('Lea Berg and Pia Nord', '', ''), keyFor('', '2020', 'The Old Quay')]).toEqual(['mullerludenscheidt2019', 'berg', 'old2020'])
  expect(tidied(WATSON, ['watson1953', 'watson1953b'])?.key).toBe('watson1953c')
})

const CITED = 'see \\cite{knuth, 10.1038/171737a0}.'

async function desk(role: string, files: Record<string, string>) {
  const made = await deskOf({ role, files, answer: (type) => (type === 'source' ? WATSON : null) })
  const id = made.work.at('main.tex')?.id ?? ''
  return { ...made, id, get: () => fetchSource(made.around, id, '10.1038/171737a0', files['main.tex']?.lastIndexOf('10.1038') ?? 0) }
}

test('the source goes into the list and its key into the text', async () => {
  const { get, words } = await desk('edit', { 'main.tex': CITED, 'a.bib': '@book{knuth, title={x}}' })
  await get()
  expect(words('main.tex')).toBe('see \\cite{knuth, watson1953}.')
  expect(words('a.bib')).toBe(`@book{knuth, title={x}}\n\n${TIDY}`)
})

test('a source that is there already is not fetched again', async () => {
  const { get, words, sent } = await desk('edit', { 'main.tex': CITED, 'a.bib': '@book{own,\n  doi = {10.1038/171737A0},\n}' })
  await get()
  expect(words('main.tex')).toBe('see \\cite{knuth, own}.')
  expect(sent.filter(({ type }) => type === 'source')).toEqual([])
})

test('a source is only the same with the whole doi', () => {
  const list = '@book{long,\n  doi = {10.1000/12},\n  note = {see 10.1000/1},\n}\n@book{own, title={x}, DOI = "https://doi.org/10.1000/1"}'
  expect([keyOfDoi(list, '10.1000/1'), keyOfDoi(list, '10.1000/12'), keyOfDoi(list, '10.1000/2')]).toEqual(['own', 'long', null])
})

test('the key goes to the place that was chosen', async () => {
  const twice = 'at 10.1038/171737a0 see \\cite{10.1038/171737a0}'
  const { get, words } = await desk('edit', { 'main.tex': twice, 'a.bib': '' })
  await get()
  expect(words('main.tex')).toBe('at 10.1038/171737a0 see \\cite{watson1953}')
})

test('a value in quotes with unequal braces is refused', () => {
  expect([tidied('@misc{x, title="a } b"}', []), tidied('@misc{x, title="a { b"}', [])]).toEqual([null, null])
  expect(tidied('@misc{x, title="The {"}Old{"} Quay"}', [])?.words).toContain('{The {"}Old{"} Quay}')
})

test('without a list of sources it says what is missing', async () => {
  const { get, words, told } = await desk('edit', { 'main.tex': CITED })
  await get()
  expect([words('main.tex'), told.length]).toEqual([CITED, 1])
})

test('what was typed meanwhile stays', async () => {
  const { get, words, work, id } = await desk('edit', { 'main.tex': CITED, 'a.bib': '' })
  const done = get()
  work.type(id, ChangeSet.of({ from: 0, insert: 'Now ' }, CITED.length))
  await done
  expect([words('main.tex'), words('a.bib')]).toEqual(['Now see \\cite{knuth, watson1953}.', TIDY])
})

test('a source of another project comes along with its key', async () => {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': 'see \\cite{tides}', 'a.bib': '' }, answer: (type) => (type === 'sources' ? [{ project: 'Harbour', entry: '@book{berg2020,\n  title = {Tides},\n  author = {Berg, Lea},\n  year = 2020\n}' }] : null) })
  const [found] = await sourcesElsewhere(made.around, 'tides')
  expect(found).toMatchObject({ key: 'berg2020', title: 'Tides', author: 'Berg, Lea', project: 'Harbour' })
  if (found) bringSource(made.around, found)
  expect(made.words('a.bib')).toBe('@book{berg2020,\n  title = {Tides},\n  author = {Berg, Lea},\n  year = 2020\n}\n')
  expect(await sourcesElsewhere(made.around, 'tides')).toEqual([])
})
