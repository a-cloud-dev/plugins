import type { CalendarEvent, CalendarInfo } from '../engine/model'
import type { EntityChange } from '../engine/series'

export function hiddenHomeOf(uid: string, events: Iterable<CalendarEvent>, calendars: readonly CalendarInfo[]): string | null {
  const homes = new Set([...events].filter((event) => event.uid === uid).map((event) => event.calendarId))
  const own = calendars.filter((calendar) => homes.has(calendar.id))
  return own.some((calendar) => calendar.isVisible) ? null : (own[0]?.id ?? null)
}

export function hiddenTargets(changes: readonly EntityChange[], calendars: readonly CalendarInfo[]): string[] {
  const arrived = new Set(changes.flatMap(({ before, after }) => (after && before?.calendarId !== after.calendarId ? [after.calendarId] : [])))
  return calendars.filter((calendar) => arrived.has(calendar.id) && !calendar.isVisible).map((calendar) => calendar.id)
}
