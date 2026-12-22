import type { DeckShape, Point } from './types'

export const MARGIN = 24

export function fitScale(box: { width: number; height: number }, slide: { w: number; h: number }, zoom: number): number {
  if (box.width <= 0 || box.height <= 0 || slide.w <= 0 || slide.h <= 0) return 1
  const fit = Math.min((box.width - 2 * MARGIN) / slide.w, (box.height - 2 * MARGIN) / slide.h)
  return Math.max(0.05, fit) * zoom
}

export function shapeAt(shapes: readonly DeckShape[], point: Point): DeckShape | null {
  for (let index = shapes.length - 1; index >= 0; index -= 1) {
    const shape = shapes[index]
    if (shape && !shape.hidden && point.x >= shape.x && point.x <= shape.x + shape.w && point.y >= shape.y && point.y <= shape.y + shape.h) return shape
  }
  return null
}

export function toSlide(client: Point, origin: Point, scale: number): Point {
  return { x: (client.x - origin.x) / scale, y: (client.y - origin.y) / scale }
}

export function selectionParams(shape: DeckShape, selected: readonly number[], additive: boolean): { ids: number[]; add?: boolean; toggle?: boolean } {
  if (additive) return { ids: [shape.id], toggle: true }
  return selected.includes(shape.id) ? { ids: [...selected] } : { ids: [shape.id] }
}

export function dragDelta(from: Point, to: Point, scale: number): Point {
  return { x: Math.round(((to.x - from.x) / scale) * 10) / 10, y: Math.round(((to.y - from.y) / scale) * 10) / 10 }
}

export function moved(delta: Point, scale: number): boolean {
  return Math.hypot(delta.x, delta.y) * scale >= 3
}

export function thumbScale(width: number, slide: { w: number }): number {
  return slide.w > 0 ? width / slide.w : 1
}

export function nudge(key: string, big: boolean): Point | null {
  const step = big ? 10 : 1
  if (key === 'ArrowLeft') return { x: -step, y: 0 }
  if (key === 'ArrowRight') return { x: step, y: 0 }
  if (key === 'ArrowUp') return { x: 0, y: -step }
  if (key === 'ArrowDown') return { x: 0, y: step }
  return null
}
