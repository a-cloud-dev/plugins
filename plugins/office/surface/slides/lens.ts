import type { Point } from './types.ts'

export const POINTS = 96 / 72
export const MARGIN = 28

const marginOf = (room: Point): number => (room[0] < 600 ? 10 : MARGIN)

export type Lens = { scale: number; left: number; top: number; width: number; height: number }

export function lensOf(size: Point, zoom: number, room: Point): Lens {
  const scale = zoom * POINTS
  const [wide, high] = [size[0] * scale, size[1] * scale]
  const margin = marginOf(room)
  const width = Math.max(room[0], wide + 2 * margin)
  const height = Math.max(room[1], high + 2 * margin)
  return { scale, left: Math.round((width - wide) / 2), top: Math.round((height - high) / 2), width, height }
}

export const fitting = (size: Point, room: Point): number => {
  const margin = marginOf(room)
  return Math.min(4, Math.max(0.1, Math.min((room[0] - 2 * margin) / size[0], (room[1] - 2 * margin) / size[1]) / POINTS))
}

export const onSlide = ({ scale, left, top }: Lens, x: number, y: number): Point => [(x - left) / scale, (y - top) / scale]
export const onScreen = ({ scale, left, top }: Lens, [x, y]: Point): Point => [left + x * scale, top + y * scale]
