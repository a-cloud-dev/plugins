import type { Found } from './types.ts'

export const PAGE_ROWS = 50

type Turn = 'previous' | 'next'

export function paging({ offset, page }: Found, onPage: (offset: number) => void) {
  if (page.total <= PAGE_ROWS) return {}
  return {
    page: { from: offset + 1, to: Math.min(offset + PAGE_ROWS, page.total), total: page.total },
    onPage: (turn: Turn) => onPage(turn === 'next' ? offset + PAGE_ROWS : Math.max(0, offset - PAGE_ROWS)),
  }
}
