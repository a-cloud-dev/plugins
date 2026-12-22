import { describe, expect, test } from 'vitest'
import { handlePoint, resizedBox } from './resizeModel'

const box = { x: 100, y: 50, w: 200, h: 100 }

describe('resizing a shape from its handles', () => {
  test('the east and south handles grow the box and keep the top left', () => {
    expect(resizedBox(box, 'e', { x: 30, y: 99 }, false)).toEqual({ x: 100, y: 50, w: 230, h: 100 })
    expect(resizedBox(box, 's', { x: 99, y: -20 }, false)).toEqual({ x: 100, y: 50, w: 200, h: 80 })
  })

  test('the west and north handles keep the opposite edge where it is', () => {
    expect(resizedBox(box, 'w', { x: 40, y: 0 }, false)).toEqual({ x: 140, y: 50, w: 160, h: 100 })
    expect(resizedBox(box, 'nw', { x: -10, y: -10 }, false)).toEqual({ x: 90, y: 40, w: 210, h: 110 })
  })

  test('a box never gets thinner than four points and the far edge stays', () => {
    const squeezed = resizedBox(box, 'w', { x: 500, y: 0 }, false)
    expect(squeezed.w).toBe(4)
    expect(squeezed.x + squeezed.w).toBe(300)
  })

  test('locking the aspect ratio scales both sides together', () => {
    const grown = resizedBox(box, 'se', { x: 40, y: 0 }, true)
    expect(grown.w).toBe(240)
    expect(grown.h).toBe(120)
  })

  test('handle points sit on the edges and the centres of the sides', () => {
    expect(handlePoint(box, 'nw')).toEqual({ x: 100, y: 50 })
    expect(handlePoint(box, 'se')).toEqual({ x: 300, y: 150 })
    expect(handlePoint(box, 'n')).toEqual({ x: 200, y: 50 })
  })
})
