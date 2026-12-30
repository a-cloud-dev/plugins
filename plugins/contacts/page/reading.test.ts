import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { Book, FrameData, Row } from './shared/types.ts'

const own: Book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner', owner: 'Anna', usual: true, count: 1, shares: [] }
const theirs: Book = { ...own, id: 'b2', name: 'Harbour', role: 'view', owner: 'Ben', usual: false }
const frame: FrameData = { books: [own, theirs], labels: [{ name: 'Choir', count: 1 }], prefs: { sort: 'first', columns: ['email'] }, total: 3, undo: null, has_written: false }
const row = (id: number, book: string): Row => ({ id, name: `Ida ${id}`, company: '', job: '', email: '', phone: '', city: '', labels: [], starred: false, book, birthday: '', photo: false })
const query = { q: '', label: '', book: 'b2', view: '', page: 0 }
const rows = [row(1, 'b1'), row(2, 'b2'), row(3, 'b2')]
const open = (view: string, data: object, narrow = false) => openPage({ view, narrow, data: JSON.parse(JSON.stringify({ frame, query, found: { rows, total: rows.length, page: 0, pages: 1, letters: [] }, ...data })) })
type Page = Awaited<ReturnType<typeof open>>
const buttons = (page: Page) => page.all('Button').map((one) => one.children.join(''))
const offered = (page: Page) => JSON.stringify(page.find('Menu', 'More actions').props.items)

test('chosen contacts that may only be read offer nothing that changes them', async () => {
  const page = await open('People', { colleagues: [] })
  await page.fire(page.find('Table'), 'select', ['2', '3'])
  expect(page.all('Popover')).toHaveLength(0)
  expect(buttons(page)).toContain('Email')
  expect(buttons(page)).not.toContain('Merge')
  for (const item of ['"star"', '"unstar"', '"delete"', 'move:']) expect(offered(page)).not.toContain(item)
  for (const item of ['export:vcard', 'copy:b1', '"hide"']) expect(offered(page)).toContain(item)
})

test('one contact of your own among them brings everything back', async () => {
  const page = await open('People', { colleagues: [], query: { ...query, book: '' } })
  await page.fire(page.find('Table'), 'select', ['2', '3'])
  expect(offered(page)).not.toContain('"delete"')
  await page.fire(page.find('Table'), 'select', ['1', '2'])
  expect(buttons(page)).toContain('Merge')
  expect(offered(page)).toContain('"delete"')
})

test('a shared address book says whose it is', async () => {
  const page = await open('People', { colleagues: [] })
  expect(page.all('AppHeader')[0]?.props.title).toBe('Harbour · Ben (3)')
  expect(page.find('NavItem', 'Harbour · Ben')).toBeTruthy()
})

test('an empty address book of somebody else does not ask for the first contact', async () => {
  const page = await open('People', { colleagues: [], found: { rows: [], total: 0, page: 0, pages: 0, letters: [] } })
  expect(page.find('Empty').props).toMatchObject({ title: 'No contacts yet' })
  expect(page.find('Empty').props.body).toBeUndefined()
  expect(buttons(page)).not.toContain('Import')
})

test('the round plus of a phone stands over lists only', async () => {
  expect((await open('People', { colleagues: [] }, true)).all('NavAction')).toHaveLength(1)
  expect((await open('Person', { person: null }, true)).all('NavAction')).toHaveLength(0)
  expect((await open('Person', { person: null })).all('NavAction')).toHaveLength(1)
})

test('a shared address book is left with a button, after a question', async () => {
  const page = await open('AddressBooks', {})
  expect(page.all('Menu').map((one) => one.props.label)).not.toContain('More for “Harbour”')
  await page.press(page.find('Button', 'Leave address book'))
  expect(page.visits.filter((visit) => visit.method === 'post')).toEqual([])
  await page.fire(page.find('Dialog', 'Leave “Harbour”?'), 'confirm', null)
  expect(page.visits.filter((visit) => visit.method === 'post').map((visit) => visit.path)).toEqual(['/books/b2/leave'])
})
