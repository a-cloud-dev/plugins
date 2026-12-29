import type { Texts } from './format.ts'

type Moment = { label: string; at: string }

const at = (now: Date, days: number, hour: number): string => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour).toISOString()
const until = (now: Date, weekday: number): number => (weekday - now.getDay() + 7) % 7 || 7

export function snoozes(t: Texts, now = new Date()): Moment[] {
  const found: Moment[] = []
  if (now.getHours() < 17) found.push({ label: t('when.evening'), at: at(now, 0, 18) })
  found.push({ label: t('when.tomorrow'), at: at(now, 1, 8) })
  if (now.getDay() > 0 && now.getDay() < 5) found.push({ label: t('when.weekend'), at: at(now, until(now, 6), 8) })
  if (now.getDay() !== 0) found.push({ label: t('when.week'), at: at(now, until(now, 1), 8) })
  return found
}

export function departures(t: Texts, now = new Date()): Moment[] {
  const found: Moment[] = [
    { label: t('when.morning'), at: at(now, 1, 8) },
    { label: t('when.afternoon'), at: at(now, 1, 13) },
  ]
  if (now.getDay() !== 0) found.push({ label: t('when.monday'), at: at(now, until(now, 1), 8) })
  return found
}

export const asDay = (day: Date): string => [day.getFullYear(), day.getMonth() + 1, day.getDate()].map((part) => String(part).padStart(2, '0')).join('-')

export function startOf(day: string): Date | null {
  const [year, month, date] = day.split('-').map(Number)
  return year && month && date ? new Date(year, month - 1, date) : null
}
