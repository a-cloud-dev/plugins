import { useMemo } from '@a-cloud/ui'
import { indexFor, occurrencesBetween } from '@/engine/index'
import type { CalendarInfo } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { MS_DAY, zoneTable } from '@/engine/time'
import { isLedBy } from '@/state/reached'
import { useStoreState, useTaskState, type CalendarEnv } from '@/state/env'
import { keyOf as taskKeyOf } from '@/state/taskTimes'
import type { Task } from '@/host/api'
import type { Signal } from '@/theme/signal'
import { entriesOf, keyOf, type Entry } from './entries.ts'
import { meetingsOf, type Meeting } from './meetings.ts'
import { signalsOf } from './signals.ts'
import type { Span } from './spans.ts'
import type { Range } from './views.ts'

export type Model = {
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  meetings: readonly Meeting[]
  byKey: ReadonlyMap<string, Meeting>
  occurrences: ReadonlyMap<string, Occurrence>
  tasks: ReadonlyMap<string, Task>
  entries: Entry[]
}

export function spanOf({ fromDay, toDay }: Range, zone: string): Span {
  const table = zoneTable(zone)
  return { from: Math.floor(table.localToInstant(fromDay * MS_DAY) / 1000), to: Math.ceil(table.localToInstant(toDay * MS_DAY) / 1000) }
}

export function useModel(env: CalendarEnv, range: Range): Model {
  const { events, calendars } = useStoreState(env.store)
  const { tasks } = useTaskState(env.tasks)
  const { displayZone: zone, myAddresses } = env
  return useMemo(() => {
    const homes = new Map(calendars.map((calendar) => [calendar.id, calendar]))
    const signals = signalsOf(calendars)
    const { from, to } = spanOf(range, zone)
    const found = occurrencesBetween(indexFor(events), from * 1000, to * 1000, { displayZone: zone, myAddresses })
    const isOwnShown = (id: string) => homes.get(id)?.owner === null && homes.get(id)?.isVisible === true
    const led = new Set([...events.values()].filter((event) => isOwnShown(event.calendarId) && isLedBy(event, myAddresses)).map(({ uid }) => uid))
    const meetings = meetingsOf(found.filter(({ calendarId }) => homes.get(calendarId)?.isVisible === true), homes, led)
    return {
      calendars,
      signals,
      meetings,
      byKey: new Map(meetings.flatMap((meeting) => [[meeting.main.id, meeting] as const, [keyOf(meeting.main.id), meeting] as const])),
      occurrences: new Map(meetings.flatMap(({ main }) => [[main.id, main] as const, [keyOf(main.id), main] as const])),
      tasks: new Map(tasks.map((task) => [keyOf(taskKeyOf(task)), task])),
      entries: entriesOf(meetings, tasks, { zone, range, homes, signals }),
    }
  }, [events, calendars, tasks, zone, myAddresses, range.fromDay, range.toDay])
}
