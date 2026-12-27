import { expect, test } from 'vitest'
import { cutBy, dragged, wholeOf } from '../ui/crop.ts'
import { settled } from './Crop.tsx'

const rect = { x: 100, y: 50, w: 200, h: 100 }

test('the whole picture is found again from its cropped frame', () => {
  expect(wholeOf(rect, [0.25, 0, 0.25, 0.5])).toEqual({ x: 0, y: 50, w: 400, h: 200 })
})

test('an edge stops at the border of the picture', () => {
  const whole = { x: 0, y: 50, w: 400, h: 200 }
  expect(dragged(rect, whole, 'w', -500, 0)).toEqual({ x: 0, y: 50, w: 300, h: 100 })
  expect(dragged(rect, whole, 'move', 500, 500)).toEqual({ x: 200, y: 150, w: 200, h: 100 })
  expect(cutBy({ x: 100, y: 50, w: 200, h: 100 }, whole)).toEqual([0.25, 0, 0.25, 0.5])
})

test('a turned picture stays where it was drawn', () => {
  const placed = settled({ x: 100, y: 50, w: 100, h: 100 }, { ...rect, rot: 90, flipH: false, flipV: false })
  expect(placed.x).toBeCloseTo(150)
  expect(placed.y).toBeCloseTo(0)
})
