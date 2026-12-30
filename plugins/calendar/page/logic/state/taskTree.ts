import type { Task, TaskSpot } from '@/host/api'
import type { CalendarInfo } from '../engine/model'
import { momentOf, keyOf } from './taskTimes'
import { MS_MINUTE, zoneTable } from '../engine/time'

export type TaskRow = { task: Task; isSub: boolean }
export type TaskSort = 'manual' | 'date'

const NEVER = Number.MAX_SAFE_INTEGER
const STEP = 1024

export const byHand = (a: Task, b: Task): number => a.order - b.order || a.uid.localeCompare(b.uid)

function dueInstant({ due }: Task, zone: string): number {
  if (due === null) return NEVER
  const { day, ms } = momentOf(due, zone)
  return ms ?? zoneTable(zone).localToInstant(day * 1440 * MS_MINUTE)
}

export function openRows(tasks: readonly Task[], sort: TaskSort, zone: string): TaskRow[] {
  const open = tasks.filter((task) => task.doneAt === null)
  const known = new Set(open.filter((task) => task.parent === null).map((task) => task.uid))
  const order = sort === 'manual' ? byHand : (a: Task, b: Task) => dueInstant(a, zone) - dueInstant(b, zone) || byHand(a, b)
  const isSub = (task: Task) => task.parent !== null && known.has(task.parent)
  return open
    .filter((task) => !isSub(task))
    .sort(order)
    .flatMap((task) => [{ task, isSub: false }, ...open.filter((below) => isSub(below) && below.parent === task.uid).sort(order).map((below) => ({ task: below, isSub: true }))])
}

export function doneRows(tasks: readonly Task[]): TaskRow[] {
  return tasks
    .filter((task) => task.doneAt !== null)
    .sort((a, b) => (b.doneAt ?? 0) - (a.doneAt ?? 0) || byHand(a, b))
    .map((task) => ({ task, isSub: task.parent !== null }))
}

export function shownLists(lists: readonly CalendarInfo[], calendars: readonly CalendarInfo[], tasks: readonly Task[], home: string): CalendarInfo[] {
  const holding = new Set(tasks.map((task) => task.calendarId))
  return [...lists, ...calendars.filter((calendar) => holding.has(calendar.id) || (lists.length === 0 && calendar.id === home))]
}

export const subtasksOf = (tasks: readonly Task[], { calendarId, uid }: Task): Task[] => tasks.filter((task) => task.calendarId === calendarId && task.parent === uid).sort(byHand)

function afterBlock(rows: readonly TaskRow[], from: number): number {
  const next = rows.findIndex((row, index) => index >= from && !row.isSub)
  return next < 0 ? rows.length : next
}

function topSpot(rows: readonly TaskRow[], moving: Task, at: number, isSame: boolean): number {
  const from = rows.findIndex(({ task }) => keyOf(task) === keyOf(moving))
  const end = from < 0 ? -1 : afterBlock(rows, from + 1)
  if (isSame && at > from && at <= end) return afterBlock(rows, end + 1)
  if (!rows[at]?.isSub) return at
  const isUp = !isSame || at < from
  return isUp ? rows.findLastIndex((row, index) => index < at && !row.isSub) : afterBlock(rows, at)
}

export function spotOf(rows: readonly TaskRow[], tasks: readonly Task[], moving: Task, list: string, before: string | null): TaskSpot | null {
  const isSame = moving.calendarId === list
  const found = before === null ? -1 : rows.findIndex(({ task }) => keyOf(task) === before)
  if (found < 0) return { list, parent: null, before: null }
  const hasSubtasks = subtasksOf(tasks, moving).length > 0
  const at = hasSubtasks ? topSpot(rows, moving, found, isSame) : found
  const row = rows[at]
  if (!row) return { list, parent: null, before: null }
  if (keyOf(row.task) === keyOf(moving)) return null
  return { list, parent: row.isSub ? row.task.parent : null, before: row.task.uid }
}

export const siblingsOf = (tasks: readonly Task[], { list, parent }: Pick<TaskSpot, 'list' | 'parent'>, moving: string): Task[] =>
  tasks.filter((task) => task.calendarId === list && task.parent === parent && task.uid !== moving).sort(byHand)

export function spotOfNow(tasks: readonly Task[], task: Task): TaskSpot {
  const beside = siblingsOf(tasks, { list: task.calendarId, parent: task.parent }, '')
  const next = beside[beside.findIndex((one) => one.uid === task.uid) + 1]
  return { list: task.calendarId, parent: task.parent, before: next?.uid ?? null }
}

export function placed(tasks: readonly Task[], moving: Task, spot: TaskSpot): Task[] {
  const beside = siblingsOf(tasks, spot, moving.uid)
  const found = beside.findIndex((task) => task.uid === spot.before)
  const at = found < 0 ? beside.length : found
  const next: Task = { ...moving, calendarId: spot.list, parent: spot.parent }
  const line = [...beside.slice(0, at), next, ...beside.slice(at)]
  const first = beside[0]?.order ?? moving.order
  const orders = new Map(line.map((task, index) => [keyOf(task), first + index * STEP]))
  const below = new Set(subtasksOf(tasks, moving).map(keyOf))
  return tasks.map((task) => {
    if (keyOf(task) === keyOf(moving)) return { ...next, order: orders.get(keyOf(next)) ?? next.order }
    if (below.has(keyOf(task))) return { ...task, calendarId: spot.list }
    const order = orders.get(keyOf(task))
    return order === undefined ? task : { ...task, order }
  })
}
