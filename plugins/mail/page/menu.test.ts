import { expect, test, vi } from 'vitest'
import { frame, found, list, mail, open, row } from './testkit.ts'

test('the one search field finds words, suggests people and opens the options', async () => {
  const page = await mail({}, (visit) => (visit.path.startsWith('/suggest') ? { value: [{ name: 'Lena Park', address: 'lena@example.com' }] } : {}))
  await page.fire(page.find('Page'), 'search', ' boat ')
  expect(page.visits.at(-1)?.path).toBe('/?q=boat')
  await page.fire(page.find('Page'), 'searchchange', 'len')
  await vi.waitFor(() => expect(page.find('Page').props.search?.commands?.[0]?.label).toBe('Mail from Lena Park (lena@example.com)'))
  await page.fire(page.find('Page'), 'command', 'from-0')
  expect(page.visits.at(-1)?.path).toBe('/?q=from%3Alena%40example.com')
  await page.fire(page.find('Page'), 'filter', null)
  expect(page.find('Dialog', 'Search options')).toBeTruthy()
})

test('the search offers mails while typing and earlier searches before', async () => {
  const page = await mail({}, (visit) => (visit.path.startsWith('/more') ? { value: { rows: [row('5', 'Boat keys', { people: ['Lena Park', ''] })], next: null } } : visit.path === '/searched' ? { value: ['boat', 'harbour'] } : visit.path.startsWith('/suggest') ? { value: [] } : {}))
  const labels = () => page.find('Page').props.search?.commands?.map((one) => one.label)
  expect(labels()).toEqual(['harbour', 'Forget earlier searches', 'Write'])
  await page.fire(page.find('Page'), 'searchchange', 'boat')
  await vi.waitFor(() => expect(labels()?.[0]).toBe('Boat keys – Lena Park, me'))
  expect(page.visits.some((visit) => visit.path === '/more?q=subject%3A%22boat%22')).toBe(true)
  await page.fire(page.find('Page'), 'command', 'mail-0')
  expect(page.visits.at(-1)?.path).toBe('/?in=all&open=5')
  await page.fire(page.find('Page'), 'command', 'again-0')
  expect(page.visits.at(-1)?.path).toBe('/?q=harbour')
  await vi.waitFor(() => expect(labels()?.slice(0, 2)).toEqual(['boat', 'harbour']))
  await page.fire(page.find('Page'), 'command', 'forget')
  expect(labels()).toEqual(['Write'])
})

test('the menu of a row acts on that row, or on all chosen ones it belongs to', async () => {
  const page = await mail({}, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  const tell = (type: string, data: object) => page.fire(page.find('Surface', 'Messages'), 'message', { type, data: data as never })
  await tell('menu', { id: '6', act: 'move' })
  await page.fire(page.find('CommandPicker', 'Move to'), 'choose', '9')
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'move', value: '9', talks: ['6'] } })
  await tell('choose', { id: '5' })
  await tell('menu', { id: '5', act: 'unread' })
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'unread', talks: ['5'] } })
  await tell('menu', { id: '5', act: 'search' })
  expect(page.visits.at(-1)?.path).toBe('/?q=from%3Alena%40example.com')
})

test('beside an open conversation the menu of another row leaves the open one alone', async () => {
  const beside = { ...frame, prefs: { ...frame.prefs, pane: 'beside' } }
  const page = await mail({ open, frame: beside }, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'menu', data: { id: '6', act: 'label' } })
  await page.fire(page.find('CommandPicker', 'Label'), 'choose', 'l-trips')
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'label', talks: ['6'] } })
  await page.press(page.find('IconButton', 'Label'))
  await page.fire(page.find('CommandPicker', 'Label'), 'choose', 'l-trips')
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { talks: ['5'] } })
})
