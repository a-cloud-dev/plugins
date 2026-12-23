import type { Prim, Thing } from '../types.ts'
import { DARK, fillFor, inkFor, legible, LIGHT, type Theme } from './colours.ts'
import { drawEquation } from './equation.ts'
import { family, PER_POINT, widthOf } from './fonts.ts'
import { drawPrims } from './prims.ts'
import { wrapped, type Room } from './text.ts'

type Pen = CanvasRenderingContext2D
type Engine = { call: <T>(method: string, ...args: unknown[]) => Promise<T> }

export class Drawings {
  private charts = new Map<string, readonly Prim[]>()
  private pictures = new Map<string, ImageBitmap | null>()
  private asked = new Set<string>()

  constructor(
    private engine: Engine,
    private arrived: () => void,
  ) {}

  chart(sheet: number, { id, frame }: Thing, revision: number): readonly Prim[] | undefined {
    const place = `${sheet}:${id}`
    const key = `${place}:${revision}:${frame[2]}x${frame[3]}`
    if (!this.asked.has(key)) {
      this.asked.add(key)
      void this.engine.call<readonly Prim[]>('drawing', id, frame[2], frame[3]).then((prims) => {
        if (!prims) return
        this.charts.set(place, prims)
        this.arrived()
      })
    }
    return this.charts.get(place)
  }

  picture(sheet: number, { id }: Thing): ImageBitmap | null {
    const key = `${sheet}:${id}`
    if (!this.pictures.has(key)) {
      this.pictures.set(key, null)
      void this.engine
        .call<Uint8Array<ArrayBuffer>>('picture', id)
        .then((bytes) => createImageBitmap(new Blob([bytes])))
        .then((bitmap) => {
          this.pictures.set(key, bitmap)
          this.arrived()
        })
        .catch(() => undefined)
    }
    return this.pictures.get(key) ?? null
  }

  async all(things: readonly Thing[], sheet: number, revision: number): Promise<void> {
    const waiting = () => things.some((thing) => (thing.kind === 'chart' ? !this.chart(sheet, thing, revision) : thing.kind === 'image' && !this.picture(sheet, thing)))
    for (let tries = 0; waiting() && tries < 60; tries += 1) await new Promise((next) => setTimeout(next, 20))
  }
}

function outline(pen: Pen, shape: string | undefined, width: number, height: number): void {
  pen.beginPath()
  if (shape === 'Ellipse') pen.ellipse(width / 2, height / 2, width / 2, height / 2, 0, 0, Math.PI * 2)
  else if (shape === 'RoundedRectangle') pen.roundRect(0, 0, width, height, Math.min(width, height) / 6)
  else if (shape === 'Triangle') {
    pen.moveTo(width / 2, 0)
    pen.lineTo(width, height)
    pen.lineTo(0, height)
    pen.closePath()
  } else pen.rect(0, 0, width, height)
}

function stroke(pen: Pen, arrow: boolean, width: number, height: number): void {
  pen.beginPath()
  pen.moveTo(0, 0)
  pen.lineTo(width, height)
  pen.stroke()
  if (!arrow) return
  const turn = Math.atan2(height, width)
  pen.beginPath()
  for (const side of [2.6, -2.6]) {
    pen.moveTo(width, height)
    pen.lineTo(width + 11 * Math.cos(turn + side), height + 11 * Math.sin(turn + side))
  }
  pen.stroke()
}

function shapeText(pen: Pen, thing: Thing, theme: Theme, behind: string): void {
  if (!thing.title || !thing.text) return
  const [, , width, height] = thing.frame
  const { size, bold, italic, font, color, align, anchor } = thing.text
  const art = thing.shape === 'WordArt'
  const px = size * PER_POINT
  const face = `${italic ? 'italic ' : ''}${bold || art ? '700 ' : ''}${px}px ${family(font ?? 'Calibri')}`
  const lines = wrapped(pen, face, thing.title, width - 14)
  const step = px * 1.22
  const free = height - lines.length * step
  const middle = anchor ? /middle|center/i.test(anchor) : thing.shape !== 'TextBox'
  const top = middle ? free / 2 : /bottom/i.test(anchor ?? '') ? free - 5 : 5
  const side = align ? (align.toLowerCase() as 'left' | 'center' | 'right') : thing.shape === 'TextBox' ? 'left' : 'center'
  pen.font = face
  pen.textAlign = side
  pen.fillStyle = art && thing.fill ? thing.fill : inkFor(theme, color, behind)
  const x = side === 'left' ? 7 : side === 'right' ? width - 7 : width / 2
  lines.forEach((line, at) => pen.fillText(line, x, top + (at + 0.79) * step))
}

