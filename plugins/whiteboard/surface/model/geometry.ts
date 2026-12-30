import type { Bind, Thing } from './thing.ts'

export type Point = { readonly x: number; readonly y: number }
export type Rect = { readonly x: number; readonly y: number; readonly w: number; readonly h: number }
export type Find = (id: string) => Thing | undefined

const CURVE_STEPS = 20
const GAP = 4

export const centre = ({ x, y, w, h }: Rect): Point => ({ x: x + w / 2, y: y + h / 2 })

export function turned({ x, y }: Point, about: Point, angle: number): Point {
  if (angle === 0) return { x, y }
  const [cos, sin] = [Math.cos(angle), Math.sin(angle)]
  const [dx, dy] = [x - about.x, y - about.y]
  return { x: about.x + dx * cos - dy * sin, y: about.y + dx * sin + dy * cos }
}

export const corners = ({ x, y, w, h }: Rect): readonly Point[] => [{ x, y }, { x: x + w, y }, { x: x + w, y: y + h }, { x, y: y + h }]

export function around(points: readonly Point[]): Rect {
  if (points.length === 0) return { x: 0, y: 0, w: 0, h: 0 }
  let [left, top, right, bottom] = [Infinity, Infinity, -Infinity, -Infinity]
  for (const { x, y } of points) {
    left = Math.min(left, x)
    top = Math.min(top, y)
    right = Math.max(right, x)
    bottom = Math.max(bottom, y)
  }
  return { x: left, y: top, w: right - left, h: bottom - top }
}

export const united = (rects: readonly Rect[]): Rect => around(rects.flatMap(({ x, y, w, h }) => [{ x, y }, { x: x + w, y: y + h }]))

export const grown = ({ x, y, w, h }: Rect, by: number): Rect => ({ x: x - by, y: y - by, w: w + by * 2, h: h + by * 2 })

export const meets = (first: Rect, second: Rect): boolean => first.x <= second.x + second.w && second.x <= first.x + first.w && first.y <= second.y + second.h && second.y <= first.y + first.h

export const contains = (outer: Rect, inner: Rect): boolean => inner.x >= outer.x && inner.y >= outer.y && inner.x + inner.w <= outer.x + outer.w && inner.y + inner.h <= outer.y + outer.h

export const pairs = (flat: readonly number[], x = 0, y = 0): Point[] => Array.from({ length: Math.floor(flat.length / 2) }, (_, at) => ({ x: x + (flat[at * 2] ?? 0), y: y + (flat[at * 2 + 1] ?? 0) }))

const FORM_POINTS: Partial<Record<Thing['form'], readonly number[]>> = {
  diamond: [0.5, 0, 1, 0.5, 0.5, 1, 0, 0.5],
  triangle: [0.5, 0, 1, 1, 0, 1],
  hexagon: [0.25, 0, 0.75, 0, 1, 0.5, 0.75, 1, 0.25, 1, 0, 0.5],
  slant: [0.2, 0, 1, 0, 0.8, 1, 0, 1],
  star: [0.5, 0, 0.62, 0.36, 1, 0.38, 0.7, 0.61, 0.81, 1, 0.5, 0.77, 0.19, 1, 0.3, 0.61, 0, 0.38, 0.38, 0.36],
}

export function outline(thing: Thing): readonly Point[] {
  const { x, y, w, h, form, kind } = thing
  const flat = kind === 'shape' ? FORM_POINTS[form] : undefined
  if (flat) return pairs(flat).map((point) => ({ x: x + point.x * w, y: y + point.y * h }))
  if (kind !== 'shape' || form !== 'oval') return corners(thing)
  return Array.from({ length: 32 }, (_, at) => ({ x: x + (w / 2) * (1 + Math.cos((at * Math.PI) / 16)), y: y + (h / 2) * (1 + Math.sin((at * Math.PI) / 16)) }))
}

function crossing(from: Point, to: Point, first: Point, second: Point): number | null {
  const [ax, ay, bx, by] = [to.x - from.x, to.y - from.y, second.x - first.x, second.y - first.y]
  const below = ax * by - ay * bx
  if (Math.abs(below) < 1e-9) return null
  const along = ((first.x - from.x) * by - (first.y - from.y) * bx) / below
  const across = ((first.x - from.x) * ay - (first.y - from.y) * ax) / below
  return along >= 0 && along <= 1 && across >= 0 && across <= 1 ? along : null
}

export const isLoose = ({ fx, fy }: Bind): boolean => fx > 0.2 && fx < 0.8 && fy > 0.2 && fy < 0.8

function spot(thing: Thing, { fx, fy }: Bind): Point {
  return turned({ x: thing.x + fx * thing.w, y: thing.y + fy * thing.h }, centre(thing), thing.angle)
}

function edge(thing: Thing, towards: Point): Point {
  const middle = centre(thing)
  const shape = outline(thing).map((point) => turned(point, middle, thing.angle))
  const hits = shape.flatMap((point, at) => crossing(middle, towards, point, shape[(at + 1) % shape.length] ?? point) ?? [])
  const along = Math.max(0, ...hits)
  const length = Math.hypot(towards.x - middle.x, towards.y - middle.y) || 1
  const reach = Math.min(1, along + GAP / length)
  return { x: middle.x + (towards.x - middle.x) * reach, y: middle.y + (towards.y - middle.y) * reach }
}

