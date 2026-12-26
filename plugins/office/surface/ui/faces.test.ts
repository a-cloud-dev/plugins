import { expect, test } from 'vitest'
import { initialsOf } from './Faces.tsx'
import { tonesOf } from './tones.ts'

test('a face shows the first letters of the first and the last name', () => {
  expect(initialsOf('Ada Maria Muster')).toBe('AM')
  expect(initialsOf('  émile ')).toBe('É')
  expect(initialsOf('')).toBe('?')
})

test('people who are here together have different colours', () => {
  const ids = ['a', 'g', 'm', 's', 'b', 'c']
  expect(new Set(tonesOf(ids).values()).size).toBe(6)
  expect(tonesOf(['a', 'x']).get('a')).toBe(tonesOf(['a']).get('a'))
  expect(tonesOf([...ids, 'd']).get('d')).toBeTruthy()
})
