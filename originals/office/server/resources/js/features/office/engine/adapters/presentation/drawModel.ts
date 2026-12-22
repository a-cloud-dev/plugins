import type { Point } from './types'

export const DRAW_TEXT = 'draw.textBox'

const MIN_SIDE = 12

export function rectFrom(a: Point, b: Point): [number, number, number, number] | null {
  const w = Math.abs(b.x - a.x)
  const h = Math.abs(b.y - a.y)
  if (w < MIN_SIDE || h < MIN_SIDE) return null
  const round = (value: number) => Math.round(value * 10) / 10
  return [round(Math.min(a.x, b.x)), round(Math.min(a.y, b.y)), round(w), round(h)]
}
