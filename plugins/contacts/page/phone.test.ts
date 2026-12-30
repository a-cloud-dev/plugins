import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FrameData, Row } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 3, shares: [] }
const frame: FrameData = { books: [book], labels: [], prefs: { sort: 'first', columns: ['email'] }, total: 3, undo: null, has_written: false }
const row = (id: number, changes: Partial<Row>): Row => ({ id, name: `Ida ${id}`, company: '', job: '', email: '', phone: '', city: '', labels: [], starred: false, book: 'b1', birthday: '', photo: false, ...changes })
const query = { q: '', label: '', book: '', view: '', page: 0 }
const rows = [row(1, { phone: '+49 1555 1', email: 'ida@example.com', starred: true }), row(2, { email: 'two@example.com' }), row(3, { company: 'Nordlicht' })]
const open = (found: object = {}, visit?: (visit: Visit) => Reply) => openPage({ view: 'People', narrow: true, visit, data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found: { rows, total: 3, page: 0, pages: 1, letters: [], ...found } })) })

test('on a phone a person has a number, an address or a company under the name', async () => {
  const page = await open()
  expect(page.all('Table')).toHaveLength(0)
  expect(page.all('ListItem').map((one) => [one.props.title, one.props.description, one.props.to]).sort()).toEqual([
    ['Ida 1', '+49 1555 1', '/c/1'],
    ['Ida 2', 'two@example.com', '/c/2'],
    ['Ida 3', 'Nordlicht', '/c/3'],
  ])
  await page.fire(page.find('ListItem', 'Ida 1'), 'action', 'star')
  expect(page.visits.findLast((visit) => visit.method === 'put')).toMatchObject({ path: '/star', data: { ids: [1], on: false } })
  expect(page.all('ListItem').every((one) => one.props.checked === undefined)).toBe(true)
})

test('people are ticked on a phone after "Select", and the ticks go with the bar', async () => {
  const page = await open()
  await page.fire(page.find('Menu', 'View'), 'choose', 'select')
  await page.fire(page.find('ListItem', 'Ida 2'), 'check', true)
  expect(page.find('SelectionBar').props.count).toBe(1)
  expect(page.find('ListItem', 'Ida 2').props.checked).toBe(true)
  await page.fire(page.find('SelectionBar'), 'clear', null)
  expect(page.find('ListItem', 'Ida 2').props.checked).toBeUndefined()
})

test('a long press on a person starts choosing with that person', async () => {
  const page = await open()
  await page.fire(page.find('ListItem', 'Ida 2'), 'hold', null)
  expect(page.find('SelectionBar').props.count).toBe(1)
  expect(page.all('ListItem').map((one) => [one.props.title, one.props.checked]).sort()).toEqual([['Ida 1', false], ['Ida 2', true], ['Ida 3', false]])
  await page.press(page.find('ListItem', 'Ida 1'))
  expect(page.find('SelectionBar').props.count).toBe(2)
})

test('the menu of a phone offers no columns, it has none', async () => {
  const items = JSON.stringify((await open()).find('Menu', 'View').props.items)
  expect(items).not.toContain('birthday')
  expect(items).toContain('select')
})

test('a long list has pages on a phone too', async () => {
  const page = await open({ total: 144, pages: 2 })
  await page.fire(page.find('List'), 'page', 'next')
  expect(page.visits.findLast((visit) => visit.path.includes('page'))?.path).toBe('/?page=1')
})
