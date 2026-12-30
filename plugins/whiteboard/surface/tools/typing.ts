import { meets, type Point, type Rect } from '../model/geometry.ts'
import { freshId, isBoxed, round, type Patch, type Thing } from '../model/thing.ts'
import type { Desk, Press } from './desk.ts'
import { placing, strung } from './drawing.ts'
import { GAP, grow } from './joining.ts'
import { made, NOTE } from './style.ts'

const BESIDE = 32
const MOST_RINGS = 8
const STEP = 10
const LEAST = 20

type Way = { readonly x: -1 | 0 | 1; readonly y: -1 | 0 | 1 }

const isPlaced = (tool: string): tool is 'note' | 'shape' | 'text' | 'frame' => ['note', 'shape', 'text', 'frame'].includes(tool)

const AROUND: readonly (readonly [number, number])[] = Array.from({ length: MOST_RINGS * 2 + 1 }, (_, row) => Array.from({ length: MOST_RINGS * 2 + 1 }, (_one, column) => [column - MOST_RINGS, row - MOST_RINGS] as const))
  .flat()
  .sort(([ax, ay], [bx, by]) => Math.hypot(ax, ay) - Math.hypot(bx, by))

export function free(middle: Point, taken: readonly Rect[], { w, h }: { readonly w: number; readonly h: number }): Point {
  const found = AROUND.map(([x, y]) => ({ x: middle.x + (x * w) / 2, y: middle.y + (y * h) / 2 })).find((at) => !taken.some((rect) => meets(rect, { x: at.x - w / 2, y: at.y - h / 2, w, h })))
  return found ?? { x: middle.x + BESIDE, y: middle.y + BESIDE }
}

export function placeHere(desk: Desk): boolean {
  const { tool, writes } = desk.editor.state
  if (!writes || !isPlaced(tool)) return false
  const { board, stage } = desk.editor
  const taken = tool === 'frame' ? [] : board.all().filter(({ kind }) => kind !== 'frame').map((thing) => stage.bounds(thing))
  const at = free(desk.editor.middle(), taken, { w: NOTE + BESIDE, h: NOTE + BESIDE })
  const press: Press = { at, screen: at, shift: false, mod: false, alt: false, isTouch: false }
  placing(desk, press, tool).end(press)
  return true
}

export function joinTowards(desk: Desk, { x, y }: Way): void {
  const { editor } = desk
  const [from, more] = editor.chosen
  if (!from || more || !isBoxed(from) || from.kind === 'frame' || !editor.state.writes) return
  const beside: Rect = { x: from.x + x * (from.w + GAP), y: from.y + y * (from.h + GAP), w: from.w, h: from.h }
  const there = editor.board.all().findLast((thing) => thing.id !== from.id && isBoxed(thing) && thing.kind !== 'frame' && meets(editor.stage.bounds(thing), beside))
  if (!there) return grow(desk, from, { x, y })
  const [start, end] = [{ id: from.id, fx: (x + 1) / 2, fy: (y + 1) / 2 }, { id: there.id, fx: (1 - x) / 2, fy: (1 - y) / 2 }]
  const spot = ({ x: left, y: top, w, h }: Thing, { fx, fy }: { fx: number; fy: number }): Point => ({ x: left + w * fx, y: top + h * fy })
  editor.add([made('line', editor.state.looks.line, { ...strung([spot(from, start), spot(there, end)]), id: freshId(), by: editor.me, start, end, frame: from.frame })], false)
  editor.choose([there.id])
  editor.reveal([there])
}

export function resized(things: readonly Thing[], { x, y }: Way): (readonly [string, Patch])[] {
  return things
    .filter((thing) => isBoxed(thing) && !thing.locked)
    .map((thing) => {
      const { id, w, h, kind } = thing
      const by = (x === 0 ? y : x) * STEP
      if (kind === 'note' || kind === 'picture') {
        const scale = Math.max(LEAST / Math.min(w, h), (w + by) / w)
        return [id, { w: round(w * scale), h: round(h * scale) }] as const
      }
      return [id, { ...(x === 0 ? {} : { w: Math.max(LEAST, round(w + by)), ...(kind === 'text' ? { fixed: true } : {}) }), ...(y === 0 || kind === 'text' ? {} : { h: Math.max(LEAST, round(h + by)) }) }] as const
    })
}
