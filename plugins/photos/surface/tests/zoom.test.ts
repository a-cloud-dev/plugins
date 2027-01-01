import { expect, test } from 'vitest'
import { kept, swipeOf, WHOLE, zoomed } from '../timeline/zoom.ts'

const box = { width: 800, height: 600 }

test('zooming keeps the point under the pointer where it is', () => {
  const at = { x: 100, y: -50 }
  const view = zoomed(WHOLE, 2, at, box)

  expect(view.scale).toBe(2)
  expect((at.x - view.x) / view.scale).toBeCloseTo(at.x)
  expect((at.y - view.y) / view.scale).toBeCloseTo(at.y)
})

test('a picture never leaves the window and never gets smaller than it', () => {
  expect(kept({ scale: 0.2, x: 50, y: 50 }, box)).toEqual(WHOLE)
  expect(kept({ scale: 2, x: 5000, y: -5000 }, box)).toEqual({ scale: 2, x: 400, y: -300 })
  expect(zoomed({ scale: 8, x: 0, y: 0 }, 4, { x: 0, y: 0 }, box).scale).toBe(8)
})

test('a swipe is clear or none', () => {
  expect([swipeOf(100, 10), swipeOf(-100, 10), swipeOf(5, 120), swipeOf(70, 70), swipeOf(20, 0)]).toEqual(['before', 'after', 'close', null, null])
})
