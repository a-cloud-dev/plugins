import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { Participant } from '@/engine/model'
import { nothing, open, today } from './opened.ts'

const person = (email: string, role: 'owner' | 'attendee'): Participant => ({ name: email, email, roles: [role], participationStatus: 'accepted', kind: 'individual' })

test.each([
  [['oskar'], 'The change goes to one guest.'],
  [['oskar', 'priya'], 'The change goes to 2 guests.'],
  [[], ''],
])('the message of a moved meeting says to how many guests it goes: %j', async (guests, told) => {
  const participants = Object.fromEntries([person('mara', 'owner'), ...guests.map((name) => person(name, 'attendee'))].map((one) => [one.email, one]))
  const event = { ...makeEvent('plan', { title: 'Plan', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC', participants }), calendarId: 'work' }
  const page = await open(nothing, true, { events: [event] })
  const [entry] = page.find('Calendar').props.entries
  await page.fire(page.find('Calendar'), 'change', { id: entry?.id ?? '', kind: 'move', copy: false, allDay: false, start: `${today()}T14:00:00.000Z`, end: `${today()}T15:00:00.000Z` })
  const { message } = page.find('Toast').props
  expect(message).toContain('Plan moved to')
  expect(message.slice(message.indexOf('. ') + 2).startsWith('The change') ? message.slice(message.indexOf('The change')) : '').toBe(told)
})
