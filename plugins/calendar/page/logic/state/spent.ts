import { isOff, type Occurrence } from '../engine/occurrence'
import type { WorkSpan } from '@/host/api'
import { daysInMonthOf, isoWeekday, monthStartDay, MS_MINUTE, startOfWeekDay } from '../engine/time'

type Span = readonly [number, number]
export type Spent = { total: number; withOthers: number; groups: Array<{ id: string; minutes: number }> }

export type Period = 'week' | 'month'

export function daysOf(period: Period, anchorDay: number, weekStart: number): readonly [number, number] {
  const first = period === 'month' ? monthStartDay(anchorDay) : startOfWeekDay(anchorDay, weekStart)
  return [first, first + (period === 'month' ? daysInMonthOf(anchorDay) : 7)]
}

export function workIn(work: readonly WorkSpan[], fromDay: number, toDay: number): number {
  const days = Array.from({ length: toDay - fromDay }, (_, at) => isoWeekday(fromDay + at))
  return days.reduce((sum, day) => sum + work.filter((span) => span.day === day).reduce((part, span) => part + span.end - span.start, 0), 0)
}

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

export function spentIn(occurrences: readonly Occurrence[], fromMs: number, toMs: number, groupOf: (found: Occurrence) => string): Spent {
  const counted = occurrences.filter((found) => found.busy && !isOff(found) && !found.allDay && found.endMs > fromMs && found.startMs < toMs)
  const spanOf = (found: Occurrence): Span => [Math.max(found.startMs, fromMs), Math.min(found.endMs, toMs)]
  const minutes = (part: readonly Occurrence[]) => covered(part.map(spanOf))
  const ids = [...new Set(counted.map(groupOf))]
  return {
    total: minutes(counted),
    withOthers: minutes(counted.filter((found) => found.attendees > 0)),
    groups: ids.map((id) => ({ id, minutes: minutes(counted.filter((found) => groupOf(found) === id)) })).sort((a, b) => b.minutes - a.minutes),
  }
}
