import type { TaskDue } from '@/host/api'
import { dayNumberOf, zoneTable } from '../engine/time'
import type { CalendarEnv } from './env'
import { momentOf } from './taskTimes'

export function dueWords(due: TaskDue, { t, fmt, now, displayZone }: Pick<CalendarEnv, 't' | 'fmt' | 'now' | 'displayZone'>): string {
  const { day, ms } = momentOf(due, displayZone)
  const today = dayNumberOf(zoneTable(displayZone).instantToLocal(now))
  const date = day === today ? t('cal.tasks.today') : day === today + 1 ? t('cal.tasks.tomorrow') : fmt.dayMedium(day)
  return ms === null ? date : `${date}, ${fmt.time(ms)}`
}
