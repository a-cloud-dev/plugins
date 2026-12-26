import { expandEvent, type ExpandContext } from './expand'
import type { CalendarEvent } from './model'
import type { Occurrence } from './occurrence'

const DAY_MS = 86_400_000
const REACHES_MS = [400 * DAY_MS, 100 * 366 * DAY_MS]

const distance = (one: Occurrence, now: number) => Math.max(one.startMs - now, now - one.endMs, 0)

type Wanted = (one: Occurrence) => boolean

export function nearest(event: CalendarEvent, now: number, ctx: ExpandContext, isWanted: Wanted = () => true): Occurrence | null {
  for (const reach of REACHES_MS) {
    const [first, ...others] = expandEvent(event, now - reach, now + reach, ctx).filter(isWanted)
    if (first !== undefined) return others.reduce((best, one) => (distance(one, now) < distance(best, now) ? one : best), first)
  }
  return null
}

export function byNearness(events: readonly CalendarEvent[], now: number, ctx: ExpandContext, isWanted?: Wanted): Occurrence[] {
  const found = events.flatMap((event) => nearest(event, now, ctx, isWanted) ?? nearest(event, now, ctx) ?? [])
  return found.sort((a, b) => distance(a, now) - distance(b, now) || (a.id < b.id ? -1 : 1))
}
