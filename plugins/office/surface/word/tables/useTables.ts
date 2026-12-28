import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { cornerAt, gripAt, knobsAt, plusAt, sameGrip, startOf, strokeAt, type Grid, type Grip, type Kind, type Knob, type Plus, type Stroke } from './grips.ts'
import { useGrids } from './useGrids.ts'
import type { View, WordSession } from '../session.ts'

type Spot = { page: number; x: number; y: number }
type Over = { page: number; grid: Grid; grip: Grip | null; corner: Grip | null }
type Drag = { page: number; grip: Grip; grid: Grid; from: Spot; count: number; isAlone: boolean; dx: number; dy: number }
type Setting = { session: WordSession; drawn: string; caret: View['caret']; readOnly: boolean; css: number; spot: (event: PointerEvent) => Spot | null }

export type Marks = { page: number; stroke: Stroke | null; plus: Plus | null; corner: Grip | null; knobs: readonly Knob[] }

const RANKS: readonly (readonly [ReadonlySet<Kind>, reach: number])[] = [
  [new Set(['whole']), 0],
  [new Set(['column', 'row']), 0],
  [new Set(['addRow', 'addColumn']), 3],
  [new Set(['takeRow', 'takeColumn']), 0],
]
const CURSORS: Partial<Record<Kind, string>> = { whole: 'move', column: 'col-resize', row: 'row-resize', addRow: 'pointer', addColumn: 'pointer', takeRow: 'default', takeColumn: 'default' }
const TAKES: ReadonlySet<Kind> = new Set(['takeRow', 'takeColumn'])
const LEAVES_PX = 14
const STARTS_PX = 2
const AGAIN_MS = 450

function useTaking(session: WordSession) {
  const next = useRef<object | null>(null)
  const isBusy = useRef(false)
  return async (params: object) => {
    next.current = params
    if (isBusy.current) return
    isBusy.current = true
    while (next.current) {
      const now = next.current
      next.current = null
      await session.run('table.selectAt', { ...now })
    }
    isBusy.current = false
  }
}

function useKnobs(ask: (page: number) => Promise<Grid>, isFinger: boolean, caret: View['caret'], drawn: string): Marks | null {
  const [marks, setMarks] = useState<Marks | null>(null)
  useEffect(() => {
    if (!isFinger || !caret) return setMarks(null)
    const [page, x, top, height] = caret
    let isLeft = false
    void ask(page).then((grid) => isLeft || setMarks({ page, stroke: null, plus: null, corner: null, knobs: knobsAt(grid, x, top + height / 2) }))
    return () => void (isLeft = true)
  }, [isFinger, drawn, caret?.join()])
  return marks
}

export function useTables({ session, drawn, caret, readOnly, css, spot }: Setting) {
  const { ask, known } = useGrids(session, drawn)
  const [over, setOver] = useState<Over | null>(null)
  const [drag, setDrag] = useState<Drag | null>(null)
  const [isFinger, setFinger] = useState(false)
  const take = useTaking(session)
  const last = useRef<{ at: number; grip: string } | null>(null)
  const knobs = useKnobs(ask, isFinger && !readOnly, caret, drawn)
  useEffect(() => setOver(null), [drawn])
  const find = (grid: Grid, { x, y }: Spot): Grip | null => RANKS.reduce<Grip | null>((found, [kinds, reach]) => found ?? gripAt(grid, kinds, x, y, reach), null)
  const hover = async (event: PointerEvent) => {
    const at = spot(event)
    if (readOnly || event.buttons !== 0 || event.pointerType === 'touch') return
    if (!at) return setOver(null)
    if (!known(at.page)) await ask(at.page)
    const grid = known(at.page)
    if (!grid) return
    const [grip, corner] = [find(grid, at), cornerAt(grid, at.x, at.y)]
    setOver((before) => (!grip && !corner ? null : before?.grip === grip && before.corner === corner ? before : { page: at.page, grid, grip, corner }))
  }
  const grab = (event: PointerEvent, at: Spot, grid: Grid, grip: Grip) => {
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    const name = `${at.page}:${grip.slice(4).join()}`
    const count = last.current?.grip === name && event.timeStamp - last.current.at < AGAIN_MS ? 2 : 1
    last.current = { at: event.timeStamp, grip: name }
    setDrag({ page: at.page, grip, grid, from: at, count, isAlone: event.shiftKey, dx: 0, dy: 0 })
    if (TAKES.has(grip[4])) void take({ ...at, extend: event.shiftKey })
  }
  const press = (event: PointerEvent): boolean => {
    setFinger(event.pointerType === 'touch')
    const at = spot(event)
    const grid = at && known(at.page)
    const grip = !readOnly && grid && event.button === 0 && event.pointerType !== 'touch' ? find(grid, at) : null
    if (!grip || !grid) return false
    grab(event, at, grid, grip)
    return true
  }
  const hold = (event: PointerEvent, { grip }: Knob) => {
    const at = spot(event)
    const grid = knobs && known(knobs.page)
    event.stopPropagation()
    if (at && grid) grab(event, at, grid, grip)
  }
  const move = (event: PointerEvent): boolean => {
    if (!drag) return false
    const at = spot(event)
    if (at?.page !== drag.page) return true
    setDrag({ ...drag, isAlone: event.shiftKey, dx: at.x - drag.from.x, dy: at.y - drag.from.y })
    if (TAKES.has(drag.grip[4])) void take({ ...drag.from, toX: at.x, toY: at.y })
    return true
  }
  const drop = async ({ page, grip, from, count, isAlone, dx, dy }: Drag, ctrl: boolean) => {
    if (TAKES.has(grip[4])) return
    const grid = await ask(page)
    const now = sameGrip(grid, grip)
    if (!now) return
    const plus = plusAt(grid, now)
    if (plus && Math.hypot(dx, dy) * css > LEAVES_PX) return
    if (plus) return session.run('table.insertAt', { page, x: plus.x, y: plus.y })
    const [x, y] = startOf(grid, now, from.y, from.x)
    const [toX, toY] = [x + dx, y + dy]
    if (now[4] === 'whole') return isFinger || Math.hypot(dx, dy) * css < STARTS_PX ? session.run('table.selectAt', { page, x, y }) : session.run('table.moveDrag', { page, x, y, toX, toY })
    if (count === 2 && now[4] === 'column') return session.run('table.fitColumn', { page, x, y })
    const isMoved = Math.abs(now[4] === 'column' ? dx : dy) * css >= STARTS_PX
    if (isMoved) await session.run('table.resizeDrag', { page, x, y, toX, toY, shift: isAlone, ctrl })
  }
  const release = (event: PointerEvent): boolean => {
    if (!drag) return false
    void drop(drag, event.ctrlKey).finally(() => setDrag(null))
    return true
  }
  const held = drag ?? over
  const plus = held?.grip ? plusAt(held.grid, held.grip) : null
  const isStill = drag?.grip[4] === 'whole' && (isFinger || Math.hypot(drag.dx, drag.dy) * css < STARTS_PX)
  const stroke = plus?.line ?? (drag && !isStill ? strokeAt(drag.grid, drag.grip, drag.dx, drag.dy, drag.isAlone) : null)
  const marks: Marks = { page: held?.page ?? knobs?.page ?? 0, stroke, plus: drag && isFinger ? null : plus, corner: drag ? null : (over?.corner ?? null), knobs: knobs?.knobs ?? [] }
  return { hover, press, hold, move, release, cancel: () => setDrag(null), cursor: held?.grip ? CURSORS[held.grip[4]] : undefined, marks }
}
