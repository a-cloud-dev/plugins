import { expect, test } from 'vitest'
import type { Task } from '@/host/api'
import type { CalendarInfo } from '../engine/model'
import { dayOfIso } from '../engine/time'
import { taskEntries } from './taskEntries'

const rights = { mayWriteAll: true } as CalendarInfo['rights']
const own = { id: '1', color: '#d50000', isVisible: true, rights } as CalendarInfo
const shown = { zone: 'Europe/Berlin', fromDay: dayOfIso('2026-06-15'), toDay: dayOfIso('2026-06-22') }
const task: Task = { calendarId: '1', uid: 'a', title: 'Bread', text: '', due: { at: '2026-06-17', timeZone: null }, rules: [], doneAt: null, isStarred: false, order: 0, parent: null }

test('a task stands on its day, or at its time for half an hour', () => {
  expect(taskEntries([task], [own], shown)).toMatchObject([{ key: 'task:1/a', start: '2026-06-17', end: '2026-06-18', allDay: true, check: 'open', editable: true }])
  const timed = { ...task, due: { at: '2026-06-17T09:00:00', timeZone: 'Europe/Berlin' }, doneAt: 4 }
  expect(taskEntries([timed], [own], shown)).toMatchObject([{ start: '2026-06-17T07:00:00.000Z', end: '2026-06-17T07:30:00.000Z', allDay: false, check: 'done', declined: true }])
})

test('tasks without a date, of other weeks and of hidden calendars stay out', () => {
  const others = [{ ...task, due: null }, { ...task, due: { at: '2026-06-22', timeZone: null } }]
  expect(taskEntries(others, [own], shown)).toEqual([])
  expect(taskEntries([task], [{ ...own, isVisible: false }], shown)).toEqual([])
})
