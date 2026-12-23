import { FLAG, type Cell, type Line, type Style } from '../types.ts'
import { fontOf, PER_POINT, widthOf } from './fonts.ts'
import { keyOf, type Prepared } from './prepared.ts'

export type Room = { x: number; y: number; width: number; height: number }
export type Side = 'left' | 'center' | 'right'

const PAD = 3
const INDENT = 9
const LINE = 1.22

export const sideOf = (style: Style, flags: number): Side => {
  if (style.h === 'Center' || style.h === 'CenterAcross' || style.h === 'Distributed') return 'center'
  if (style.h === 'Right') return 'right'
  if (style.h === 'General') return flags & FLAG.numeric ? 'right' : flags & (FLAG.box | FLAG.error) ? 'center' : 'left'
  return 'left'
}

const broken = new Map<string, readonly string[]>()

export function wrapped(pen: CanvasRenderingContext2D, font: string, text: string, width: number): readonly string[] {
  const key = `${font}|${Math.round(width)}|${text}`
  const known = broken.get(key)
  if (known) return known
  if (broken.size > 8000) broken.clear()
  const lines: string[] = []
  for (const paragraph of text.split('\n')) {
    let line = ''
    for (const word of paragraph.split(/(?<=[\s-])/)) {
      if (line && widthOf(pen, font, (line + word).trimEnd()) > width) {
        lines.push(line.trimEnd())
        line = ''
      }
      line += word
      while (line.length > 1 && widthOf(pen, font, line.trimEnd()) > width) {
        let fits = line.length - 1
        while (fits > 1 && widthOf(pen, font, line.slice(0, fits)) > width) fits -= 1
        lines.push(line.slice(0, fits))
        line = line.slice(fits)
      }
    }
    lines.push(line)
  }
  broken.set(key, lines)
  return lines
}

function spill({ cells, starts, covers }: Prepared, lines: readonly Line[], cell: Cell, wanted: number, room: number, step: 1 | -1): number {
  const at = lines.findIndex(([index]) => index === cell[1])
  let width = room
  for (let next = at + step; at >= 0 && width < wanted; next += step) {
    const line = lines[next]
    if (!line) break
    const beside = cells.get(keyOf(cell[0], line[0]))
    if ((beside && (beside[2] !== '' || beside[4] & FLAG.box)) || starts.has(keyOf(cell[0], line[0])) || covers(cell[0], line[0])) break
    width += line[2]
  }
  return width
}

export type Written = { lines: readonly string[]; font: string; side: Side; clip: Room; x: number; top: number; step: number; style: Style; width: number }

function padded(text: string, cell: Cell, pen: CanvasRenderingContext2D, font: string, room: number): string {
  const repeat = cell[5]?.repeat
  if (!repeat) return text
  const [filler, at] = repeat
  const left = room - widthOf(pen, font, text)
  const count = Math.max(0, Math.floor(left / Math.max(1, widthOf(pen, font, filler))))
  return text.slice(0, at) + filler.repeat(count) + text.slice(at)
}

