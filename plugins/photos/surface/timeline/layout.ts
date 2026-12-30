export type Frame = { width: number; height: number }

export type Day = { day: number; first: number; count: number; top: number; column: number }

export type Spot = { left: number; top: number; size: number }

export type Layout = { days: readonly Day[]; columns: number; size: number; height: number; total: number }

export const HEAD = 44
export const GAP = 4
const WIDE_CELL = 176
const NARROW_CELL = 112
const NARROW = 640

export function layOut(pairs: readonly number[], width: number): Layout {
  const wish = width < NARROW ? NARROW_CELL : WIDE_CELL
  const columns = Math.max(3, Math.round((width + GAP) / (wish + GAP)))
  const size = (width - GAP * (columns - 1)) / columns
  const days: Day[] = []
  let [top, height, first, used] = [0, 0, 0, columns]
  for (let at = 0; at + 1 < pairs.length; at += 2) {
    const count = pairs[at + 1] ?? 0
    const isBeside = used + count <= columns
    if (!isBeside) {
      top = height
      used = 0
      height += HEAD + Math.ceil(count / columns) * (size + GAP)
    }
    days.push({ day: pairs[at] ?? 0, first, count, top, column: used })
    first += count
    used = count > columns ? columns : used + count
  }
  return { days, columns, size, height, total: first }
}

function lastBefore(days: readonly Day[], isAfter: (day: Day) => boolean): number {
  let low = 0
  let high = days.length
  while (low < high) {
    const middle = (low + high) >> 1
    const day = days[middle]
    if (day && !isAfter(day)) low = middle + 1
    else high = middle
  }
  return Math.max(0, low - 1)
}

export const dayOf = ({ days }: Layout, index: number): Day | undefined => days[lastBefore(days, (day) => day.first > index)]

export function spotOf(layout: Layout, index: number): Spot {
  const { columns, size } = layout
  const day = dayOf(layout, index)
  if (!day) return { left: 0, top: 0, size }
  const place = day.column + index - day.first
  return { left: (place % columns) * (size + GAP), top: day.top + HEAD + Math.floor(place / columns) * (size + GAP), size }
}

function firstBeside({ days }: Layout, at: number): number {
  let first = at
  while (first > 0 && days[first - 1]?.top === days[at]?.top) first -= 1
  return first
}

export function daysBetween(layout: Layout, top: number, bottom: number): readonly Day[] {
  const { days } = layout
  const from = firstBeside(layout, lastBefore(days, (day) => day.top > top))
  const to = lastBefore(days, (day) => day.top > bottom)
  return days.slice(from, to + 1)
}

export function rangeBetween(layout: Layout, top: number, bottom: number): { from: number; to: number } {
  const { columns, size, total } = layout
  const days = daysBetween(layout, top, bottom)
  const [upper, lower] = [days[0], days.at(-1)]
  if (!upper || !lower) return { from: 0, to: 0 }
  const rows = (day: Day, at: number) => Math.max(0, Math.floor((at - day.top - HEAD) / (size + GAP)))
  const from = upper.count > columns ? upper.first + Math.min(upper.count, rows(upper, top) * columns) : upper.first
  const to = lower.count > columns ? lower.first + Math.min(lower.count, (rows(lower, bottom) + 1) * columns) : lower.first + lower.count
  return { from: Math.min(from, total), to: Math.min(Math.max(from, to), total) }
}

type Row = { first: number; last: number }

function rowOf(layout: Layout, index: number): Row {
  const { columns, days } = layout
  const at = lastBefore(days, (day) => day.first > index)
  const day = days[at]
  if (!day) return { first: 0, last: 0 }
  if (day.count > columns) {
    const first = index - ((index - day.first) % columns)
    return { first, last: Math.min(first + columns, day.first + day.count) - 1 }
  }
  let end = at
  while (days[end + 1]?.top === day.top) end += 1
  const last = days[end] ?? day
  return { first: days[firstBeside(layout, at)]?.first ?? day.first, last: last.first + last.count - 1 }
}

export function step(layout: Layout, index: number, key: string): number {
  const last = Math.max(0, layout.total - 1)
  const row = rowOf(layout, index)
  const into = (other: Row) => Math.min(other.last, other.first + index - row.first)
  switch (key) {
    case 'ArrowLeft': return Math.max(0, index - 1)
    case 'ArrowRight': return Math.min(last, index + 1)
    case 'ArrowDown': return row.last < last ? into(rowOf(layout, row.last + 1)) : index
    case 'ArrowUp': return row.first > 0 ? into(rowOf(layout, row.first - 1)) : index
    case 'Home': return 0
    case 'End': return last
    default: return index
  }
}
