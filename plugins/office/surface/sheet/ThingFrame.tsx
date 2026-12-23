import { useReducer, useRef, useEffect, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { cursorFor, HANDLES, resized, type Handle } from '../ui/handles.ts'
import type { Pointer } from './pointer.ts'
import type { Stage } from './stage.ts'
import type { Thing } from './types.ts'

export function useStageMoves(stage: Stage): void {
  const [, again] = useReducer((count: number) => count + 1, 0)
  useEffect(() => stage.onMove(again), [stage])
}

export function ThingFrame({ stage, pointer, thing, readOnly }: { stage: Stage; pointer: Pointer; thing: Thing; readOnly: boolean }) {
  const say = useWords()
  const drag = useRef<{ x: number; y: number; handle: Handle } | null>(null)
  useStageMoves(stage)
  const at = stage.framed(thing.frame)
  if (!at) return null
  const start = (handle: Handle) => (event: PointerEvent) => {
    event.stopPropagation()
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    drag.current = { x: event.clientX, y: event.clientY, handle }
  }
  const move = (event: PointerEvent) => {
    if (!drag.current) return
    event.stopPropagation()
    const [x, y, w, h] = thing.frame
    const next = resized({ x, y, w, h }, drag.current.handle, (event.clientX - drag.current.x) / stage.zoom, (event.clientY - drag.current.y) / stage.zoom, event.shiftKey || thing.kind !== 'image')
    stage.moved = { thing, frame: [next.x, next.y, next.w, next.h] }
    stage.paint()
  }
  const end = () => {
    drag.current = null
    void pointer.drop(thing)
  }
  return (
    <div className="object still" role="group" aria-label={say(['Selected object', 'Ausgewähltes Objekt'])} style={at}>
      {readOnly ? null : HANDLES.map((handle) => <i key={handle.join()} style={{ left: `${(handle[0] + 1) * 50}%`, top: `${(handle[1] + 1) * 50}%`, cursor: cursorFor(handle) }} onPointerDown={start(handle)} onPointerMove={move} onPointerUp={end} onPointerCancel={end} />)}
    </div>
  )
}
