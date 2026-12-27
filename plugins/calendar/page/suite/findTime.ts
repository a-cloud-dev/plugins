import { nextFree, suggestSlots, workingIntervals, type Suggestion } from '@/engine/availability'
import type { BusyInterval, CalendarInfo, Person } from '@/engine/model'
import { MS_DAY, MS_MINUTE, zoneTable } from '@/engine/time'
import { intervalFromDraft, type EditorDraft, type Guest } from '@/state/editorDraft'
import { guestTime, slotOf, type GuestTime, type Slot } from '@/state/guestTimes'
import { isMailAddress } from '@/state/named'
import { LABEL_SIGNALS, type Signal } from '@/theme/signal'

export const FIND_WINDOW_MS = 14 * MS_DAY
export const DURATIONS = [15, 30, 45, 60, 90, 120] as const

const HALF_HOUR_MS = 30 * MS_MINUTE
const MOST_SPANS = 500
const MOST_SUGGESTED = 6

export type Busy = ReadonlyMap<string, readonly BusyInterval[]>
export type FormEvent = { guests: readonly Guest[]; invited: readonly Guest[]; slot: Slot; own: Slot | null; minutes: number }
export type Wish = { minutes: number; isLate: boolean; now: number; zone: string }

export function suggestionsFor(people: readonly Person[], busy: Busy, { minutes, isLate, now, zone }: Wish): Suggestion[] {
  const fromMs = Math.ceil(now / HALF_HOUR_MS) * HALF_HOUR_MS
  return suggestSlots(people, busy, { fromMs, toMs: fromMs + FIND_WINDOW_MS, durationMinutes: minutes, stepMinutes: 30, limit: MOST_SUGGESTED, organizerZone: zone, allowOutsideHours: isLate }).sort((one, other) => one.startMs - other.startMs)
}

export function eventIn(draft: EditorDraft, base: EditorDraft | null, zone: string): FormEvent | null {
  const slot = slotOf(draft, zone)
  if (!slot || slot.toMs <= slot.fromMs) return null
  const { start, end } = intervalFromDraft(draft)
  const isKept = base !== null && base.occurrenceId !== null
  return { guests: draft.guests, invited: isKept ? base.guests : [], slot, own: isKept ? slotOf(base, zone) : null, minutes: end - start }
}

export function dayStart(ms: number, zone: string): number {
  const table = zoneTable(zone)
  return table.localToInstant(Math.floor(table.instantToLocal(ms) / MS_DAY) * MS_DAY)
}

export function timesOf({ guests, invited, slot, own }: FormEvent, busy: Busy): ReadonlyMap<string, GuestTime> {
  const asked = new Set(invited.map(({ email }) => email.toLowerCase()))
  return new Map(guests.flatMap(({ id, email }): Array<[string, GuestTime]> => {
    const time = isMailAddress(email) ? null : guestTime(busy.get(id), slot, asked.has(email.toLowerCase()) ? own : null)
    return time ? [[email, time]] : []
  }))
}

export function nextFor(people: readonly Person[], busy: Busy, { slot, minutes }: Pick<FormEvent, 'slot' | 'minutes'>, { now, toMs }: { now: number; toMs: number }): number | null {
  if (people.some(({ id }) => !busy.has(id))) return null
  return nextFree(people, busy, { fromMs: Math.max(now, slot.fromMs), toMs, durationMinutes: minutes, stepMinutes: 30 })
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
