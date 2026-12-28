import { expect, test } from 'vitest'
import { cut } from '../surface/list/marks.ts'

const hits = (text: string, words: string[]) => cut(text, words).filter((_, at) => at % 2 === 1)

test('a word is marked from its beginning, never inside another', () => {
  expect(hits('Look before Tuesday for the berths', ['for', 'berth'])).toEqual(['for', 'berth'])
  expect(hits('Schöfor, 4for, for', ['for'])).toEqual(['for'])
  expect(hits('Über übermorgen', ['über'])).toEqual(['Über', 'über'])
})

test('signs in a wanted word are taken as they are', () => {
  expect(hits('noor@post.test paid 3.50 (net)', ['@post.test', '3.50', '(net)'])).toEqual(['@post.test', '3.50', '(net)'])
  expect(cut('Nothing asked', [])).toEqual(['Nothing asked'])
})
