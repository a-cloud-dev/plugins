import { expect, test, vi } from 'vitest'
import { NOTHING, body, frame, found, list, mail, message, open, row } from './testkit.ts'

test('the one search field finds words, suggests people and opens the options', async () => {
  const page = await mail({}, (visit) => (visit.path.startsWith('/suggest') ? { value: [{ name: 'Lena Park', address: 'lena@example.com' }] } : {}))
  await page.fire(page.find('Page'), 'search', ' boat ')
  expect(page.visits.at(-1)?.path).toBe('/?q=boat')
  await page.fire(page.find('Page'), 'searchchange', 'len')
  await vi.waitFor(() => expect(page.find('Page').props.search?.commands?.[0]?.label).toBe('Mail from Lena Park (lena@example.com)'))
  await page.fire(page.find('Page'), 'command', 'from-0')
  expect(page.visits.findLast((one) => one.method === 'get')?.path).toBe('/?q=from%3Alena%40example.com')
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
  expect(page.visits.findLast((one) => one.method === 'get')?.path).toBe('/?q=from%3Alena%40example.com')
})

test('beside an open conversation the menu of another row leaves the open one alone', async () => {
  const beside = { ...frame, prefs: { ...frame.prefs, pane: 'beside' } }
  const page = await mail({ open, frame: beside }, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'menu', data: { id: '6', act: 'label' } })
  await page.fire(page.find('ListItem', 'Trips'), 'check', true)
  await page.press(page.find('Button', 'Done'))
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'label', talks: ['6'] } })
  await page.press(page.find('IconButton', 'Label'))
  await page.fire(page.find('ListItem', 'Trips'), 'check', true)
  await page.press(page.find('Button', 'Done'))
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { talks: ['5'] } })
})

test('a file in the list opens at once, in its conversation', async () => {
  const file = { index: 0, name: 'map.png', media_type: 'image/png', size: 2048, picture: true, inside: false, ready: true, readable: false, key: 'm5-0' }
  const rows = [row('5', 'Boat keys', { files: true, tiles: [{ message: 'm5', index: 0, name: 'map.png' }] })]
  const shown = { ...open, messages: [{ ...message, body: { ...body, files: [file] } }], with_files: true }
  const before = { frame, place: 'inbox', query: '', searched: [], marked: NOTHING, unread: false, tabs: [], list: { rows, next: null }, open: null, gone: false, compose: '' }
  const page = await mail({ list: { rows, next: null } }, (visit) => (visit.path.includes('open=5') ? { data: JSON.parse(JSON.stringify({ ...before, open: shown })) } : {}))
  expect((page.find('Surface', 'Messages').props.data as { rows: { tiles: unknown }[] }).rows[0]?.tiles).toEqual([{ key: 'm5-0', name: 'map.png' }])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'file', data: { id: '5', act: 'm5-0' } })
  expect(page.visits.find((visit) => visit.path.includes('open=5'))?.path).toMatch(/show=m5.*files=m5-0/)
  expect(page.find('Dialog', 'map.png').props.open).toBe(true)
})

test('a hit opens at the message that holds the word, and the word is marked in it', async () => {
  const rows = [row('5', 'Boat keys', { count: 2, hits: ['m4'] })]
  const page = await mail({ query: 'shed', marked: { ...NOTHING, text: ['shed'] }, list: { rows, next: null } })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'open', data: '5' })
  expect(page.visits.at(-1)?.path).toBe('/?q=shed&open=5&show=m4')

  const inside = await mail({ query: 'shed', marked: { text: ['shed'], subject: ['shed', 'boat'], people: [] }, open, list: { rows, next: null } })
  expect(inside.find('Surface', 'Message text').props.data).toMatchObject({ marked: ['shed'] })
})

test('a file too large to be taken out points to the original', async () => {
  const file = { index: 0, name: 'film.mp4', media_type: 'video/mp4', size: 40_000_000, picture: false, inside: false, ready: false, huge: true, readable: false, key: 'm5-0' }
  const page = await mail({ open: { ...open, with_files: true, messages: [{ ...message, body: { ...body, files: [file] } }] } })
  await page.fire(page.find('Surface', 'Attachments'), 'message', { type: 'open', data: 'm5-0' })
  expect(page.visits.some((visit) => visit.path.includes('files='))).toBe(false)
  expect(page.all('FileLink')).toHaveLength(0)
  expect(page.find('Dialog', 'film.mp4').children.length).toBeGreaterThan(0)
  expect(page.find('Button', 'Original message').props.to).toBe('/original/m5')
})

test('a file that did not come along is asked for when it is opened', async () => {
  const file = { index: 0, name: 'film.mp4', media_type: 'video/mp4', size: 30_000_000, picture: false, inside: false, ready: false, readable: false, key: 'm5-0' }
  const page = await mail({ open: { ...open, with_files: true, messages: [{ ...message, body: { ...body, files: [file] } }] } })
  await page.fire(page.find('Surface', 'Attachments'), 'message', { type: 'open', data: 'm5-0' })
  expect(page.visits.at(-1)?.path).toMatch(/open=5.*files=m5-0/)
  expect(page.all('Text').some((one) => one.children.includes('Preparing the attachments …'))).toBe(true)
})
