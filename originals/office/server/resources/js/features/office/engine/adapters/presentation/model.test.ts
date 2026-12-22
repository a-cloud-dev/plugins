import { describe, expect, test } from 'vitest'
import { dragDelta, fitScale, moved, nudge, selectionParams, shapeAt, thumbScale, toSlide } from './model'
import type { DeckShape } from './types'

const shape = (id: number, x: number, y: number, w: number, h: number, extra: Partial<DeckShape> = {}): DeckShape => ({ id, name: String(id), x, y, w, h, rot: 0, text: '', placeholder: false, hidden: false, locked: false, ...extra })

describe('fitting and coordinates', () => {
  test('the slide fits the frame with a margin and the zoom multiplies it', () => {
    expect(fitScale({ width: 1048, height: 900 }, { w: 960, h: 540 }, 1)).toBeCloseTo(1.0417, 3)
    expect(fitScale({ width: 1048, height: 900 }, { w: 960, h: 540 }, 0.5)).toBeCloseTo(0.5208, 3)
    expect(fitScale({ width: 0, height: 0 }, { w: 960, h: 540 }, 1)).toBe(1)
  })

  test('a client point becomes a point on the slide', () => {
    expect(toSlide({ x: 150, y: 80 }, { x: 50, y: 40 }, 0.5)).toEqual({ x: 200, y: 80 })
    expect(thumbScale(168, { w: 960 })).toBeCloseTo(0.175)
  })
})

describe('hit testing and selection', () => {
  const shapes = [shape(1, 0, 0, 500, 500), shape(2, 100, 100, 100, 100), shape(3, 100, 100, 100, 100, { hidden: true })]

  test('the topmost visible shape under the point wins and empty space hits nothing', () => {
    expect(shapeAt(shapes, { x: 150, y: 150 })?.id).toBe(2)
    expect(shapeAt(shapes, { x: 400, y: 400 })?.id).toBe(1)
    expect(shapeAt(shapes, { x: 900, y: 900 })).toBeNull()
  })

  test('clicking a selected shape keeps the selection, shift toggles, otherwise it replaces', () => {
    const front = shape(2, 0, 0, 1, 1)
    expect(selectionParams(front, [2, 1], false)).toEqual({ ids: [2, 1] })
    expect(selectionParams(front, [1], false)).toEqual({ ids: [2] })
    expect(selectionParams(front, [1], true)).toEqual({ ids: [2], toggle: true })
  })
})

describe('moving', () => {
  test('a drag becomes a delta in points, rounded to a tenth, and tiny drags do not move anything', () => {
    expect(dragDelta({ x: 10, y: 10 }, { x: 40.04, y: 5 }, 1)).toEqual({ x: 30, y: -5 })
    expect(moved({ x: 1, y: 1 }, 1)).toBe(false)
    expect(moved({ x: 4, y: 0 }, 1)).toBe(true)
  })

  test('arrow keys nudge by one point and by ten with shift', () => {
    expect(nudge('ArrowLeft', false)).toEqual({ x: -1, y: 0 })
    expect(nudge('ArrowDown', true)).toEqual({ x: 0, y: 10 })
    expect(nudge('a', false)).toBeNull()
  })
})
