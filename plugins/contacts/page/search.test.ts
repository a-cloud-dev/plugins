import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FrameData } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 0, shares: [] }
const frame: FrameData = { books: [book], labels: [], prefs: { sort: 'first', columns: ['email'] }, total: 0, undo: null, has_written: false }

const open = (view: string, data: object) => openPage({ view, data: JSON.parse(JSON.stringify({ frame, ...data })) })

test('the field of the bar searches within the list that is open, while typing', async () => {
  const query = { q: 'ida', label: 'Choir', book: '', view: '', page: 3 }
  const page = await open('People', { colleagues: [], query, found: { rows: [], total: 0, page: 0, pages: 0, letters: [] } })
  expect(page.all('SearchField')).toHaveLength(0)
  expect(page.all('Page')[0]?.props.search).toMatchObject({ placeholder: 'Search contacts', value: 'ida' })
  await page.fire(page.all('Page')[0]!, 'searchchange', 'tom')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/?q=tom&label=Choir' })
})

test('on every other page the field leads to all contacts, and only when it is sent', async () => {
  const page = await open('Bin', { events: { rows: [], total: 0, page: 0, pages: 0 } })
  await page.fire(page.all('Page')[0]!, 'searchchange', 'tom')
  expect(page.visits).toHaveLength(0)
  await page.fire(page.all('Page')[0]!, 'search', 'tom')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/?q=tom' })
})

test('a ticked contact that is deleted by its row is no longer counted', async () => {
  const row = (id: number) => ({ id, name: `Ida ${id}`, company: '', job: '', email: '', phone: '', city: '', labels: [], starred: false, book: 'b1', birthday: '', photo: false })
  const query = { q: '', label: '', book: '', view: '', page: 0 }
  const page = await open('People', { colleagues: [], query, found: { rows: [row(1), row(2)], total: 2, page: 0, pages: 1, letters: [] } })
  await page.fire(page.find('Table', 'Contacts'), 'select', ['1', '2'])
  expect(page.find('SelectionBar').props.count).toBe(2)
  await page.fire(page.find('Table', 'Contacts'), 'action', { row: '1', action: 'delete' })
  expect(page.find('SelectionBar').props.count).toBe(1)
})
