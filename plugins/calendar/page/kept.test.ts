import { expect, test, vi } from 'vitest'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import { nothing, open, press, today } from './opened.ts'

type Page = Awaited<ReturnType<typeof open>>

const daily = (): CalendarEvent => ({ ...makeEvent('tide', { title: 'Read the tide', start: `${today(-7)}T06:00:00`, duration: 'PT30M', timeZone: 'UTC' }), calendarId: 'work', recurrenceRules: [{ frequency: 'daily' }] })
const single = (id: string, title: string): CalendarEvent => ({ ...makeEvent(id, { title, start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work' })
const entry = (page: Page, title: string, at = 0) => page.find('Calendar').props.entries.filter((one) => one.title.includes(title))[at]?.id ?? ''
const edit = (page: Page, title: string) => page.fire(page.find('Calendar'), 'edit', entry(page, title))
const titleField = (page: Page) => page.find('TextField', 'Add title')
const isAsked = (page: Page) => page.all('Dialog').some(({ props }) => props.open && props.title === 'Discard your changes?')
const message = (page: Page) => page.all('Toast').at(-1)?.props.message ?? ''

async function editing(events: CalendarEvent[]) {
  const page = await open(nothing, true, { events })
  await edit(page, events[0]?.title ?? '')
  await page.change(titleField(page), 'Written with care')
  return page
}

test('a quick entry saved beside an open editor leaves the editor and its text alone', async () => {
  const page = await editing([single('call', 'Call the harbour')])
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch')
  await page.fire(page.find('Form', 'Create'), 'submit', null)
  expect(titleField(page).props.value).toBe('Written with care')
  expect(page.visits.filter(({ path }) => path === '/events').map(({ data }) => data?.fields)).toMatchObject([{ title: 'Lunch' }])
})

test('deleting another day of a series does not close the editor of the day in work', async () => {
  const page = await editing([daily()])
  await page.fire(page.find('Calendar'), 'delete', entry(page, 'Read the tide', 1))
  await page.press(page.find('Button', 'This event'))
  expect(titleField(page).props.value).toBe('Written with care')
})

test.each(['s', 'q'])('a panel asks before it takes the place of unsaved text, and stays away when the text wins: %s', async (keys) => {
  const page = await editing([single('call', 'Call the harbour')])
  await press(page, keys)
  expect(isAsked(page)).toBe(true)
  await page.press(page.find('Button', 'Keep editing'))
  expect(titleField(page).props.value).toBe('Written with care')
  await page.change(titleField(page), 'Call the harbour')
  await page.fire(page.find('SidePanel'), 'close', null)
  expect(page.all('SidePanel')).toEqual([])
})

test('another event asks before it takes the editor', async () => {
  const page = await editing([single('call', 'Call the harbour'), single('nets', 'Mend the nets')])
  await edit(page, 'Mend the nets')
  expect([isAsked(page), titleField(page).props.value]).toEqual([true, 'Written with care'])
})

test('words that were refused ask before they take the place of others', async () => {
  const page = await open((visit) => (visit.method === 'put' ? { errors: { call: 'failed' } } : nothing(visit)), true, { events: [single('call', 'Call the harbour'), single('nets', 'Mend the nets')] })
  await edit(page, 'Call the harbour')
  await page.change(titleField(page), 'Refused words')
  await page.fire(page.find('SidePanel'), 'action', 'save')
  await edit(page, 'Mend the nets')
  await page.change(titleField(page), 'Newer words')
  await page.fire(page.find('Toast'), 'action', null)
  expect([isAsked(page), titleField(page).props.value]).toEqual([true, 'Newer words'])
  await page.press(page.find('Button', 'Keep editing'))
  expect(page.find('Toast').props.action).toBe('Open again')
  await page.fire(page.find('Toast'), 'action', null)
  await page.press(page.find('Button', 'Discard'))
  expect(titleField(page).props.value).toBe('Refused words')
})

test('a quick entry that is left with words in it can be taken up again', async () => {
  const page = await open(nothing)
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch')
  await page.fire(page.find('Calendar'), 'close', null)
  expect(message(page)).toBe('Draft discarded')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.find('TextField', 'Add title and time').props.value).toBe('Lunch')
})

test('a quick entry that was saved or opened in full is not called discarded', async () => {
  const page = await open(nothing)
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch')
  await page.press(page.find('Button', 'More options'))
  expect([titleField(page).props.value, page.all('Toast')]).toEqual(['Lunch', []])
})

test('the name and the text of a task are unsaved from the first letter on', async () => {
  const page = await open(nothing, true, { tasks: [{ calendarId: 'work', uid: 'paint', title: 'Paint the hull', text: '', due: null, rules: [], doneAt: null, isStarred: false, order: 0, parent: null }] })
  await press(page, 'q')
  await page.press(page.find('ListItem', 'Paint the hull'))
  const isUnsaved = () => page.find('Page').props.unsaved
  expect(isUnsaved()).toBe(false)
  await page.change(page.find('TextField', 'Task'), 'Paint the hull blue')
  expect(isUnsaved()).toBe(true)
  await page.change(page.find('TextField', 'Task'), 'Paint the hull')
  await page.change(page.find('TextField', 'Description'), 'Two coats')
  expect(isUnsaved()).toBe(true)
  await page.fire(page.find('TextField', 'Description'), 'commit', 'Two coats')
  await vi.waitFor(() => expect(isUnsaved()).toBe(false))
  expect(page.visits.filter(({ method }) => method === 'put').map(({ data }) => data?.wish)).toEqual([{ title: 'Paint the hull', text: 'Two coats' }])
})

test('a task that is left while its text is being written is saved', async () => {
  const page = await open(nothing, true, { tasks: [{ calendarId: 'work', uid: 'paint', title: 'Paint the hull', text: '', due: null, rules: [], doneAt: null, isStarred: false, order: 0, parent: null }] })
  await press(page, 'q')
  await page.press(page.find('ListItem', 'Paint the hull'))
  await page.change(page.find('TextField', 'Description'), 'Two coats')
  await page.fire(page.find('SidePanel'), 'close', null)
  expect(page.visits.filter(({ method }) => method === 'put').map(({ data }) => data?.wish)).toEqual([{ title: 'Paint the hull', text: 'Two coats' }])
})

test('a draft in the quick entry stays while the editor beside it is written in and closed', async () => {
  const page = await editing([single('call', 'Call the harbour')])
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch')
  await page.change(titleField(page), 'Written with more care')
  await page.fire(page.find('SidePanel'), 'action', 'save')
  expect(page.find('TextField', 'Add title and time').props.value).toBe('Lunch')
})
