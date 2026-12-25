import type { Speak } from '../core/words.ts'
import type { Frame, Host } from './host.ts'
import { habitOf, keepHabit } from './habits.ts'
import type { Point, Spot, Tool } from './model.ts'

export type Extent = 'distance' | 'perimeter' | 'area'
export type Units = 'mm' | 'cm' | 'm' | 'km' | 'in' | 'ft'
export type Plan = { ratio: number; unit: Units; places: number; snap: boolean }
export type Path = { page: number; points: readonly Point[]; at: Point | null; jumped: boolean }

export const MEASURES: ReadonlySet<Tool> = new Set<Tool>(['distance', 'perimeter', 'area', 'gauge'])
export const LEAST_POINTS: Partial<Record<Tool, number>> = { distance: 2, gauge: 2, perimeter: 2, area: 3 }
export const RATIOS = [1, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000]
export const UNITS: Record<Units, number> = { mm: 1, cm: 10, m: 1000, km: 1_000_000, in: 25.4, ft: 304.8 }
export const FIRST_PLAN: Plan = { ratio: 1, unit: 'cm', places: 2, snap: true }

const MM = 25.4 / 72
const SAME = 3
const REACH = 8
const LARGEST = 1e9

export const planOf = ({ habits }: Pick<Frame, 'habits'>): Plan => {
  const plan = habitOf(habits.measure, FIRST_PLAN)
  return { ...plan, ratio: plan.ratio > 0 && plan.ratio <= LARGEST ? plan.ratio : 1, unit: plan.unit in UNITS ? plan.unit : 'cm', places: Math.min(4, Math.max(0, Math.round(plan.places))) }
}

export const keepPlan = (host: Host, part: Partial<Plan>): void => keepHabit(host, 'measure', JSON.stringify({ ...planOf(host.frame.get()), ...part }))

const apart = (a: Point, b: Point): number => Math.hypot(a[0] - b[0], a[1] - b[1])

export function lengthOf(points: readonly Point[], closed = false): number {
  const steps = points.slice(1).reduce((sum, point, at) => sum + apart(points[at] ?? point, point), 0)
  const [first, last] = [points[0], points.at(-1)]
  return (steps + (closed && first && last ? apart(first, last) : 0)) * MM
}

export function areaOf(points: readonly Point[]): number {
  const twice = points.reduce((sum, [x, y], at) => {
    const [a, b] = points[(at + 1) % points.length] ?? [x, y]
    return sum + x * b - a * y
  }, 0)
  return (Math.abs(twice) / 2) * MM * MM
}

export function readingOf(tool: Tool, points: readonly Point[], { ratio, unit, places }: Plan, say: Speak): string {
  const by = ratio / UNITS[unit]
  const value = tool === 'area' ? areaOf(points) * by * by : lengthOf(points) * by
  const number = new Intl.NumberFormat(say(['en', 'de']), { minimumFractionDigits: places, maximumFractionDigits: places }).format(value)
  return `${number} ${unit}${tool === 'area' ? '²' : ''}`
}

export const ratioOf = (paper: number, real: number, unit: Units): number => (paper > 0 && real > 0 ? Number(((real * UNITS[unit]) / paper).toPrecision(8)) : 0)

export type Told = { real: number; unit: string } | null

export function ownPlan(told: Told, plan: Plan): Pick<Plan, 'ratio' | 'unit'> | null {
  if (!told || !(told.unit in UNITS)) return null
  const unit = told.unit as Units
  const ratio = Number((told.real * UNITS[unit]).toPrecision(6))
  return ratio > 0 && (ratio !== plan.ratio || unit !== plan.unit) ? { ratio, unit } : null
}

export function straightened(from: Point, to: Point): Point {
  const far = apart(from, to)
  const turn = Math.round(Math.atan2(to[1] - from[1], to[0] - from[0]) / (Math.PI / 4)) * (Math.PI / 4)
  const along = far * Math.cos(Math.atan2(to[1] - from[1], to[0] - from[0]) - turn)
  return [from[0] + along * Math.cos(turn), from[1] + along * Math.sin(turn)]
}

export function isDone(tool: Tool, points: readonly Point[], next: Point): boolean {
  if (points.length < (LEAST_POINTS[tool] ?? 2)) return false
  const [first, last] = [points[0], points.at(-1)]
  return (last !== undefined && apart(last, next) < SAME) || (tool === 'area' && first !== undefined && apart(first, next) < SAME)
}

async function aimed(host: Host, { page, x, y }: Spot, straight: boolean): Promise<{ at: Point; jumped: boolean }> {
  const { frame, session } = host
  const { path, zoom } = frame.get()
  const last = path?.page === page ? path.points.at(-1) : undefined
  if (straight && last) return { at: straightened(last, [x, y]), jumped: false }
  if (!planOf(frame.get()).snap) return { at: [x, y], jumped: false }
  const found = await session.ask<{ at: Point }>({ ask: 'snap', page, at: [x, y], reach: REACH / zoom })
  return found ? { at: found.at, jumped: true } : { at: [x, y], jumped: false }
}

type Aim = { spot: Spot; straight: boolean }
const waiting = new WeakMap<Host, { next: Aim | null }>()

export async function hover(host: Host, spot: Spot, straight: boolean): Promise<void> {
  const held = waiting.get(host)
  if (held) return void (held.next = { spot, straight })
  const line: { next: Aim | null } = { next: { spot, straight } }
  waiting.set(host, line)
  while (line.next) {
    const { spot: to, straight: only } = line.next
    line.next = null
    const { at, jumped } = await aimed(host, to, only)
    const { path, tool } = host.frame.get()
    if (!MEASURES.has(tool)) break
    if (path && path.points.length > 0 && path.page !== to.page) continue
    host.frame.set({ path: { page: to.page, points: path?.points ?? [], at, jumped } })
  }
  waiting.delete(host)
}

export async function endPath(host: Host, say: Speak): Promise<void> {
  const { frame, session } = host
  const { path, tool, looks } = frame.get()
  if (!path || path.points.length < (LEAST_POINTS[tool] ?? 2)) return
  const { page, points } = path
  if (tool === 'gauge') return frame.set({ path: { ...path, at: null }, dialog: 'gauge' })
  frame.set({ path: null })
  const { ratio, unit, places } = planOf(frame.get())
  const gauge = { paper: 1, real: ratio / UNITS[unit], unit, places, comma: say(['.', ',']) === ',' }
  await session.act({ on: 'comment', do: 'measure', page, extent: tool, points, gauge, look: looks.measure })
}

export async function setPoint(host: Host, spot: Spot, straight: boolean, say: Speak): Promise<void> {
  const { at } = await aimed(host, spot, straight)
  const { path, tool } = host.frame.get()
  const points = path?.points ?? []
  if (path && points.length > 0 && path.page !== spot.page) return
  if (isDone(tool, points, at)) return endPath(host, say)
  if (points.some((point, index) => index === points.length - 1 && apart(point, at) < SAME)) return
  host.frame.set({ path: { page: spot.page, points: [...points, at], at, jumped: false } })
  if ((tool === 'distance' || tool === 'gauge') && points.length === 1) await endPath(host, say)
}

export function backOne(host: Host): boolean {
  const { path } = host.frame.get()
  if (!path || path.points.length === 0) return false
  host.frame.set({ path: { ...path, points: path.points.slice(0, -1) } })
  return true
}
