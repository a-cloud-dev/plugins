import { dateOf } from './model.ts'
import type { IssueRow } from './types.ts'

export const ZOOMS = ['week', 'month', 'quarter'] as const
export type Zoom = (typeof ZOOMS)[number]

export const NO_DATE = 'none'

export type Period = { id: string; title: string; from: string; to: string; isNow: boolean }

const DAY = 86_400_000
const COUNT: Record<Zoom, number> = { week: 12, month: 12, quarter: 8 }

const iso = (time: number): string => new Date(time).toISOString().slice(0, 10)
const time = (date: string): number => Date.parse(`${date}T00:00:00Z`)

function startOf(zoom: Zoom, at: number): number {
  const date = new Date(at)
  if (zoom === 'week') return at - ((date.getUTCDay() + 6) % 7) * DAY
  const month = zoom === 'month' ? date.getUTCMonth() : Math.floor(date.getUTCMonth() / 3) * 3
  return Date.UTC(date.getUTCFullYear(), month, 1)
}

function step(zoom: Zoom, start: number, count: number): number {
  if (zoom === 'week') return start + count * 7 * DAY
  const date = new Date(start)
  return Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + count * (zoom === 'month' ? 1 : 3), 1)
}

function titleOf(zoom: Zoom, start: number, locale: string): string {
  const date = new Date(start)
  if (zoom === 'quarter') return `Q${Math.floor(date.getUTCMonth() / 3) + 1} ${date.getUTCFullYear()}`
  const parts = zoom === 'week' ? ({ day: 'numeric', month: 'short' } as const) : ({ month: 'short', year: 'numeric' } as const)
  return new Intl.DateTimeFormat(locale, { ...parts, timeZone: 'UTC' }).format(date)
}

const beginning = (epic: IssueRow): string | null => epic.startDate ?? epic.dueDate

export function periodsFor(zoom: Zoom, epics: IssueRow[], locale: string, now = Date.now()): Period[] {
  const today = startOf(zoom, time(iso(now)))
  const dated = epics.filter((epic) => !epic.resolved).map(beginning).filter((date): date is string => date !== null).map((date) => startOf(zoom, time(date)))
  const first = Math.max(Math.min(today, ...dated), step(zoom, today, -4))
  return Array.from({ length: COUNT[zoom] }, (_, index) => {
    const start = step(zoom, first, index)
    return { id: iso(start), title: titleOf(zoom, start, locale), from: iso(start), to: iso(step(zoom, start, 1) - DAY), isNow: start === today }
  })
}

export function periodOf(epic: IssueRow, periods: Period[]): string {
  const date = beginning(epic)
  if (date === null) return NO_DATE
  const found = periods.find((period) => date <= period.to)
  return (found ?? periods.at(-1))?.id ?? NO_DATE
}

export function moved(epic: IssueRow, column: string, periods: Period[]): { startDate: string | null; dueDate: string | null } {
  const period = periods.find((entry) => entry.id === column)
  if (!period) return { startDate: null, dueDate: null }
  const start = beginning(epic)
  if (start === null || epic.dueDate === null) return { startDate: period.from, dueDate: epic.dueDate ?? period.to }
  return { startDate: period.from, dueDate: iso(time(period.from) + time(epic.dueDate) - time(start)) }
}

export function span(epic: IssueRow, t: (key: string) => string): string | undefined {
  const dates = [epic.startDate, epic.dueDate].filter((date): date is string => date !== null)
  return dates.length === 0 ? undefined : dates.map((date) => dateOf(date, t)).join(' – ')
}
