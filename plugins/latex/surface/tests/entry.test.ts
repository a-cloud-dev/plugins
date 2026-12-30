import { ChangeSet, Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { editsFor, isWhole, madeOf, partFor, peopleIn, shownValue, writtenAt } from '../core/entry.ts'

const LIST = `@string{jp = {Journal of Ports}}
@article{berg2020,
  author = "Berg, Lea and {Quay and Sons}",
  title  = {Tides \\& {Ports}},
  journal = jp,
  year = 2020
}

@Book{nord,
  title = {Piers},

  year = {1999},
}
`

const edited = (list: string, key: string, type: string, wanted: Record<string, string>): string => {
  const written = writtenAt(list, key)
  if (!written) throw new Error('not found')
  return ChangeSet.of(editsFor(written, type, wanted), list.length).apply(Text.of(list.split('\n'))).toString()
}

test('an entry is read as people see it', () => {
  const written = writtenAt(LIST, 'berg2020')
  expect(written?.type).toBe('article')
  const value = (field: string) => written && shownValue(field, partFor(written, field)?.value ?? '')
  expect([value('author'), value('title'), value('journal'), value('year')]).toEqual(['Berg, Lea\n{Quay and Sons}', 'Tides & {Ports}', 'jp', '2020'])
  expect(peopleIn('A and\n  B AND C')).toEqual(['A', 'B', 'C'])
})

test('only what was changed is written anew', () => {
  const next = edited(LIST, 'berg2020', 'article', { title: 'Tides & Piers 100%', pages: '3--9' })
  expect(next).toBe(LIST.replace('Tides \\& {Ports}', 'Tides \\& Piers 100\\%').replace('year = 2020', 'year = 2020,\n  pages = {3--9},'))
})

test('fields come and go, also when the last one goes', () => {
  const next = edited(LIST, 'berg2020', 'techreport', { year: '', number: '4' })
  expect(next).toContain('@techreport{berg2020')
  expect(writtenAt(next, 'berg2020')?.parts.map(({ name }) => name)).toEqual(['author', 'title', 'journal', 'number'])
  expect(next).not.toMatch(/,\s*,/)
})

test('an entry with an empty line in it is read and one that never ends is not', () => {
  expect(writtenAt(LIST, 'nord')?.parts.map(({ name }) => name)).toEqual(['title', 'year'])
  expect(edited(LIST, 'nord', 'book', { publisher: 'Mole' })).toContain('  year = {1999},\n  publisher = {Mole},\n}')
  expect(writtenAt('@book{a,\n title = {b', 'a')).toBeNull()
  expect(writtenAt('@book{a,\n title = {b} what }', 'a')).toBeNull()
  expect(writtenAt(LIST, 'none')).toBeNull()
})

test('another name of a field is kept', () => {
  expect(edited('@online{a,\n  date = {2020-01-02}\n}', 'a', 'online', { year: '2021' })).toBe('@online{a,\n  date = {2021}\n}')
})

test('a new entry gets a key that is free', () => {
  expect(madeOf('book', { title: 'Old Piers', author: 'Pia Nord\nLea Berg', year: '1999', note: ' ' }, ['nord1999'])).toEqual({ key: 'nord1999b', words: '@book{nord1999b,\n  title = {Old Piers},\n  author = {Pia Nord and Lea Berg},\n  year = {1999},\n}\n' })
})

test('braces that do not match are seen', () => {
  expect(['a {b}', 'a {b', 'a} {b', 'a \\{', 'a\\'].map(isWhole)).toEqual([true, false, false, true, false])
})
