import { bounds, centre, turned, united, type Find, type Point, type Rect } from './geometry.ts'
import { round, type Patch, type Thing } from './thing.ts'

export type Patches = Map<string, Patch>
export type Side = 'left' | 'middle' | 'right' | 'top' | 'centre' | 'bottom'
export type Handle = { readonly x: -1 | 0 | 1; readonly y: -1 | 0 | 1 }
const SPACE = 24

export function unitsOf(things: readonly Thing[], find: Find): { readonly things: readonly Thing[]; readonly rect: Rect }[] {
  const units = new Map<string, Thing[]>()
  for (const thing of things) {
    const key = thing.groups.at(-1) ?? thing.id
    units.set(key, [...(units.get(key) ?? []), thing])
  }
  return [...units.values()].map((unit) => ({ things: unit, rect: united(unit.map((thing) => bounds(thing, find))) }))
}

export function shifted(things: readonly Thing[], dx: number, dy: number): Patches {
  return new Map(things.map((thing) => [thing.id, { x: round(thing.x + dx), y: round(thing.y + dy) }]))
}

const merged = (all: readonly Patches[]): Patches => new Map(all.flatMap((patches) => [...patches]))

export function aligned(things: readonly Thing[], side: Side, find: Find): Patches {
  const units = unitsOf(things, find)
  const all = united(units.map(({ rect }) => rect))
  const offset = (rect: Rect): Point => {
    if (side === 'left') return { x: all.x - rect.x, y: 0 }
    if (side === 'right') return { x: all.x + all.w - rect.x - rect.w, y: 0 }
    if (side === 'middle') return { x: all.x + all.w / 2 - rect.x - rect.w / 2, y: 0 }
    if (side === 'top') return { x: 0, y: all.y - rect.y }
    if (side === 'bottom') return { x: 0, y: all.y + all.h - rect.y - rect.h }
    return { x: 0, y: all.y + all.h / 2 - rect.y - rect.h / 2 }
  }
  return merged(units.map(({ things: unit, rect }) => shifted(unit, offset(rect).x, offset(rect).y)))
}

export function spread(things: readonly Thing[], isWide: boolean, find: Find): Patches {
  const units = unitsOf(things, find).sort((first, second) => (isWide ? first.rect.x - second.rect.x : first.rect.y - second.rect.y))
  const all = united(units.map(({ rect }) => rect))
  const used = units.reduce((sum, { rect }) => sum + (isWide ? rect.w : rect.h), 0)
  const gap = ((isWide ? all.w : all.h) - used) / Math.max(1, units.length - 1)
  let at = isWide ? all.x : all.y
  return merged(
    units.map(({ things: unit, rect }) => {
      const patches = isWide ? shifted(unit, at - rect.x, 0) : shifted(unit, 0, at - rect.y)
      at += (isWide ? rect.w : rect.h) + gap
      return patches
    }),
  )
}

const inReading = (first: Rect, second: Rect): number => (Math.abs(first.y - second.y) > Math.min(first.h, second.h) / 2 ? first.y - second.y : first.x - second.x)

export const reading = (things: readonly Thing[]): Thing[] => [...things].sort(inReading)

export function grid(things: readonly Thing[], find: Find, order: 'place' | 'given' = 'place'): Patches {
  const units = unitsOf(things, find)
  if (order === 'place') units.sort((first, second) => inReading(first.rect, second.rect))
  const all = united(units.map(({ rect }) => rect))
  const across = Math.max(1, Math.ceil(Math.sqrt(units.length)))
  const [w, h] = [Math.max(...units.map(({ rect }) => rect.w)) + SPACE, Math.max(...units.map(({ rect }) => rect.h)) + SPACE]
  return merged(units.map(({ things: unit, rect }, at) => shifted(unit, all.x + (at % across) * w - rect.x, all.y + Math.floor(at / across) * h - rect.y)))
}

export function columns(things: readonly Thing[], keyOf: (thing: Thing) => string): Patches {
  const all = united(things)
  const piles = new Map<string, Thing[]>()
  for (const thing of reading(things)) piles.set(keyOf(thing), [...(piles.get(keyOf(thing)) ?? []), thing])
  const patches: Patches = new Map()
  let x = all.x
  for (const [, pile] of [...piles].sort(([first], [second]) => first.localeCompare(second))) {
    let y = all.y
    for (const thing of pile) {
      patches.set(thing.id, { x: round(x), y: round(y) })
      y += thing.h + SPACE / 2
    }
    x += Math.max(...pile.map(({ w }) => w)) + SPACE
  }
  return patches
}

const LEAST = 8
export const keepsShape = ({ kind }: Thing): boolean => kind === 'note' || kind === 'picture'

