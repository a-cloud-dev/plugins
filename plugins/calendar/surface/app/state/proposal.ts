import type { Interval } from '@/ui/schedule/machine'
import type { CalendarEvent, Participant, ParticipationStatus, Proposed, Said } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { buildRule, startsBetween } from '../engine/recurrence'
import type { EntityChange } from '../engine/series'
import { formatLocal, MS_DAY, MS_MINUTE, parseLocal, zoneTable } from '../engine/time'

export type Wish = { date: string; minutes: number }

export const isOfSeries = ({ source, recurrenceId }: Occurrence): boolean => source.recurrenceRules.length > 0 && recurrenceId !== null

const LONGEST_DAYS = 31

export const canPropose = ({ allDay, startDay, endDay }: Occurrence): boolean => !allDay || endDay - startDay <= LONGEST_DAYS

const wholeDays = ({ startDay, endDay }: Pick<Occurrence, 'startDay' | 'endDay'>): Proposed => ({ start: (startDay * MS_DAY) / 1000, end: (endDay * MS_DAY) / 1000 })

export const daysOf = ({ start, end }: Proposed): { startDay: number; endDay: number } => ({ startDay: (start * 1000) / MS_DAY, endDay: (end * 1000) / MS_DAY })

export function wishOf({ allDay, startDay, startMs }: Pick<Occurrence, 'allDay' | 'startDay' | 'startMs'>, zone: string): Wish {
  if (allDay) return { date: formatLocal(startDay * MS_DAY).slice(0, 10), minutes: 0 }
  const local = zoneTable(zone).instantToLocal(startMs)
  return { date: formatLocal(local).slice(0, 10), minutes: Math.floor((local % MS_DAY) / MS_MINUTE) }
}

export function proposedAt(wish: Wish, occurrence: Occurrence, zone: string): Proposed | null {
  const local = parseLocal(wish.date) + wish.minutes * MS_MINUTE
  if (Number.isNaN(local)) return null
  if (occurrence.allDay) {
    const startDay = Math.floor(local / MS_DAY)
    return startDay === occurrence.startDay ? null : wholeDays({ startDay, endDay: startDay + occurrence.endDay - occurrence.startDay })
  }
  const startMs = zoneTable(zone).localToInstant(local)
  if (startMs === occurrence.startMs) return null
  return { start: startMs / 1000, end: (startMs + occurrence.endMs - occurrence.startMs) / 1000 }
}

export function intervalOf(proposed: Proposed, zone: string, allDay: boolean): Interval {
  if (allDay) return { start: proposed.start / 60, end: proposed.end / 60, allDay }
  const table = zoneTable(zone)
  const minutes = (seconds: number) => Math.round(table.instantToLocal(seconds * 1000) / MS_MINUTE)
  return { start: minutes(proposed.start), end: minutes(proposed.end), allDay: false }
}

export function isStanding(proposed: Proposed, event: Occurrence): boolean {
  const own = event.allDay ? wholeDays(event) : { start: event.startMs / 1000, end: event.endMs / 1000 }
  return proposed.start === own.start && proposed.end === own.end
}

export function reachOf(said: Said, occurrence: Occurrence, isMine: (email: string) => boolean): 'this' | 'all' | 'ask' {
  if (!isOfSeries(occurrence)) return 'all'
  const own = Object.values(occurrence.fields.participants).find((one) => isMine(one.email) && !one.roles.includes('owner'))
  return said.proposed || own?.proposed ? 'this' : 'ask'
}

export function saidAgain(status: ParticipationStatus, occurrence: Occurrence, isMine: (email: string) => boolean): Said {
  const own = Object.values(occurrence.fields.participants).find((one) => isMine(one.email) && !one.roles.includes('owner'))
  return { status, note: own?.note ?? '', proposed: status === 'accepted' ? null : (own?.proposed ?? null) }
}

export function withAnswer(event: Pick<CalendarEvent, 'participants'>, isMine: (email: string) => boolean, said: Pick<Participant, 'participationStatus' | 'note' | 'proposed'>): Record<string, Participant> {
  return Object.fromEntries(Object.entries(event.participants).map(([key, one]) => [key, isMine(one.email) ? { ...one, ...said } : one]))
}

const MOST_KEPT = 200

type Own = Parameters<typeof withAnswer>[2]

export function answeredFrom(event: CalendarEvent, recurrenceId: string, isMine: (email: string) => boolean, said: Own): EntityChange[] {
  const start = parseLocal(event.start)
  const cut = parseLocal(recurrenceId)
  const before = event.recurrenceRules.flatMap((rule) => (cut > start ? startsBetween(buildRule(rule, start), start, cut - 1) : []))
  const kept = before.slice(-MOST_KEPT).map((ms) => [formatLocal(ms), { participants: event.participants, ...event.recurrenceOverrides[formatLocal(ms)] }] as const)
  const answered = Object.entries(event.recurrenceOverrides).map(([key, own]) => [key, own.participants && parseLocal(key) >= cut ? { ...own, participants: withAnswer({ participants: own.participants }, isMine, said) } : own] as const)
  const recurrenceOverrides = { ...Object.fromEntries(answered), ...Object.fromEntries(kept) }
  return [{ id: event.id, before: event, after: { ...event, participants: withAnswer(event, isMine, said), recurrenceOverrides, sequence: event.sequence + 1 } }]
}
