import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { decimal } from './model.ts'
import { board, frame, panel } from './samples.ts'

test('escape closes the issue beside the board, also for those who turned the single keys off', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel, frame: { ...frame, keys: false } } })
  await page.fire(page.all('Hotkey').find((key) => key.props.keys === 'escape')!, 'press', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/WEB/board' })
  page.close()
})

const found = { q: '', error: null, exported: '', page: { issues: [], total: 0, offset: 0, limit: 50 } }

test('the slash goes to the search of the list that is open, and to the search over all without one', async () => {
  const press = (page: Awaited<ReturnType<typeof openPage>>) => page.fire(page.all('Hotkey').find((key) => key.props.keys === '/')!, 'press', null)
  const list = await openPage({ view: 'Search', data: { frame, found, names: { types: [], statuses: [] }, panel: null } })
  expect(list.all('SearchField')[0]?.props.autoFocus ?? false).toBe(false)
  await press(list)
  expect(list.all('SearchField')[0]?.props.autoFocus).toBe(true)
  expect(list.visits.filter((visit) => visit.path === '/search')).toEqual([])
  list.close()
  const page = await openPage({ view: 'ProjectBoard', data: board })
  await press(page)
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/search' })
  page.close()
})

test('a German reads a comma in halves and thirds, whole numbers stay as they are', () => {
  expect(decimal(12.5, () => 'de')).toBe('12,5')
  expect(decimal(12.5, () => 'en')).toBe('12.5')
  expect(decimal(1200, () => 'de')).toBe('1200')
})
