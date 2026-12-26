import { useRef, type PointerEvent } from 'react'
import { coalesced } from '../core/coalesced.ts'
import type { Model } from './model.ts'
import { areaName, cellName, spanned } from './names.ts'
import type { Stage } from './stage.ts'
import type { Pointer } from './pointer.ts'
import { useStageMoves } from './ThingFrame.tsx'

export function Grips({ stage, model, pointer }: { stage: Stage; model: Model; pointer: Pointer }) {
  const { session, state, editing } = model
  const still = useRef<readonly [number, number] | null>(null)
  const select = useRef(coalesced((params: { range: string; active: string }) => session.run('selection.set', params)))
  useStageMoves(stage)
  const area = state.view.ranges[0]
  const frame = area && stage.areaFrame(area)
  const at = frame && stage.framed(frame)
  if (!area || !at || editing.now || state.chosen || state.view.ranges.length > 1) return null
  const [top, left, bottom, right] = area
  const start = (end: boolean) => (event: PointerEvent) => {
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    still.current = end ? [top, left] : [bottom, right]
    stage.dragging = true
    if (event.pointerType !== 'mouse') pointer.down(event)
  }
  const move = (event: PointerEvent) => {
    const hit = still.current && stage.hit(event)
    if (still.current && hit) void select.current({ range: areaName(spanned(still.current[0], still.current[1], hit.row, hit.col)), active: cellName(...still.current) })
  }
  const stop = (event: PointerEvent) => {
    still.current = null
    stage.dragging = false
    if (event.type === 'pointercancel') pointer.cancel()
    else if (event.pointerType !== 'mouse') pointer.up(event)
  }
  return (
    <>
      {[false, true].map((end) => (
        <i key={String(end)} className="grip" style={end ? { left: at.left + at.width, top: at.top + at.height } : { left: at.left, top: at.top }} onPointerDown={start(end)} onPointerMove={move} onPointerUp={stop} onPointerCancel={stop} />
      ))}
    </>
  )
}
