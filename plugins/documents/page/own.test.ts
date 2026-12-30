import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { FIELDS, row, shelf } from './sample.ts'
import { canonical } from './screens/own.ts'
import { innerOf, treeOf } from './screens/tags.ts'
import { NOTHING } from './screens/wanted.ts'

const TAG = { code: null, parent: null, colour: null, is_inbox: false }

test('a number is read in the way of the language', () => {
  expect(['1.234,5', '12,5', '12.5', '1.234', '-3'].map((text) => canonical(text, 'de'))).toEqual(['1234.5', '12.5', '12.5', '1234', '-3'])
  expect(['1,234.5', '12.5', '1,234', 'x', '1.23456'].map((text) => canonical(text, 'en'))).toEqual(['1234.5', '12.5', '1234', null, null])
})

test('tags stand below the tag they belong to', () => {
  const tags = [{ ...TAG, id: 1, name: 'A', parent: 3 }, { ...TAG, id: 2, name: 'B' }, { ...TAG, id: 3, name: 'C' }, { ...TAG, id: 4, name: 'D', parent: 1 }, { ...TAG, id: 5, name: 'E', parent: 99 }]

  expect(treeOf(tags).map(({ tag, depth }) => `${tag.name}${depth}`)).toEqual(['B0', 'C0', 'A1', 'D2', 'E0'])
  expect(innerOf(tags, 3)).toEqual([3, 1, 4])
})

test('fields are shown, filled in and linked in the details', async () => {
  const visit = ({ path }: { path: string }) => (path === '/documents/1/links' ? { value: [{ field: 23, id: 2, name: 'Letter 2.pdf', date: '2026-03-01', sender: 3, named: null }] } : {})
  const one = row(1, { own: [{ field: 21, text: '1234.5' }] })
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [one, row(2)], fields: FIELDS, wanted: { ...NOTHING, one: 1 } }), locale: 'en', visit })
  const cost = page.find('TextField', 'Cost')
  expect(cost.props.value).toBe('1,234.5')
  expect(page.find('List', 'Belongs to')).toBeTruthy()
  await page.fire(cost, 'commit', '1,5x')
  expect(page.visits.some(({ path }) => path === '/values')).toBe(false)
  await page.fire(cost, 'commit', '2,000')
  await page.fire(page.find('Menu', 'Fill in a field'), 'choose', '22')
  await page.fire(page.find('Select', 'Paid'), 'change', 'yes')

  expect(page.visits.filter(({ path }) => path === '/values').map(({ data }) => data)).toEqual([{ ids: [1], field: 21, text: '2000' }, { ids: [1], field: 22, text: 'yes' }])
  page.close()
})

test('a field narrows the list and is a column of the table', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [row(1, { own: [{ field: 22, text: 'no' }] })], fields: FIELDS }), locale: 'en' })
  await page.fire(page.find('Select', 'Field of your own'), 'change', '21')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', data: { own: '21,,,,' } })
  await page.fire(page.find('Menu', 'View as'), 'choose', 'table')
  const table = page.find('Table', 'All documents')

  expect(JSON.stringify(table.props.columns)).toContain('"Paid"')
  expect(JSON.stringify(table.props.rows)).toContain('"No"')
  page.close()
})

test('an empty value is not set in several documents', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [row(1), row(2)], fields: FIELDS }), locale: 'en' })
  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  await page.fire(page.find('IconButton', 'Set a field of your own'), 'press', null)
  const dialog = () => page.find('Dialog', 'Set a field of your own')
  expect(dialog().props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('TextField', 'Is'), 'change', '12')

  expect(dialog().props.confirm).toMatchObject({ disabled: false })
  page.close()
})
