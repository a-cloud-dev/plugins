import { FLAG, type Cell, type Edge, type Frame, type Part } from '../types.ts'
import { fillFor, inkFor, legible, lineFor, type Theme } from './colours.ts'
import { drawBar, drawIcon, drawMarks } from './marks.ts'
import { keyOf, prepare, type Prepared } from './prepared.ts'
import { drawPrims } from './prims.ts'
import { lay, write, type Room, type Written } from './text.ts'

export type Sight = { offset: readonly [x: number, y: number]; clip: Frame; zoom: number; theme: Theme; printing: boolean; hidden: number | null }

type Pen = CanvasRenderingContext2D
type Placed = { cell: Cell; room: Room }

const DASHES: Record<Edge[0], readonly number[]> = { solid: [], double: [], dashed: [4, 3], dotted: [1, 2], dashdot: [5, 2, 1, 2] }

const snapped = (at: number): number => Math.round(at)

export function roomOf({ offset, zoom }: Sight, [x, y, width, height]: Frame): Room {
  const left = snapped(offset[0] + x * zoom)
  const top = snapped(offset[1] + y * zoom)
  return { x: left, y: top, width: snapped(offset[0] + (x + width) * zoom) - left, height: snapped(offset[1] + (y + height) * zoom) - top }
}

const seen = ({ clip }: Sight, room: Room): boolean => room.x < clip[0] + clip[2] && room.x + room.width > clip[0] && room.y < clip[1] + clip[3] && room.y + room.height > clip[1]

function gridlines(pen: Pen, part: Part, sight: Sight): void {
  const { clip, offset, zoom, theme } = sight
  pen.fillStyle = theme.grid
  const right = part.cols.at(-1)
  const bottom = part.rows.at(-1)
  const wide = right ? offset[0] + (right[1] + right[2]) * zoom : 0
  const high = bottom ? offset[1] + (bottom[1] + bottom[2]) * zoom : 0
  for (const [, start, size] of part.cols) {
    const at = snapped(offset[0] + (start + size) * zoom) - 1
    if (at >= clip[0] && at < clip[0] + clip[2]) pen.fillRect(at, clip[1], 1, Math.min(clip[3], high - clip[1]))
  }
  for (const [, start, size] of part.rows) {
    const at = snapped(offset[1] + (start + size) * zoom) - 1
    if (at >= clip[1] && at < clip[1] + clip[3]) pen.fillRect(clip[0], at, Math.min(clip[2], wide - clip[0]), 1)
  }
}

function placed(held: Prepared, sight: Sight): Placed[] {
  const rows = new Map(held.part.rows.map((line) => [line[0], line]))
  const cols = new Map(held.part.cols.map((line) => [line[0], line]))
  const found: Placed[] = []
  for (const cell of held.part.cells) {
    const merge = held.starts.get(keyOf(cell[0], cell[1]))
    if (!merge && held.covers(cell[0], cell[1])) continue
    const row = rows.get(cell[0])
    const col = cols.get(cell[1])
    if (!merge && (!row || !col)) continue
    const frame: Frame = merge ? [merge[4], merge[5], merge[6], merge[7]] : [col?.[1] ?? 0, row?.[1] ?? 0, col?.[2] ?? 0, row?.[2] ?? 0]
    const room = roomOf(sight, frame)
    const long = cell[2].length > 6 && !merge
    if (seen(sight, long ? { ...room, x: room.x - 1200, width: room.width + 2400 } : room)) found.push({ cell, room })
  }
  return found
}

function fills(pen: Pen, held: Prepared, all: readonly Placed[], { theme }: Sight): void {
  for (const { cell, room } of all) {
    const { fill } = held.styleOf(cell)
    const merged = held.starts.has(keyOf(cell[0], cell[1]))
    if (fill || merged) {
      pen.fillStyle = fill ? fillFor(theme, fill) : theme.paper
      const shared = fill ? 1 : 0
      pen.fillRect(room.x - shared, room.y - shared, room.width + shared - (fill ? 0 : 1), room.height + shared - (fill ? 0 : 1))
    }
    const bar = cell[5]?.bar
    if (bar) drawBar(pen, bar, room, theme)
  }
}

