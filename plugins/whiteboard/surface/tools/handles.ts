import { keepsShape, type Handle } from '../model/arrange.ts'
import { centre, corners, joints, turned, type Point, type Rect } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import { toScreen, type View } from '../draw/view.ts'
import type { Editor } from './editor.ts'

export type Grip =
  | { readonly kind: 'size'; readonly handle: Handle }
  | { readonly kind: 'turn' }
  | { readonly kind: 'joint'; readonly at: number }
  | { readonly kind: 'bend'; readonly at: number }
  | { readonly kind: 'grow'; readonly side: Handle }
export type Placed = { readonly grip: Grip; readonly at: Point }
export type Frame = { readonly rect: Rect; readonly angle: number; readonly grips: readonly Placed[]; readonly line: boolean }

const TURN_AWAY = 26
const GROW_AWAY = 22
const LEAST_SIDE = 28
const CORNERS: readonly Handle[] = [{ x: -1, y: -1 }, { x: 1, y: -1 }, { x: 1, y: 1 }, { x: -1, y: 1 }]
const SIDES: readonly Handle[] = [{ x: 0, y: -1 }, { x: 1, y: 0 }, { x: 0, y: 1 }, { x: -1, y: 0 }]

function lineGrips(line: Thing, editor: Editor, view: View): Placed[] {
  const points = joints(line, editor.stage.find).map((point) => toScreen(point, view))
  const ends = points.map((at, nth): Placed => ({ grip: { kind: 'joint', at: nth }, at }))
  if (line.route === 'elbow') return ends
  const bends = points.slice(1).flatMap((point, nth): Placed[] => {
    const before = points[nth] ?? point
    return Math.hypot(point.x - before.x, point.y - before.y) < 50 ? [] : [{ grip: { kind: 'bend', at: nth + 1 }, at: { x: (point.x + before.x) / 2, y: (point.y + before.y) / 2 } }]
  })
  return [...bends, ...ends]
}

export function frameOf(editor: Editor, isTouch: boolean): Frame | null {
  const { view, editing, writes } = editor.state
  const things = editor.chosen.map((thing) => editor.stage.find(thing.id) ?? thing)
  const [first] = things
  if (!first) return null
  const isAlone = things.length === 1
  const isFixed = !writes || editing !== null || things.every(({ locked }) => locked)
  if (isAlone && first.kind === 'line') return { rect: editor.stage.bounds(first), angle: 0, line: true, grips: isFixed ? [] : lineGrips(first, editor, view) }
  const rect = isAlone && first.kind !== 'pen' ? first : editor.rectOf(things)
  const angle = isAlone && first.kind !== 'pen' ? first.angle : 0
  if (isFixed) return { rect, angle, line: false, grips: [] }
  const box = { ...toScreen(rect, view), w: rect.w * view.zoom, h: rect.h * view.zoom }
  const place = ({ x, y }: Handle, away = 0): Point => turned({ x: box.x + (box.w * (x + 1)) / 2 + x * away, y: box.y + (box.h * (y + 1)) / 2 + y * away }, centre(box), angle)
  const hasSides = !things.some(keepsShape)
  const sides = SIDES.filter(({ x }) => hasSides && (x === 0 ? box.w : box.h) > LEAST_SIDE && !(isAlone && first.kind === 'text' && x === 0))
  const grips: Placed[] = [...CORNERS, ...sides].map((handle) => ({ grip: { kind: 'size', handle }, at: place(handle) }))
  const canGrow = isAlone && !isTouch && (first.kind === 'note' || first.kind === 'shape')
  if (canGrow) grips.push(...SIDES.map((side): Placed => ({ grip: { kind: 'grow', side }, at: place(side, GROW_AWAY) })))
  grips.push({ grip: { kind: 'turn' }, at: place({ x: 0, y: -1 }, canGrow ? GROW_AWAY + TURN_AWAY : TURN_AWAY) })
  return { rect, angle, line: false, grips }
}

export function gripAt(frame: Frame | null, point: Point, reach: number): Grip | null {
  const near = frame?.grips.map((placed) => ({ ...placed, far: Math.hypot(placed.at.x - point.x, placed.at.y - point.y) })).filter(({ far }) => far <= reach)
  return near?.sort((first, second) => first.far - second.far)[0]?.grip ?? null
}

const ARROWS = ['ns-resize', 'nesw-resize', 'ew-resize', 'nwse-resize']

export function cursorOf(grip: Grip, angle: number): string {
  if (grip.kind === 'turn') return 'grab'
  if (grip.kind === 'grow') return 'pointer'
  if (grip.kind !== 'size') return 'move'
  const { x, y } = grip.handle
  const way = Math.atan2(x, -y) + angle
  return ARROWS[((Math.round(way / (Math.PI / 4)) % 4) + 4) % 4] ?? 'move'
}

export const boxCorners = (frame: Frame, view: View): readonly Point[] => corners(frame.rect).map((point) => toScreen(turned(point, centre(frame.rect), frame.angle), view))