export function lay(pen: CanvasRenderingContext2D, held: Prepared, cell: Cell, room: Room, zoom: number, icon: number): Written | null {
  const style = held.styleOf(cell)
  const flags = cell[4]
  const merged = held.starts.has(keyOf(cell[0], cell[1]))
  const side = sideOf(style, flags)
  const indent = (style.indent * INDENT + (side === 'left' ? icon : 0)) * zoom
  const pad = PAD * zoom
  const inner = room.width - 2 * pad - indent
  const scaled = (by: number) => fontOf({ ...style, size: style.size * by }, zoom)
  let font = scaled(1)
  let text = padded(cell[2], cell, pen, font, inner)
  let width = widthOf(pen, font, text)
  if (style.shrink && !style.wrap && width > inner) {
    font = scaled(Math.max(0.1, inner / width))
    width = widthOf(pen, font, text)
  }
  if (flags & FLAG.numeric && !style.rotation && !style.wrap && width > room.width - 1) {
    text = '#'.repeat(Math.max(1, Math.floor(inner / Math.max(1, widthOf(pen, font, '#')))))
    width = widthOf(pen, font, text)
  }
  const lines = style.wrap || style.h === 'Justify' || style.v === 'Justify' ? wrapped(pen, font, text, Math.max(8, inner)) : [text.replaceAll('\n', ' ')]
  const step = style.size * PER_POINT * LINE * zoom
  const high = lines.length * step
  const free = room.height - high
  const top = style.v === 'Top' || free < 0 ? room.y + Math.min(zoom, 1) : style.v === 'Center' || style.v === 'Distributed' ? room.y + free / 2 : room.y + free - Math.min(zoom, 1)
  const x = side === 'left' ? room.x + pad + indent : side === 'right' ? room.x + room.width - pad - indent : room.x + room.width / 2
  const clip = { ...room }
  const free0 = !merged && lines.length === 1 && !style.wrap && !(flags & FLAG.numeric) && style.h !== 'Fill'
  if (free0 && width > inner) {
    const wanted = width + 2 * pad + indent
    const cols = held.part.cols
    const by = (goal: number, step: 1 | -1) => spill(held, cols, cell, goal / zoom, room.width / zoom, step) * zoom
    if (side === 'left') clip.width = by(wanted, 1)
    else if (side === 'right') {
      clip.width = by(wanted, -1)
      clip.x = room.x + room.width - clip.width
    } else {
      const each = room.width + (wanted - room.width) / 2
      const before = by(each, -1) - room.width
      clip.width = by(each, 1) + before
      clip.x = room.x - before
    }
  }
  return { lines, font, side, clip, x, top, step, style, width }
}

function underline(pen: CanvasRenderingContext2D, left: number, base: number, width: number, zoom: number, kind: string): void {
  const thick = Math.max(1, zoom)
  const below = base + 2 * zoom
  pen.fillRect(left, below, width, thick)
  if (kind.startsWith('Double')) pen.fillRect(left, below + 2 * thick, width, thick)
}

function turned(pen: CanvasRenderingContext2D, { lines, style, step }: Written, room: Room, zoom: number): void {
  const text = lines.join(' ')
  if (style.rotation === 255) {
    pen.textAlign = 'center'
    ;[...text].forEach((letter, at) => pen.fillText(letter, room.x + room.width / 2, room.y + (at + 0.85) * step))
    return
  }
  pen.save()
  const upright = Math.abs(style.rotation) === 90
  const down = style.v === 'Top' ? room.y + 4 * zoom : style.v === 'Center' ? room.y + room.height / 2 : room.y + room.height - 4 * zoom
  pen.translate(upright || style.h === 'Center' ? room.x + room.width / 2 : room.x + step * 0.6, down)
  pen.rotate((-style.rotation * Math.PI) / 180)
  pen.textAlign = style.v === 'Center' ? 'center' : (style.v === 'Top') === style.rotation > 0 ? 'right' : 'left'
  pen.fillText(text, 0, upright ? step * 0.28 : 0)
  pen.restore()
}

export function write(pen: CanvasRenderingContext2D, laid: Written, room: Room, colour: string, zoom: number): void {
  const { lines, font, side, clip, x, top, step, style } = laid
  pen.save()
  pen.beginPath()
  pen.rect(clip.x, clip.y, clip.width, clip.height)
  pen.clip()
  pen.font = font
  pen.fillStyle = colour
  if (style.rotation) turned(pen, laid, room, zoom)
  else {
    pen.textAlign = side
    const raise = style.vert === 'Superscript' ? -step * 0.3 : style.vert === 'Subscript' ? step * 0.08 : 0
    lines.forEach((line, at) => {
      const base = top + (at + 0.79) * step + raise
      pen.fillText(line, x, base)
      if (style.underline === 'None' && !style.strike) return
      const width = widthOf(pen, font, line)
      const left = side === 'left' ? x : side === 'right' ? x - width : x - width / 2
      if (style.underline !== 'None') underline(pen, left, base, width, zoom, style.underline)
      if (style.strike) pen.fillRect(left, base - step * 0.24, width, Math.max(1, zoom))
    })
  }
  pen.restore()
}
