import { dayOfIso, formatLocalDate, MS_MINUTE, zoneTable } from './time'
import type { Interval, ScheduleSpan } from './types'

const MINUTES_PER_DAY = 1440

export function intervalOfSpan(span: ScheduleSpan, zone: string): Interval {
  if (span.allDay) {
    const first = dayOfIso(span.start)
    return { start: first * MINUTES_PER_DAY, end: Math.max(first + 1, dayOfIso(span.end)) * MINUTES_PER_DAY, allDay: true }
  }
  const table = zoneTable(zone)
  const start = Math.round(table.instantToLocal(Date.parse(span.start)) / MS_MINUTE)
  return { start, end: Math.max(Math.round(table.instantToLocal(Date.parse(span.end)) / MS_MINUTE), start + 1), allDay: false }
}

export function spanOfInterval(interval: Interval, zone: string): ScheduleSpan {
  if (interval.allDay) {
    const first = Math.floor(interval.start / MINUTES_PER_DAY)
    return { start: formatLocalDate(first), end: formatLocalDate(first + Math.max(1, Math.round((interval.end - interval.start) / MINUTES_PER_DAY))), allDay: true }
  }
  const table = zoneTable(zone)
  const start = table.localToInstant(interval.start * MS_MINUTE)
  const end = table.localToInstant(interval.end * MS_MINUTE)
  return { start: new Date(start).toISOString(), end: new Date(Math.max(end, start + MS_MINUTE)).toISOString(), allDay: false }
}
