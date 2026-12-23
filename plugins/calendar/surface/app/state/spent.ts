import type { Occurrence } from '../engine/occurrence'
import { MS_MINUTE } from '../engine/time'

type Span = readonly [number, number]
export type Spent = { total: number; withOthers: number; calendars: Array<{ id: string; minutes: number }> }

export function covered(spans: readonly Span[]): number {
  let sum = 0
  let reached = Number.NEGATIVE_INFINITY
  for (const [start, end] of [...spans].sort((a, b) => a[0] - b[0])) {
    if (end <= reached) continue
    sum += end - Math.max(start, reached)
    reached = end
  }
  return Math.round(sum / MS_MINUTE)
}

export function spentIn(occurrences: readonly Occurrence[], fromMs: number, toMs: number): Spent {
  const counted = occurrences.filter((found) => found.busy && !found.allDay && found.endMs > fromMs && found.startMs < toMs)
  const spanOf = (found: Occurrence): Span => [Math.max(found.startMs, fromMs), Math.min(found.endMs, toMs)]
  const minutes = (part: readonly Occurrence[]) => covered(part.map(spanOf))
  const ids = [...new Set(counted.map((found) => found.calendarId))]
  return {
    total: minutes(counted),
    withOthers: minutes(counted.filter((found) => found.attendees > 0)),
    calendars: ids.map((id) => ({ id, minutes: minutes(counted.filter((found) => found.calendarId === id)) })).sort((a, b) => b.minutes - a.minutes),
  }
}
