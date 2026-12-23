import type { SheetInfo } from './model.ts'

export const CSS_SCALE = 96 / 72
export const GAP = 12
export const EDGE = 16

export type Placed = { top: number; width: number; height: number }
export type Layout = { sheets: Placed[]; width: number; height: number; zoom: number }

export function arrange(pages: readonly SheetInfo[], zoom: number): Layout {
  const scale = zoom * CSS_SCALE
  let top = EDGE
  let widest = 0
  const sheets = pages.map((page) => {
    const placed = { top, width: Math.round(page.width * scale), height: Math.round(page.height * scale) }
    top += placed.height + GAP
    widest = Math.max(widest, placed.width)
    return placed
  })
  return { sheets, width: widest + 2 * EDGE, height: top - GAP + EDGE, zoom }
}

export function sheetAt(layout: Layout, y: number): number {
  let low = 0
  let high = layout.sheets.length - 1
  while (low < high) {
    const middle = (low + high + 1) >> 1
    if ((layout.sheets[middle]?.top ?? 0) <= y) low = middle
    else high = middle - 1
  }
  return Math.max(0, low)
}

export function visible(layout: Layout, top: number, height: number): readonly [first: number, last: number] {
  return [sheetAt(layout, top), sheetAt(layout, top + height)]
}

export type Fit = 'width' | 'page' | null

export function fitted(fit: Exclude<Fit, null>, page: SheetInfo | undefined, widest: number, room: readonly [number, number]): number {
  const wide = (room[0] - 2 * EDGE) / ((fit === 'width' ? widest : (page?.width ?? widest)) * CSS_SCALE)
  const high = (room[1] - 2 * EDGE) / ((page?.height ?? 842) * CSS_SCALE)
  return Math.min(6.4, Math.max(0.1, fit === 'width' ? wide : Math.min(wide, high)))
}

const STEPS = [0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6.4]

export const stepped = (zoom: number, way: 1 | -1): number => (way > 0 ? STEPS.find((step) => step > zoom + 0.005) : STEPS.findLast((step) => step < zoom - 0.005)) ?? zoom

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
