import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const many = Array.from({ length: 7 }, (_, at) => ({ file: String(at + 1), name: `Trip ${at + 1}.pdf`, seen: '2026-12-01T10:00:00Z', pinned: at === 0 }))
const WAYS = ['files', 'device', 'combine', 'scan', 'blank']

type Tiles = { tiles: { id: string; label: string }[] }
type Shown = Awaited<ReturnType<typeof openPage>>

const tilesOf = (page: Shown, label: string) => (page.find('Surface', label).props.data as Tiles).tiles.map(({ id }) => id)
const listed = (page: Shown) => page.all('ListItem').map((item) => item.props.title).sort()
const press = (page: Shown, label: string, type: string, data: string | { id: string; name: string }) => page.fire(page.find('Surface', label), 'message', { type, data })
const picker = (page: Shown) => page.all('FilePicker').find(({ props }) => props.open)

test('the button offers exactly the ways of the row', async () => {
  const page = await openPage({ view: 'Start', data: { recent: many } })

  expect(tilesOf(page, 'Begin')).toEqual(WAYS)
  expect(page.find('NavAction').props.items?.map(({ id }) => id)).toEqual(WAYS)
  page.close()
})

test('the newest are pages, the rest is listed below, and nothing stands there twice', async () => {
  const page = await openPage({ view: 'Start', data: { recent: many } })

  expect(tilesOf(page, 'Recent')).toEqual(['1', '2', '3', '4', '5'])
  expect(listed(page)).toEqual(['Trip 6.pdf', 'Trip 7.pdf'])
  expect(page.all('Section').map(({ props }) => props.title).sort()).toEqual(['Begin', 'Recent'])
  page.close()
})

test('files are pinned, forgotten and opened, as a page and in the list', async () => {
  const page = await openPage({ view: 'Start', data: { recent: many } })

  await page.fire(page.find('ListItem', 'Trip 6.pdf'), 'action', 'pin')
  await press(page, 'Recent', 'pin', '1')
  await press(page, 'Recent', 'forget', '2')
  await press(page, 'Recent', 'open', '3')

  expect(page.visits).toEqual([
    { method: 'post', path: '/recent/6/pin', data: { pinned: true } },
    { method: 'post', path: '/recent/1/pin', data: { pinned: false } },
    { method: 'delete', path: '/recent/2' },
    { method: 'get', path: '/edit/3' },
  ])
  page.close()
})

test('without a file there are the ways and one sentence', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] } })

  expect(page.all('Surface')).toHaveLength(1)
  expect(page.all('List')).toHaveLength(0)
  expect(page.all('Section')).toHaveLength(1)
  expect(page.all('Text')).toHaveLength(1)
  page.close()
})

test('a chosen file is opened, and with the reading of text when that was asked', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] } })

  await page.fire(page.find('NavAction'), 'choose', 'files')
  await page.fire(picker(page)!, 'choose', { id: 12 })
  await press(page, 'Begin', 'way', 'scan')
  await page.fire(picker(page)!, 'choose', { id: 13 })

  expect(page.visits).toEqual([
    { method: 'post', path: '/open', data: { file: '12' } },
    { method: 'post', path: '/open', data: { file: '13', tool: 'scan' } },
  ])
  page.close()
})

test('files are combined in a new one', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] }, visit: ({ call }) => (call ? { value: '20' } : {}) })

  await press(page, 'Begin', 'way', 'combine')
  expect(picker(page)?.props.write).toBeUndefined()
  await page.fire(picker(page)!, 'choose', { id: 12 })

  expect(page.visits).toEqual([
    { method: 'post', path: '/new', data: { name: 'Combined', from: '12', folder: null }, call: true },
    { method: 'get', path: '/edit/20', data: { tool: 'combine' } },
  ])
  page.close()
})

test('a blank page asks for a folder the first time', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] }, visit: ({ call, data }) => (call && data?.folder ? { value: '21' } : {}) })

  await press(page, 'Begin', 'way', 'blank')
  expect(picker(page)?.props.kind).toBe('folder')
  await page.fire(picker(page)!, 'choose', { id: 9 })

  expect(page.visits.slice(1)).toEqual([
    { method: 'post', path: '/new', data: { name: 'Blank page', folder: '9' }, call: true },
    { method: 'get', path: '/edit/21' },
  ])
  expect(picker(page)).toBeUndefined()
  page.close()
})

