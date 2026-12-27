import type { SheetInfo } from './model.ts'

export const CSS_SCALE = 96 / 72
export const GAP = 12
export const EDGE = 16

export type Side = 'one' | 'two' | 'cover'
export type Placed = { top: number; left: number; width: number; height: number }
export type Layout = { sheets: Placed[]; width: number; height: number; zoom: number }

const SEAM = 4

export function rowOf(side: Side, page: number): number {
  if (side === 'one') return page
  return side === 'two' ? page - (page % 2) : Math.max(0, page - ((page + 1) % 2))
}

export function turned(side: Side, page: number, way: 1 | -1, last: number): number {
  const row = rowOf(side, page)
  if (way < 0) return row === 0 ? 0 : rowOf(side, row - 1)
  let next = page
  while (next <= last && rowOf(side, next) === row) next += 1
  return next > last ? page : next
}

export function arrange(pages: readonly SheetInfo[], zoom: number, side: Side = 'one'): Layout {
  const scale = zoom * CSS_SCALE
  const sizes = pages.map((page) => ({ width: Math.round(page.width * scale), height: Math.round(page.height * scale) }))
  const widest = sizes.reduce((most, { width }) => Math.max(most, width), 0)
  const middle = EDGE + widest + SEAM / 2
  const inner = side === 'one' ? widest : 2 * widest + SEAM
  let top = EDGE
  let tallest = 0
  const sheets = sizes.map((size, page) => {
    const row = rowOf(side, page)
    if (page > 0 && row === page) {
      top += tallest + GAP
      tallest = 0
    }
    tallest = Math.max(tallest, size.height)
    const right = side === 'cover' ? page % 2 === 0 : page % 2 === 1
    if (side === 'one') return { top, left: EDGE + (inner - size.width) / 2, ...size }
    return { top, left: right ? middle + SEAM / 2 : middle - SEAM / 2 - size.width, ...size }
  })
  return { sheets, width: inner + 2 * EDGE, height: top + tallest + EDGE, zoom }
}

function lastAt(layout: Layout, y: number): number {
  let low = 0
  let high = layout.sheets.length - 1
  while (low < high) {
    const middle = (low + high + 1) >> 1
    if ((layout.sheets[middle]?.top ?? 0) <= y) low = middle
    else high = middle - 1
  }
  return Math.max(0, low)
}

export function sheetAt(layout: Layout, y: number): number {
  const last = lastAt(layout, y)
  return last > 0 && layout.sheets[last - 1]?.top === layout.sheets[last]?.top ? last - 1 : last
}

export function visible(layout: Layout, top: number, height: number): readonly [first: number, last: number] {
  return [sheetAt(layout, top), lastAt(layout, top + height)]
}

export type Fit = 'width' | 'page' | null

export const heldPage = (kept: number, count: number): number => Math.max(0, Math.min(kept, count - 1))

export function fitted(fit: Exclude<Fit, null>, page: SheetInfo | undefined, widest: number, room: readonly [number, number], side: Side = 'one'): number {
  const broad = side === 'one' ? (fit === 'width' ? widest : (page?.width ?? widest)) : 2 * widest
  const wide = (room[0] - 2 * EDGE - (side === 'one' ? 0 : SEAM)) / (broad * CSS_SCALE)
  const high = (room[1] - 2 * EDGE) / ((page?.height ?? 842) * CSS_SCALE)
  return Math.min(6.4, Math.max(0.1, fit === 'width' ? wide : Math.min(wide, high)))
}

const STEPS = [0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6.4]

export const stepped = (zoom: number, way: 1 | -1): number => (way > 0 ? STEPS.find((step) => step > zoom + 0.005) : STEPS.findLast((step) => step < zoom - 0.005)) ?? zoom

export function spansOf(pages: readonly number[]): string {
  const spans: [number, number][] = []
  for (const page of [...pages].sort((a, b) => a - b)) {
    const last = spans.at(-1)
    if (last && last[1] === page - 1) last[1] = page
    else spans.push([page, page])
  }
  return spans.map(([from, to]) => (from === to ? String(from + 1) : `${from + 1}-${to + 1}`)).join(', ')
}

export function ranges(text: string, pages: number): number[] | null {
  const chosen = new Set<number>()
  for (const part of text.split(/[,;]/).map((held) => held.trim()).filter(Boolean)) {
    const found = /^(\d+)?\s*(?:([-–])\s*(\d+)?)?$/.exec(part)
    if (!found || (!found[1] && !found[3])) return null
    const from = Number(found[1] ?? 1)
    const to = found[2] ? Number(found[3] ?? pages) : from
    if (from < 1 || to > pages || from > to) return null
    for (let page = from; page <= to; page += 1) chosen.add(page - 1)
  }
  return chosen.size > 0 ? [...chosen].sort((a, b) => a - b) : null
}
