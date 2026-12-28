import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent, Participant } from '@/engine/model'
import { nothing, open, press, today } from './opened.ts'

const DAILY = [{ frequency: 'daily' as const }]
const person = (email: string, role: 'owner' | 'attendee', participationStatus: Participant['participationStatus'] = 'accepted'): Participant => ({ name: email, email, roles: [role], participationStatus, kind: 'individual' })
const meeting = (more: Partial<CalendarEvent> = {}): CalendarEvent => ({ ...makeEvent('round', { title: 'Morning round', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work', ...more })
const invited = (more: Partial<CalendarEvent> = {}) => meeting({ participants: { a: person('oskar', 'owner'), b: person('mara', 'attendee', 'needs-action') }, ...more })

async function opened(event: CalendarEvent) {
  const page = await open(nothing, true, { events: [event] })
  const entry = page.all('Calendar')[0]?.props.entries.find(({ start }) => start.startsWith(today()))
  return { page, id: entry?.id ?? '' }
}

test('moving one of a series asks with its name and the new time', async () => {
  const { page, id } = await opened(meeting({ recurrenceRules: DAILY }))
  await page.fire(page.find('Calendar'), 'change', { id, kind: 'move', copy: false, allDay: false, start: `${today()}T14:00:00.000Z`, end: `${today()}T15:00:00.000Z` })
  expect(page.find('Dialog', 'Move “Morning round”?').props.description).toMatch(/^To .+/)
})

test('deleting one of a series asks with its name and its day', async () => {
  const { page, id } = await opened(meeting({ recurrenceRules: DAILY }))
  await page.fire(page.find('Calendar'), 'open', id)
  await page.press(page.find('IconButton', 'Delete'))
  expect(page.find('Dialog', 'Delete “Morning round”?').props.description).toBeTruthy()
})

test('an answer to a series is named in the question', async () => {
  const { page, id } = await opened(invited({ recurrenceRules: DAILY }))
  await page.fire(page.find('Calendar'), 'open', id)
  await page.change(page.find('ToggleChip', 'Maybe'), true)
  expect(page.find('Dialog', 'Answer “Morning round” with “Maybe”?').props.description).toBeTruthy()
})

test('an invitation asks for the answer before anything else about it', async () => {
  const { page, id } = await opened(invited({ description: 'Bring the plans', location: 'Quay 4' }))
  await page.fire(page.find('Calendar'), 'open', id)
  const written = page.all('Text').map(({ children }) => children.join('')).reverse()
  expect(written).toEqual(expect.arrayContaining(['Going?', 'Bring the plans', 'Quay 4']))
  expect(written.indexOf('Going?')).toBeLessThan(Math.min(written.indexOf('Bring the plans'), written.indexOf('Quay 4')))
})

test('a new event shows title, time and guests, and what was typed beyond that', async () => {
  const page = await open(nothing, true, { isTwoHomes: true })
  await press(page, 'c')
  const labels = () => [...page.all('Select'), ...page.all('TextField')].map(({ props }) => props.label)
  expect(labels()).not.toEqual(expect.arrayContaining(['Location']))
  expect(labels()).not.toEqual(expect.arrayContaining(['Repeat']))
  expect(labels()).not.toEqual(expect.arrayContaining(['Calendar']))
  expect(page.find('Button', 'More options')).toBeDefined()
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch every Monday')
  expect(labels()).toEqual(expect.arrayContaining(['Repeat']))
})
