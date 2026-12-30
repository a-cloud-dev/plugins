import { useMemo } from '@a-cloud/ui'
import { indexFor, occurrencesBetween } from '@/engine/index'
import type { CalendarInfo } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { MS_DAY, zoneTable } from '@/engine/time'
import { useStoreState, useTaskState, type CalendarEnv } from '@/state/env'
import { keyOf as taskKeyOf } from '@/state/taskTimes'
import { shownLists } from '@/state/taskTree'
import { homeFor } from '@/state/editorDraft'
import type { Task } from '@/host/api'
import type { Signal } from '@/theme/signal'
import { entriesOf, keyOf, type Entry } from './entries.ts'
import { meetingsLed } from './led.ts'
import { meetingsOf, type Meeting } from './meetings.ts'
import { signalsOf } from './signals.ts'
import type { Span } from './spans.ts'
import type { Range } from './views.ts'

export type Model = {
  calendars: readonly CalendarInfo[]
  lists: readonly CalendarInfo[]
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
  const { events, calendars, undoStack } = useStoreState(env.store)
  const { tasks, lists } = useTaskState(env.tasks)
  const { displayZone: zone, myAddresses } = env
  return useMemo(() => {
    const homes = new Map(calendars.map((calendar) => [calendar.id, calendar]))
    const everywhere = [...calendars, ...lists]
    const signals = signalsOf(everywhere)
    const { from, to } = spanOf(range, zone)
    const found = occurrencesBetween(indexFor(events), from * 1000, to * 1000, { displayZone: zone, myAddresses })
    const led = meetingsLed({ events, undoStack }, homes, myAddresses)
    const meetings = meetingsOf(found.filter(({ calendarId }) => homes.get(calendarId)?.isVisible === true), homes, led)
    return {
      calendars,
      lists: shownLists(lists, calendars, tasks, homeFor(calendars, '')),
      signals,
      meetings,
      byKey: new Map(meetings.flatMap((meeting) => [[meeting.main.id, meeting] as const, [keyOf(meeting.main.id), meeting] as const])),
      occurrences: new Map(meetings.flatMap(({ main }) => [[main.id, main] as const, [keyOf(main.id), main] as const])),
      tasks: new Map(tasks.map((task) => [keyOf(taskKeyOf(task)), task])),
      entries: entriesOf(meetings, tasks, { zone, range, homes: new Map(everywhere.map((calendar) => [calendar.id, calendar])), signals }),
    }
  }, [events, calendars, undoStack, tasks, lists, zone, myAddresses, range.fromDay, range.toDay])
}
