import type { CalendarInfo } from '@/app/engine/model'
import { signalFor } from '@/app/ui/palette'
import { LABEL_SIGNALS, type Signal } from '@/ui/theme/signal'

export function signalsOf(calendars: readonly CalendarInfo[]): ReadonlyMap<string, Signal> {
  const own = calendars.filter((calendar) => calendar.owner === null)
  const signals = new Map(own.map((calendar) => [calendar.id, signalFor(calendar.color)]))
  const taken = new Set(signals.values())
  const others = calendars.filter(({ owner }) => owner !== null).sort((one, other) => one.id.localeCompare(other.id, 'en', { numeric: true }))
  for (const calendar of others) {
    const wanted = signalFor(calendar.color)
    const signal = taken.has(wanted) ? (LABEL_SIGNALS.find((free) => !taken.has(free)) ?? wanted) : wanted
    taken.add(signal)
    signals.set(calendar.id, signal)
  }
  return signals
}
