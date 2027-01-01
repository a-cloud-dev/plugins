import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FrameData, Row } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 3, shares: [] }
const frame: FrameData = { books: [book], labels: [{ name: 'Choir', count: 2 }, { name: 'Work', count: 0 }], prefs: { sort: 'first', columns: ['email'] }, total: 3, undo: null, has_written: false }
const row = (id: number, labels: string[]): Row => ({ id, name: `Ida ${id}`, company: '', job: '', email: '', phone: '', city: '', labels, starred: false, book: 'b1', birthday: '', photo: false })
const query = { q: '', label: '', book: '', view: '', page: 0 }
const found = { rows: [row(1, ['Choir']), row(2, ['Choir', 'Work']), row(3, [])], total: 3, page: 0, pages: 1, letters: [] }

async function choose(ids: string[]) {
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found })) })
  await page.fire(page.find('Table', 'Contacts'), 'select', ids)
  return page
}
const FIND = 'Find or create a label'
type Page = Awaited<ReturnType<typeof choose>>
const ticks = (page: Page) => page.all('Checkbox').map((one) => [one.props.label, one.props.checked]).sort()
const sent = (page: Page) => page.visits.filter((visit) => visit.method === 'put').map((visit) => visit.data)

test('everything about chosen people stands in one bar and the title stays', async () => {
  const page = await choose(['1', '2'])
  expect(page.find('SelectionBar').props).toMatchObject({ count: 2, total: 3 })
  expect(page.all('AppHeader')[0]?.props.title).toBe('Contacts (3)')
  await page.fire(page.find('SelectionBar'), 'clear', null)
  expect(page.find('SelectionBar').props.count).toBe(0)
})

test('the row above the list keeps its place in the bar while people are chosen', async () => {
  const page = await choose([])
  const isInBar = () => page.find('Menu', 'View') !== undefined && page.find('SelectionBar').props.rests === 'here'
  expect([page.find('SelectionBar').props.count, isInBar()]).toEqual([0, true])
  expect(page.all('Button').map((one) => one.children.join(''))).not.toContain('Email')
  await page.fire(page.find('Table', 'Contacts'), 'select', ['1'])
  expect([page.find('SelectionBar').props.count, isInBar()]).toEqual([1, true])
  expect(page.all('Button').map((one) => one.children.join(''))).toContain('Email')
})

test('labels are ticked first and given together when the list closes', async () => {
  const page = await choose(['1', '2'])
  expect(ticks(page)).toEqual([['Choir', true], ['Work', 'some']])
  await page.fire(page.find('Checkbox', 'Choir'), 'change', false)
  await page.fire(page.find('Checkbox', 'Work'), 'change', true)
  await page.fire(page.find('SearchField', FIND), 'change', 'Rowing')
  await page.press(page.find('Button', 'Create “Rowing”'))
  expect(sent(page)).toEqual([])
  await page.fire(page.find('Popover', 'Labels'), 'close', null)
  expect(sent(page)).toEqual([{ ids: [1, 2], add: ['Work', 'Rowing'], remove: ['Choir'] }])
})

test('a new label with the name of a known one ticks the known one', async () => {
  const page = await choose(['3'])
  await page.fire(page.find('SearchField', FIND), 'change', ' choir ')
  expect(page.all('Button').some((one) => one.children.join('').startsWith('Create'))).toBe(false)
  await page.fire(page.find('SearchField', FIND), 'submit', ' choir ')
  await page.press(page.find('Button', 'Done'))
  expect(sent(page)).toEqual([{ ids: [3], add: ['Choir'], remove: [] }])
})

test('a label only some have is taken from all or given to all', async () => {
  const page = await choose(['1', '2'])
  await page.fire(page.find('Checkbox', 'Work'), 'change', false)
  await page.press(page.find('Button', 'Done'))
  expect(sent(page)).toEqual([{ ids: [1, 2], add: [], remove: ['Work'] }])
})

