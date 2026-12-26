import { expect, test } from 'vitest'
import { makeFormatter } from '@/ui/schedule/format'
import { calendarTranslator } from '../messages'
import { draftFromInterval } from './editorDraft'
import { dayReminderOf, minutesOfDay, remindersFor, reminderText, usualMinutes, withReminders } from './reminders'

const prefs = { defaultReminder: 30, reminders: { team: { timed: [10, 60], allDay: [900] } } }
const say = (minutes: number, isAllDay: boolean, locale: 'en' | 'de' = 'en') => reminderText(minutes, isAllDay, { t: calendarTranslator(locale), fmt: makeFormatter(locale, 'UTC') }).replace(/\s/g, ' ')

test('a calendar has reminders of its own, others the usual one', () => {
  expect(remindersFor(prefs, 'team', false)).toEqual([10, 60])
  expect(remindersFor(prefs, 'team', true)).toEqual([900])
  expect(remindersFor(prefs, 'home', false)).toEqual([30])
  expect(remindersFor(prefs, 'home', true)).toEqual([])
})

test('a new event takes the reminders of its calendar until they are changed', () => {
  const draft = { ...draftFromInterval({ start: 0, end: 60, allDay: false }, 'home', ''), alerts: [30] }
  expect(withReminders({ ...draft, calendarId: 'team' }, draft, prefs).alerts).toEqual([10, 60])
  expect(withReminders({ ...draft, allDay: true }, draft, prefs).alerts).toEqual([])
  const own = { ...draft, alerts: [5] }
  expect(withReminders({ ...own, calendarId: 'team' }, own, prefs).alerts).toEqual([5])
  expect(withReminders({ ...draft, occurrenceId: 'a#', calendarId: 'team' }, draft, prefs).alerts).toEqual([30])
})

test('all-day events remind at a time of a day', () => {
  expect(say(-540, true)).toBe('On the day at 9:00 AM')
  expect(say(900, true)).toBe('The day before at 9:00 AM')
  expect(say(2 * 1440 - 1050, true, 'de')).toBe('2 Tage vorher um 17:30')
  for (const minutes of [-540, 0, 900, 1440, 5000]) expect(minutesOfDay(dayReminderOf(minutes))).toBe(minutes)
  expect(say(0, false)).toBe('At start')
  expect(say(10080, false)).toBe('1 week before')
})

test('quick meetings end earlier', () => {
  const minutes = (eventMinutes: number) => usualMinutes({ eventMinutes, quickMeetings: true })
  expect([15, 30, 45, 60, 90].map(minutes)).toEqual([15, 25, 35, 50, 80])
  expect(usualMinutes({ eventMinutes: 45, quickMeetings: false })).toBe(45)
})
