import { expect, test, vi } from 'vitest'
import { pieces, Writing } from './typing.ts'

test('a sign that ends a word is sent on its own, as if it was typed slowly', () => {
  expect(pieces('mfg das "ist"')).toEqual(['mfg', ' ', 'das', ' ', '"', 'ist', '"'])
})

test('nothing gets lost', () => {
  const text = 'Größe 1/2 -- 👍🏽 a.b\t§'
  expect(pieces(text).join('')).toBe(text)
})

test('after a rest the next letters are a step of their own, while writing on is one step', async () => {
  vi.useFakeTimers()
  const calls: string[] = []
  const writing = new Writing(async (text) => void calls.push(text), async () => void calls.push('rest'))
  for (const letter of 'ab') {
    writing.type(letter)
    await vi.advanceTimersByTimeAsync(1500)
  }
  await vi.advanceTimersByTimeAsync(1000)
  writing.type('c')
  await vi.advanceTimersByTimeAsync(10)

  expect(calls).toEqual(['a', 'b', 'rest', 'c'])
  vi.useRealTimers()
})
