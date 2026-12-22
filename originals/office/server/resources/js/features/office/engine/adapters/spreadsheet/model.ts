import type { Axis, CellBox, GridCell, GridView, Rect, Scroll, Span } from './types'

export const MAX_ROW = 1_048_575
export const MAX_COL = 16_383

export function columnName(col: number): string {
  let name = ''
  for (let n = col + 1; n > 0; n = Math.floor((n - 1) / 26)) name = String.fromCharCode(65 + ((n - 1) % 26)) + name
  return name
}

export function cellName(row: number, col: number): string {
  return `${columnName(col)}${row + 1}`
}

export function offsets(sizes: readonly number[]): number[] {
  const result: number[] = []
  let at = 0
  for (const size of sizes) {
    result.push(at)
    at += size
  }
  return result
}

export function total(sizes: readonly number[]): number {
  return sizes.reduce((sum, size) => sum + size, 0)
}

export function spanOf(axis: Axis, from: number, to: number): Span | null {
  const starts = offsets(axis.sizes)
  const first = axis.index.findIndex((i) => i >= from && i <= to)
  if (first < 0) return null
  let last = first
  axis.index.forEach((i, position) => {
    if (i >= from && i <= to) last = position
  })
  const start = starts[first] ?? 0
  const end = (starts[last] ?? 0) + (axis.sizes[last] ?? 0)
  return { start, size: end - start }
}

export function rectOf(columns: Axis, rows: Axis, box: CellBox): Rect | null {
  const x = spanOf(columns, box.x, box.x + box.w - 1)
  const y = spanOf(rows, box.y, box.y + box.h - 1)
  return x && y ? { left: x.start, top: y.start, width: x.size, height: y.size } : null
}

export function positionAt(axis: Axis, offset: number): number | null {
  const starts = offsets(axis.sizes)
  for (let position = axis.index.length - 1; position >= 0; position -= 1) {
    if (offset >= (starts[position] ?? 0)) {
      const size = axis.sizes[position] ?? 0
      return offset < (starts[position] ?? 0) + size ? (axis.index[position] ?? null) : null
    }
  }
  return null
}

export function visibleCount(extent: number, size: number): number {
  return Math.max(1, Math.ceil(extent / Math.max(1, size)) + 1)
}

export function clampScroll(scroll: Scroll, freeze: { rows: number; cols: number } | null): Scroll {
  return {
    row: Math.min(MAX_ROW, Math.max(freeze?.rows ?? 0, scroll.row)),
    col: Math.min(MAX_COL, Math.max(freeze?.cols ?? 0, scroll.col)),
  }
}

export function revealed(scroll: Scroll, active: { row: number; col: number }, shown: { rows: number; cols: number }, freeze: { rows: number; cols: number } | null): Scroll {
  const frozenRows = freeze?.rows ?? 0
  const frozenCols = freeze?.cols ?? 0
  let { row, col } = scroll
  if (active.row >= frozenRows) {
    if (active.row < row) row = active.row
    if (active.row >= row + shown.rows - 1) row = active.row - shown.rows + 2
  }
  if (active.col >= frozenCols) {
    if (active.col < col) col = active.col
    if (active.col >= col + shown.cols - 1) col = active.col - shown.cols + 2
  }
  return clampScroll({ row, col }, freeze)
}

export function parseCell(name: string): { row: number; col: number } | null {
  const match = /^\$?([A-Za-z]{1,3})\$?(\d{1,7})$/.exec(name.trim())
  if (!match?.[1] || !match[2]) return null
  let col = 0
  for (const letter of match[1].toUpperCase()) col = col * 26 + (letter.charCodeAt(0) - 64)
  return { row: Number(match[2]) - 1, col: col - 1 }
}

export function rangeName(from: { row: number; col: number }, to: { row: number; col: number }): string {
  const top = Math.min(from.row, to.row)
  const bottom = Math.max(from.row, to.row)
  const left = Math.min(from.col, to.col)
  const right = Math.max(from.col, to.col)
  return top === bottom && left === right ? cellName(top, left) : `${cellName(top, left)}:${cellName(bottom, right)}`
}

export type KeyAction = { id: string; params: Record<string, unknown> }

type KeyInfo = { key: string; shift: boolean; mod: boolean }

const ARROWS: Readonly<Record<string, [number, number]>> = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] }

export function navigation(event: KeyInfo, page: number): KeyAction | null {
  const arrow = ARROWS[event.key]
  if (arrow) return { id: 'selection.move', params: { dr: arrow[0], dc: arrow[1], extend: event.shift, jump: event.mod } }
  if (event.key === 'PageDown' || event.key === 'PageUp') return { id: 'selection.move', params: { dr: event.key === 'PageDown' ? page : -page, dc: 0, extend: event.shift } }
  if (event.key === 'Home') return event.mod ? { id: 'edit.goTo', params: { reference: 'A1' } } : { id: 'selection.move', params: { dr: 0, dc: -MAX_COL, extend: event.shift } }
  if (event.key === 'Tab') return { id: 'selection.move', params: { dr: 0, dc: event.shift ? -1 : 1 } }
  if (event.key === 'Enter') return { id: 'selection.move', params: { dr: event.shift ? -1 : 1, dc: 0 } }
  return null
}

export function isTyping(event: { key: string; mod: boolean; alt: boolean }): boolean {
  return event.key.length === 1 && !event.mod && !event.alt
}

export function cellsByPosition(cells: readonly GridCell[]): Map<string, GridCell> {
  return new Map(cells.map((cell) => [`${cell.r}:${cell.c}`, cell]))
}

export function dragTarget(source: { top: number; left: number; bottom: number; right: number }, to: { row: number; col: number }): { top: number; left: number; bottom: number; right: number } {
  const down = to.row - source.bottom
  const right = to.col - source.right
  if (Math.abs(down) >= Math.abs(right)) return { ...source, bottom: Math.max(source.bottom, to.row) }
  return { ...source, right: Math.max(source.right, to.col) }
}

export function scaled(view: GridView, zoom: number): GridView {
  return zoom === 1 ? view : { ...view, colWidths: view.colWidths.map((w) => w * zoom), rowHeights: view.rowHeights.map((h) => h * zoom) }
}