test('labels that were only looked at change nothing', async () => {
  const page = await choose(['1'])
  await page.fire(page.find('Popover', 'Labels'), 'close', null)
  expect(sent(page)).toEqual([])
})

test('of many labels a few stand there, the rest is found by typing', async () => {
  const labels = Array.from({ length: 40 }, (_, at) => ({ name: `Club ${at}`, count: 1 }))
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame: { ...frame, labels }, query, found })) })
  await page.fire(page.find('Table', 'Contacts'), 'select', ['3'])
  expect(page.all('Checkbox')).toHaveLength(10)
  await page.fire(page.find('SearchField', FIND), 'change', 'club 39')
  await page.fire(page.find('Checkbox', 'Club 39'), 'change', true)
  await page.press(page.find('Button', 'Done'))
  expect(sent(page)).toEqual([{ ids: [3], add: ['Club 39'], remove: [] }])
})

test('with people chosen beyond this page only the label of the list counts as given to all', async () => {
  const labelled = { ...query, label: 'Work' }
  const rows = [row(1, ['Choir', 'Work']), row(2, ['Choir', 'Work'])]
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query: labelled, found: { ...found, rows, total: 3 } })), visit: () => ({ value: [1, 2, 3] }) })
  await page.fire(page.find('Table'), 'select', ['1', '2'])
  await page.fire(page.find('SelectionBar'), 'all', null)
  expect(page.find('SelectionBar').props.count).toBe(3)
  expect(ticks(page)).toEqual([['Choir', 'some'], ['Work', true]])
})

test('labels that did not reach the server are told and sent again with one press', async () => {
  let isOffline = true
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found })), visit: (visit) => (isOffline && visit.method === 'put' ? { errors: { visit: 'failed 0' } } : {}) })
  await page.fire(page.find('Table', 'Contacts'), 'select', ['3'])
  await page.fire(page.find('Checkbox', 'Work'), 'change', true)
  await page.press(page.find('Button', 'Done'))
  expect(page.find('Toast').props).toEqual({ message: 'No connection. Nothing was saved.', action: 'Try again' })
  isOffline = false
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page)).toEqual([{ ids: [3], add: ['Work'], remove: [] }, { ids: [3], add: ['Work'], remove: [] }])
  expect(page.all('Toast')).toHaveLength(0)
})

test('what is not allowed is told without a second try', async () => {
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found })), visit: (visit) => (visit.method === 'put' ? { errors: { visit: 'failed 403' } } : {}) })
  await page.fire(page.find('Table', 'Contacts'), 'select', ['3'])
  await page.fire(page.find('Checkbox', 'Work'), 'change', true)
  await page.press(page.find('Button', 'Done'))
  expect(page.find('Toast').props.action).toBeUndefined()
})

test('arranging the columns keeps the labels ticked', async () => {
  const wide = { ...frame, prefs: { ...frame.prefs, columns: ['email', 'labels', 'phone'] } }
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame: wide, query, found })) })
  await page.fire(page.find('Menu', 'View'), 'choose', 'arrange')
  await page.fire(page.find('List', 'Arrange columns'), 'move', { items: ['phone'], list: 'columns', before: 'email' })
  expect(sent(page).at(-1)).toMatchObject({ columns: ['phone', 'email', 'labels'] })
})

test('a mail to more people than one link can hold is refused with the reason', async () => {
  const everybody = Array.from({ length: 1001 }, (_, at) => at + 1)
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found })), visit: () => ({ value: everybody }) })
  await page.fire(page.find('Table'), 'select', ['1'])
  await page.fire(page.find('SelectionBar'), 'all', null)
  await page.press(page.find('Button', 'Email'))
  expect(page.find('Toast').props.message).toBe('That works with at most 1,000 contacts. Choose fewer.')
  expect(page.visits.some((visit) => visit.path.startsWith('/addresses'))).toBe(false)
})
