import type { Layout } from './layout.ts'

export type Month = { year: number; month: number; top: number }

const DAY_MS = 86_400_000

export const dateOf = (day: number): Date => new Date(day * DAY_MS)

export function monthsOf({ days }: Layout): readonly Month[] {
  const months: Month[] = []
  for (const { day, top } of days) {
    const date = dateOf(day)
    const [year, month] = [date.getUTCFullYear(), date.getUTCMonth()]
    const last = months.at(-1)
    if (last?.year !== year || last.month !== month) months.push({ year, month, top })
  }
  return months
}

export function monthAt(months: readonly Month[], top: number): number {
  const after = months.findIndex((month) => month.top > top)
  return after === -1 ? months.length - 1 : Math.max(0, after - 1)
}

export type Mark = { year: number; at: number }

function yearsOf(months: readonly Month[], height: number): readonly { year: number; top: number; long: number }[] {
  const starts = months.filter(({ year }, at) => months[at - 1]?.year !== year)
  return starts.map(({ year, top }, at) => ({ year, top, long: (starts[at + 1]?.top ?? height) - top }))
}

export function marksOf(months: readonly Month[], height: number, room: number, least: number): readonly Mark[] {
  const kept: { year: number; at: number; long: number }[] = []
  for (const { year, top, long } of yearsOf(months, height)) {
    const at = height > 0 ? (top / height) * room : 0
    const last = kept.at(-1)
    const isCrowded = last !== undefined && at - last.at < least
    if (isCrowded && last.long >= long) continue
    if (isCrowded) kept.pop()
    kept.push({ year, at, long })
  }
  return kept.map(({ year, at }) => ({ year, at }))
}
