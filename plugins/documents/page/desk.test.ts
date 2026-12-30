import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Shelf } from './generated.ts'
import './index.tsx'
import { shelf } from './sample.ts'

const DESK = { name: 'Post', place: 5, tags: false, others: 3 }

const open = (data: Shelf) => openPage({ view: 'Shelf', data })

test('the inbox folder is chosen from the menu', async () => {
  const page = await open(shelf())
  await page.fire(page.find('NavAction'), 'choose', 'desk')
  expect(page.all('Switch')).toHaveLength(0)
  await page.fire(page.find('Button', 'Choose folder'), 'press', null)

  expect(page.find('FilePicker', 'Inbox folder').props).toMatchObject({ open: true, write: 'needed' })
  await page.fire(page.find('FilePicker', 'Inbox folder'), 'choose', { id: 12, write: true })
  expect(page.visits.find(({ method }) => method === 'post')).toMatchObject({ path: '/desk', data: { folder: '12' } })
  page.close()
})

test('the inbox folder says what in it is not read and turns folders into tags', async () => {
  const page = await open(shelf({ desk: DESK }))
  const said = '3 files in it cannot be read, their kind is not supported.'
  expect(page.find('NavItem', 'Post').props).toMatchObject({ icon: 'inbox', problem: { text: said } })

  await page.fire(page.find('NavAction'), 'choose', 'desk')
  expect(page.find('Callout').children).toContain(said)
  await page.fire(page.find('Switch', 'Folders inside become tags'), 'change', true)

  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/desk', data: { tags: true } })
  page.close()
})
