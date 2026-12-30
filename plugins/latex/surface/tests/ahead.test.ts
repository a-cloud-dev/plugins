import { expect, test } from 'vitest'
import { Ahead, pairsIn } from '../editor/ahead.ts'

test('what comes next is found from any place, also a second time', () => {
  const ahead = new Ahead('a.b.c')
  expect([0, 1, 2, 3, 4, 0].map((from) => ahead.find('.', from))).toEqual([1, 1, 3, 3, -1, 1])
  expect([ahead.end('x', 0), ahead.end('x', 3)]).toEqual([5, 5])
})

test('braces belong together inside one paragraph', () => {
  expect([...pairsIn('{a{b\\}}} } {c\n\nd}')]).toEqual([[2, 6], [0, 7]])
})
