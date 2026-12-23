import { addDays } from './model.ts'

export type Entry<T> = { from: string; until: string; what: T }
type Placed<T> = Entry<T> & { line: number }
export type Slot<T> = { what: T; part: 'whole' | 'start' | 'middle' | 'end' } | null
export type Week<T> = { days: string[]; lines: Slot<T>[][]; more: number[] }

const WEEK_DAYS = 7

export function weekOf(day: string, starts: number): string[] {
  const back = (new Date(`${day}T00:00:00Z`).getUTCDay() - starts + WEEK_DAYS) % WEEK_DAYS
  const first = addDays(day, -back)
  return Array.from({ length: WEEK_DAYS }, (_, at) => addDays(first, at))
}

export function monthOf(day: string, starts: number): string[][] {
  const month = day.slice(0, 7)
  const weeks = [weekOf(`${month}-01`, starts)]
  while (addDays(weeks.at(-1)![6]!, 1).startsWith(month)) weeks.push(weekOf(addDays(weeks.at(-1)![6]!, 1), starts))
  return weeks
}

export function monthBeside(day: string, step: number): string {
  const [year = 0, month = 1] = day.split('-').map(Number)
  return new Date(Date.UTC(year, month - 1 + step, 1)).toISOString().slice(0, 10)
}

function placed<T>(entries: Entry<T>[], days: string[]): Placed<T>[] {
  const [first, last] = [days[0]!, days.at(-1)!]
  const free: string[] = []
  const begins = (entry: Entry<T>) => (entry.from < first ? first : entry.from)
  return entries
    .filter((entry) => entry.from <= last && entry.until >= first)
    .sort((a, b) => begins(a).localeCompare(begins(b)))
    .map((entry) => {
      const found = free.findIndex((until) => until < entry.from)
      const line = found === -1 ? free.length : found
      free[line] = entry.until
      return { ...entry, line }
    })
}

function partOf<T>(entry: Entry<T>, day: string, first: string): NonNullable<Slot<T>>['part'] {
  if (entry.from === entry.until) return 'whole'
  if (day === entry.until) return 'end'
  return day === entry.from || day === first ? 'start' : 'middle'
}

export function layOut<T>(entries: Entry<T>[], days: string[], most: number): Week<T> {
  const held = placed(entries, days)
  const count = Math.min(most, Math.max(0, ...held.map((entry) => entry.line + 1)))
  const on = (day: string) => held.filter((entry) => entry.from <= day && entry.until >= day)
  const slot = (day: string, line: number): Slot<T> => {
    const entry = on(day).find((one) => one.line === line)
    return entry ? { what: entry.what, part: partOf(entry, day, days[0]!) } : null
  }
  return {
    days,
    lines: Array.from({ length: count }, (_, line) => days.map((day) => slot(day, line))),
    more: days.map((day) => on(day).filter((entry) => entry.line >= most).length),
  }
}

export const daysBetween = (from: string, to: string): number => Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000)

export type Dated = { startDate: string | null; dueDate: string | null }

export function movedTo(issue: Dated, from: string | null, to: string | null): Dated {
  if (to === null) return { startDate: null, dueDate: null }
  if (from === null) return { startDate: null, dueDate: to }
  const shift = daysBetween(from, to)
  const by = (date: string | null) => (date === null ? null : addDays(date, shift))
  return { startDate: by(issue.startDate), dueDate: by(issue.dueDate) }
}

export function dayIn(issue: Dated, days: string[]): string | null {
  const own = [issue.dueDate, issue.startDate].find((date) => date !== null && days.includes(date))
  if (own) return own
  const [from, until] = [issue.startDate ?? issue.dueDate, issue.dueDate ?? issue.startDate]
  return from !== null && until !== null && from < days[0]! && until > days.at(-1)! ? days[0]! : null
}
