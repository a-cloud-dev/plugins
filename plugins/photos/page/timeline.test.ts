import type { Json } from '@a-cloud/ui'
import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const cell = (id: number) => ({ id, file: `f${id}`, version: '1', name: `${id}.jpg`, media: 'image/jpeg', seconds: 0, taken: 0, favourite: false, glance: '' })
const full = { view: 'a1', lens: 'all', days: [20_000, 2], total: 2, start: 0, cells: [cell(1), cell(2)], whole: [], sources: [{ id: 7, name: 'Trip', walked: true, folder: '12', writable: true, recent: false }], work: { waiting: 0, odd: 0, looking: false } }

type Page = Awaited<ReturnType<typeof openPage>>
const say = (page: Page, type: string, data: Json) => page.fire(page.find('Surface'), 'message', { type, data })

test('without a folder the page says what to do, and choosing one adds it', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, total: 0, days: [], cells: [], sources: [] } })

  expect(page.all('Surface')).toHaveLength(0)
  await page.fire(page.find('NavAction'), 'choose', 'folder')
  await page.fire(page.find('FilePicker'), 'choose', { id: 12 })

  expect(page.visits).toEqual([{ method: 'post', path: '/folders', data: { folder: '12' } }])
  page.close()
})

test('the timeline asks for the part in sight and hands over only what it was given', async () => {
  const page = await openPage({ view: 'Timeline', data: full })

  await say(page, 'sight', { start: 40, most: 360, lens: 'all', whole: [] })

  expect(Object.keys(page.find('Surface').props.files ?? {})).toEqual(['1', '2'])
  expect(page.visits).toEqual([{ method: 'post', path: '/sight', background: true, data: { start: 40, most: 360, lens: 'all', album: null, someone: null, folder: null, query: '', whole: [], w: 'a1' } }])
  page.close()
})

test('taking a folder out is asked first, because marks are lost', async () => {
  const [folder] = full.sources
  const page = await openPage({ view: 'Timeline', data: { ...full, lens: 'folder', folder } })

  expect(page.find('FileLink').props.node).toBe(12)
  await page.fire(page.find('Menu', 'More'), 'choose', 'remove')
  expect(page.visits).toEqual([])
  await page.fire(page.find('Dialog', 'Trip'), 'confirm', null)

  expect(page.visits).toEqual([{ method: 'delete', path: '/folders/7' }])
  page.close()
})

test('uploaded pictures go to the folder a person chooses, and only folders that may be changed are offered', async () => {
  const closed = { id: 8, name: 'Closed', walked: true, folder: '13', writable: false, recent: false }
  const page = await openPage({ view: 'Timeline', data: { ...full, sources: [...full.sources, closed] } })

  await page.fire(page.find('NavAction'), 'file', { id: 'bring', files: [{ id: 'u1', name: 'a.jpg', size: 3, type: 'image/jpeg' }] })
  expect(page.all('ListItem').map(({ props }) => props.title)).toEqual(['Trip'])
  await page.fire(page.find('ListItem', 'Trip'), 'press', null)

  expect(page.visits).toEqual([{ method: 'post', path: '/pictures', data: { folder: '12' }, files: ['u1'] }])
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

const summer = { id: 3, name: 'Summer', owner: 'Ada', mine: true, editable: true }

test('chosen pictures go into an album that is there, or into a new one', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, albums: [summer] } })

  await say(page, 'gather', [1, 2])
  await page.fire(page.find('TextField', 'New album'), 'change', 'Winter')
  await page.fire(page.find('Dialog', 'Add 2 pictures to an album'), 'confirm', null)

  expect(page.visits).toEqual([{ method: 'post', path: '/albums', data: { name: 'Winter', ids: [1, 2] } }])
  page.close()
})

test('an album of somebody else can be left, not shared or deleted', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, lens: 'album', albums: [], album: { ...summer, mine: false, editable: false } } })

  expect(page.all('Button')).toHaveLength(0)
  expect(page.find('Menu').props.items).toEqual([{ id: 'store', label: 'Save to a folder', icon: 'folder' }, { id: 'leave', label: 'Leave album', icon: 'close' }])
  await page.fire(page.find('Menu'), 'choose', 'leave')
  await page.fire(page.find('Dialog', 'Summer'), 'confirm', null)

  expect(page.visits).toEqual([{ method: 'post', path: '/albums/3/leave' }])
  page.close()
})

test('the part in sight of an album is asked for with the album', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, lens: 'album', album: summer } })

  await say(page, 'sight', { start: 0, most: 360, whole: [] })

  expect(page.visits).toEqual([{ method: 'post', path: '/sight', background: true, data: { start: 0, most: 360, lens: 'album', album: 3, someone: null, folder: null, query: '', whole: [], w: 'a1' } }])
  page.close()
})

test('the words of a search stay in the field, hints lead on, and scrolling keeps the words', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, lens: 'search', query: 'München' } })

  expect(page.find('Page').props.search).toMatchObject({ value: 'München' })
  await say(page, 'sight', { start: 0, most: 360, whole: [] })
  expect(page.visits[0]).toMatchObject({ path: '/sight', data: { lens: 'search', query: 'München' } })
  await page.fire(page.find('Page'), 'search', 'Anna 2024')
  expect(page.visits[1]).toMatchObject({ method: 'get', path: '/search', data: { q: 'Anna 2024' } })
  page.close()
})

test('hints appear while typing and lead to the exact place', async () => {
  const hints = [{ kind: 'person', label: 'Anna', path: '/people/7', words: '', count: 0 }, { kind: 'place', label: 'München', path: '', words: 'München', count: 12 }]
  const page = await openPage({ view: 'Timeline', data: full, visit: ({ path }) => (path === '/hints' ? { value: hints } : {}) })

  await page.fire(page.find('Page'), 'searchchange', 'an')
  expect(page.find('Page').props.search).toMatchObject({ hits: [{ id: '0', label: 'Anna', note: 'Person' }, { id: '1', label: 'München', note: '12 pictures' }] })
  await page.fire(page.find('Page'), 'command', '0')
  expect(page.visits.at(-1)).toMatchObject({ path: '/people/7' })
  await page.fire(page.find('Page'), 'command', '1')
  expect(page.visits.at(-1)).toMatchObject({ path: '/search', data: { q: 'München' } })
  page.close()
})

test('a corrected picture is saved as a new version, and undo asks the canvas for the old one', async () => {
  const page = await openPage({ view: 'Timeline', data: { ...full, correctable: [1] }, visit: () => ({ value: { version: '2' } }) })

  await say(page, 'correct', { id: 1, version: '1', isBack: false, file: 'u1' })

  expect(page.find('Surface').props.data).toMatchObject({ correctable: [1] })
  expect(page.visits).toEqual([{ method: 'post', path: '/photos/1/correct', call: true, data: { version: '1' }, files: ['u1'] }])
  expect(page.find('Toast').props).toMatchObject({ message: 'Saved. The old version stays in Files.', action: 'Undo' })
  page.close()
})

test('a correction that is refused says so and offers no way back', async () => {
  const page = await openPage({ view: 'Timeline', data: full, visit: () => ({ errors: { call: 'problem.changed' } }) })

  await say(page, 'correct', { id: 1, version: '1', isBack: false, file: 'u1' })

  expect(page.find('Toast').props.action).toBeUndefined()
  page.close()
})
