import type { Line, Page, Window } from '../types.ts'
import { shownX, shownY, type Hit, type Lens } from './lens.ts'

export type Break = { rows: boolean; line: number; at: number }

const BLUE = '#2f62c9'
const NEAR = 4

export const FLOWING = 2

export function lineNear(lines: readonly Line[], at: number): number {
  const held = lines.findLast(([, start]) => start <= at) ?? lines[0]
  if (!held) return 0
  const [index, start, size] = held
  return at - start > size / 2 ? index + 1 : index
}

export const placeOf = (lines: readonly Line[], line: number): number | null => {
  const next = lines.find(([index]) => index === line)
  if (next) return next[1]
  const before = lines.find(([index]) => index === line - 1)
  return before ? before[1] + before[2] : null
}

function around(pages: readonly Page[]): readonly [left: number, top: number, right: number, bottom: number] {
  return [Math.min(...pages.map(([x]) => x)), Math.min(...pages.map(([, y]) => y)), Math.max(...pages.map(([x, , width]) => x + width)), Math.max(...pages.map(([, y, , height]) => y + height))]
}

export function breakAt(lens: Lens, left: number, top: number, hit: Hit): Break | null {
  const { pages, rows, cols } = lens.window
  if (!pages.length || hit.head) return null
  const [first, highest, last, lowest] = around(pages)
  const room = NEAR / lens.zoom
  if (hit.x < first - room || hit.x > last + room || hit.y < highest - room || hit.y > lowest + room) return null
  const across = pages.flatMap(([x, , width]) => [x, x + width]).find((x) => Math.abs(shownX(lens, x) - left) <= NEAR)
  if (across !== undefined) return { rows: false, line: lineNear(cols, across), at: across }
  const down = pages.flatMap(([, y, , height]) => [y, y + height]).find((y) => Math.abs(shownY(lens, y) - top) <= NEAR)
  return down === undefined ? null : { rows: true, line: lineNear(rows, down), at: down }
}

export function drawBreaks(pen: CanvasRenderingContext2D, pages: Window['pages'], placed: (page: Page) => readonly [number, number, number, number]): void {
  pen.strokeStyle = BLUE
  pen.lineWidth = 2
  const stroke = (dashed: boolean, x0: number, y0: number, x1: number, y1: number) => {
    pen.setLineDash(dashed ? [7, 5] : [])
    pen.beginPath()
    pen.moveTo(x0, y0)
    pen.lineTo(x1, y1)
    pen.stroke()
  }
  for (const page of pages) {
    const [x, y, width, height] = placed(page)
    stroke(page[4] === FLOWING, x, y, x + width, y)
    stroke(page[5] === FLOWING, x, y, x, y + height)
  }
  const [left, top, right, bottom] = around(pages)
  const [x, y, width, height] = placed([left, top, right - left, bottom - top, 0, 0])
  pen.setLineDash([])
  pen.strokeRect(x, y, width, height)
}
