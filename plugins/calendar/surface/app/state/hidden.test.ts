import { expect, test } from 'vitest'
import { makeEvent } from '../engine/build'
import { FULL_RIGHTS, type CalendarInfo } from '../engine/model'
import { hiddenHomeOf } from './hidden'

const calendar = (id: string, isVisible: boolean): CalendarInfo => ({ id, name: id, color: '', kind: 'personal', rights: FULL_RIGHTS, isVisible, owner: null, leavable: false, timeZone: null })
const event = (id: string, uid: string, calendarId: string) => ({ ...makeEvent(id, { start: '2026-12-01T10:00:00', timeZone: 'Europe/Berlin', duration: 'PT30M' }), uid, calendarId })

test('an event that is asked for names the calendar that hides it', () => {
  const calendars = [calendar('open', true), calendar('shut', false)]
  const events = [event('1', 'a', 'open'), event('2', 'b', 'shut'), event('3', 'c', 'open'), event('4', 'c', 'shut')]
  expect(hiddenHomeOf('b', events, calendars)).toBe('shut')
  expect(hiddenHomeOf('a', events, calendars)).toBeNull()
  expect(hiddenHomeOf('c', events, calendars)).toBeNull()
  expect(hiddenHomeOf('unknown', events, calendars)).toBeNull()
})
