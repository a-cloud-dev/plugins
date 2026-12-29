import type { Json } from '@a-cloud/ui'
import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const cell = (id: number) => ({ id, file: `f${id}`, version: '1', name: `${id}.jpg`, media: 'image/jpeg', seconds: 0, taken: 0, favourite: false, glance: '' })
const full = { lens: 'all', days: [20_000, 2], total: 2, start: 0, cells: [cell(1), cell(2)], whole: [], sources: [{ id: 7, name: 'Trip', walked: true }], work: { waiting: 0, odd: 0, looking: false } }

type Page = Awaited<ReturnType<typeof openPage>>
const say = (page: Page, type: string, data: Json) => page.fire(page.find('Surface'), 'message', { type, data })

test('without a folder the page says what to do, and choosing one adds it', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, total: 0, days: [], cells: [], sources: [] } })

  expect(page.all('Surface')).toHaveLength(0)
  await page.fire(page.find('NavAction'), 'press', null)
  await page.fire(page.find('FilePicker'), 'choose', { id: 12 })

  expect(page.visits).toEqual([{ method: 'post', path: '/folders', data: { folder: '12' } }])
  page.close()
})

test('the timeline asks for the part in sight and hands over only what it was given', async () => {
  const page = await openPage({ view: 'Timeline', data: full })

  await say(page, 'sight', { start: 40, most: 360, lens: 'all', whole: [] })

  expect(Object.keys(page.find('Surface').props.files ?? {})).toEqual(['1', '2'])
  expect(page.visits).toEqual([{ method: 'post', path: '/sight', background: true, data: { start: 40, most: 360, lens: 'all', whole: [] } }])
  page.close()
})

test('taking a folder out is asked first, because marks are lost', async () => {
  const page = await openPage({ view: 'Timeline', data: full })

  await page.fire(page.find('NavItem', 'Trip'), 'press', null)
  expect(page.visits).toEqual([])
  await page.fire(page.find('Dialog', 'Trip'), 'confirm', null)

  expect(page.visits).toEqual([{ method: 'delete', path: '/folders/7' }])
  page.close()
})

test('what is still being read and what could not be read is said', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, work: { waiting: 1200, odd: 3, looking: false } } })

  await page.fire(page.find('Button', 'Reading 1,200'), 'press', null)

  expect(page.find('Dialog', 'What is going on').props.open).toBe(true)
  expect(page.all('Text')).toHaveLength(2)
  page.close()
})

test('with a picture open there is nothing in the way of it', async () => {
  const page = await openPage({ view: 'Timeline', data: full })

  await say(page, 'opened', null)
  expect(page.all('NavAction')).toHaveLength(0)
  await say(page, 'closed', null)

  expect(page.all('NavAction')).toHaveLength(1)
  page.close()
})
