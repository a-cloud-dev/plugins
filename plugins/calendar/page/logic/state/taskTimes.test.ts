import { describe, expect, test } from 'vitest'
import type { Task, TaskDue } from '@/host/api'
import { parseQuick } from '../nlp/parse'
import { dueAt, dueOn, groupOf, groupsOf, minutesOf, momentOf, tasksAbout, wishFrom } from './taskTimes'

const ZONE = 'Europe/Berlin'
const NOW = Date.parse('2026-06-17T10:00:00Z')
const LOCAL = Date.parse('2026-06-17T12:00:00Z')
const wish = (text: string) => wishFrom(parseQuick(text, LOCAL, 'en', true), text, ZONE)

function task(title: string, due: TaskDue | null, doneAt: number | null = null): Task {
  return { calendarId: '1', uid: title, title, text: '', due, rules: [], doneAt, isStarred: false, order: 0, parent: null }
}

describe('when a task is due', () => {
  test('a day stays a day, a time follows its zone', () => {
    expect(momentOf({ at: '2026-06-17', timeZone: null }, ZONE).ms).toBeNull()
    const far = momentOf({ at: '2026-06-17T23:30:00', timeZone: 'America/New_York' }, ZONE)
    expect(minutesOf(far, ZONE)).toBe(330)
    expect(far.day - momentOf({ at: '2026-06-17', timeZone: null }, ZONE).day).toBe(1)
  })

  test('a chosen day and time become a due date and back', () => {
    expect(dueOn('2026-06-18', 555, ZONE)).toEqual({ at: '2026-06-18T09:15:00', timeZone: ZONE })
    expect(dueOn('2026-06-18', null, ZONE)).toEqual({ at: '2026-06-18', timeZone: null })
    expect(dueAt(NOW, ZONE)).toEqual({ at: '2026-06-17T12:00:00', timeZone: ZONE })
  })
})

test('tasks fall into groups, the next one first and the last finished one first', () => {
  expect(groupOf(task('a', { at: '2026-06-17T11:00:00', timeZone: ZONE }), ZONE, NOW)).toBe('overdue')
  expect(groupOf(task('a', { at: '2026-06-17', timeZone: null }), ZONE, NOW)).toBe('today')
  const all = [task('z', null), task('late', { at: '2026-06-20', timeZone: null }), task('soon', { at: '2026-06-18T08:00:00', timeZone: ZONE }), task('b', null), task('old', null, 1), task('new', null, 2)]
  const groups = groupsOf(all, ZONE, NOW)
  const titles = (group: 'later' | 'none' | 'done') => groups.get(group)?.map((one) => one.title)
  expect([titles('later'), titles('none'), titles('done')]).toEqual([['soon', 'late'], ['b', 'z'], ['new', 'old']])
})

test('the search finds title and description without accents, open ones first', () => {
  const all = [task('Café bill', null, 9), { ...task('Bill', null), text: 'at the cafe' }, task('Bread', null)]
  expect(tasksAbout(all, 'CAFE bill', ZONE, NOW).map((one) => one.title)).toEqual(['Bill', 'Café bill'])
})

describe('typing a task', () => {
  test('finds day, time and repetition and keeps the place in the title', () => {
    expect(wish('Call the dentist tomorrow 9:00')).toEqual({ title: 'Call the dentist', due: { at: '2026-06-18T09:00:00', timeZone: ZONE }, rules: [] })
    expect(wish('Buy bread at the market').title).toBe('Buy bread at the market')
    expect(wish('Water the plants every day')).toMatchObject({ title: 'Water the plants', due: { at: '2026-06-17', timeZone: null }, rules: [{ frequency: 'daily' }] })
  })

  test('without a date there is none', () => {
    expect(wish('Read the report')).toEqual({ title: 'Read the report', due: null, rules: [] })
  })
})
