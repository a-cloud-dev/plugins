import { expect, test } from 'vitest'
import type { Prim } from '../types.ts'
import type { Theme } from './colours.ts'
import { drawPrims } from './prims.ts'

test('a slice of a ring is drawn between its two radii, clockwise from the top', () => {
  const arcs: unknown[][] = []
  const pen = { beginPath() {}, closePath() {}, fill() {}, lineTo() {}, arc: (...args: unknown[]) => arcs.push(args) } as unknown as CanvasRenderingContext2D
  const slice: Prim = { Wedge: { cx: 50, cy: 40, r_outer: 30, r_inner: 10, a0: 0, a1: Math.PI / 2, fill: [200, 0, 0, 255], stroke: null } }

  drawPrims(pen, { dark: false } as Theme, [slice])

  expect(arcs).toEqual([
    [50, 40, 30, -Math.PI / 2, 0],
    [50, 40, 10, 0, -Math.PI / 2, true],
  ])
})
