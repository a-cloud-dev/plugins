import { expect, it } from 'vitest'
import { free, resized } from '../tools/typing.ts'
import { box } from './stand.ts'

it('makes a thing larger without breaking a note', () => {
  const sizes = resized([box('n', { kind: 'note' }), box('s'), box('l', { kind: 'line' }), box('k', { locked: true })], { x: 1, y: 0 })
  expect(sizes).toEqual([['n', { w: 110, h: 110 }], ['s', { w: 110 }]])
  expect(resized([box('n', { kind: 'note', w: 21, h: 21 })], { x: -1, y: 0 })).toEqual([['n', { w: 20, h: 20 }]])
})

it('finds a free place near the middle', () => {
  const size = { w: 100, h: 100 }
  expect(free({ x: 0, y: 0 }, [], size)).toEqual({ x: 0, y: 0 })
  const at = free({ x: 0, y: 0 }, [{ x: -50, y: -50, w: 100, h: 100 }], size)
  expect(Math.max(Math.abs(at.x), Math.abs(at.y))).toBeGreaterThan(100)
  expect(Math.hypot(at.x, at.y)).toBeLessThan(200)
})
