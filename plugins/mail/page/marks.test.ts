import { expect, test } from 'vitest'
import { cut, excerpt, side } from '../surface/list/marks.ts'

const hits = (text: string, words: string[]) => cut(text, words).filter((_, at) => at % 2 === 1)

test('a short word is marked only from the beginning of one, a longer one also in a compound', () => {
  expect(hits('Look before Tuesday for the berths', ['for', 'berth'])).toEqual(['for', 'berth'])
  expect(hits('Schöfor, 4for, for', ['for'])).toEqual(['for'])
  expect(hits('Über übermorgen', ['über'])).toEqual(['Über', 'über'])
  expect(hits('Hafenplan: Plan', ['plan'])).toEqual(['plan', 'Plan'])
  expect(hits('明日会議があります', ['会議'])).toEqual(['会議'])
})

test('signs in a wanted word are taken as they are', () => {
  expect(hits('noor@post.test paid 3.50 (net)', ['@post.test', '3.50', '(net)'])).toEqual(['@post.test', '3.50', '(net)'])
  expect(cut('Nothing asked', [])).toEqual(['Nothing asked'])
})

test('a text reads from the side of its first letter', () => {
  expect(['موعد الاجتماع (Plan B)', '10:30 שלום', 'Re: موعد', '日本', '12 – ', ''].map(side)).toEqual(['rtl', 'rtl', 'ltr', 'ltr', 'ltr', 'ltr'])
})

test('the words around a hit are shown when it stands far behind', () => {
  const text = 'We talked for a long time about the weather and the coffee, and then about the lighthouse on the north pier.'
  expect(excerpt(text, ['lighthouse'])).toBe('… and then about the lighthouse on the north pier.')
  expect(excerpt(text, ['talked'])).toBe(text)
  expect(excerpt(text, ['boat'])).toBe(text)
})
