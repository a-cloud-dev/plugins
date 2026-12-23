import type { CalendarSettings } from '@/host/api'

export type CalendarPrefs = CalendarSettings & {
  workStart: number
  workEnd: number
  workDays: readonly number[]
  update: (change: Partial<CalendarSettings>) => Promise<void>
}

export function prefsOf(settings: CalendarSettings, update: CalendarPrefs['update'] = () => Promise.resolve()): CalendarPrefs {
  const { work } = settings
  return {
    ...settings,
    workStart: work.length === 0 ? 540 : Math.min(...work.map(({ start }) => start)),
    workEnd: work.length === 0 ? 1020 : Math.max(...work.map(({ end }) => end)),
    workDays: [...new Set(work.map(({ day }) => day))],
    update,
  }
}