export function joints(line: Thing, find: Find): Point[] {
  const points = pairs(line.points, line.x, line.y)
  const from = line.start && find(line.start.id)
  const to = line.end && find(line.end.id)
  const last = points.length - 1
  if (last < 1) return points
  if (from && line.start) points[0] = spot(from, line.start)
  if (to && line.end) points[last] = spot(to, line.end)
  const [first, second, before, end] = [points[0], points[1], points[last - 1], points[last]]
  if (from && line.start && isLoose(line.start) && second) points[0] = edge(from, last === 1 && end ? end : second)
  if (to && line.end && isLoose(line.end) && before) points[last] = edge(to, last === 1 && first ? first : before)
  return points
}

const bezier = (a: number, b: number, c: number, d: number, t: number): number => (1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t * t * c + t ** 3 * d

function curve(a: Point, b: Point, c: Point, d: Point): Point[] {
  return Array.from({ length: CURVE_STEPS }, (_, at) => ({ x: bezier(a.x, b.x, c.x, d.x, (at + 1) / CURVE_STEPS), y: bezier(a.y, b.y, c.y, d.y, (at + 1) / CURVE_STEPS) }))
}

function bent(points: readonly Point[]): Point[] {
  const [first, last] = [points[0], points.at(-1)]
  if (!first || !last) return []
  if (points.length === 2) {
    const isWide = Math.abs(last.x - first.x) >= Math.abs(last.y - first.y)
    const middle = centre(around([first, last]))
    return [first, ...(isWide ? curve(first, { x: middle.x, y: first.y }, { x: middle.x, y: last.y }, last) : curve(first, { x: first.x, y: middle.y }, { x: last.x, y: middle.y }, last))]
  }
  const all = [first]
  for (let at = 0; at < points.length - 1; at += 1) {
    const [a, b] = [points[at] ?? first, points[at + 1] ?? last]
    const [before, next] = [points[at - 1] ?? a, points[at + 2] ?? b]
    all.push(...curve(a, { x: a.x + (b.x - before.x) / 6, y: a.y + (b.y - before.y) / 6 }, { x: b.x - (next.x - a.x) / 6, y: b.y - (next.y - a.y) / 6 }, b))
  }
  return all
}

function squared(points: readonly Point[]): Point[] {
  return points.flatMap((point, at) => {
    const next = points[at + 1]
    if (!next) return [point]
    const middle = centre(around([point, next]))
    const isWide = Math.abs(next.x - point.x) >= Math.abs(next.y - point.y)
    return isWide ? [point, { x: middle.x, y: point.y }, { x: middle.x, y: next.y }] : [point, { x: point.x, y: middle.y }, { x: next.x, y: middle.y }]
  })
}

export function path(line: Thing, find: Find): readonly Point[] {
  const points = joints(line, find)
  if (line.route === 'curved') return bent(points)
  return line.route === 'elbow' ? squared(points) : points
}

export function bounds(thing: Thing, find: Find): Rect {
  if (thing.kind === 'line') return grown(around(path(thing, find)), thing.width / 2)
  if (thing.kind === 'pen') return grown(around(pairs(thing.points, thing.x, thing.y)), thing.width / 2)
  if (thing.angle === 0) return thing
  const middle = centre(thing)
  return around(corners(thing).map((point) => turned(point, middle, thing.angle)))
}

export function away(point: Point, first: Point, second: Point): number {
  const [dx, dy] = [second.x - first.x, second.y - first.y]
  const long = dx * dx + dy * dy
  const along = long === 0 ? 0 : Math.max(0, Math.min(1, ((point.x - first.x) * dx + (point.y - first.y) * dy) / long))
  return Math.hypot(point.x - first.x - along * dx, point.y - first.y - along * dy)
}

export function inside(point: Point, shape: readonly Point[]): boolean {
  let isIn = false
  shape.forEach((a, at) => {
    const b = shape[(at + 1) % shape.length] ?? a
    if (a.y > point.y !== b.y > point.y && point.x < ((b.x - a.x) * (point.y - a.y)) / (b.y - a.y) + a.x) isIn = !isIn
  })
  return isIn
}

const near = (point: Point, points: readonly Point[], reach: number): boolean => points.some((one, at) => away(point, one, points[at + 1] ?? one) <= reach)

export function hits(thing: Thing, point: Point, slack: number, find: Find): boolean {
  const reach = slack + thing.width / 2
  if (thing.kind === 'line') return near(point, path(thing, find), reach)
  if (thing.kind === 'pen') return near(point, pairs(thing.points, thing.x, thing.y), reach)
  const flat = turned(point, centre(thing), -thing.angle)
  if (!meets(grown(thing, slack), { ...flat, w: 0, h: 0 })) return false
  const shape = outline(thing)
  const isHollow = thing.kind === 'frame' || (thing.kind === 'shape' && thing.fill === 'transparent' && thing.text === '')
  return near(flat, [...shape, shape[0] ?? flat], reach) || (!isHollow && inside(flat, shape))
}
