import type { SheetInfo } from './model.ts'

export type Layout = 'one' | 'two' | 'four' | 'booklet'
export type Paper = Pick<SheetInfo, 'width' | 'height'>
export type Placed = { page: number; left: number; top: number; width: number; height: number }
export type Printed = { paper: Paper; placed: Placed[] }

type Page = Paper & { page: number }

const MARGIN = 14
const GRID = { two: 2, four: 4, booklet: 2 } as const

function booklet(pages: readonly Page[]): (Page | null)[] {
  const all: (Page | null)[] = [...pages, ...Array<null>((4 - (pages.length % 4)) % 4).fill(null)]
  return Array.from({ length: all.length / 2 }, (_, side) => {
    const [early, late] = [all[side] ?? null, all[all.length - 1 - side] ?? null]
    return side % 2 === 0 ? [late, early] : [early, late]
  }).flat()
}

function fitted(page: Page, cell: { left: number; top: number; width: number; height: number }): Placed {
  const by = Math.min((cell.width - 2 * MARGIN) / page.width, (cell.height - 2 * MARGIN) / page.height)
  const [width, height] = [page.width * by, page.height * by]
  return { page: page.page, left: cell.left + (cell.width - width) / 2, top: cell.top + (cell.height - height) / 2, width, height }
}

export function imposed(pages: readonly Page[], layout: Layout): Printed[] {
  const [first] = pages
  if (!first) return []
  if (layout === 'one') return pages.map(({ page, width, height }) => ({ paper: { width, height }, placed: [{ page, left: 0, top: 0, width, height }] }))
  const each = GRID[layout]
  const paper = each === 2 ? { width: first.height, height: first.width } : { width: first.width, height: first.height }
  const across = each === 4 || paper.width >= paper.height ? 2 : 1
  const down = each / across
  const order = layout === 'booklet' ? booklet(pages) : pages
  const cell = { width: paper.width / across, height: paper.height / down }
  return Array.from({ length: Math.ceil(order.length / each) }, (_, sheet) => ({
    paper,
    placed: order.slice(sheet * each, (sheet + 1) * each).flatMap((page, at) => (page ? [fitted(page, { ...cell, left: (at % across) * cell.width, top: Math.floor(at / across) * cell.height })] : [])),
  }))
}
