import type { CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { MS_MINUTE } from '../engine/time'

export type Due = { key: string; occurrence: Occurrence; atMs: number }
export type Handled = ReadonlyMap<string, number>

const NEVER = Number.POSITIVE_INFINITY

export function alertTimes(occurrence: Occurrence): number[] {
  return occurrence.fields.alerts.map(({ minutesBefore }) => occurrence.startMs - minutesBefore * MS_MINUTE)
}

export function mine(occurrences: readonly Occurrence[], calendars: readonly CalendarInfo[]): Occurrence[] {
  const own = new Set(calendars.filter((calendar) => calendar.owner === null).map((calendar) => calendar.id))
  return occurrences.filter((found) => own.has(found.calendarId) && found.myStatus !== 'declined' && found.status !== 'cancelled')
}

export function dueNow(occurrences: readonly Occurrence[], handled: Handled, sinceMs: number, nowMs: number): Due[] {
  return occurrences
    .flatMap((occurrence): Due[] => {
      const passed = alertTimes(occurrence).filter((at) => at > sinceMs && at <= nowMs)
      const last = Math.max(...passed)
      const key = `${occurrence.id}@${last}`
      if (passed.length === 0 || occurrence.endMs <= nowMs || (handled.get(key) ?? 0) > nowMs) return []
      return [{ key, occurrence, atMs: last }]
    })
    .sort((a, b) => a.occurrence.startMs - b.occurrence.startMs)
}

export function dismissed(handled: Handled, key: string): Handled {
  return new Map(handled).set(key, NEVER)
}

export function snoozed(handled: Handled, key: string, untilMs: number): Handled {
  return new Map(handled).set(key, untilMs)
}
