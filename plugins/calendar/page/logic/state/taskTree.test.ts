import { expect, test } from 'vitest'
import type { Task } from '@/host/api'
import { openRows, placed, shownLists, spotOf, spotOfNow } from './taskTree'
import { keyOf } from './taskTimes'
import { FULL_RIGHTS, type CalendarInfo } from '../engine/model'

const task = (uid: string, order: number, more: Partial<Task> = {}): Task => ({ calendarId: 'home', uid, title: uid, text: '', due: null, rules: [], doneAt: null, isStarred: false, order, parent: null, ...more })
const list = (id: string): CalendarInfo => ({ id, name: id, color: '#3b7bd4', kind: 'personal', rights: FULL_RIGHTS, isVisible: true, owner: null, leavable: false, timeZone: null })

const held = [task('a', 1), task('b', 2), task('b1', 1, { parent: 'b' }), task('c', 3), task('gone', 0, { doneAt: 5 })]
const rows = openRows(held, 'manual', 'UTC')
const names = (tasks: readonly Task[]) => openRows(tasks.filter((one) => one.calendarId === 'home'), 'manual', 'UTC').map(({ task, isSub }) => (isSub ? `-${task.uid}` : task.uid))
const moved = (uid: string, before: string | null) => {
  const moving = held.find((one) => one.uid === uid)!
  const spot = spotOf(rows, held, moving, 'home', before === null ? null : keyOf(held.find((one) => one.uid === before)!))
  return spot ? names(placed(held, moving, spot)) : null
}

test('open tasks stand in the order of the hand with their subtasks below them', () => {
  expect(names(held)).toEqual(['a', 'b', '-b1', 'c'])
})

test('by date the earliest comes first and tasks without one last', () => {
  const dated = [task('late', 1, { due: { at: '2027-03-09', timeZone: null } }), task('never', 2), task('soon', 3, { due: { at: '2027-03-02', timeZone: null } })]
  expect(openRows(dated, 'date', 'UTC').map(({ task }) => task.uid)).toEqual(['soon', 'late', 'never'])
})

test('a row is placed before another one, and among subtasks it becomes one', () => {
  expect(moved('c', 'a')).toEqual(['c', 'a', 'b', '-b1'])
  expect(moved('c', 'b1')).toEqual(['a', 'b', '-c', '-b1'])
  expect(moved('b1', 'a')).toEqual(['b1', 'a', 'b', 'c'])
  expect(moved('a', null)).toEqual(['b', '-b1', 'c', 'a'])
  expect(moved('a', 'a')).toBeNull()
})

test('a task with subtasks moves past a whole block and never becomes a subtask', () => {
  expect(moved('b', 'a')).toEqual(['b', '-b1', 'a', 'c'])
  expect(moved('b', 'c')).toEqual(['a', 'c', 'b', '-b1'])
})

test('where a task stands is remembered, so a move can be taken back', () => {
  expect(spotOfNow(held, held[0]!)).toEqual({ list: 'home', parent: null, before: 'b' })
  expect(spotOfNow(held, held[3]!)).toEqual({ list: 'home', parent: null, before: null })
})

test('the lists shown are those for tasks, calendars that hold some, and one to begin with', () => {
  const calendars = [list('home'), list('work')]
  const ids = (lists: CalendarInfo[], tasks: Task[]) => shownLists(lists, calendars, tasks, 'home').map(({ id }) => id)
  expect(ids([], [])).toEqual(['home'])
  expect(ids([list('shop')], [])).toEqual(['shop'])
  expect(ids([list('shop')], [task('x', 1, { calendarId: 'work' })])).toEqual(['shop', 'work'])
})
