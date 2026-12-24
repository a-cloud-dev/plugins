import { LAST_COL, LAST_ROW } from '../names.ts'
import type { Frame, Line, Window } from '../types.ts'

export type Lens = {
  window: Window
  zoom: number
  scroll: readonly [x: number, y: number]
  size: readonly [width: number, height: number]
  heads: readonly [width: number, height: number]
}

export type Quarter = { frozenRows: boolean; frozenCols: boolean; clip: Frame; offset: readonly [x: number, y: number] }

export type Hit = { row: number; col: number; head: 'row' | 'col' | 'corner' | null; x: number; y: number }

export const shownX = ({ window, zoom, scroll, heads }: Lens, x: number): number => heads[0] + (x < window.frozen[1] ? x : x - scroll[0]) * zoom
export const shownY = ({ window, zoom, scroll, heads }: Lens, y: number): number => heads[1] + (y < window.frozen[0] ? y : y - scroll[1]) * zoom

export function sheetPoint({ window, zoom, scroll, heads }: Lens, left: number, top: number): readonly [x: number, y: number] {
  const x = (left - heads[0]) / zoom
  const y = (top - heads[1]) / zoom
  return [x < window.frozen[1] ? x : x + scroll[0], y < window.frozen[0] ? y : y + scroll[1]]
}

export function lineAt(lines: readonly Line[], at: number, last: number): number {
  let low = 0
  let high = lines.length - 1
  while (low < high) {
    const middle = (low + high + 1) >> 1
    if ((lines[middle]?.[1] ?? 0) <= at) low = middle
    else high = middle - 1
  }
  const found = lines[low]
  if (!found) return 0
  const past = at - (found[1] + found[2])
  if (past < 0) return found[0]
  const next = lines[low + 1]
  return next ? next[0] : Math.min(last, found[0] + 1 + Math.floor(past / Math.max(found[2], 12)))
}

export function hitAt(lens: Lens, left: number, top: number): Hit {
  const [x, y] = sheetPoint(lens, left, top)
  const inRows = left < lens.heads[0]
  const inCols = top < lens.heads[1]
  return { row: lineAt(lens.window.rows, y, LAST_ROW), col: lineAt(lens.window.cols, x, LAST_COL), head: inRows && inCols ? 'corner' : inRows ? 'row' : inCols ? 'col' : null, x, y }
}

export function quarters({ window, zoom, scroll, size, heads }: Lens): Quarter[] {
  const [frozenY, frozenX] = window.frozen
  const [wide, high] = [frozenX * zoom, frozenY * zoom]
  const [left, top] = heads
  const all: Quarter[] = []
  for (const frozenRows of [false, true]) {
    for (const frozenCols of [false, true]) {
      if ((frozenRows && !high) || (frozenCols && !wide)) continue
      const clip: Frame = [frozenCols ? left : left + wide, frozenRows ? top : top + high, frozenCols ? wide : size[0] - left - wide, frozenRows ? high : size[1] - top - high]
      if (clip[2] <= 0 || clip[3] <= 0) continue
      all.push({ frozenRows, frozenCols, clip, offset: [left - (frozenCols ? 0 : scroll[0] * zoom), top - (frozenRows ? 0 : scroll[1] * zoom)] })
    }
  }
  return all
}

function drawnParts([from, to]: readonly [number, number], gaps: (readonly [number, number])[]): (readonly [number, number])[] {
  const parts: (readonly [number, number])[] = []
  let at = from
  for (const [start, end] of gaps.sort((one, other) => one[0] - other[0])) {
    if (start > at) parts.push([at, Math.min(start, to)])
    at = Math.max(at, end)
  }
  return at < to ? [...parts, [at, to]] : parts
}

export function frozenLines(lens: Lens): Frame[] {
  const { window, zoom, scroll, size, heads } = lens
  const [high, wide] = window.frozen
  const lines: Frame[] = []
  if (high) {
    const gaps = window.merges.flatMap(([, , , , x, y, width, height]) => (scroll[1] || y >= high || y + height <= high ? [] : [[Math.max(heads[0] + (x < wide ? 0 : wide * zoom), shownX(lens, x)), shownX(lens, x + width - 1 / zoom)] as const]))
    const at = Math.round(heads[1] + high * zoom) - 1
    lines.push(...drawnParts([heads[0], size[0]], gaps).map(([from, to]): Frame => [from, at, to - from, 1]))
  }
  if (wide) {
    const gaps = window.merges.flatMap(([, , , , x, y, width, height]) => (scroll[0] || x >= wide || x + width <= wide ? [] : [[Math.max(heads[1] + (y < high ? 0 : high * zoom), shownY(lens, y)), shownY(lens, y + height - 1 / zoom)] as const]))
    const at = Math.round(heads[0] + wide * zoom) - 1
    lines.push(...drawnParts([heads[1], size[1]], gaps).map(([from, to]): Frame => [at, from, 1, to - from]))
  }
  return lines
}

const nearest = (lines: readonly Line[], index: number): Line | undefined => lines.find(([at]) => at >= index) ?? lines.at(-1)

export function spanOf(lines: readonly Line[], from: number, to: number, end: number): readonly [start: number, size: number] {
  const first = nearest(lines, from)
  const last = [...lines].reverse().find(([at]) => at <= to) ?? lines[0]
  if (!first || !last || last[0] < from || first[0] > to) return [0, -1]
  const stop = last[0] < to && last === lines.at(-1) ? end : last[1] + last[2]
  return [first[1], stop - first[1]]
}

export const FAR = 1e7

export function frameOf(window: Window, [top, left, bottom, right]: readonly [number, number, number, number]): Frame | null {
  const [x, width] = spanOf(window.cols, left, right, FAR)
  const [y, height] = spanOf(window.rows, top, bottom, FAR)
  return width < 0 || height < 0 ? null : [x, y, width, height]
}
