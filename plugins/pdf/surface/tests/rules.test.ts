import { expect, test } from 'vitest'
import { LANGUAGES, RULES } from '../pdf/rules.ts'

test('every rule has a name and a help of its own in both languages', () => {
  const told = Object.values(RULES).flatMap(({ words, help }) => [...words, ...help])

  expect(Object.keys(RULES)).toHaveLength(32)
  expect(new Set(told).size).toBe(told.length)
  expect(told.filter((text) => text.trim() === '')).toEqual([])
})

test('the languages have codes a screen reader knows', () => {
  expect(LANGUAGES.map(({ code }) => Intl.getCanonicalLocales(code)[0])).toEqual(LANGUAGES.map(({ code }) => code))
})
