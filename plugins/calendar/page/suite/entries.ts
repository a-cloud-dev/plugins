import type { ComponentProps } from '@a-cloud/ui'
import type { CalendarInfo } from '@/app/engine/model'
import { isOff, type Occurrence } from '@/app/engine/occurrence'
import { formatLocalDate } from '@/app/engine/time'
import { mayChange } from '@/app/state/forward'
import { taskEntries } from '@/app/views/taskEntries'
import { signalFor } from '@/app/ui/palette'
import type { Task } from '@/host/api'
import type { Signal } from '@/ui/theme/signal'
import type { Meeting } from './meetings.ts'
import type { Range } from './views.ts'

export type Entry = ComponentProps<'Calendar'>['entries'][number]

const MOST_ENTRIES = 2000
const LONGEST_TEXT = 500
const LONGEST_KEY = 200

const iso = (ms: number) => new Date(ms).toISOString()

function shortened(text: string): string {
  let sum = 0
  for (const letter of text) sum = (Math.imul(sum, 31) + (letter.codePointAt(0) ?? 0)) >>> 0
  return `${text.slice(0, 80)}~${text.slice(-80)}~${sum.toString(36)}`
}

export const keyOf = (id: string): string => (id.length <= LONGEST_KEY ? id : shortened(id))

function stateOf(occurrence: Occurrence): NonNullable<Entry['state']> {
  if (isOff(occurrence)) return 'firm'
  if (occurrence.myStatus === 'needs-action') return 'unanswered'
  return occurrence.myStatus === 'tentative' || occurrence.status === 'tentative' ? 'tentative' : 'firm'
}

function entryOf({ main, others }: Meeting, { homes, signals }: Shown): Entry {
  const signal = main.color ? signalFor(main.color) : (signals.get(main.calendarId) ?? 'blue')
  const also = others.flatMap(({ calendarId }) => signals.get(calendarId) ?? [])
  return {
    id: keyOf(main.id),
    title: main.title.slice(0, LONGEST_TEXT),
    start: main.allDay ? formatLocalDate(main.startDay) : iso(main.startMs),
    end: main.allDay ? formatLocalDate(main.endDay) : iso(main.endMs),
    allDay: main.allDay,
    signal,
    state: stateOf(main),
    editable: homes.get(main.calendarId)?.rights.mayWriteAll === true && mayChange(main),
    declined: isOff(main),
    ...(main.location ? { detail: main.location.slice(0, LONGEST_TEXT) } : {}),
    ...(also.length > 0 ? { also: also.slice(0, 10) } : {}),
  }
}

type Shown = { zone: string; range: Range; homes: ReadonlyMap<string, CalendarInfo>; signals: ReadonlyMap<string, Signal> }

export function entriesOf(meetings: readonly Meeting[], tasks: readonly Task[], shown: Shown): Entry[] {
  const { zone, range, homes, signals } = shown
  const due = taskEntries(tasks, [...homes.values()], { zone, ...range }).map(
    ({ key, title, start, end, allDay, editable, declined, check }): Entry => ({ id: keyOf(key), title: title.slice(0, LONGEST_TEXT), start, end, allDay, editable, declined, check, signal: signals.get(tasks.find((task) => key === `task:${task.calendarId}/${task.uid}`)?.calendarId ?? '') ?? 'blue' }),
  )
  return [...meetings.map((meeting) => entryOf(meeting, shown)), ...due].slice(0, MOST_ENTRIES)
}

export const forPaper = (entries: readonly Entry[]): Entry[] => entries.filter(({ declined }) => !declined)

export function besideEachOther(entries: readonly Entry[], meetings: ReadonlyMap<string, Meeting>, calendars: readonly CalendarInfo[]): Entry[] {
  const owners = new Map(calendars.map(({ id, owner }) => [id, owner ?? 'me']))
  const peopleOf = ({ main, others }: Meeting) => [...new Set([main, ...others].map(({ calendarId }) => owners.get(calendarId) ?? 'me'))]
  return entries.map((entry) => {
    const meeting = meetings.get(entry.id)
    return { ...entry, lanes: meeting ? peopleOf(meeting) : ['me'] }
  })
}
