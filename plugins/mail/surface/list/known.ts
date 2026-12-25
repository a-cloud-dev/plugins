import type { ListData, ListRow, Tell } from './types.ts'

const MARGIN = 20

export type Known = Map<string, ListRow>

export function learn(known: Known, data: ListData): Known {
  const next: Known = new Map()
  const fresh = new Map(data.rows.map((row) => [row.id, row]))
  for (const id of data.order) {
    const row = fresh.get(id) ?? known.get(id)
    if (row) next.set(id, row)
  }
  return next
}

export function blank(id: string): HTMLLIElement {
  const line = document.createElement('li')
  line.className = 'row blank'
  line.dataset.id = id
  line.setAttribute('aria-busy', 'true')
  return line
}

function middleOf(list: HTMLElement): string {
  const { left, top, width, height } = list.getBoundingClientRect()
  const line = document.elementFromPoint(left + width / 2, top + height / 2)?.closest<HTMLElement>('.row')
  return line?.dataset.id ?? ''
}

export function askNear(list: HTMLElement, data: ListData, tell: Tell): void {
  const middle = middleOf(list)
  const at = data.order.indexOf(middle)
  const from = data.order.indexOf(data.rows[0]?.id ?? '')
  if (at < 0) return
  const isEarly = from > 0 && at < from + MARGIN
  const to = from + data.rows.length
  if (isEarly || (to < data.order.length && at >= to - MARGIN)) tell('near', middle)
}
