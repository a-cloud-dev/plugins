import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const data = { file: '7', name: 'Costs.xlsx', kind: 'sheet', version: 'a', size: 3, writable: true, person: 'Ada Muster', options: '' }
const told = { state: 'saved', undo: true, redo: false, comments: false, unsaved: false }

test('the bar shows the state of the file and sends its presses to the editor', async () => {
  const page = await openPage({ view: 'Editor', data })
  const surface = () => page.find('Surface')

  expect(page.fileBar().title()).toBe('Costs.xlsx')
  expect(page.fileBar().status()).toBeUndefined()
  expect(page.fileBar().action('undo').disabled).toBe(true)

  await page.fire(surface(), 'message', { type: 'bar', data: told })
  await page.fire(surface(), 'message', { type: 'commands', data: { all: [{ id: 'c1', label: 'Bold' }], off: ['c1'] } })

  expect(page.fileBar().status()).toBe('Saved')
  expect(page.fileBar().action('undo').disabled).toBe(false)
  expect(page.fileBar().action('redo').disabled).toBe(true)
  expect(page.fileBar().action('c1')).toMatchObject({ label: 'Bold', disabled: true })
  expect(page.find('FileBar').props.icon).toBe('spreadsheet')
  page.close()
})

test('back leaves at once while nothing is open yet, and asks the editor afterwards', async () => {
  const page = await openPage({ view: 'Editor', data })
  await page.fire(page.find('FileBar'), 'back', null)
  expect(page.visits.filter(({ method }) => method === 'get')).toEqual([{ method: 'get', path: '/', data: undefined }])

  await page.fire(page.find('Surface'), 'message', { type: 'bar', data: told })
  await page.fire(page.find('FileBar'), 'back', null)
  expect(page.visits.filter(({ method }) => method === 'get')).toHaveLength(1)
  page.close()
})

test('leaving is asked about only while something written is still on its way', async () => {
  const page = await openPage({ view: 'Editor', data })
  const said = (unsaved: boolean) => page.fire(page.find('Surface'), 'message', { type: 'bar', data: { ...told, state: 'changed', unsaved } })
  expect(page.find('Page').props.unsaved).toBe(false)
  await said(true)
  expect(page.find('Page').props.unsaved).toBe(true)
  await said(false)
  expect(page.find('Page').props.unsaved).toBe(false)
  page.close()
})
