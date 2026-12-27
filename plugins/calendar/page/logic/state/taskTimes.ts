import type { Task, TaskDue, TaskWish } from '@/host/api'
import { dayNumberOf, dayOfIso, formatLocal, formatLocalDate, MS_MINUTE, parseLocal, zoneTable } from '../engine/time'
import { plain, termsOf } from '../engine/matching'
import type { QuickParse } from '../nlp/parse'

export type TaskGroup = 'overdue' | 'today' | 'later' | 'none' | 'done'
export type DueMoment = { day: number; ms: number | null }

export const TASK_GROUPS: readonly TaskGroup[] = ['overdue', 'today', 'later', 'none', 'done']
const NO_DATE = Number.POSITIVE_INFINITY

export const keyOf = ({ calendarId, uid }: Pick<Task, 'calendarId' | 'uid'>): string => `task:${calendarId}/${uid}`

export function momentOf(due: TaskDue, zone: string): DueMoment {
  if (!due.at.includes('T')) return { day: dayOfIso(due.at), ms: null }
  const ms = zoneTable(due.timeZone ?? zone).localToInstant(parseLocal(due.at))
  return { day: dayNumberOf(zoneTable(zone).instantToLocal(ms)), ms }
}

export function dueOn(date: string, minutes: number | null, zone: string): TaskDue {
  if (minutes === null) return { at: date, timeZone: null }
  return { at: formatLocal(parseLocal(`${date}T00:00:00`) + minutes * MS_MINUTE), timeZone: zone }
}

export function dueAt(ms: number, zone: string): TaskDue {
  return { at: formatLocal(zoneTable(zone).instantToLocal(ms)), timeZone: zone }
}

export function minutesOf({ ms }: DueMoment, zone: string): number | null {
  if (ms === null) return null
  const local = zoneTable(zone).instantToLocal(ms)
  return Math.round(local / MS_MINUTE) - dayNumberOf(local) * 1440
}

export function groupOf(task: Task, zone: string, now: number): TaskGroup {
  if (task.doneAt !== null) return 'done'
  if (task.due === null) return 'none'
  const { day, ms } = momentOf(task.due, zone)
  const today = dayNumberOf(zoneTable(zone).instantToLocal(now))
  if (day < today || (ms !== null && ms < now)) return 'overdue'
  return day === today ? 'today' : 'later'
}

function orderOf(task: Task, zone: string): number {
  if (task.doneAt !== null) return -task.doneAt
  if (task.due === null) return NO_DATE
  const { day, ms } = momentOf(task.due, zone)
  return ms ?? zoneTable(zone).localToInstant(day * 1440 * MS_MINUTE)
}

export function groupsOf(tasks: readonly Task[], zone: string, now: number): Map<TaskGroup, Task[]> {
  const groups = new Map<TaskGroup, Task[]>(TASK_GROUPS.map((group) => [group, []]))
  const sorted = [...tasks].sort((a, b) => {
    const [first, second] = [orderOf(a, zone), orderOf(b, zone)]
    return first === second ? a.title.localeCompare(b.title) : first - second
  })
  for (const task of sorted) groups.get(groupOf(task, zone, now))?.push(task)
  return groups
}

export function tasksAbout(tasks: readonly Task[], text: string, zone: string, now: number): Task[] {
  const terms = termsOf(text)
  const isFound = (task: Task) => {
    const told = plain(`${task.title}\n${task.text}`)
    return terms.every((term) => told.includes(term))
  }
  return [...groupsOf(tasks.filter(isFound), zone, now).values()].flat()
}

export function wishFrom(parsed: QuickParse, typed: string, zone: string): TaskWish {
  const { startLocal, allDay, recurrence } = parsed
  const date = startLocal === null ? null : formatLocalDate(dayNumberOf(startLocal))
  const minutes = startLocal === null || allDay ? null : Math.round(startLocal / MS_MINUTE) - dayNumberOf(startLocal) * 1440
  return { title: parsed.title || typed.trim(), due: date === null ? null : dueOn(date, minutes, zone), rules: recurrence ? [recurrence] : [] }
}
