import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Shelf } from './generated.ts'
import './index.tsx'
import { shelf } from './sample.ts'

const DESK = { name: 'Post', place: 5, tags: false, others: 0 }
const MADE = { type: 'made', data: { id: 'f1', name: 'Scan.pdf' } }

const shooting = async (data: Shelf) => {
  const page = await openPage({ view: 'Shelf', data })
  await page.fire(page.find('NavAction'), 'choose', 'camera')
  return page
}

test('photographed pages go into the inbox folder as one PDF', async () => {
  const page = await shooting(shelf({ desk: DESK }))
  expect(page.find('Surface').props).toMatchObject({ name: 'scan', height: 'fill' })
  expect(page.find('Page').props['unsaved']).toBe(false)

  await page.fire(page.find('Surface'), 'message', { type: 'count', data: 2 })
  expect(page.find('Page').props['unsaved']).toBe(true)
  await page.fire(page.find('Surface'), 'message', MADE)

  expect(page.visits.find(({ method }) => method === 'post')).toMatchObject({ path: '/brought', files: ['f1'] })
  page.close()
})

test('without an inbox folder it is asked for and the pages stay until then', async () => {
  const page = await shooting(shelf())
  await page.fire(page.find('Surface'), 'message', MADE)
  expect(page.find('FilePicker', 'Inbox folder').props['open']).toBe(true)

  await page.fire(page.find('FilePicker', 'Inbox folder'), 'close', null)

  expect(page.all('Surface')).toHaveLength(1)
  expect(page.visits.filter(({ method }) => method === 'post')).toHaveLength(0)
  await page.fire(page.find('AppHeader'), 'back', null)
  expect(page.all('Surface')).toHaveLength(0)
  page.close()
})

test('photos are not thrown away without a question', async () => {
  const page = await shooting(shelf({ desk: DESK }))
  await page.fire(page.find('Surface'), 'message', { type: 'count', data: 1 })
  await page.fire(page.find('AppHeader'), 'back', null)
  expect(page.all('Surface')).toHaveLength(1)

  await page.fire(page.find('Dialog', 'Discard the pages?'), 'confirm', null)

  expect(page.all('Surface')).toHaveLength(0)
  page.close()
})
