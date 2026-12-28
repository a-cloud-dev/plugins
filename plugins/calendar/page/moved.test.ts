import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { nothing, open, today } from './opened.ts'

const daily = (): CalendarEvent => ({ ...makeEvent('tide', { title: 'Read the tide', start: `${today(-7)}T06:00:00`, duration: 'PT30M', timeZone: 'UTC' }), calendarId: 'work', recurrenceRules: [{ frequency: 'daily' }] })

async function moving() {
  const page = await open(nothing, true, { events: [daily()], isTwoHomes: true })
  const second = page.find('Calendar').props.entries[1]
  await page.fire(page.find('Calendar'), 'edit', second?.id ?? '')
  await page.change(page.find('Select', 'Calendar'), 'travel')
  const save = () => page.fire(page.find('SidePanel'), 'action', 'save')
  const sent = () => page.visits.find(({ method }) => method === 'put')?.data
  return { page, save, sent, choices: () => page.find('Dialog', 'Change “Read the tide”?').props.description }
}

test.each([
  ['This event', 'this'],
  ['This and following events', 'following'],
  ['All events', 'all'],
])('another calendar and another time in one save are both kept: %s', async (chosen, scope) => {
  const { page, save, sent, choices } = await moving()
  await page.change(page.find('TimeField', 'Start'), '09:15')
  await save()
  expect(sent()).toBeUndefined()
  expect(choices()).toMatch(/^What changes: Time \(.+\)\. The whole series moves to “Travel”\. Choose for which events the other changes count\.$/)
  await page.press(page.find('Button', chosen))
  expect(sent()).toMatchObject({ scope, moveTo: 'travel', recurrenceId: expect.stringMatching(/T06:00:00$/), patch: { start: expect.stringMatching(/T\d\d:15:00$/) } })
})

test('another calendar alone says before it is saved that the whole series moves', async () => {
  const { page, save, sent, choices } = await moving()
  await save()
  expect(sent()).toBeUndefined()
  expect(choices()).toBe('The whole series moves to “Travel”.')
  expect(page.all('Button').some(({ children }) => children.includes('This event'))).toBe(false)
  await page.press(page.find('Button', 'All events'))
  expect(sent()).toMatchObject({ scope: 'all', moveTo: 'travel', patch: {} })
})
