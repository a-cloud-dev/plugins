import { isOwn, type BusyInterval, type CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import type { Meeting } from '../data/people'

type Span = { fromMs: number; toMs: number }

export function myBusy(occurrences: readonly Occurrence[], calendars: readonly CalendarInfo[], told: readonly BusyInterval[], loaded: Span, without: Meeting | null = null): BusyInterval[] {
  const own = new Set(calendars.filter(isOwn).map((calendar) => calendar.id))
  const seen = occurrences
    .filter((found) => own.has(found.calendarId) && found.busy && !found.allDay && found.myStatus !== 'declined' && found.kind !== 'holiday' && (found.eventId !== without?.event || found.startMs !== without.startMs))
    .map((found): BusyInterval => ({ start: found.startMs, end: found.endMs, status: found.status === 'tentative' || found.myStatus === 'tentative' ? 'tentative' : 'busy' }))
  const beyond = told.filter((span) => span.end <= loaded.fromMs || span.start >= loaded.toMs)
  return [...seen.filter((span) => span.end > loaded.fromMs && span.start < loaded.toMs), ...beyond].sort((a, b) => a.start - b.start)
}
