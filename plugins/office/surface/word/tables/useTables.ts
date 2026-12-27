import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { gripAt, plusAt, sameGrip, startOf, strokeAt, type Grid, type Grip, type Kind, type Stroke } from './grips.ts'
import type { WordSession } from '../session.ts'

type Spot = { page: number; x: number; y: number }
type Drag = { page: number; grip: Grip; grid: Grid; from: Spot; count: number; isAlone: boolean; dx: number; dy: number }
type Setting = { session: WordSession; drawn: string; readOnly: boolean; css: number; spot: (event: PointerEvent) => Spot | null }

const LINES: ReadonlySet<Kind> = new Set(['column', 'row'])
const ADDS: ReadonlySet<Kind> = new Set(['addRow', 'addColumn'])
const CURSORS: Partial<Record<Kind, string>> = { column: 'col-resize', row: 'row-resize', addRow: 'pointer', addColumn: 'pointer' }
const NOTHING: Grid = { tables: [], grips: [] }
const FINGER_PX = 14
const PLUS_REACH = 3
const STARTS_PX = 2
const AGAIN_MS = 450

function useGrids(session: WordSession, drawn: string) {
  const held = useRef({ drawn, pages: new Map<number, Grid>(), asked: new Map<number, Promise<Grid>>() })
  if (held.current.drawn !== drawn) held.current = { drawn, pages: new Map(), asked: new Map() }
  const ask = (page: number): Promise<Grid> => {
    const { pages, asked } = held.current
    const before = asked.get(page)
    if (before) return before
    const coming = session.ask<Grid>('surface.tables', { page }).then((grid) => {
      if (grid) pages.set(page, grid)
      else asked.delete(page)
      return grid ?? NOTHING
    })
    asked.set(page, coming)
    return coming
  }
  return { ask, known: (page: number) => held.current.pages.get(page) }
}

export function useTables({ session, drawn, readOnly, css, spot }: Setting) {
  const { ask, known } = useGrids(session, drawn)
  const [over, setOver] = useState<{ page: number; grip: Grip; grid: Grid } | null>(null)
  const [drag, setDrag] = useState<Drag | null>(null)
  const last = useRef<{ at: number; grip: string } | null>(null)
  useEffect(() => setOver(null), [drawn])
  const find = (at: Spot, isFinger: boolean): Grip | null => {
    const grid = known(at.page)
    return grid ? (gripAt(grid, LINES, at.x, at.y, isFinger ? FINGER_PX / css : 0) ?? gripAt(grid, ADDS, at.x, at.y, PLUS_REACH)) : null
  }
  const hover = async (event: PointerEvent) => {
    const at = spot(event)
    if (readOnly || event.buttons !== 0) return
    if (!at) return setOver(null)
    if (!known(at.page)) await ask(at.page)
    const [grip, grid] = [find(at, false), known(at.page)]
    setOver((before) => (!grip || !grid ? null : before?.grip === grip ? before : { page: at.page, grip, grid }))
  }
  const press = (event: PointerEvent): boolean => {
    const at = spot(event)
    const grip = !readOnly && at && event.button === 0 ? find(at, event.pointerType === 'touch') : null
    const grid = at && known(at.page)
    if (!grip || !grid || !at) return false
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    const name = `${at.page}:${grip.slice(4).join()}`
    const count = last.current?.grip === name && event.timeStamp - last.current.at < AGAIN_MS ? 2 : 1
    last.current = { at: event.timeStamp, grip: name }
    setDrag({ page: at.page, grip, grid, from: at, count, isAlone: event.shiftKey, dx: 0, dy: 0 })
    return true
  }
  const move = (event: PointerEvent): boolean => {
    if (!drag) return false
    const at = spot(event)
    if (at?.page === drag.page) setDrag({ ...drag, isAlone: event.shiftKey, dx: at.x - drag.from.x, dy: at.y - drag.from.y })
    return true
  }
  const drop = async ({ page, grip, from, count, isAlone, dx, dy }: Drag, ctrl: boolean) => {
    const grid = await ask(page)
    const now = sameGrip(grid, grip)
    if (!now) return
    const plus = plusAt(grid, now)
    if (plus && Math.hypot(dx, dy) * css > FINGER_PX) return
    if (plus) return session.run('table.insertAt', { page, x: plus.x, y: plus.y })
    const [x, y] = startOf(grid, now, from.y, from.x)
    if (count === 2 && now[4] === 'column') return session.run('table.fitColumn', { page, x, y })
    const isMoved = Math.abs(now[4] === 'column' ? dx : dy) * css >= STARTS_PX
    if (isMoved) await session.run('table.resizeDrag', { page, x, y, toX: x + dx, toY: y + dy, shift: isAlone, ctrl })
  }
  const release = (event: PointerEvent): boolean => {
    if (!drag) return false
    void drop(drag, event.ctrlKey).finally(() => setDrag(null))
    return true
  }
  const held = drag ?? over
  const plus = held && plusAt(held.grid, held.grip)
  const stroke: Stroke | null = plus?.line ?? (drag && strokeAt(drag.grid, drag.grip, drag.dx, drag.dy, drag.isAlone))
  return { hover, press, move, release, cancel: () => setDrag(null), cursor: CURSORS[held?.grip[4] ?? 'whole'], stroke, plus, page: held?.page ?? 0 }
}
