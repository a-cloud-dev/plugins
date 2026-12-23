import type { CalendarEvent, CalendarInfo } from '../engine/model'

export function hiddenHomeOf(uid: string, events: Iterable<CalendarEvent>, calendars: readonly CalendarInfo[]): string | null {
  const homes = new Set([...events].filter((event) => event.uid === uid).map((event) => event.calendarId))
  const own = calendars.filter((calendar) => homes.has(calendar.id))
  return own.some((calendar) => calendar.isVisible) ? null : (own[0]?.id ?? null)
}
