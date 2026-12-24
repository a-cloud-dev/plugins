import { expect, test } from 'vitest'
import { initialsOf, toneOf } from './Faces.tsx'

test('a face shows the first letters of the first and the last name', () => {
  expect(initialsOf('Ada Maria Muster')).toBe('AM')
  expect(initialsOf('  émile ')).toBe('É')
  expect(initialsOf('')).toBe('?')
})

test('a person keeps one colour', () => {
  expect(toneOf('abc')).toBe(toneOf('abc'))
  expect(new Set(['a', 'b', 'c', 'd', 'e', 'f'].map(toneOf)).size).toBe(6)
})
