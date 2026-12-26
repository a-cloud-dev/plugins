import type { CalendarEvent, EventFields, EventKind, EventStatus, ParticipationStatus } from './model'

export type Occurrence = {
  id: string
  eventId: string
  recurrenceId: string | null
  calendarId: string
  title: string
  location: string
  color: string | null
  kind: EventKind
  status: EventStatus
  busy: boolean
  allDay: boolean
  startMs: number
  endMs: number
  startDay: number
  endDay: number
  zone: string | null
  recurring: boolean
  isException: boolean
  myStatus: ParticipationStatus | null
  isInvitation: boolean
  attendees: number
  linkCount: number
  bufferBefore: number
  bufferAfter: number
  fields: EventFields
  source: CalendarEvent
}

export function compareOccurrences(a: Occurrence, b: Occurrence): number {
  if (a.allDay !== b.allDay) return a.allDay ? -1 : 1
  if (a.startMs !== b.startMs) return a.startMs - b.startMs
  const lengthA = a.endMs - a.startMs
  const lengthB = b.endMs - b.startMs
  if (lengthA !== lengthB) return lengthB - lengthA
  return a.id < b.id ? -1 : a.id > b.id ? 1 : 0
}

export const isOff = (found: Pick<Occurrence, 'myStatus' | 'status'>): boolean => found.myStatus === 'declined' || found.status === 'cancelled'
