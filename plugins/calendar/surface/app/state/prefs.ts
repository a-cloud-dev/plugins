import type { CalendarSettings } from '@/host/api'

export type CalendarPrefs = {
  showWeekends: boolean
  showWeekNumbers: boolean
  workStart: number
  workEnd: number
  workDays: readonly number[]
  defaultReminder: number | null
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
