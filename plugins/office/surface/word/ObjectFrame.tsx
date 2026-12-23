import { useRef, useState, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import type { Placed } from './places.ts'
import type { Framed, WordSession } from './session.ts'

type Box = { x: number; y: number; w: number; h: number }
type Handle = readonly [horizontal: -1 | 0 | 1, vertical: -1 | 0 | 1]

const HANDLES: readonly Handle[] = [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]]
const LEAST = 4

export function resized(box: Box, [across, down]: Handle, dx: number, dy: number, free: boolean): Box {
  let w = Math.max(LEAST, box.w + across * dx)
  let h = Math.max(LEAST, box.h + down * dy)
  if (across && down && !free) {
    const scale = Math.max(w / box.w, h / box.h)
    w = box.w * scale
    h = box.h * scale
  }
  return { x: across < 0 ? box.x + box.w - w : box.x, y: down < 0 ? box.y + box.h - h : box.y, w, h }
}

type Props = { session: WordSession; object: Framed; at: Placed; css: number; left: number; readOnly: boolean }

export function ObjectFrame({ session, object, at, css, left, readOnly }: Props) {
  const say = useWords()
  const drag = useRef<{ x: number; y: number; handle: Handle | null } | null>(null)
  const [moved, setMoved] = useState<Box | null>(null)
  const box = moved ?? object
  const start = (handle: Handle | null) => (event: PointerEvent) => {
    event.stopPropagation()
    if (readOnly || event.button !== 0) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    drag.current = { x: event.clientX, y: event.clientY, handle }
  }
  const move = (event: PointerEvent) => {
    const held = drag.current
    if (!held) return
    event.stopPropagation()
    const dx = (event.clientX - held.x) / css
    const dy = (event.clientY - held.y) / css
    if (!moved && Math.hypot(dx, dy) < 2) return
    setMoved(held.handle ? resized(object, held.handle, dx, dy, event.shiftKey) : { ...object, x: object.x + dx, y: object.y + dy })
  }
  const end = async () => {
    const held = drag.current
    drag.current = null
    if (!held || !moved) return
    await session.run('arrange.bounds', held.handle ? { width: moved.w, height: moved.h } : { x: moved.x, y: moved.y, page: object.page })
    setMoved(null)
  }
  const style = { left: left + at.left + box.x * css, top: at.top + box.y * css, width: box.w * css, height: box.h * css }
  return (
    <div className="object" role="group" aria-label={say(['Selected object', 'Ausgewähltes Objekt'])} style={style} onPointerDown={object.text ? undefined : start(null)} onPointerMove={move} onPointerUp={() => void end()} onPointerCancel={() => void end()}>
      {readOnly
        ? null
        : HANDLES.map((handle) => (
            <i key={handle.join()} style={{ left: `${(handle[0] + 1) * 50}%`, top: `${(handle[1] + 1) * 50}%`, cursor: handle[0] === 0 ? 'ns-resize' : handle[1] === 0 ? 'ew-resize' : handle[0] === handle[1] ? 'nwse-resize' : 'nesw-resize' }} onPointerDown={start(handle)} />
          ))}
    </div>
  )
}
