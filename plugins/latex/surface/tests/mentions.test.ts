import { expect, test } from 'vitest'
import { mentionedIn, partsOf, suggested, withName } from '../core/mentions.ts'

const READERS = [{ id: '1', name: 'Ann' }, { id: '2', name: 'Ann Lee' }, { id: '3', name: 'Ben Cole' }]

test('names are offered after the sign, by any of their words', () => {
  const names = (words: string) => suggested(words, words.length, READERS)?.people.map(({ name }) => name)
  expect(names('look @')).toEqual(['Ann', 'Ann Lee', 'Ben Cole'])
  expect(names('@co')).toEqual(['Ben Cole'])
  expect(names('@ann l')).toEqual(['Ann Lee'])
  expect(names('mail a@b')).toBeUndefined()
  expect(names('no sign')).toBeUndefined()
})

test('a chosen name replaces what was typed', () => {
  expect(withName('hi @be there', 3, 6, 'Ben Cole')).toEqual({ value: 'hi @Ben Cole there', caret: 13 })
})

test('the longest name counts and a longer word is no name', () => {
  expect(mentionedIn('@Ann Lee and @Ben Cole, look', READERS)).toEqual(['2', '3'])
  expect(mentionedIn('@Anna', READERS)).toEqual([])
  expect(partsOf('hi @Ann!', READERS)).toEqual([{ words: 'hi ', isName: false }, { words: '@Ann', isName: true }, { words: '!', isName: false }])
})
