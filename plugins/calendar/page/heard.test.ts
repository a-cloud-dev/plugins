import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { nothing, open, press, today } from './opened.ts'

type Page = Awaited<ReturnType<typeof open>>
const made = (id: string, title: string, more: Partial<CalendarEvent> = {}): CalendarEvent => ({ ...makeEvent(id, { title, start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work', ...more })
const message = (page: Page) => page.all('Toast').at(-1)?.props.message ?? ''
const at = (hours: number, minutes = 0) => new Date(Date.parse(`${today()}T00:00:00Z`) + (hours * 60 + minutes) * 60_000).toISOString()
const move = (page: Page, id: string, from: string, to: string, kind = 'move') => page.fire(page.find('Calendar'), 'change', { id, start: from, end: to, allDay: false, kind, copy: false })

test('each step with the keys is said with the name and the new time, never twice the same', async () => {
  const page = await open(nothing, true, { events: [made('call', 'Call the harbour')] })
  const id = page.find('Calendar').props.entries[0]?.id ?? ''
  await move(page, id, at(12, 15), at(13, 15))
  const first = message(page)
  await move(page, id, at(12, 30), at(13, 30))
  expect(first).toMatch(/^Call the harbour moved to .*:15/)
  expect(message(page)).toMatch(/^Call the harbour moved to .*:30/)
  await move(page, id, at(12, 30), at(13, 45), 'resize')
  expect(message(page)).toMatch(/^Call the harbour is now .*:30\s.*:45/)
  await press(page, 'z')
  expect(message(page)).toMatch(/^Undone: Call the harbour is now/)
  expect(page.all('Toast')).toHaveLength(1)
})

test('a deleted event is named, one of a series only once it is known which are meant', async () => {
  const page = await open(nothing, true, { events: [made('call', 'Call the harbour', { recurrenceRules: [{ frequency: 'daily' }] })] })
  await page.fire(page.find('Calendar'), 'delete', page.find('Calendar').props.entries[0]?.id ?? '')
  expect(page.all('Toast')).toEqual([])
  await page.press(page.find('Button', 'This event'))
  expect(message(page)).toBe('Call the harbour deleted')
})

test('a made event is named with its time', async () => {
  const page = await open(nothing, true, { events: [] })
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch 13:00')
  await page.fire(page.find('Form', 'Create'), 'submit', null)
  expect(message(page)).toMatch(/^Lunch created for .*1:00|^Lunch created for .*13:00/)
})

test('a task that is moved is said too', async () => {
  const page = await open(nothing, true, { events: [], tasks: [{ calendarId: 'work', uid: 'paint', title: 'Paint the hull', text: '', due: { at: `${today()}T09:00:00`, timeZone: 'UTC' }, rules: [], doneAt: null, isStarred: false, order: 0, parent: null }] })
  const id = page.find('Calendar').props.entries[0]?.id ?? ''
  await move(page, id, at(10), at(10, 30))
  expect(message(page)).toMatch(/^Paint the hull moved to /)
})
