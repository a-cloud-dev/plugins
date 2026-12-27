import type { Interval } from '@/schedule/types'
import type { CalendarEnv } from '../state/env'
import { MS_MINUTE, zoneTable } from '../engine/time'

const LONGEST = 100
const DAY = 1440

type Teller = Pick<CalendarEnv, 't' | 'fmt' | 'displayZone'>

export function whenOf({ start, end, allDay }: Interval, { fmt, displayZone }: Teller): string {
  const [first, last] = [Math.floor(start / DAY), Math.floor((end - 1) / DAY)]
  if (allDay) return last > first ? `${fmt.dayMedium(first)} – ${fmt.dayMedium(last)}` : fmt.dayMedium(first)
  const table = zoneTable(displayZone)
  const msOf = (minutes: number) => table.localToInstant(minutes * MS_MINUTE)
  if (last > first) return `${fmt.dayMedium(first)}, ${fmt.time(msOf(start))} – ${fmt.dayMedium(last)}, ${fmt.time(msOf(end))}`
  return `${fmt.dayMedium(first)}, ${fmt.timeRange(msOf(start), msOf(end))}`
}

export const nameOf = (title: string, { t }: Pick<Teller, 't'>): string => (title.trim() || t('cal.noTitle')).slice(0, LONGEST)

export const saidOf = (what: 'edited' | 'deleted' | 'answered' | 'restored', title: string, env: Pick<Teller, 't'>): string => env.t(`cal.announce.${what}`, { title: nameOf(title, env) })

export const saidWhen = (what: 'created' | 'moved' | 'resized', title: string, interval: Interval, env: Teller): string => env.t(`cal.announce.${what}`, { title: nameOf(title, env), when: whenOf(interval, env) })
