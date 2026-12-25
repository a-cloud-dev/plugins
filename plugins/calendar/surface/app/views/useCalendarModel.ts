import type { Task } from '@/host/api'
import { useStoreState, useTaskState, type CalendarEnv } from '../state/env'
import { isMe } from '../engine/identity'
import { suggestSlots, type Suggestion } from '../engine/availability'
import { indexFor, occurrencesBetween } from '../engine/index'
import type { Person } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import type { ScheduleEntry, ScheduleLane } from '@/ui/ScheduleGrid'
import { dayNumberOf, MS_DAY, MS_MINUTE, isoWeekday, zoneTable } from '../engine/time'
import type { Interval } from '@/ui/schedule/machine'
import { gridDays, isGridView, LOADED_MARGIN_DAYS, visibleRange } from '../state/range'
import type { StoreState } from '../state/store'
import { keyOf } from '../state/taskTimes'
import type { ViewState } from '../state/viewState'
import { FIND_WINDOW_MS } from '../ui/FindTimePanel'
import { myBusy } from './myBusy'
import { entriesOf, laneOf } from './schedule'
import { taskEntries } from './taskEntries'

export type CalendarModel = {
  state: StoreState
  occurrences: Occurrence[]
  occurrenceMap: Map<string, Occurrence>
  entries: ScheduleEntry[]
  tasks: Map<string, Task>
  colors: Map<string, string>
  editableCalendars: Set<string>
  days: number[]
  range: { fromDay: number; toDay: number }
  lanes: ScheduleLane[]
  suggestions: Suggestion[]
  suggestionInterval: Interval | null
  today: number
  workStart: number
  workEnd: number
}

export function useCalendarModel(env: CalendarEnv, view: ViewState): CalendarModel {
  const state = useStoreState(env.store)
  const { tasks } = useTaskState(env.tasks)
  const zone = env.displayZone
  const table = zoneTable(zone)
  const ctx = { displayZone: zone, myAddresses: env.myAddresses }
  const index = indexFor(state.events)
  const range = visibleRange(view.view, view.anchorDay, env.weekStart, view.listDays)
  const visible = new Set(state.calendars.filter((calendar) => calendar.isVisible).map((calendar) => calendar.id))
  const fromMs = table.localToInstant(range.fromDay * MS_DAY)
  const toMs = table.localToInstant(range.toDay * MS_DAY)
  const occurrences = occurrencesBetween(index, fromMs, toMs, ctx).filter((o) => visible.has(o.calendarId))

  const me = env.people.find((person) => isMe(env.myAddresses, person.email))
  const find = view.findTime
  let suggestions: Suggestion[] = []
  let lanes: ScheduleLane[] = []
  if (find.open && me) {
    const from = Math.ceil(env.now / (30 * MS_MINUTE)) * 30 * MS_MINUTE
    const loaded = { fromMs: table.localToInstant((range.fromDay - LOADED_MARGIN_DAYS) * MS_DAY), toMs: table.localToInstant((range.toDay + LOADED_MARGIN_DAYS) * MS_DAY) }
    const meBusy = myBusy(occurrencesBetween(index, loaded.fromMs, loaded.toMs, ctx), state.calendars, env.busy.get(me.id) ?? [], loaded)
    const people: Person[] = [me, ...find.people.map((id) => env.people.find((person) => person.id === id)).filter((person): person is Person => person !== undefined)]
    const busy = new Map(env.busy)
    busy.set(me.id, meBusy)
    suggestions = suggestSlots(people, busy, { fromMs: from, toMs: from + FIND_WINDOW_MS, durationMinutes: find.duration, stepMinutes: 30, limit: 6, organizerZone: zone, allowOutsideHours: find.relax })
    lanes = people.map((person) => laneOf(person, busy.get(person.id) ?? [], fromMs, toMs))
  }
  const picked = find.picked === null ? undefined : suggestions[find.picked]
  const suggestionInterval: Interval | null = picked
    ? { start: Math.round(table.instantToLocal(picked.startMs) / MS_MINUTE), end: Math.round(table.instantToLocal(picked.endMs) / MS_MINUTE), allDay: false }
    : null
  const hours: ReadonlyArray<readonly [number, number]> = me?.workingHours[isoWeekday(view.anchorDay)] ?? me?.workingHours[1] ?? [[env.prefs.workStart, env.prefs.workEnd]]
  const colors = new Map(state.calendars.map((calendar) => [calendar.id, calendar.color]))
  const editableCalendars = new Set(state.calendars.filter((calendar) => calendar.rights.mayWriteAll).map((calendar) => calendar.id))
  return {
    state,
    occurrences,
    entries: [...entriesOf(occurrences, colors, editableCalendars, env.t), ...taskEntries(tasks, state.calendars, { zone, ...range })],
    tasks: new Map(tasks.map((task) => [keyOf(task), task])),
    occurrenceMap: new Map(occurrences.map((o) => [o.id, o])),
    colors,
    editableCalendars,
    days: isGridView(view.view) ? gridDays(view.view, view.anchorDay, env.weekStart, env.prefs.showWeekends) : [],
    range,
    lanes,
    suggestions,
    suggestionInterval,
    today: dayNumberOf(table.instantToLocal(env.now)),
    workStart: hours[0]?.[0] ?? 540,
    workEnd: hours[hours.length - 1]?.[1] ?? 1080,
  }
}
