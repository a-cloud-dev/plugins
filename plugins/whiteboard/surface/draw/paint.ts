import { centre, outline, pairs, path, type Find, type Point } from '../model/geometry.ts'
import { isMono, laid, LINE, PADDING, room, type Laid, type Measure } from '../model/layout.ts'
import { CLEAR, type Thing } from '../model/thing.ts'
import { inkOn, onPaper } from './colour.ts'
import { fontOf } from './measure.ts'

export type Pen = CanvasRenderingContext2D
export type Shown = { readonly image: CanvasImageSource; readonly w: number; readonly h: number }
export type Scene = {
  readonly dark: boolean
  readonly zoom: number
  readonly find: Find
  readonly measure: Measure
  readonly picture: (key: string) => Shown | null
  readonly editing: string | null
  readonly label: (thing: Thing) => string
}

const READABLE = 3.5
const VISIBLE = 1.2
const CORNER = 12
const NOTE_CORNER = 3
const TITLE = 13

const texts = new WeakMap<Thing, Laid>()
const strokes = new WeakMap<Thing, Path2D>()

export function laidOnce(thing: Thing, measure: Measure): Laid {
  const known = texts.get(thing)
  if (known) return known
  const made = laid(thing, measure)
  texts.set(thing, made)
  return made
}

export const forget = (thing: Thing): boolean => texts.delete(thing)

function dashed(pen: Pen, { dash, width }: Thing): void {
  pen.setLineDash(dash === 'dashed' ? [width * 4, width * 3] : dash === 'dotted' ? [0.1, width * 2.2] : [])
}

function smooth(points: readonly Point[]): Path2D {
  const made = new Path2D()
  const [first, ...rest] = points
  if (!first) return made
  made.moveTo(first.x, first.y)
  if (rest.length === 0) made.lineTo(first.x + 0.1, first.y)
  rest.forEach((point, at) => {
    const next = rest[at + 1]
    if (next) made.quadraticCurveTo(point.x, point.y, (point.x + next.x) / 2, (point.y + next.y) / 2)
    else made.lineTo(point.x, point.y)
  })
  return made
}

function stroke(pen: Pen, thing: Thing, scene: Scene): void {
  let made = strokes.get(thing)
  if (!made) {
    made = smooth(pairs(thing.points))
    strokes.set(thing, made)
  }
  pen.save()
  pen.translate(thing.x, thing.y)
  pen.strokeStyle = onPaper(thing.stroke, scene.dark)
  pen.lineWidth = thing.width
  pen.lineCap = 'round'
  pen.lineJoin = 'round'
  if (thing.marker) pen.globalCompositeOperation = scene.dark ? 'screen' : 'multiply'
  pen.stroke(made)
  pen.restore()
}

function head(pen: Pen, kind: Thing['head'], tip: Point, from: Point, width: number): void {
  if (kind === 'none') return
  const size = 8 + width * 2.5
  const angle = Math.atan2(tip.y - from.y, tip.x - from.x)
  pen.setLineDash([])
  pen.beginPath()
  if (kind === 'dot') {
    pen.arc(tip.x, tip.y, size / 3, 0, Math.PI * 2)
    pen.fill()
    return
  }
  for (const side of [-0.45, 0.45]) {
    pen.moveTo(tip.x, tip.y)
    pen.lineTo(tip.x - size * Math.cos(angle + side), tip.y - size * Math.sin(angle + side))
  }
  pen.stroke()
}

function line(pen: Pen, thing: Thing, scene: Scene): void {
  const points = path(thing, scene.find)
  const [first, last] = [points[0], points.at(-1)]
  if (!first || !last) return
  pen.strokeStyle = onPaper(thing.stroke, scene.dark)
  pen.fillStyle = pen.strokeStyle
  pen.lineWidth = thing.width
  pen.lineCap = 'round'
  pen.lineJoin = 'round'
  dashed(pen, thing)
  pen.beginPath()
  points.forEach(({ x, y }, at) => (at === 0 ? pen.moveTo(x, y) : pen.lineTo(x, y)))
  pen.stroke()
  if (scene.zoom * (8 + thing.width) < 2) return
  head(pen, thing.head, last, points.at(-2) ?? first, thing.width)
  head(pen, thing.tail, first, points[1] ?? last, thing.width)
  pen.setLineDash([])
}

function shaped(pen: Pen, thing: Thing): void {
  const { x, y, w, h, form, kind } = thing
  pen.beginPath()
  if (kind === 'note') pen.roundRect(x, y, w, h, NOTE_CORNER)
  else if (form === 'round') pen.roundRect(x, y, w, h, Math.min(CORNER, w / 4, h / 4))
  else if (form === 'oval') pen.ellipse(x + w / 2, y + h / 2, w / 2, h / 2, 0, 0, Math.PI * 2)
  else {
    outline(thing).forEach((point, at) => (at === 0 ? pen.moveTo(point.x, point.y) : pen.lineTo(point.x, point.y)))
    pen.closePath()
  }
}

