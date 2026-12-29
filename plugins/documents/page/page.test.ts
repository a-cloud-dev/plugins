import { openPage } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import type { Row, Shelf } from './generated.ts'
import './index.tsx'
import { addressOf, NOTHING } from './screens/wanted.ts'

const ABOUT = { amount: null, currency: null, number: null, named: null, class: null, maybe: [], proposed: [], doubted: [], checked: false }

const row = (id: number, more: Partial<Row> = {}): Row => ({ id, file: String(id + 100), version: 'v1', name: `Letter ${id}.pdf`, date: '2026-03-01', state: 'read', reason: null, pages: 2, sender: null, kind: null, tags: [], about: ABOUT, copies: 1, passage: null, ...more })

const shelf = (more: Partial<Shelf> = {}): Shelf => ({
  wanted: NOTHING,
  rows: [row(1), row(2)],
  total: 2,
  shown: 50,
  state: { all: 2, waiting: 0, unread: 0, twice: 0, open: 0, looking: false, ordering: false },
  checking: false,
  folders: [{ id: 5, source: 9, name: 'Post', root: true }],
  senders: [{ id: 3, name: 'Hafenwerk' }],
  kinds: [],
  tags: [{ id: 4, name: 'Tax' }, { id: 6, name: 'House' }],
  views: [],
  rules: [],
  ...more,
})

const open = (data: Shelf) => openPage({ view: 'Shelf', data })

afterEach(() => void vi.useRealTimers())

test('without a folder the page says what to do', async () => {
  const page = await open(shelf({ rows: [], total: 0, folders: [] }))

  expect(page.all('List')).toHaveLength(0)
  expect(page.find('Empty').props.title).toBe('Find every PDF by the words in it')
  page.close()
})

test('a passage names its page and marks the word', async () => {
  const page = await open(shelf({ rows: [row(1, { passage: { before: 'the ', word: 'harbour', after: ' fee', page: 2 } })] }))

  expect(page.find('ListItem').props).toMatchObject({ description: 'Page 2: the harbour fee', marked: ['harbour'] })
  page.close()
})

test('what could not be read says why', async () => {
  const page = await open(shelf({ rows: [row(1, { state: 'failed', reason: 'locked' })] }))

  expect(page.find('ListItem').props.trailing).toContainEqual({ kind: 'chip', label: 'Protected by a password', signal: 'red' })
  page.close()
})

test('words keep the filters and start on the first part', async () => {
  const page = await open(shelf({ wanted: { ...NOTHING, sender: 3, part: 2 } }))

  await page.fire(page.find('Page'), 'search', 'fee')

  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/', data: { words: 'fee', sender: '3' } })
  expect(page.visits.at(-1)?.data).not.toHaveProperty('part')
  page.close()
})

test('a tag is set on all chosen documents', async () => {
  const page = await open(shelf())

  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  await page.fire(page.find('IconButton', 'Add a tag'), 'press', null)
  await page.fire(page.find('TextField', 'Name'), 'change', 'Tax')
  await page.fire(page.find('Dialog', 'Add a tag'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/tags', data: { ids: [1, 2], tag: 'Tax', on: true } })
  page.close()
})

test('a tag taken away in the panel is taken from this document only', async () => {
  const page = await open(shelf({ rows: [row(1, { tags: [4, 6] })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  await page.fire(page.find('MultiSelectField', 'Tags'), 'change', ['4'])

  expect(page.visits.filter(({ method }) => method === 'post')).toMatchObject([{ path: '/tags', data: { ids: [1], tag: 'House', on: false } }])
  page.close()
})

const PROPOSED = { ...ABOUT, amount: 12_990, currency: 'EUR', number: 'R-7', named: 'Seaside Power', class: 'invoice' as const, proposed: ['sender' as const, 'kind' as const, 'amount' as const, 'number' as const], doubted: ['amount' as const] }

test('what was read names the document and stays a proposal', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  expect(page.find('ListItem').props).toMatchObject({ title: 'Seaside Power, Invoice R-7', description: '€129.90 · Letter 1.pdf' })
  expect(page.find('ListItem').props.trailing).toContainEqual({ kind: 'chip', label: 'Proposal', signal: 'indigo' })
  page.close()
})

test('one press confirms every proposal of a document', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  expect(page.all('Callout')).toHaveLength(1)
  await page.fire(page.find('Button', 'Confirm all'), 'press', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/confirmed', data: { ids: [1], names: { invoice: 'Invoice' } } })
  page.close()
})

test('one field is confirmed by itself', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  await page.fire(page.find('IconButton', 'Sender: Confirm'), 'press', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/fields', data: { ids: [1], fields: { sender: 'Seaside Power' } } })
  page.close()
})

test('a rule is made from a document', async () => {
  const page = await open(shelf({ rows: [row(1, { sender: 3 })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  await page.fire(page.find('Button', 'Make a rule of it'), 'press', null)
  expect(page.find('Dialog', 'Add a rule').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('MultiSelectField', 'this tag'), 'change', ['4'])
  await page.fire(page.find('Dialog', 'Add a rule'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/rules', data: { sender: 'Hafenwerk', words: '', kind: '', tag: 'Tax' } })
  page.close()
})

test('a folder is taken out only after the question', async () => {
  const page = await open(shelf())

  await page.fire(page.find('NavItem', 'Post'), 'choose', 'remove')
  expect(page.visits.filter(({ method }) => method === 'delete')).toEqual([])
  await page.fire(page.find('Dialog', 'Post'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'delete')).toMatchObject({ path: '/folders/9' })
  page.close()
})

test('while documents are waiting the page says how many are done', async () => {
  const page = await open(shelf({ state: { all: 10, waiting: 4, unread: 0, twice: 0, open: 0, looking: false, ordering: false } }))

  expect(page.find('ProgressBar').props).toMatchObject({ value: 0.6, label: '6 of 10 documents read' })
  page.close()
})

test('the address holds what is asked for and nothing else', () => {
  expect(addressOf(NOTHING)).toBe('/')
  expect(addressOf({ ...NOTHING, words: 'a & b', tag: 4 })).toBe('/?words=a%20%26%20b&tag=4')
})
