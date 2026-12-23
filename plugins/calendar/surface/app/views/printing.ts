import type { Occurrence } from '../engine/occurrence'

export function weeksOf({ fromDay, toDay }: { fromDay: number; toDay: number }): number[][] {
  return Array.from({ length: Math.ceil((toDay - fromDay) / 7) }, (_, week) => Array.from({ length: Math.min(7, toDay - fromDay - week * 7) }, (_day, index) => fromDay + week * 7 + index))
}

export function eventsOfDay(occurrences: readonly Occurrence[], day: number): Occurrence[] {
  return occurrences
    .filter((found) => found.startDay <= day && day < Math.max(found.endDay, found.startDay + 1) && found.myStatus !== 'declined')
    .sort((a, b) => Number(b.allDay) - Number(a.allDay) || a.startMs - b.startMs)
}