function words(pen: Pen, thing: Thing, scene: Scene): void {
  if (thing.text === '' || scene.editing === thing.id) return
  const about = (thing.size || 20) * scene.zoom
  if (about < VISIBLE) return
  const { lines, size } = laidOnce(thing, scene.measure)
  const inner = thing.kind === 'text' ? { w: thing.w, h: thing.h } : room(thing)
  const height = size * LINE
  const top = thing.kind === 'text' ? thing.y : thing.y + (thing.h - lines.length * height) / 2
  const left = thing.x + (thing.w - inner.w) / 2
  pen.fillStyle = inkOn(thing.ink, thing.kind === 'text' ? CLEAR : thing.fill, scene.dark)
  if (size * scene.zoom < READABLE) {
    pen.globalAlpha *= 0.45
    lines.forEach((said, at) => {
      const wide = Math.min(inner.w, said.length * size * 0.5)
      pen.fillRect(thing.align === 'center' ? thing.x + (thing.w - wide) / 2 : left, top + at * height + size * 0.35, wide, size * 0.5)
    })
    return
  }
  pen.font = fontOf(size, isMono(thing))
  pen.textAlign = thing.align
  pen.textBaseline = 'middle'
  const x = thing.align === 'center' ? thing.x + thing.w / 2 : thing.align === 'right' ? left + inner.w : left
  lines.forEach((said, at) => pen.fillText(said, x, top + (at + 0.5) * height))
}

function box(pen: Pen, thing: Thing, scene: Scene): void {
  shaped(pen, thing)
  if (thing.fill !== CLEAR) {
    const hasShade = thing.kind === 'note' && scene.zoom > 0.35
    if (hasShade) {
      pen.shadowColor = scene.dark ? 'rgb(0 0 0 / 55%)' : 'rgb(16 24 40 / 22%)'
      pen.shadowBlur = 8 * scene.zoom
      pen.shadowOffsetY = 2 * scene.zoom
    }
    pen.fillStyle = thing.fill
    pen.fill()
    if (hasShade) pen.shadowColor = 'transparent'
  }
  if (thing.stroke !== CLEAR) {
    pen.strokeStyle = onPaper(thing.stroke, scene.dark)
    pen.lineWidth = thing.width
    pen.lineCap = 'round'
    dashed(pen, thing)
    pen.stroke()
    pen.setLineDash([])
  }
  words(pen, thing, scene)
}

function frame(pen: Pen, thing: Thing, scene: Scene): void {
  const edge = 1 / scene.zoom
  pen.beginPath()
  pen.roundRect(thing.x, thing.y, thing.w, thing.h, 6)
  pen.fillStyle = scene.dark ? 'rgb(255 255 255 / 4%)' : 'rgb(16 24 40 / 2%)'
  pen.fill()
  pen.strokeStyle = scene.dark ? '#5b5f6b' : '#b4b9c4'
  pen.lineWidth = edge * 1.5
  pen.stroke()
  if (thing.w * scene.zoom < 40 || scene.editing === thing.id) return
  pen.fillStyle = scene.dark ? '#b7bcc8' : '#5a6172'
  pen.font = fontOf(TITLE / scene.zoom, false, 500)
  pen.textAlign = 'left'
  pen.textBaseline = 'alphabetic'
  pen.save()
  pen.beginPath()
  pen.rect(thing.x, thing.y - 24 / scene.zoom, thing.w, 24 / scene.zoom)
  pen.clip()
  pen.fillText(scene.label(thing), thing.x, thing.y - 7 / scene.zoom)
  pen.restore()
}

function picture(pen: Pen, thing: Thing, scene: Scene): void {
  const shown = thing.picture === null ? null : scene.picture(thing.picture)
  if (shown) return pen.drawImage(shown.image, thing.x, thing.y, thing.w, thing.h)
  blank(pen, thing, scene)
}

function blank(pen: Pen, thing: Thing, scene: Scene): void {
  pen.fillStyle = scene.dark ? '#262830' : '#eef0f4'
  pen.fillRect(thing.x, thing.y, thing.w, thing.h)
  pen.strokeStyle = scene.dark ? '#5b5f6b' : '#b4b9c4'
  pen.lineWidth = 1 / scene.zoom
  pen.strokeRect(thing.x, thing.y, thing.w, thing.h)
  if (thing.w * scene.zoom < 60) return
  pen.fillStyle = scene.dark ? '#b7bcc8' : '#5a6172'
  pen.font = fontOf(TITLE / scene.zoom, false)
  pen.textAlign = 'center'
  pen.textBaseline = 'middle'
  pen.fillText(scene.label(thing), thing.x + thing.w / 2, thing.y + thing.h / 2, thing.w - PADDING)
}

export function paint(pen: Pen, thing: Thing, scene: Scene): void {
  pen.globalAlpha = thing.opacity / 100
  const isTurned = thing.angle !== 0
  if (isTurned) {
    const { x, y } = centre(thing)
    pen.save()
    pen.translate(x, y)
    pen.rotate(thing.angle)
    pen.translate(-x, -y)
  }
  if (thing.kind === 'pen') stroke(pen, thing, scene)
  else if (thing.kind === 'line') line(pen, thing, scene)
  else if (thing.kind === 'frame') frame(pen, thing, scene)
  else if (thing.kind === 'picture') picture(pen, thing, scene)
  else if (thing.kind === 'other') blank(pen, thing, scene)
  else if (thing.kind === 'text') words(pen, thing, scene)
  else box(pen, thing, scene)
  if (isTurned) pen.restore()
  pen.globalAlpha = 1
}

