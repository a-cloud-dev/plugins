import { useMemo, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { boundsOf, eraserOf, inside, isPen, thinned, type Ink, type Point } from './ink.ts'
import type { Placed } from './places.ts'
import type { WordSession } from './session.ts'

type Spot = { page: number; x: number; y: number }
type Props = { session: WordSession; ink: Ink; onInk: (ink: Ink) => void; placed: readonly Placed[]; css: number; left: number; spot: (event: { clientX: number; clientY: number }) => Spot | null }
type Held = { page: number; points: Point[]; moving: boolean }

const APART = 0.4

export function InkLayer({ session, ink, onInk, placed, css, left, spot }: Props) {
  const say = useWords()
  const held = useRef<Held | null>(null)
  const [drawn, setDrawn] = useState<Held | null>(null)
  const erase = useMemo(() => eraserOf(session), [session])
  const { tool, looped } = ink
  const put = (page: number, [x, y]: Point): string => {
    const at = placed[page]
    return at ? `${left + at.left + x * css},${at.top + y * css}` : ''
  }
  const down = (event: PointerEvent) => {
    event.stopPropagation()
    const at = spot(event)
    if (!at || event.button !== 0) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    const point: Point = [at.x, at.y]
    held.current = { page: at.page, points: [point], moving: tool === 'lasso' && looped?.page === at.page && inside(looped, point) }
    if (tool === 'eraser') void erase(at)
  }
  const move = (event: PointerEvent) => {
    const now = held.current
    if (!now) return
    event.stopPropagation()
    for (const step of event.nativeEvent.getCoalescedEvents?.() ?? [event]) {
      const at = spot(step)
      if (at?.page !== now.page) continue
      now.points.push([at.x, at.y])
      if (tool === 'eraser') void erase(at)
    }
    setDrawn({ ...now, points: [...now.points] })
  }
  const loop = async ({ page, points }: Held) => {
    const found = points.length > 2 ? ((await session.run('draw.lasso', { page, points })) as { count?: number } | undefined) : undefined
    onInk({ ...ink, looped: found?.count ? { page, box: boundsOf(points) } : null })
  }
  const shift = async ({ points }: Held) => {
    const [from, to] = [points[0], points.at(-1)]
    if (!from || !to || !looped) return
    const [dx, dy] = [to[0] - from[0], to[1] - from[1]]
    await session.run('draw.lassoMove', { dx, dy })
    const [x, y, w, h] = looped.box
    onInk({ ...ink, looped: { ...looped, box: [x + dx, y + dy, w, h] } })
  }
  const up = async (event: PointerEvent) => {
    event.stopPropagation()
    const now = held.current
    held.current = null
    if (now && isPen(tool)) await session.run('draw.stroke', { page: now.page, tool, points: thinned(now.points, APART), ...ink.pens[tool] })
    else if (now && tool === 'lasso') await (now.moving ? shift(now) : loop(now))
    setDrawn(null)
  }
  const press = (event: KeyboardEvent) => {
    if (event.key === 'Escape') return onInk({ ...ink, tool: null, looped: null })
    if (!looped || (event.key !== 'Delete' && event.key !== 'Backspace')) return
    event.preventDefault()
    event.stopPropagation()
    void session.run('draw.lassoDelete')
    onInk({ ...ink, looped: null })
  }
  const pen = isPen(tool) ? ink.pens[tool] : null
  const [first, last] = [drawn?.points[0], drawn?.points.at(-1)]
  const by = drawn?.moving && first && last ? [last[0] - first[0], last[1] - first[1]] : [0, 0]
  const frame = looped && placed[looped.page]
  return (
    <svg className={`ink-layer ${tool ?? ''}`} tabIndex={0} role="application" aria-label={say(['Drawing layer. Escape ends drawing.', 'Zeichenebene. Escape beendet das Zeichnen.'])} onPointerDown={down} onPointerMove={move} onPointerUp={(event) => void up(event)} onPointerCancel={(event) => void up(event)} onKeyDown={press}>
      {drawn && !drawn.moving && tool !== 'eraser' ? <polyline points={drawn.points.map((point) => put(drawn.page, point)).join(' ')} className={pen ? undefined : 'loop'} style={pen ? { stroke: `#${pen.color}`, strokeWidth: pen.width * css, opacity: tool === 'highlighter' ? 0.5 : 1 } : undefined} /> : null}
      {looped && frame ? <rect className="loop" x={left + frame.left + (looped.box[0] + (by[0] ?? 0)) * css} y={frame.top + (looped.box[1] + (by[1] ?? 0)) * css} width={looped.box[2] * css} height={looped.box[3] * css} /> : null}
    </svg>
  )
}
