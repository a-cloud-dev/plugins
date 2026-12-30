import { expect, test } from 'vitest'
import { changeSource, citeNew, newSource } from '../ui/describing.ts'
import { deskOf } from './desk.ts'

const LIST = '@article{berg2020,\n  title = {Tides},\n  year = {2020},\n}\n'
const NEW = { kind: 'book', title: 'Old Piers', author: 'Pia Nord', year: '1999' }

test('a described source goes into the list and into the text', async () => {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': 'see \\cite{}.', 'a.bib': LIST }, fills: () => ({ values: NEW, changed: [] }) })
  await citeNew(made.around, made.work.at('main.tex')?.id ?? '', 10)
  expect(made.words('main.tex')).toBe('see \\cite{nord1999}.')
  expect(made.words('a.bib')).toBe(`${LIST}\n@book{nord1999,\n  title = {Old Piers},\n  author = {Pia Nord},\n  year = {1999},\n}\n`)
})

test('without a list one is made', async () => {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': '' }, fills: () => ({ values: NEW, changed: [] }) })
  expect(await newSource(made.around)).toBe('nord1999')
  expect(made.sent.find(({ type }) => type === 'entry')?.data).toMatchObject({ kind: 'add', path: 'sources.bib' })
})

test('what is missing or broken is asked for again with what was typed', async () => {
  const seen: unknown[] = []
  const answers = [{ ...NEW, title: '' }, { ...NEW, title: 'Old {Piers' }, NEW]
  const made = await deskOf({ role: 'edit', files: { 'main.tex': '', 'a.bib': '' }, fills: ({ errors }) => (seen.push(errors ?? null), { values: answers[seen.length - 1] ?? NEW, changed: [] }) })
  await newSource(made.around)
  expect(seen).toEqual([null, { title: 'A title is needed' }, { title: 'Every { needs a }' }])
})

test('only the changed fields are saved', async () => {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': '', 'a.bib': LIST }, fills: () => ({ values: { kind: 'article', title: 'Tides & Ports', year: '2020', doi: '' }, changed: ['title', 'year'] }) })
  await changeSource(made.around, made.work.at('a.bib')?.id ?? '', 'berg2020')
  expect(made.words('a.bib')).toBe(LIST.replace('Tides', 'Tides \\& Ports'))
})

test('a source the form cannot read stays as it is', async () => {
  const made = await deskOf({ role: 'edit', files: { 'main.tex': '', 'a.bib': '@book{a,\n title = {b' }, fills: () => ({ values: NEW, changed: ['title'] }) })
  await changeSource(made.around, made.work.at('a.bib')?.id ?? '', 'a')
  expect(made.words('a.bib')).toBe('@book{a,\n title = {b')
  expect(made.told).toHaveLength(1)
})
