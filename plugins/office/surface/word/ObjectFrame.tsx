import { useRef, useState, type CSSProperties, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { cursorFor, HANDLES, resized, type Box, type Handle } from '../ui/handles.ts'
import type { Placed } from './places.ts'
import type { Framed, WordSession } from './session.ts'

const spotted = (handle: Handle) => ({ left: `${(handle[0] + 1) * 50}%`, top: `${(handle[1] + 1) * 50}%` })

export const Beside = ({ style }: { style: CSSProperties }) => (
  <div className="object still" style={style}>
    {HANDLES.map((handle) => (
      <i key={handle.join()} style={{ ...spotted(handle), pointerEvents: 'none' }} />
    ))}
  </div>
)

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
            <i key={handle.join()} style={{ ...spotted(handle), cursor: cursorFor(handle) }} onPointerDown={start(handle)} />
          ))}
    </div>
  )
}
