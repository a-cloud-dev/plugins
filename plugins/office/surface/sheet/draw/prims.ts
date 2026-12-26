import type { Prim } from '../types.ts'
import { DARK, legible, light, type Theme } from './colours.ts'

type Pen = CanvasRenderingContext2D
type Rgba = readonly [number, number, number, number]
type Stroke = readonly [Rgba, number] | null

const hex = ([r, g, b]: Rgba): string => `#${[r, g, b].map((part) => part.toString(16).padStart(2, '0')).join('')}`

function shade(theme: Theme, colour: Rgba, ink: boolean): string {
  if (!theme.dark) return `rgb(${colour[0]} ${colour[1]} ${colour[2]} / ${colour[3] / 255})`
  if (ink) return legible(hex(colour), theme.paper)
  const grey = Math.max(colour[0], colour[1], colour[2]) - Math.min(colour[0], colour[1], colour[2]) < 12
  if (grey && light(hex(colour)) > 0.9) return theme.paper
  return grey && light(hex(colour)) > 0.5 ? DARK.line : hex(colour)
}

function finish(pen: Pen, theme: Theme, fill: Rgba | null, stroke: Stroke): void {
  if (fill) {
    pen.fillStyle = shade(theme, fill, false)
    pen.fill()
  }
  if (!stroke) return
  pen.strokeStyle = shade(theme, stroke[0], false)
  pen.lineWidth = stroke[1]
  pen.stroke()
}

function trace(pen: Pen, points: readonly (readonly [number, number])[]): void {
  pen.beginPath()
  points.forEach(([x, y], at) => (at ? pen.lineTo(x, y) : pen.moveTo(x, y)))
}

const BASE: Record<string, CanvasTextBaseline> = { Top: 'top', Middle: 'middle', Bottom: 'bottom' }

function words(pen: Pen, theme: Theme, text: Extract<Prim, { Text: object }>['Text']): void {
  pen.save()
  pen.translate(text.x, text.y)
  pen.rotate(text.rotation)
  pen.font = `${text.bold ? '600 ' : ''}${text.size * (4 / 3) * 0.75}px Inter, system-ui, sans-serif`
  pen.fillStyle = shade(theme, text.color, true)
  pen.textAlign = text.align.toLowerCase() as CanvasTextAlign
  pen.textBaseline = BASE[text.valign] ?? 'middle'
  pen.fillText(text.text, 0, 0)
  pen.restore()
}

function one(pen: Pen, theme: Theme, prim: Prim): void {
  if ('Rect' in prim) {
    const { x, y, w, h, radius, fill, stroke } = prim.Rect
    pen.beginPath()
    if (radius) pen.roundRect(x, y, w, h, radius)
    else pen.rect(x, y, w, h)
    finish(pen, theme, fill, stroke)
  } else if ('Line' in prim) {
    pen.save()
    pen.setLineDash(prim.Line.dash ? [4, 3] : [])
    pen.lineJoin = 'round'
    trace(pen, prim.Line.pts)
    finish(pen, theme, null, [prim.Line.color, prim.Line.width])
    pen.restore()
  } else if ('Polygon' in prim) {
    trace(pen, prim.Polygon.pts)
    pen.closePath()
    finish(pen, theme, prim.Polygon.fill, prim.Polygon.stroke)
  } else if ('Wedge' in prim) {
    const { cx, cy, r_outer: outer, r_inner: inner, a0, a1, fill, stroke } = prim.Wedge
    const [from, to] = [a0 - Math.PI / 2, a1 - Math.PI / 2]
    pen.beginPath()
    pen.arc(cx, cy, outer, from, to)
    if (inner > 0) pen.arc(cx, cy, inner, to, from, true)
    else pen.lineTo(cx, cy)
    pen.closePath()
    finish(pen, theme, fill, stroke)
  } else if ('Circle' in prim) {
    pen.beginPath()
    pen.arc(prim.Circle.cx, prim.Circle.cy, prim.Circle.r, 0, Math.PI * 2)
    finish(pen, theme, prim.Circle.fill, prim.Circle.stroke)
  } else words(pen, theme, prim.Text)
}

export const drawPrims = (pen: Pen, theme: Theme, prims: readonly Prim[]): void => prims.forEach((prim) => one(pen, theme, prim))
