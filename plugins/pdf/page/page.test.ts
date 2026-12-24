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
  await page.fire(page.find('FilePicker'), 'choose', { id: 12 })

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

  await page.fire(page.find('Surface'), 'message', { type: 'state', data: { state: 'changed', undo: true, redo: false, print: true, panel: 'edit' } })

  expect(bar.status()).toBe('Saving…')
  expect(bar.action('undo').disabled).toBe(false)
  expect(bar.action('edit').pressed).toBe(true)
  expect(bar.action('download').disabled).toBe(true)
  page.close()
})
