import type { CalendarEnv } from '../state/env'

export function clockOf(fmt: CalendarEnv['fmt']): { format: (minutes: number) => string; hour12: boolean } {
  return { format: (minutes) => fmt.timeIn(Date.UTC(2024, 0, 1, 0, minutes), 'UTC'), hour12: fmt.hour12 }
}
