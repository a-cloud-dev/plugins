import { useState, type PointerEvent } from 'react'
import type { Box } from '../model.ts'
import { placedStyle } from '../Sheet.tsx'

export type Shift = { x: number; y: number; size: boolean } | null

const LEAST = 3

export function useDragging(may: boolean, end: (by: { x: number; y: number }, size: boolean) => Promise<unknown>) {
  const [shift, setShift] = useState<Shift>(null)
  const start = (size: boolean) => (event: PointerEvent<HTMLElement>) => {
    if (!may || event.button !== 0) return
    event.stopPropagation()
    const element = event.currentTarget
    const from = { x: event.clientX, y: event.clientY }
    let now = { x: 0, y: 0 }
    element.setPointerCapture(event.pointerId)
    const move = ({ clientX, clientY }: globalThis.PointerEvent) => {
      now = { x: clientX - from.x, y: clientY - from.y }
      setShift({ ...now, size })
    }
    const stop = async () => {
      element.removeEventListener('pointermove', move)
      element.removeEventListener('pointerup', stop)
      element.removeEventListener('pointercancel', stop)
      if (Math.hypot(now.x, now.y) > LEAST) await end(now, size)
      setShift(null)
    }
    element.addEventListener('pointermove', move)
    element.addEventListener('pointerup', stop)
    element.addEventListener('pointercancel', stop)
  }
  return { shift, start }
}

export function shifted(box: Box, scale: number, shift: Shift) {
  const style = placedStyle(box, scale)
  if (!shift) return style
  return shift.size ? { ...style, width: Math.max(8, style.width + shift.x), height: Math.max(8, style.height + shift.y) } : { ...style, left: style.left + shift.x, top: style.top + shift.y }
}

export const grown = (box: Box, by: { x: number; y: number }, scale: number): Box => [box[0], box[1], Math.max(8, box[2] + by.x / scale), Math.max(8, box[3] + by.y / scale)]
export const moved = (box: Box, by: { x: number; y: number }, scale: number): Box => [box[0] + by.x / scale, box[1] + by.y / scale, box[2], box[3]]
