import { useRef, type PointerEvent, type RefObject } from 'react'
import type { Lens } from './lens.ts'
import { onSlide } from './lens.ts'
import type { Mods, Press, SlidesSession } from './session.ts'
import type { Hit, Point } from './types.ts'

const NEAR_PX = { mouse: 5, pen: 8, touch: 16 }
const TWICE_MS = 450

type Around = { session: SlidesSession; lens: RefObject<Lens>; field: RefObject<HTMLTextAreaElement | null>; readOnly: boolean }
type Last = { at: number; x: number; y: number; count: number }

export const modsOf = (event: { shiftKey: boolean; altKey: boolean; ctrlKey: boolean; metaKey: boolean }): Mods => ({ shift: event.shiftKey, alt: event.altKey, cmd: event.ctrlKey || event.metaKey })

const TURNED = ['ns-resize', 'nesw-resize', 'ew-resize', 'nwse-resize'] as const
const SIDES = [3, 0, 1, 2, 3, 0, 1, 2]

export function cursorOf(under: Hit): string {
  if (!under) return 'default'
  const { hit, turned } = under
  if (hit.kind === 'resize') return TURNED[(SIDES[hit.handle ?? 0]! + Math.round(turned / 45) + 8) % 4] ?? 'move'
  if (hit.kind === 'rotate') return 'grab'
  if (hit.kind === 'tableColumn') return 'col-resize'
  if (hit.kind === 'tableRow') return 'row-resize'
  if (hit.kind === 'shape') return hit.text ? 'text' : 'move'
  return hit.kind === 'frame' ? 'move' : 'crosshair'
}

export function usePointer({ session, lens, field, readOnly }: Around) {
  const last = useRef<Last | null>(null)
  const down = useRef<{ id: number; moved: boolean } | null>(null)
  const asked = useRef<Point | null>(null)
  const place = (event: PointerEvent): Point => {
    const box = event.currentTarget.getBoundingClientRect()
    return onSlide(lens.current, event.clientX - box.left, event.clientY - box.top)
  }
  const press = (event: PointerEvent, kind: Press['kind']) => {
    const [x, y] = place(event)
    const near = NEAR_PX[event.pointerType as keyof typeof NEAR_PX] ?? NEAR_PX.mouse
    return session.press({ kind, x, y, mods: modsOf(event), tol: near / lens.current.scale, ...(event.pointerType === 'pen' ? { pressure: event.pressure } : {}) })
  }
  const onPointerDown = (event: PointerEvent) => {
    if (event.button !== 0) return
    event.preventDefault()
    field.current?.focus({ preventScroll: true })
    event.currentTarget.setPointerCapture(event.pointerId)
    const before = last.current
    const again = before !== null && event.timeStamp - before.at < TWICE_MS && Math.hypot(event.clientX - before.x, event.clientY - before.y) < 6
    const count = again ? before.count + 1 : 1
    last.current = { at: event.timeStamp, x: event.clientX, y: event.clientY, count }
    down.current = { id: event.pointerId, moved: false }
    void press(event, count === 2 ? 'doubleClick' : count === 3 ? 'tripleClick' : 'down')
  }
  const hover = async (event: PointerEvent) => {
    const { drawing, shapes } = session.store.get().view
    const target = event.currentTarget as HTMLElement
    const drawn = drawing.tool.kind !== 'select'
    if (drawn || shapes.some(({ points }) => points)) void press(event, 'move')
    if (drawn) return void (target.style.cursor = drawing.tool.kind === 'textBox' ? 'text' : 'crosshair')
    if (drawing.painter || drawing.animationPainter) return void (target.style.cursor = 'copy')
    const waiting = asked.current !== null
    const near = NEAR_PX.mouse / lens.current.scale
    asked.current = place(event)
    if (waiting) return
    while (asked.current) {
      const [x, y]: Point = asked.current
      const under = await session.engine.call<Hit>('under', x, y, near).catch(() => null)
      if (asked.current?.[0] === x && asked.current[1] === y) asked.current = null
      target.style.cursor = cursorOf(under)
    }
  }
  const onPointerMove = (event: PointerEvent) => {
    if (!down.current) return void (event.pointerType === 'mouse' && hover(event))
    if (down.current.id !== event.pointerId) return
    if (!down.current.moved && last.current && Math.hypot(event.clientX - last.current.x, event.clientY - last.current.y) < 3) return
    if (readOnly && !session.store.get().view.text) return
    down.current.moved = true
    if (last.current && last.current.count < 2) void press(event, 'drag')
  }
  const onPointerUp = (event: PointerEvent) => {
    if (!down.current) return
    down.current = null
    void press(event, 'up')
  }
  const onPointerCancel = () => {
    if (down.current) void session.run('office.tool', { cancel: true })
    down.current = null
  }
  return { onPointerDown, onPointerMove, onPointerUp, onPointerCancel, place }
}
