import { addDays } from './model.ts'

const WEEK_DAYS = 7

export function weekOf(day: string, starts: number): string[] {
  const back = (new Date(`${day}T00:00:00Z`).getUTCDay() - starts + WEEK_DAYS) % WEEK_DAYS
  const first = addDays(day, -back)
  return Array.from({ length: WEEK_DAYS }, (_, at) => addDays(first, at))
}

export function daysOf(day: string): string[] {
  const [first, next] = [`${day.slice(0, 7)}-01`, monthBeside(day, 1)]
  return Array.from({ length: daysBetween(first, next) }, (_, at) => addDays(first, at))
}

export function monthBeside(day: string, step: number): string {
  const [year = 0, month = 1] = day.split('-').map(Number)
  return new Date(Date.UTC(year, month - 1 + step, 1)).toISOString().slice(0, 10)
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

export function afterChange(issue: Dated, start: string, end: string, kind: 'move' | 'resize'): Dated {
  const last = end > start ? addDays(end, -1) : start
  if (kind === 'move') return { startDate: issue.startDate === null ? null : start, dueDate: issue.dueDate === null ? null : last }
  return { startDate: start === last && issue.startDate === null ? null : start, dueDate: last }
}
