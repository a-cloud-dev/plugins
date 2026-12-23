import type { BusyInterval, CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'

type Span = { fromMs: number; toMs: number }

export function myBusy(occurrences: readonly Occurrence[], calendars: readonly CalendarInfo[], told: readonly BusyInterval[], loaded: Span): BusyInterval[] {
  const own = new Set(calendars.filter((calendar) => calendar.owner === null).map((calendar) => calendar.id))
  const seen = occurrences
    .filter((found) => own.has(found.calendarId) && found.busy && !found.allDay && found.myStatus !== 'declined' && found.kind !== 'holiday')
    .map((found): BusyInterval => ({ start: found.startMs, end: found.endMs, status: found.status === 'tentative' || found.myStatus === 'tentative' ? 'tentative' : 'busy' }))
  const beyond = told.filter((span) => span.end <= loaded.fromMs || span.start >= loaded.toMs)
  return [...seen.filter((span) => span.end > loaded.fromMs && span.start < loaded.toMs), ...beyond].sort((a, b) => a.start - b.start)
}
