import type { Texts } from './format.ts'

export type Moment = { id: string; label: string; at: Date }

const at = (now: Date, days: number, hour: number): Date => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour)
const until = (now: Date, weekday: number): number => (weekday - now.getDay() + 7) % 7 || 7

export function snoozes(t: Texts, now = new Date()): Moment[] {
  const found: Moment[] = []
  if (now.getHours() < 17) found.push({ id: 'evening', label: t('when.evening'), at: at(now, 0, 18) })
  found.push({ id: 'tomorrow', label: t('when.tomorrow'), at: at(now, 1, 8) })
  if (now.getDay() > 0 && now.getDay() < 5) found.push({ id: 'weekend', label: t('when.weekend'), at: at(now, until(now, 6), 8) })
  if (now.getDay() !== 0) found.push({ id: 'week', label: t('when.week'), at: at(now, until(now, 1), 8) })
  return found
}

export function departures(t: Texts, now = new Date()): Moment[] {
  const found: Moment[] = [
    { id: 'morning', label: t('when.morning'), at: at(now, 1, 8) },
    { id: 'afternoon', label: t('when.afternoon'), at: at(now, 1, 13) },
  ]
  if (now.getDay() !== 0) found.push({ id: 'monday', label: t('when.monday'), at: at(now, until(now, 1), 8) })
  return found
}

export const asDay = (day: Date): string => [day.getFullYear(), day.getMonth() + 1, day.getDate()].map((part) => String(part).padStart(2, '0')).join('-')

export function joined(day: string, time: string): Date | null {
  const [year, month, date] = day.split('-').map(Number)
  const [hour, minute] = time.split(':').map(Number)
  if (!year || !month || !date || hour === undefined || minute === undefined || Number.isNaN(hour + minute)) return null
  return new Date(year, month - 1, date, hour, minute)
}

export const TIMES = Array.from({ length: 48 }, (_, half) => `${String(Math.floor(half / 2)).padStart(2, '0')}:${half % 2 ? '30' : '00'}`)