function edge(pen: Pen, [kind, width, colour]: Edge, from: readonly [number, number], to: readonly [number, number], { theme, zoom }: Sight): void {
  const thick = Math.max(1, Math.round(width * Math.min(zoom, 1.5)))
  pen.strokeStyle = lineFor(theme, colour)
  pen.lineWidth = thick
  pen.setLineDash(DASHES[kind].map((part) => part * Math.max(1, zoom)))
  const level = from[1] === to[1]
  const slanted = !level && from[0] !== to[0]
  const move = (by: number) => {
    const [dx, dy] = slanted ? [0, 0] : level ? [0, by] : [by, 0]
    pen.beginPath()
    pen.moveTo(from[0] + dx, from[1] + dy)
    pen.lineTo(to[0] + dx, to[1] + dy)
    pen.stroke()
  }
  if (kind === 'double') {
    pen.lineWidth = 1
    move(-1.5)
    move(0.5)
  } else move(thick % 2 ? -0.5 : -1)
}

function borders(pen: Pen, held: Prepared, all: readonly Placed[], sight: Sight): void {
  pen.save()
  for (const { cell, room } of all) {
    const lines = held.styleOf(cell).borders
    if (!lines) continue
    const { x, y } = room
    const [right, bottom] = [x + room.width, y + room.height]
    const [left, after, top, below, down, up] = lines
    if (left) edge(pen, left, [x, y - 1], [x, bottom], sight)
    if (top) edge(pen, top, [x - 1, y], [right, y], sight)
    if (after) edge(pen, after, [right, y - 1], [right, bottom], sight)
    if (below) edge(pen, below, [x - 1, bottom], [right, bottom], sight)
    if (down) edge(pen, down, [x, y], [right, bottom], sight)
    if (up) edge(pen, up, [x, bottom], [right, y], sight)
  }
  pen.restore()
}

function uncovered(pen: Pen, { clip }: Written, room: Room, { theme }: Sight): void {
  if (clip.width <= room.width) return
  pen.fillStyle = theme.paper
  if (clip.x < room.x) pen.fillRect(clip.x, room.y, room.x - clip.x, room.height - 1)
  if (clip.x + clip.width > room.x + room.width) pen.fillRect(room.x + room.width - 1, room.y, clip.x + clip.width - room.x - room.width, room.height - 1)
}

function texts(pen: Pen, held: Prepared, all: readonly Placed[], sight: Sight): void {
  const { theme, zoom, printing } = sight
  const laid = all.flatMap(({ cell, room }) => {
    if (cell[2] === '' || keyOf(cell[0], cell[1]) === sight.hidden) return []
    const icon = cell[5]?.icon ? 18 : 0
    const written = lay(pen, held, cell, room, zoom, icon)
    return written ? [{ cell, room, written }] : []
  })
  for (const { cell, room, written } of laid) if (!held.styleOf(cell).fill) uncovered(pen, written, room, sight)
  for (const { cell, room, written } of laid) {
    const { fill, color } = written.style
    const behind = fill ? fillFor(theme, fill) : theme.paper
    const colour = cell[4] & FLAG.link && !color ? legible(theme.tint, behind) : inkFor(theme, color, behind)
    write(pen, written, room, colour, zoom)
  }
  for (const { cell, room } of all) {
    const [, , , , flags, extra] = cell
    if (extra?.icon) drawIcon(pen, extra.icon[0], extra.icon[1], room.x + 3 * zoom, room.y + (room.height - 14 * zoom) / 2, 14 * zoom)
    if (extra?.spark) {
      pen.save()
      pen.translate(room.x, room.y)
      pen.scale(zoom, zoom)
      drawPrims(pen, theme, extra.spark)
      pen.restore()
    }
    if (flags) drawMarks(pen, flags, room, theme, zoom, printing)
  }
}

export function drawCells(pen: Pen, part: Part, sight: Sight): void {
  const held = prepare(part)
  if (part.gridlines) gridlines(pen, part, sight)
  const all = placed(held, sight)
  fills(pen, held, all, sight)
  texts(pen, held, all, sight)
  borders(pen, held, all, sight)
}
