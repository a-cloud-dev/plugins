import { describe, expect, test } from 'vitest'
import { rectFrom } from './drawModel'

describe('drawing a box on the slide', () => {
  test('any drag direction gives the same positive rectangle', () => {
    expect(rectFrom({ x: 100, y: 80 }, { x: 40, y: 20 })).toEqual([40, 20, 60, 60])
    expect(rectFrom({ x: 40, y: 20 }, { x: 100, y: 80 })).toEqual([40, 20, 60, 60])
  })

  test('a click or a sliver draws nothing', () => {
    expect(rectFrom({ x: 5, y: 5 }, { x: 6, y: 6 })).toBeNull()
    expect(rectFrom({ x: 5, y: 5 }, { x: 300, y: 8 })).toBeNull()
  })
})
