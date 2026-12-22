import type { DeckShape, Point } from './types'

export type Handle = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w'

export const HANDLES: readonly Handle[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w']

const MIN_SIDE = 4

export type Box = { x: number; y: number; w: number; h: number }

export function handlePoint(box: Box, handle: Handle): Point {
  const x = handle.includes('w') ? box.x : handle.includes('e') ? box.x + box.w : box.x + box.w / 2
  const y = handle.includes('n') ? box.y : handle.includes('s') ? box.y + box.h : box.y + box.h / 2
  return { x, y }
}

export function resizedBox(shape: Box, handle: Handle, delta: Point, lockAspect: boolean): Box {
  const west = handle.includes('w')
  const east = handle.includes('e')
  const north = handle.includes('n')
  const south = handle.includes('s')
  let w = Math.max(MIN_SIDE, shape.w + (east ? delta.x : west ? -delta.x : 0))
  let h = Math.max(MIN_SIDE, shape.h + (south ? delta.y : north ? -delta.y : 0))
  if (lockAspect && shape.w > 0 && shape.h > 0) {
    const ratio = shape.w / shape.h
    if ((east || west) && (north || south)) {
      if (Math.abs(w - shape.w) / shape.w >= Math.abs(h - shape.h) / shape.h) h = Math.max(MIN_SIDE, w / ratio)
      else w = Math.max(MIN_SIDE, h * ratio)
    } else if (east || west) h = Math.max(MIN_SIDE, w / ratio)
    else w = Math.max(MIN_SIDE, h * ratio)
  }
  return { x: west ? shape.x + shape.w - w : shape.x, y: north ? shape.y + shape.h - h : shape.y, w, h }
}

export function resizable(shape: DeckShape): boolean {
  return !shape.locked && !shape.hidden && shape.rot === 0
}

export function round(value: number): number {
  return Math.round(value * 10) / 10
}