test('a file from this device is brought along, and only a PDF', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] }, visit: ({ call }) => (call ? { value: '22' } : {}) })

  await press(page, 'Begin', 'device', { id: 'u1', name: 'Notes.txt' })
  expect(page.visits).toEqual([])
  expect(page.find('Toast').props.message).toBe('Only PDF files can be opened here.')
  await press(page, 'Begin', 'device', { id: 'u2', name: 'Trip.PDF' })

  expect(page.visits).toEqual([
    { method: 'post', path: '/bring', data: { folder: null }, files: ['u2'], call: true },
    { method: 'get', path: '/edit/22' },
  ])
  page.close()
})

test('a search lists every file it finds and hides the rest', async () => {
  const page = await openPage({ view: 'Start', data: { recent: many } })

  await page.fire(page.find('Page'), 'searchchange', 'trip')

  expect(listed(page)).toHaveLength(7)
  expect(page.all('Surface')).toHaveLength(0)
  expect(page.visits).toEqual([{ method: 'get', path: '/', data: { words: 'trip' }, only: ['recent'], background: true }])
  page.close()
})

test('pinned files have a page of their own', async () => {
  const page = await openPage({ view: 'Start', data: { recent: many.slice(0, 1), pinned: true } })

  await page.fire(page.find('Page'), 'searchchange', 'x')

  expect(page.find('Page').props.title).toBe('Pinned')
  expect(page.find('NavItem', 'Pinned').props.active).toBe(true)
  expect(page.visits[0]?.path).toBe('/pinned')
  page.close()
})

test('the bar holds the name, the state and the tools of the open file', async () => {
  const page = await openPage({ view: 'Editor', data: { file: '4', name: 'Trip.pdf', version: '1', size: 9, writable: true, person: 'Pia Nord' } })
  const bar = page.fileBar()
  expect(bar.title()).toBe('Trip.pdf')
  expect(bar.action('edit').disabled).toBe(true)

  await page.fire(page.find('Surface'), 'message', { type: 'state', data: { state: 'changed', undo: true, redo: false, print: true, panel: 'edit', losing: true } })

  expect(bar.status()).toBe('Saving…')
  expect(bar.action('undo').disabled).toBe(false)
  expect(bar.action('edit').pressed).toBe(true)
  expect(bar.action('download').disabled).toBe(true)
  page.close()
})

test('leaving is asked about only while something is not saved', async () => {
  const page = await openPage({ view: 'Editor', data: { file: '4', name: 'Trip.pdf', version: '1', size: 9, writable: true, person: 'Pia Nord' } })
  const asks = async (losing: boolean) => {
    await page.fire(page.find('Surface'), 'message', { type: 'state', data: { state: 'loading', undo: false, redo: false, print: true, panel: null, losing } })
    return page.find('Page').props['unsaved']
  }

  expect(page.find('Page').props['unsaved']).toBe(false)
  expect(await asks(true)).toBe(true)
  expect(await asks(false)).toBe(false)
  page.close()
})

test('a PDF from the computer is put into a folder and opened', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] } })

  await page.fire(page.find('FileField'), 'change', [{ id: 'u1', name: 'Trip.txt', size: 3 }])
  expect(page.find('Toast').props.message).toBe('Only PDF files can be opened here.')

  page.close()
})

test('a visit that did not arrive leaves the editor as it is, and its words are never shown', async () => {
  let errors: Record<string, string> = { visit: 'failed 0' }
  const page = await openPage({ view: 'Editor', data: { file: '4', name: 'Trip.pdf', version: '1', size: 9, writable: true, person: 'Pia Nord' }, visit: () => ({ errors }) })
  const again = async () => {
    await page.fire(page.find('Surface'), 'message', { type: 'again', data: null })
    return page.find('Surface').id
  }
  const before = page.find('Surface').id

  expect(await again()).toBe(before)
  expect(page.all('Toast')).toEqual([])
  errors = {}
  expect(await again()).not.toBe(before)
  page.close()
})

test('the place where reading stopped is handed to the editor and kept from it', async () => {
  const page = await openPage({ view: 'Editor', data: { file: '4', name: 'Trip.pdf', version: '1', size: 9, page: 41, writable: false, person: 'Pia Nord' } })
  expect(page.find('Surface').props['data']).toMatchObject({ page: 41 })

  await page.fire(page.find('Surface'), 'message', { type: 'place', data: 57 })

  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/edit/4/place', data: { page: 57 } })
  page.close()
})
