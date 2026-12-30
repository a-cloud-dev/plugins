import { inside, joints, outline, turned, centre, type Point } from '../model/geometry.ts'
import type { Handle } from '../model/arrange.ts'
import { freshId, isBoxed, round, type Bind, type Patch, type Thing } from '../model/thing.ts'
import { clear, type Desk, type Gesture, type Press } from './desk.ts'
import { strung } from './drawing.ts'
import { made } from './style.ts'

const EDGE = 14
export const GAP = 80

function side(value: number, reach: number): number | null {
  if (value < reach) return 0
  return value > 1 - reach ? 1 : null
}

const middled = (value: number): number => (Math.abs(value - 0.5) < 0.15 ? 0.5 : Math.min(1, Math.max(0, Math.round(value * 1000) / 1000)))

export function bindAt(desk: Desk, at: Point, except: string | null): Bind | null {
  const { editor } = desk
  const slack = EDGE / editor.stage.view.zoom
  const thing = editor.board.all().findLast((one) => {
    if (!isBoxed(one) || one.kind === 'frame' || one.id === except) return false
    const flat = turned(at, centre(one), -one.angle)
    return (flat.x >= one.x - slack && flat.y >= one.y - slack && flat.x <= one.x + one.w + slack && flat.y <= one.y + one.h + slack) || inside(flat, outline(one))
  })
  if (!thing) return null
  const flat = turned(at, centre(thing), -thing.angle)
  const [fx, fy] = [(flat.x - thing.x) / Math.max(1, thing.w), (flat.y - thing.y) / Math.max(1, thing.h)]
  const [left, top] = [side(fx, Math.min(0.2, slack / Math.max(1, thing.w))), side(fy, Math.min(0.2, slack / Math.max(1, thing.h)))]
  if (left !== null) return { id: thing.id, fx: left, fy: middled(fy) }
  if (top !== null) return { id: thing.id, fx: middled(fx), fy: top }
  return { id: thing.id, fx: 0.5, fy: 0.5 }
}

const other = (bind: Bind | null, held: Bind | null): Bind | null => (bind && held && bind.id === held.id ? null : bind)

export function joining(desk: Desk, start: Press, from: Bind | null = null): Gesture {
  const { editor } = desk
  const id = freshId()
  const begin = from ?? (start.mod ? null : bindAt(desk, start.at, null))
  let line: Thing | null = null
  return {
    move: ({ at, mod, shift }) => {
      const end = mod ? null : other(bindAt(desk, at, null), begin)
      const flat = shift && !end ? squared(start.at, at) : at
      line = made('line', editor.state.looks.line, { ...strung([start.at, flat]), id, by: editor.me, start: begin, end })
      desk.marks.target = end?.id ?? null
      desk.preview([line])
    },
    end: () => {
      if (line && Math.hypot(line.w, line.h) * editor.stage.view.zoom > 8) {
        editor.add([{ ...line, frame: editor.frameAt(line) }])
        editor.used()
      }
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}

function squared(from: Point, to: Point): Point {
  const step = Math.PI / 4
  const angle = Math.round(Math.atan2(to.y - from.y, to.x - from.x) / step) * step
  const long = Math.hypot(to.x - from.x, to.y - from.y)
  return { x: from.x + Math.cos(angle) * long, y: from.y + Math.sin(angle) * long }
}

export function bending(desk: Desk, line: Thing, at: number, isNew: boolean): Gesture {
  const { editor } = desk
  const before = joints(line, editor.stage.find)
  let patch: Patch = {}
  return {
    move: ({ at: point, mod, shift }) => {
      const points = isNew ? before.toSpliced(at, 0, point) : before.with(at, point)
      const [isFirst, isLast] = [!isNew && at === 0, !isNew && at === before.length - 1]
      const from = isFirst ? before[1] : isLast ? before.at(-2) : undefined
      const bind = (isFirst || isLast) && !mod ? other(bindAt(desk, point, null), isFirst ? line.end : line.start) : null
      if (shift && from && !bind) points[at] = squared(from, point)
      patch = { ...strung(points), ...(isFirst ? { start: bind } : {}), ...(isLast ? { end: bind } : {}) }
      desk.marks.target = bind?.id ?? null
      desk.preview([{ ...line, ...patch }])
    },
    end: () => {
      editor.patch([[line.id, patch]])
      clear(desk)
    },
    cancel: () => clear(desk),
  }
}

export function grow(desk: Desk, from: Thing, { x, y }: Handle): void {
  const { editor } = desk
  const next: Thing = { ...from, id: freshId(), text: '', by: editor.me, x: round(from.x + x * (from.w + GAP)), y: round(from.y + y * (from.h + GAP)), groups: [], more: {} }
  const start = { id: from.id, fx: (x + 1) / 2, fy: (y + 1) / 2 }
  const end = { id: next.id, fx: (1 - x) / 2, fy: (1 - y) / 2 }
  const line = made('line', editor.state.looks.line, { ...strung([{ x: from.x + from.w * start.fx, y: from.y + from.h * start.fy }, { x: next.x + next.w * end.fx, y: next.y + next.h * end.fy }]), id: freshId(), by: editor.me, start, end, frame: from.frame })
  editor.add([next, line], false)
  editor.edit(next.id)
}
