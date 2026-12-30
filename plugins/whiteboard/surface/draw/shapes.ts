import { type Point } from '../model/geometry.ts'
import { laid, LINE, room, type Laid, type Measure } from '../model/layout.ts'
import type { Thing } from '../model/thing.ts'

export const CORNER = 12
export const NOTE_CORNER = 3

export type Placed = { readonly lines: readonly string[]; readonly size: number; readonly x: number; readonly left: number; readonly top: number; readonly height: number; readonly wide: number }

const texts = new WeakMap<Thing, Laid>()

export function laidOnce(thing: Thing, measure: Measure): Laid {
  const known = texts.get(thing)
  if (known) return known
  const made = laid(thing, measure)
  texts.set(thing, made)
  return made
}

export const forget = (thing: Thing): boolean => texts.delete(thing)

export function placed(thing: Thing, measure: Measure): Placed {
  const { lines, size } = laidOnce(thing, measure)
  const wide = thing.kind === 'text' ? thing.w : room(thing).w
  const height = size * LINE
  const top = thing.kind === 'text' ? thing.y : thing.y + (thing.h - lines.length * height) / 2
  const left = thing.x + (thing.w - wide) / 2
  const x = thing.align === 'center' ? thing.x + thing.w / 2 : thing.align === 'right' ? left + wide : left
  return { lines, size, x, left, top, height, wide }
}

const near = (value: number): number => Math.round(value * 100) / 100 + 0

export function smooth(points: readonly Point[]): string {
  const [first, ...rest] = points
  if (!first) return ''
  const begin = `M${near(first.x)} ${near(first.y)}`
  if (rest.length === 0) return `${begin}L${near(first.x + 0.1)} ${near(first.y)}`
  const parts = rest.map((point, at) => {
    const next = rest[at + 1]
    return next ? `Q${near(point.x)} ${near(point.y)} ${near((point.x + next.x) / 2)} ${near((point.y + next.y) / 2)}` : `L${near(point.x)} ${near(point.y)}`
  })
  return begin + parts.join('')
}

export const headSize = (width: number): number => 8 + width * 2.5

export function wings(tip: Point, from: Point, width: number): readonly Point[] {
  const size = headSize(width)
  const angle = Math.atan2(tip.y - from.y, tip.x - from.x)
  return [-0.45, 0.45].map((side) => ({ x: tip.x - size * Math.cos(angle + side), y: tip.y - size * Math.sin(angle + side) }))
}

export const dashes = ({ dash, width }: Thing): readonly number[] => (dash === 'dashed' ? [width * 4, width * 3] : dash === 'dotted' ? [0.1, width * 2.2] : [])

export const cornerOf = ({ kind, form, w, h }: Thing): number => (kind === 'note' ? NOTE_CORNER : form === 'round' ? Math.min(CORNER, w / 4, h / 4) : 0)
