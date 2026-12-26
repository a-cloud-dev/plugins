import { expect, test } from 'vitest'
import { front, placed } from './shared/front.ts'
import type { Node } from './shared/types.ts'

const node = (id: number, parent: number | null): Node => ({ id, parent, title: `Page ${id}`, emoji: '', published: true, children: id === 1 })
const tree = [node(1, null), node(2, 1), node(3, 2), node(4, 1), node(5, null)]
const move = (key: number, parent: number | null, before: number | null) => placed(tree, 1, { key: String(key), parent: parent === null ? null : String(parent), before: before === null ? null : String(before) })

test('the pages below the home page stand beside it', () => {
  expect(front(tree, 1).map((one) => one.parent)).toEqual([null, null, 2, null, null])
  expect(front(tree, 1)[0]?.children).toBe(false)
  expect(front(tree, null)).toBe(tree)
  expect(front(tree, 3)).toBe(tree)
})

test('a move beside the home page goes where the neighbour really is', () => {
  expect(move(3, null, 4)).toEqual({ parent: 1, before: 4 })
  expect(move(3, null, 5)).toEqual({ parent: null, before: 5 })
  expect(move(3, null, 1)).toEqual({ parent: null, before: 1 })
  expect(move(3, null, null)).toEqual({ parent: null, before: null })
  expect(move(5, null, null)).toEqual({ parent: 1, before: null })
  expect(move(5, 2, 3)).toEqual({ parent: 2, before: 3 })
  expect(placed([node(1, null), node(2, 1)], 1, { key: '2', parent: null, before: null })).toEqual({ parent: 1, before: null })
})
