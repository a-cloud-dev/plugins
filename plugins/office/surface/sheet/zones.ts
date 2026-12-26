import { filterRoom } from './draw/marks.ts'
import { breakAt, type Break } from './draw/breaks.ts'
import { knobs, levelButtons, type Knob } from './draw/heads.ts'
import { leafAt } from './draw/leaves.ts'
import { frameOf, hitAt, shownX, shownY, type Hit, type Lens } from './draw/lens.ts'
import { keyOf, prepare } from './draw/prepared.ts'
import { FLAG, type Area, type Frame, type Line, type Thing, type View } from './types.ts'
import { thingAt } from './stage.ts'

export type Zone =
  | { kind: 'cell' | 'rim' | 'margin' | 'desk' | 'head' | 'filter' | 'box' | 'handle' | 'border'; hit: Hit }
  | { kind: 'edge'; hit: Hit; line: Line; rows: boolean }
  | { kind: 'break'; hit: Hit; held: Break }
  | { kind: 'thing'; hit: Hit; thing: Thing }
  | { kind: 'knob'; hit: Hit; knob: Knob }
  | { kind: 'level'; hit: Hit; level: number; rows: boolean }

const NEAR = 4

function edgeAt(lens: Lens, left: number, top: number, hit: Hit): { line: Line; rows: boolean } | null {
  if (hit.head !== 'row' && hit.head !== 'col') return null
  const rows = hit.head === 'row'
  const at = rows ? top : left
  const lines = rows ? lens.window.rows : lens.window.cols
  const place = (line: Line) => (rows ? shownY(lens, line[1]) : shownX(lens, line[1])) + line[2] * lens.zoom
  const line = lines.findLast((held) => Math.abs(place(held) - at) <= NEAR)
  return line ? { line, rows } : null
}

const inside = ([x, y, width, height]: Frame, left: number, top: number, by: number): boolean => left >= x - by && left <= x + width + by && top >= y - by && top <= y + height + by

function markAt(lens: Lens, hit: Hit): 'filter' | 'box' | null {
  const held = prepare(lens.window)
  const merge = held.covers(hit.row, hit.col)
  const cell = held.cells.get(merge ? keyOf(merge[0], merge[1]) : keyOf(hit.row, hit.col))
  const area: Area = merge ? [merge[0], merge[1], merge[2], merge[3]] : [hit.row, hit.col, hit.row, hit.col]
  const frame = cell && frameOf(lens.window, area)
  if (!frame) return null
  const room = { x: frame[0], y: frame[1], width: frame[2], height: frame[3] }
  if (cell[4] & FLAG.filter) {
    const at = filterRoom(room, 1)
    if (hit.x >= at.x && hit.y >= at.y) return 'filter'
  }
  const middle = Math.abs(hit.x - room.x - room.width / 2) < 10 && Math.abs(hit.y - room.y - room.height / 2) < 10
  return cell[4] & FLAG.box && middle ? 'box' : null
}

function selectionAt(lens: Lens, view: View, left: number, top: number): 'handle' | 'border' | null {
  const range = view.ranges.length === 1 ? view.ranges[0] : undefined
  const frame = range && frameOf(lens.window, range)
  if (!frame) return null
  const at: Frame = [shownX(lens, frame[0]), shownY(lens, frame[1]), frame[2] * lens.zoom, frame[3] * lens.zoom]
  const corner: Frame = [at[0] + at[2] - 5, at[1] + at[3] - 5, 9, 9]
  if (inside(corner, left, top, 1)) return 'handle'
  return inside(at, left, top, 2) && !inside(at, left, top, -3) ? 'border' : null
}

export function zoneAt(lens: Lens, view: View, left: number, top: number, readOnly: boolean): Zone {
  const hit = hitAt(lens, left, top)
  if (hit.head) {
    const knob = knobs(lens).find(({ x, y }) => Math.abs(x - left) < 8 && Math.abs(y - top) < 8)
    if (knob) return { kind: 'knob', hit, knob }
    const level = levelButtons(lens).find(({ x, y }) => Math.abs(x - left) < 7 && Math.abs(y - top) < 7)
    if (level) return { kind: 'level', hit, level: level.level, rows: level.rows }
    const edge = readOnly ? null : edgeAt(lens, left, top, hit)
    return edge ? { kind: 'edge', hit, ...edge } : { kind: 'head', hit }
  }
  const place = leafAt(lens.window, hit.x, hit.y)
  if (place !== 'body' && !(selectionAt(lens, view, left, top) === 'handle' && !readOnly)) return { kind: place, hit }
  const thing = thingAt(lens.window, hit.x, hit.y)
  if (thing) return { kind: 'thing', hit, thing }
  const chosen = readOnly ? null : selectionAt(lens, view, left, top)
  const held = readOnly || chosen === 'handle' ? null : breakAt(lens, left, top, hit)
  if (held) return { kind: 'break', hit, held }
  const mark = readOnly ? null : (chosen ?? markAt(lens, hit))
  return { kind: mark ?? 'cell', hit }
}

const CURSORS: Partial<Record<Zone['kind'], string>> = { cell: 'cell', handle: 'crosshair', border: 'move', filter: 'pointer', box: 'pointer', thing: 'move', knob: 'pointer', level: 'pointer', rim: 'pointer', margin: 'default', desk: 'default' }

export function cursorOf(zone: Zone): string {
  if (zone.kind === 'break') return zone.held.rows ? 'ns-resize' : 'ew-resize'
  if (zone.kind === 'edge') return zone.rows ? 'row-resize' : 'col-resize'
  if (zone.kind === 'head') return zone.hit.head === 'row' ? 'e-resize' : zone.hit.head === 'col' ? 's-resize' : 'cell'
  return CURSORS[zone.kind] ?? 'cell'
}
