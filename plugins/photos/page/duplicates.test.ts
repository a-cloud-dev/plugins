import { expect, test } from 'vitest'
import { openPage } from '@a-cloud/ui/testing'
import './index.tsx'

const twin = (id: number, name: string) => ({ id, file: String(id), version: 'a', name, size: 2_000_000, taken: 0, width: 4000, height: 3000, favourite: false })
const data = {
  groups: [{ exact: true, pictures: [twin(1, 'a.jpg'), twin(2, 'b.jpg'), twin(3, 'c.jpg')] }],
  total: 1,
  copies: 2,
  waiting: 0,
  sources: [{ id: 1, name: 'Phone', walked: true, folder: '9', writable: true, recent: false }],
  albums: [],
  faces: false,
}

test('keeping the best puts the others into the archive, with a way back', async () => {
  const page = await openPage({ view: 'Duplicates', data, visit: () => ({}) })

  await page.fire(page.find('Section'), 'action', 'best')
  expect(page.visits.at(-1)).toMatchObject({ path: '/hide', data: { ids: [2, 3], on: true } })
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.at(-1)).toMatchObject({ path: '/hide', data: { ids: [2, 3], on: false } })
  await page.fire(page.find('ListItem', 'b.jpg'), 'action', 'only')
  expect(page.visits.at(-1)).toMatchObject({ path: '/hide', data: { ids: [1, 3], on: true } })
  page.close()
})

test('keeping all and tidying up ask the server and can be undone', async () => {
  const page = await openPage({ view: 'Duplicates', data, visit: ({ path }) => (path === '/duplicates/tidy' ? { value: { ids: [2, 3] } } : {}) })

  await page.fire(page.find('Section'), 'action', 'all')
  expect(page.visits.at(-1)).toMatchObject({ path: '/duplicates/part', data: { ids: [1, 2, 3], on: true } })
  await page.fire(page.find('Dialog'), 'confirm', null)
  expect(page.visits.at(-1)).toMatchObject({ path: '/duplicates/tidy' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.at(-1)).toMatchObject({ path: '/hide', data: { ids: [2, 3], on: false } })
  page.close()
})
