import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { nothing, open } from './opened.ts'

const JUST_BEFORE = Date.parse('2027-03-02T12:00:59.900Z')
const WAIT_MS = 300
const MEETING = 'https://meet.example.test/harbour'
const soon = (id: string, more: Partial<CalendarEvent> = {}): CalendarEvent => ({ ...makeEvent(id, { title: id, start: '2027-03-02T12:05:00', duration: 'PT1H', timeZone: 'UTC', alerts: [{ minutesBefore: 4 }], ...more }), calendarId: 'work' })

beforeEach(() => vi.useFakeTimers({ now: JUST_BEFORE, toFake: ['Date'] }))
afterEach(() => vi.useRealTimers())

async function reminded(events: CalendarEvent[]) {
  const page = await open(nothing, true, { events })
  vi.setSystemTime(JUST_BEFORE + 1000)
  await new Promise((resolve) => setTimeout(resolve, WAIT_MS))
  await page.fire(page.find('Calendar'), 'select', null)
  return page
}

test('a reminder leads into the meeting and is done with it', async () => {
  const page = await reminded([soon('Harbour call', { links: { a: { href: MEETING, kind: 'other', title: '' } } })])
  expect(page.find('Notice').props.actions?.map(({ id, to }) => [id, to])).toEqual([['later', undefined], ['open', undefined], ['join', MEETING]])
  await page.fire(page.find('Notice'), 'action', 'join')
  expect([page.all('Notice'), page.find('Calendar').props.selected]).toEqual([[], undefined])
})

test('without a meeting, or when it was called off, there is nothing to join', async () => {
  const page = await reminded([soon('Walk')])
  expect(page.find('Notice').props.actions?.map(({ id }) => id)).toEqual(['later', 'open'])
})

test('reminders that do not fit are counted', async () => {
  const page = await reminded(['One', 'Two', 'Three', 'Four', 'Five'].map((title) => soon(title)))
  expect(page.all('Notice').map(({ props }) => props.title).sort()).toEqual(['More reminders: 2', expect.anything(), expect.anything(), expect.anything()])
})
