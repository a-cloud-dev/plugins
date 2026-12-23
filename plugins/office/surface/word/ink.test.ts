import { expect, test } from 'vitest'
import { boundsOf, inside, thinned } from './ink.ts'

test('a stroke keeps its ends and loses points that lie on each other', () => {
  expect(thinned([[0, 0], [0.1, 0], [0.2, 0], [5, 0], [5.1, 0]], 0.5)).toEqual([[0, 0], [5, 0], [5.1, 0]])
  expect(thinned([[1, 1]], 0.5)).toEqual([[1, 1]])
})

test('a loop is held by its box', () => {
  const box = boundsOf([[10, 20], [40, 25], [15, 60]])
  expect(box).toEqual([10, 20, 30, 40])
  expect(inside({ page: 0, box }, [12, 22])).toBe(true)
  expect(inside({ page: 0, box }, [9, 22])).toBe(false)
})