export function stretched(rect: Rect, handle: Handle, by: Point, isEven: boolean, isCentred: boolean): Rect {
  const grow = isCentred ? 2 : 1
  let w = handle.x === 0 ? rect.w : Math.max(LEAST, rect.w + handle.x * by.x * grow)
  let h = handle.y === 0 ? rect.h : Math.max(LEAST, rect.h + handle.y * by.y * grow)
  if (isEven && rect.w > 0 && rect.h > 0) {
    const scale = handle.x === 0 ? h / rect.h : handle.y === 0 ? w / rect.w : Math.max(w / rect.w, h / rect.h)
    w = rect.w * scale
    h = rect.h * scale
  }
  const anchor = (start: number, before: number, now: number, side: number): number => (isCentred || side === 0 ? start + (before - now) / 2 : side < 0 ? start + before - now : start)
  return { x: anchor(rect.x, rect.w, w, handle.x), y: anchor(rect.y, rect.h, h, handle.y), w, h }
}

export function scaled(things: readonly Thing[], from: Rect, to: Rect): Patches {
  const [sx, sy] = [from.w === 0 ? 1 : to.w / from.w, from.h === 0 ? 1 : to.h / from.h]
  const isEven = Math.abs(sx - sy) < 0.001
  return new Map(
    things.map((thing) => {
      const patch = { x: round(to.x + (thing.x - from.x) * sx), y: round(to.y + (thing.y - from.y) * sy), w: round(thing.w * sx), h: round(thing.h * sy) }
      if (thing.kind === 'line' || thing.kind === 'pen') return [thing.id, { ...patch, points: thing.points.map((value, at) => round(value * (at % 2 === 0 ? sx : sy))) }]
      if (thing.kind === 'text' && isEven) return [thing.id, { ...patch, size: round(thing.size * sx) }]
      return [thing.id, thing.kind === 'text' ? { ...patch, fixed: true } : patch]
    }),
  )
}

export function stretchedAlone(thing: Thing, handle: Handle, by: Point, isEven: boolean, isCentred: boolean): Patch {
  const local = turned(by, { x: 0, y: 0 }, -thing.angle)
  const to = stretched(thing, handle, local, isEven, isCentred)
  const before = centre(thing)
  const wanted = turned(centre(to), before, thing.angle)
  const patch = scaled([thing], thing, to).get(thing.id) ?? {}
  return { ...patch, x: round(wanted.x - to.w / 2), y: round(wanted.y - to.h / 2) }
}

export function rotated(things: readonly Thing[], about: Point, angle: number): Patches {
  return new Map(
    things.map((thing): [string, Patch] => {
      if (thing.kind === 'line' || thing.kind === 'pen') {
        const start = turned(thing, about, angle)
        const points = Array.from({ length: thing.points.length / 2 }, (_, at) => turned({ x: thing.points[at * 2] ?? 0, y: thing.points[at * 2 + 1] ?? 0 }, { x: 0, y: 0 }, angle))
        return [thing.id, { x: round(start.x), y: round(start.y), points: points.flatMap(({ x, y }) => [round(x), round(y)]) }]
      }
      const middle = turned(centre(thing), about, angle)
      const whole = Math.PI * 2
      return [thing.id, { x: round(middle.x - thing.w / 2), y: round(middle.y - thing.h / 2), angle: Math.round((((thing.angle + angle) % whole) + whole) % whole * 10_000) / 10_000 }]
    }),
  )
}

export type Guide = { readonly isWide: boolean; readonly at: number; readonly from: number; readonly to: number }
export type Snapped = { readonly dx: number; readonly dy: number; readonly guides: readonly Guide[] }

const marks = (start: number, length: number): readonly number[] => [start, start + length / 2, start + length]

export function snapped(moving: Rect, others: readonly Rect[], reach: number): Snapped {
  let [dx, dy] = [reach, reach]
  let [upright, level]: [Guide | null, Guide | null] = [null, null]
  for (const other of others) {
    for (const there of marks(other.x, other.w))
      for (const here of marks(moving.x, moving.w))
        if (Math.abs(there - here) < Math.abs(dx)) {
          dx = there - here
          upright = { isWide: false, at: there, from: Math.min(moving.y, other.y), to: Math.max(moving.y + moving.h, other.y + other.h) }
        }
    for (const there of marks(other.y, other.h))
      for (const here of marks(moving.y, moving.h))
        if (Math.abs(there - here) < Math.abs(dy)) {
          dy = there - here
          level = { isWide: true, at: there, from: Math.min(moving.x, other.x), to: Math.max(moving.x + moving.w, other.x + other.w) }
        }
  }
  return { dx: upright ? dx : 0, dy: level ? dy : 0, guides: [upright, level].filter((guide) => guide !== null) }
}
