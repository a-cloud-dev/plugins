import { expect, test } from 'vitest'
import type { Comment } from '../pdf/model.ts'
import { inOrder, timeOf } from '../pdf/sorting.ts'

const made = (index: number, page: number, author: string | null, kind: string, changed: string | null) => ({ index, page, author, kind, changed, box: [0, index, 1, 1] }) as unknown as Comment
const all = [made(1, 2, 'Lindholm', 'Text', "D:20260301100000+01'00'"), made(2, 0, 'Abel', 'Ink', 'D:20260301093000Z'), made(3, 1, null, 'Text', null)]
const order = (by: 'page' | 'date' | 'author' | 'kind') => [...all].sort(inOrder(by)).map(({ index }) => index)

test('comments can be put in four orders', () => {
  expect([order('page'), order('date'), order('author'), order('kind')]).toEqual([[2, 3, 1], [2, 1, 3], [3, 2, 1], [2, 3, 1]])
})

test('a date of a PDF is read with its zone, and a wrong one is none', () => {
  expect(timeOf("D:20260301100000+01'00'")).toBe(Date.UTC(2026, 2, 1, 9))
  expect([timeOf('yesterday'), timeOf(null)]).toEqual([null, null])
})
