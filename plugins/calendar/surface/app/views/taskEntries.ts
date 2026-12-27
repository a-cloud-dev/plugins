import type { Task } from '@/host/api'
import type { ScheduleEntry } from '@/ui/schedule/types'
import type { CalendarInfo } from '../engine/model'
import { formatLocalDate, MS_MINUTE } from '../engine/time'
import { keyOf, momentOf } from '../state/taskTimes'
import { signalFor } from '../ui/palette'

const SHOWN_MINUTES = 30

type Shown = { zone: string; fromDay: number; toDay: number }

export function taskEntries(tasks: readonly Task[], calendars: readonly CalendarInfo[], { zone, fromDay, toDay }: Shown): ScheduleEntry[] {
  const homes = new Map(calendars.filter((calendar) => calendar.isVisible).map((calendar) => [calendar.id, calendar]))
  return tasks.flatMap((task): ScheduleEntry[] => {
    const home = homes.get(task.calendarId)
    if (!home || task.due === null) return []
    const { day, ms } = momentOf(task.due, zone)
    if (day < fromDay || day >= toDay) return []
    const isDone = task.doneAt !== null
    const span = ms === null ? { start: formatLocalDate(day), end: formatLocalDate(day + 1), allDay: true } : { start: new Date(ms).toISOString(), end: new Date(ms + SHOWN_MINUTES * MS_MINUTE).toISOString(), allDay: false }
    return [{ ...span, key: keyOf(task), title: task.title, color: signalFor(home.color), state: 'firm', editable: home.rights.mayWriteAll, declined: isDone, check: isDone ? 'done' : 'open' }]
  })
}
