import type { CalendarSettings } from '@/types/api'

export type CalendarPrefs = {
  showWeekends: boolean
  showWeekNumbers: boolean
  workStart: number
  workEnd: number
  workDays: readonly number[]
  defaultReminder: number | null
}

export const DEFAULT_SETTINGS: CalendarSettings = {
  weekStart: 1,
  showWeekends: true,
  showWeekNumbers: true,
  workStart: 540,
  workEnd: 1020,
  workDays: [1, 2, 3, 4, 5],
  secondZone: null,
  defaultReminder: null,
  defaultView: 'week',
}

export function prefsOf(settings: CalendarSettings): CalendarPrefs {
  return {
    showWeekends: settings.showWeekends,
    showWeekNumbers: settings.showWeekNumbers,
    workStart: settings.workStart,
    workEnd: settings.workEnd,
    workDays: settings.workDays,
    defaultReminder: settings.defaultReminder,
  }
}
