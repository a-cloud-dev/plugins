import type { Formatter } from '@/ui/schedule/format'
import type { CalendarTranslator } from '../messages'
import type { EditorDraft } from './editorDraft'
import type { CalendarPrefs } from './prefs'

const DAY = 1440
const UNITS = [
  [10080, 'week', 'weeks'],
  [DAY, 'day', 'days'],
  [60, 'hour', 'hours'],
  [1, 'minute', 'minutes'],
] as const

type Known = Pick<CalendarPrefs, 'reminders' | 'defaultReminder'>

export function remindersFor({ reminders, defaultReminder }: Known, calendarId: string, isAllDay: boolean): number[] {
  const own = reminders[calendarId]
  if (own) return [...(isAllDay ? own.allDay : own.timed)]
  return isAllDay || defaultReminder === null ? [] : [defaultReminder]
}

export function withReminders(next: EditorDraft, before: EditorDraft, prefs: Known): EditorDraft {
  const isSameHome = next.calendarId === before.calendarId && next.allDay === before.allDay
  if (next.occurrenceId !== null || isSameHome) return next
  const usual = remindersFor(prefs, before.calendarId, before.allDay)
  return usual.join() === next.alerts.join() ? { ...next, alerts: remindersFor(prefs, next.calendarId, next.allDay) } : next
}

export type DayReminder = { days: number; at: number }

export const dayReminderOf = (minutes: number): DayReminder => {
  const days = Math.max(0, Math.ceil(minutes / DAY))
  return { days, at: days * DAY - minutes }
}

export const minutesOfDay = ({ days, at }: DayReminder): number => days * DAY - at

export function reminderText(minutes: number, isAllDay: boolean, { t, fmt }: { t: CalendarTranslator; fmt: Formatter }): string {
  if (isAllDay) {
    const { days, at } = dayReminderOf(minutes)
    const time = fmt.timeIn(Date.UTC(2024, 0, 1, 0, at), 'UTC')
    if (days === 0) return t('cal.reminder.sameDay', { time })
    return days === 1 ? t('cal.reminder.dayBefore', { time }) : t('cal.reminder.daysBefore', { n: days, time })
  }
  const unit = UNITS.find(([size]) => minutes > 0 && minutes % size === 0)
  if (!unit) return minutes < 0 ? t('cal.reminder.after', { n: -minutes }) : t('cal.notification.atStart')
  const [size, one, many] = unit
  const n = minutes / size
  return n === 1 ? t(`cal.notification.${one}`) : t(`cal.notification.${many}`, { n: String(n) })
}

export function usualMinutes({ eventMinutes, quickMeetings }: Pick<CalendarPrefs, 'eventMinutes' | 'quickMeetings'>): number {
  if (!quickMeetings || eventMinutes < 30) return eventMinutes
  return eventMinutes - (eventMinutes < 45 ? 5 : 10)
}