function drawShape(pen: Pen, thing: Thing, theme: Theme): void {
  const [, , width, height] = thing.frame
  if (thing.turn) {
    pen.translate(width / 2, height / 2)
    pen.rotate((thing.turn * Math.PI) / 180)
    pen.translate(-width / 2, -height / 2)
  }
  const line = thing.line ? (theme.dark ? legible(thing.line, theme.paper) : thing.line) : null
  pen.strokeStyle = line ?? 'transparent'
  pen.lineWidth = (thing.width ?? 0.75) * PER_POINT
  if (thing.shape === 'Line' || thing.shape === 'Arrow') return stroke(pen, thing.shape === 'Arrow', width, height)
  if (thing.shape === 'Equation' && thing.math) return drawEquation(pen, thing.math, width, height, line ?? theme.ink)
  const fill = thing.shape === 'WordArt' ? null : thing.fill
  outline(pen, thing.shape, width, height)
  if (fill) {
    pen.fillStyle = fillFor(theme, fill)
    pen.fill()
  }
  if (line && thing.shape !== 'WordArt') pen.stroke()
  shapeText(pen, thing, theme, fill ? fillFor(theme, fill) : theme.paper)
}

export const TILE = { top: 30, height: 24, gap: 3, pad: 8 }

export function tileFrames({ frame, columns = 1, tiles = [] }: Thing): Room[] {
  const wide = (frame[2] - 2 * TILE.pad - (columns - 1) * TILE.gap) / columns
  return tiles.map((_, at) => ({ x: TILE.pad + (at % columns) * (wide + TILE.gap), y: TILE.top + Math.floor(at / columns) * (TILE.height + TILE.gap), width: wide, height: TILE.height }))
}

function drawSlicer(pen: Pen, thing: Thing, theme: Theme): void {
  const [, , width, height] = thing.frame
  pen.fillStyle = theme.paper
  pen.strokeStyle = theme.line
  pen.lineWidth = 1
  pen.beginPath()
  pen.roundRect(0.5, 0.5, width - 1, height - 1, 6)
  pen.fill()
  pen.stroke()
  pen.clip()
  pen.textAlign = 'left'
  pen.fillStyle = theme.ink
  pen.font = '600 13px Inter, system-ui, sans-serif'
  pen.fillText(thing.title ?? '', TILE.pad, 20)
  const some = thing.tiles?.some(([, , on]) => !on)
  if (some) {
    pen.fillStyle = theme.tint
    pen.textAlign = 'right'
    pen.fillText('×', width - TILE.pad, 20)
    pen.textAlign = 'left'
  }
  const font = '12px Inter, system-ui, sans-serif'
  tileFrames(thing).forEach((room, at) => {
    const tile = thing.tiles?.[at]
    if (!tile || room.y > height) return
    pen.fillStyle = tile[2] ? theme.headOn : theme.head
    pen.beginPath()
    pen.roundRect(room.x, room.y, room.width, room.height, 4)
    pen.fill()
    pen.fillStyle = tile[2] ? theme.ink : theme.headInk
    let text = tile[1]
    while (text.length > 1 && widthOf(pen, font, text) > room.width - 16) text = text.slice(0, -1)
    pen.font = font
    pen.fillText(text, room.x + 8, room.y + 16)
  })
}

export function drawThing(pen: Pen, thing: Thing, theme: Theme, drawings: Drawings, sheet: number, revision: number): void {
  const [, , width, height] = thing.frame
  if (thing.kind === 'chart') {
    const prims = drawings.chart(sheet, thing, revision)
    if (!prims) return
    pen.beginPath()
    pen.rect(0, 0, width, height)
    pen.clip()
    drawPrims(pen, theme, prims)
  } else if (thing.kind === 'image') {
    const picture = drawings.picture(sheet, thing)
    if (picture) pen.drawImage(picture, 0, 0, width, height)
  } else if (thing.kind === 'slicer') drawSlicer(pen, thing, theme)
  else drawShape(pen, thing, theme)
}

export const themeOf = (dark: boolean): Theme => (dark ? DARK : LIGHT)
