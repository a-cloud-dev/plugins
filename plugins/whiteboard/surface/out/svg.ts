import { inkOn } from '../draw/colour.ts'
import { MONO, SANS } from '../draw/measure.ts'
import { cornerOf, dashes, headSize, placed, smooth, wings } from '../draw/shapes.ts'
import { centre, outline, pairs, path, type Find, type Point } from '../model/geometry.ts'
import { isMono, type Measure } from '../model/layout.ts'
import { CLEAR, type Head, type Thing } from '../model/thing.ts'
import type { Piece } from './pieces.ts'

export type Source = { readonly find: Find; readonly measure: Measure; readonly label: (thing: Thing) => string; readonly picture: (key: string) => string | null }
type Marks = Readonly<Record<string, string | number | null>>

const SIGNS: Readonly<Record<string, string>> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }
const UNSEEN = /[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/g
export const SAFE_PICTURE = /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]*$/

const clean = (text: string): string => text.replace(UNSEEN, '').replace(/[&<>"']/g, (sign) => SIGNS[sign] ?? '')
const shown = (value: string | number): string => (typeof value === 'number' ? String(Math.round(value * 100) / 100 + 0) : clean(value))

function tag(name: string, marks: Marks, inner = ''): string {
  const written = Object.entries(marks).flatMap(([key, value]) => (value === null ? [] : [` ${key}="${shown(value)}"`]))
  return `<${name}${written.join('')}${inner === '' ? '/>' : `>${inner}</${name}>`}`
}

const line = (points: readonly Point[]): string => points.map(({ x, y }, at) => `${at === 0 ? 'M' : 'L'}${shown(x)} ${shown(y)}`).join('')
const pen = ({ stroke, width }: Thing): Marks => ({ fill: 'none', stroke, 'stroke-width': width, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' })
const dashOf = (thing: Thing): string | null => (thing.dash === 'solid' ? null : dashes(thing).map(shown).join(' '))

function head(thing: Thing, kind: Head, tip: Point, from: Point): string {
  if (kind === 'none') return ''
  if (kind === 'dot') return tag('circle', { cx: tip.x, cy: tip.y, r: headSize(thing.width) / 3, fill: thing.stroke })
  const [first, second] = wings(tip, from, thing.width)
  return first && second ? tag('path', { d: line([first, tip, second]), ...pen(thing) }) : ''
}

function arrow(thing: Thing, find: Find): string {
  const points = path(thing, find)
  const [first, last] = [points[0], points.at(-1)]
  if (!first || !last) return ''
  return tag('path', { d: line(points), ...pen(thing), 'stroke-dasharray': dashOf(thing) }) + head(thing, thing.head, last, points.at(-2) ?? first) + head(thing, thing.tail, first, points[1] ?? last)
}

function words(thing: Thing, { measure }: Source): string {
  if (thing.text === '') return ''
  const { lines, size, x, top, height } = placed(thing, measure)
  const anchor = { left: 'start', center: 'middle', right: 'end' }[thing.align]
  const inner = lines.map((said, at) => (said === '' ? '' : tag('tspan', { x, y: top + (at + 0.5) * height + size * 0.36 }, clean(said)))).join('')
  return inner === '' ? '' : tag('text', { 'font-family': isMono(thing) ? MONO : SANS, 'font-size': size, 'text-anchor': anchor, fill: inkOn(thing.ink, thing.kind === 'text' ? CLEAR : thing.fill, false) }, inner)
}

function box(thing: Thing): string {
  const { x, y, w, h, form, kind, fill, stroke, width } = thing
  const look = { fill: fill === CLEAR ? 'none' : fill, stroke: stroke === CLEAR ? 'none' : stroke, 'stroke-width': stroke === CLEAR ? null : width, 'stroke-dasharray': stroke === CLEAR ? null : dashOf(thing), 'stroke-linecap': 'round' }
  if (kind === 'shape' && form === 'oval') return tag('ellipse', { cx: x + w / 2, cy: y + h / 2, rx: w / 2, ry: h / 2, ...look })
  if (cornerOf(thing) > 0 || form === 'rect') return tag('rect', { x, y, width: w, height: h, rx: cornerOf(thing), ...look })
  return tag('polygon', { points: outline(thing).map((point) => `${shown(point.x)},${shown(point.y)}`).join(' '), ...look })
}

function framed(thing: Thing, { label }: Source): string {
  const { x, y, w, h } = thing
  return tag('rect', { x, y, width: w, height: h, rx: 6, fill: '#f7f7f8', stroke: '#b4b9c4', 'stroke-width': 1.5 }) + tag('text', { x, y: y - 7, 'font-family': SANS, 'font-size': 13, 'font-weight': 500, fill: '#5a6172' }, clean(label(thing)))
}

function pictured({ x, y, w, h, picture }: Thing, source: Source): string {
  const url = picture === null ? null : source.picture(picture)
  const isSafe = url !== null && SAFE_PICTURE.test(url)
  return isSafe ? tag('image', { x, y, width: w, height: h, preserveAspectRatio: 'none', href: url }) : tag('rect', { x, y, width: w, height: h, fill: '#eef0f4', stroke: '#b4b9c4' })
}

function one(thing: Thing, source: Source): string {
  const { kind } = thing
  if (kind === 'line') return arrow(thing, source.find)
  if (kind === 'pen') return tag('path', { d: smooth(pairs(thing.points, thing.x, thing.y)), ...pen(thing), style: thing.marker ? 'mix-blend-mode:multiply' : null })
  if (kind === 'frame') return framed(thing, source)
  if (kind === 'picture' || kind === 'other') return pictured(thing, source)
  return (kind === 'text' ? '' : box(thing)) + words(thing, source)
}

function dressed(thing: Thing, source: Source): string {
  const inner = one(thing, source)
  const middle = centre(thing)
  const turn = thing.angle === 0 ? null : `rotate(${shown((thing.angle * 180) / Math.PI)} ${shown(middle.x)} ${shown(middle.y)})`
  if (inner === '' || (turn === null && thing.opacity === 100)) return inner
  return tag('g', { transform: turn, opacity: thing.opacity === 100 ? null : thing.opacity / 100 }, inner)
}

export function svgOf(things: readonly Thing[], { rect: { x, y, w, h } }: Piece, paper: string, source: Source): string {
  const ground = tag('rect', { x, y, width: w, height: h, fill: paper })
  return tag('svg', { xmlns: 'http://www.w3.org/2000/svg', width: w, height: h, viewBox: [x, y, w, h].map(shown).join(' ') }, ground + things.map((thing) => dressed(thing, source)).join(''))
}
