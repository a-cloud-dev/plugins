import type { Interval } from '@/ui/schedule/machine'
import type { CalendarEvent, Participant, ParticipationStatus, Proposed, Said } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { formatLocal, MS_DAY, MS_MINUTE, parseLocal, zoneTable } from '../engine/time'

export type Wish = { date: string; minutes: number }

export const canPropose = (occurrence: Occurrence): boolean => !occurrence.allDay && occurrence.source.recurrenceRules.length === 0

export function wishOf(startMs: number, zone: string): Wish {
  const local = zoneTable(zone).instantToLocal(startMs)
  return { date: formatLocal(local).slice(0, 10), minutes: Math.floor((local % MS_DAY) / MS_MINUTE) }
}

export function proposedAt(wish: Wish, occurrence: Occurrence, zone: string): Proposed | null {
  const local = parseLocal(wish.date) + wish.minutes * MS_MINUTE
  if (Number.isNaN(local)) return null
  const startMs = zoneTable(zone).localToInstant(local)
  if (startMs === occurrence.startMs) return null
  return { start: startMs / 1000, end: (startMs + occurrence.endMs - occurrence.startMs) / 1000 }
}

export function intervalOf(proposed: Proposed, zone: string): Interval {
  const table = zoneTable(zone)
  const minutes = (seconds: number) => Math.round(table.instantToLocal(seconds * 1000) / MS_MINUTE)
  return { start: minutes(proposed.start), end: minutes(proposed.end), allDay: false }
}

export const isStanding = (proposed: Proposed, event: Occurrence): boolean => proposed.start * 1000 === event.startMs && proposed.end * 1000 === event.endMs

export function saidAgain(status: ParticipationStatus, occurrence: Occurrence, isMine: (email: string) => boolean): Said {
  const own = Object.values(occurrence.fields.participants).find((one) => isMine(one.email) && !one.roles.includes('owner'))
  return { status, note: own?.note ?? '', proposed: status === 'accepted' ? null : (own?.proposed ?? null) }
}

export function withAnswer(event: CalendarEvent, isMine: (email: string) => boolean, said: Pick<Participant, 'participationStatus' | 'note' | 'proposed'>): Record<string, Participant> {
  return Object.fromEntries(Object.entries(event.participants).map(([key, one]) => [key, isMine(one.email) ? { ...one, ...said } : one]))
}
