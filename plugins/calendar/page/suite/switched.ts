import type { Interval } from '@/ui/schedule/machine'

const MINUTES_A_DAY = 1440
const MORNING = 9 * 60

export function switched({ start, end, allDay }: Interval, minutes: number): Interval {
  const day = Math.floor(start / MINUTES_A_DAY) * MINUTES_A_DAY
  if (allDay) return { start: day + MORNING, end: day + MORNING + minutes, allDay: false }
  return { start: day, end: (Math.floor(Math.max(end - 1, start) / MINUTES_A_DAY) + 1) * MINUTES_A_DAY, allDay: true }
}
