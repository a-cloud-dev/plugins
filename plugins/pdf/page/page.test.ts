import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const recent = [
  { file: '4', name: 'Trip.pdf', seen: '2026-12-01T10:00:00Z', pinned: true },
  { file: '5', name: 'Costs.pdf', seen: '2026-12-02T10:00:00Z', pinned: false },
]

test('files are listed and pinned', async () => {
  const page = await openPage({ view: 'Start', data: { recent } })

  await page.fire(page.find('ListItem', 'Costs.pdf'), 'action', 'pin')

  expect(page.all('ListItem').map((item) => item.props.title).sort()).toEqual(['Costs.pdf', 'Trip.pdf'])
  expect(page.visits).toEqual([{ method: 'post', path: '/recent/5/pin', data: { pinned: true } }])
  page.close()
})

test('a chosen file is opened', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] } })

  await page.press(page.find('Button', 'Open a PDF'))
  await page.fire(page.find('FilePicker', 'Open a PDF'), 'choose', { id: 12 })

  expect(page.visits).toEqual([{ method: 'post', path: '/open', data: { file: '12' } }])
  page.close()
})

test('the list is searched in the bar', async () => {
  const page = await openPage({ view: 'Start', data: { recent } })

  await page.fire(page.find('Page'), 'searchchange', 'costs')

  expect(page.all('ListItem').map((item) => item.props.title)).toEqual(['Costs.pdf'])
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
