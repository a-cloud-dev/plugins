import { expect, test } from 'vitest'
import { pieces } from './typing.ts'

test('a sign that ends a word is sent on its own, as if it was typed slowly', () => {
  expect(pieces('mfg das "ist"')).toEqual(['mfg', ' ', 'das', ' ', '"', 'ist', '"'])
})

test('nothing gets lost', () => {
  const text = 'Größe 1/2 -- 👍🏽 a.b\t§'
  expect(pieces(text).join('')).toBe(text)
})
