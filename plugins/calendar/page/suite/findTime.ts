import { suggestSlots, workingIntervals, type Suggestion } from '@/app/engine/availability'
import type { BusyInterval, CalendarInfo, Person } from '@/app/engine/model'
import { MS_DAY, MS_MINUTE } from '@/app/engine/time'
import { LABEL_SIGNALS, type Signal } from '@/ui/theme/signal'

export const FIND_WINDOW_MS = 14 * MS_DAY
export const DURATIONS = [15, 30, 45, 60, 90, 120] as const

const HALF_HOUR_MS = 30 * MS_MINUTE
const MOST_SPANS = 500
const MOST_SUGGESTED = 6

export type Busy = ReadonlyMap<string, readonly BusyInterval[]>
export type Wish = { minutes: number; isLate: boolean; now: number; zone: string }

export function suggestionsFor(people: readonly Person[], busy: Busy, { minutes, isLate, now, zone }: Wish): Suggestion[] {
  const fromMs = Math.ceil(now / HALF_HOUR_MS) * HALF_HOUR_MS
  return suggestSlots(people, busy, { fromMs, toMs: fromMs + FIND_WINDOW_MS, durationMinutes: minutes, stepMinutes: 30, limit: MOST_SUGGESTED, organizerZone: zone, allowOutsideHours: isLate }).sort((one, other) => one.startMs - other.startMs)
}

export function personSignals(people: readonly Person[], calendars: readonly CalendarInfo[], signals: ReadonlyMap<string, Signal>): ReadonlyMap<string, Signal> {
  const ofOwner = (id: string) => {
    const shown = calendars.find((calendar) => (id === 'me' ? calendar.owner === null && calendar.isDefault : calendar.owner === id))
    return shown ? signals.get(shown.id) : undefined
  }
  const found = new Map<string, Signal>()
  const known = people.flatMap(({ id }) => ofOwner(id) ?? [])
  for (const { id } of people) {
    const taken = new Set(found.values())
    const own = ofOwner(id)
    const free = LABEL_SIGNALS.find((signal) => !taken.has(signal) && !known.includes(signal)) ?? LABEL_SIGNALS[found.size % LABEL_SIGNALS.length] ?? 'gray'
    found.set(id, own && !taken.has(own) ? own : free)
  }
  return found
}

const iso = (ms: number) => new Date(ms).toISOString()

export function laneOf(person: Person, name: string, signal: Signal, busy: readonly BusyInterval[], { fromMs, toMs, note }: { fromMs: number; toMs: number; note?: string }) {
  return {
    id: person.id,
    name,
    ...(note ? { note } : {}),
    signal,
    open: workingIntervals(person, fromMs, toMs).slice(0, MOST_SPANS).map(([start, end]) => ({ start: iso(start), end: iso(end) })),
    busy: busy
      .filter(({ start, end }) => start < toMs && end > fromMs && end > start)
      .slice(0, MOST_SPANS)
      .map(({ start, end, status }) => ({ start: iso(start), end: iso(end), tentative: status === 'tentative' })),
  }
}
