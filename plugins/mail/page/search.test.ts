import { expect, test, vi } from 'vitest'
import { askedOf, queryOf } from './shared/query.ts'
import { list, mail, row } from './testkit.ts'

test.each<[string, object, string?]>([
  ['boat keys', { words: 'boat keys' }],
  ['from:lena@example.com subject:(boat keys) oars', { from: 'lena@example.com', subject: 'boat keys', words: 'oars' }],
  ['from:"Lena Park"', { from: '"Lena Park"' }, 'from:("Lena Park")'],
  ['von:lena an:tom betreff:Boot', { from: 'lena', to: 'tom', subject: 'Boot' }, 'from:lena to:tom subject:Boot'],
  ['-rope -"old net"', { without: 'rope "old net"' }, '-{rope "old net"}'],
  ['-{rope net}', { without: 'rope net' }],
  ['has:attachment larger:5m after:2026-01-31 before:2026-02-01 in:trash', { files: true, larger: 5, after: '2026-01-31', before: '2026-02-01', place: 'trash' }],
  ['larger:7m after:31.1.2026 in:harbour is:unread newer_than:7d', { words: 'larger:7m after:31.1.2026 in:harbour is:unread newer_than:7d' }],
  ['from:lena from:tom', { from: 'lena', words: 'from:tom' }],
  ['from:lena OR from:tom', { words: 'from:lena OR from:tom' }],
  ['from:(lena (park)) boat', { words: 'from:(lena (park)) boat' }],
  ['-from:lena -(boat keys) http://a.example', { words: '-from:lena -(boat keys) http://a.example' }],
  ['subject:"boat', { words: 'subject:"boat' }],
])('the search %s fills the fields and says the same again', (query, fields, again = query) => {
  const empty = { from: '', to: '', subject: '', words: '', without: '', files: false, larger: null, after: '', before: '', place: '' }
  expect(askedOf(query)).toEqual({ ...empty, ...fields })
  expect(queryOf(askedOf(query))).toBe(again)
})

const labels = (page: Awaited<ReturnType<typeof mail>>) => page.all('TextField').map(({ props }) => `${props.label}: ${props.value}`).sort()

test('the window of the search holds what was searched, with the rare fields behind More', async () => {
  const page = await mail({ query: 'from:lena boat' })
  await page.fire(page.find('Page'), 'filter', null)
  expect(labels(page)).toEqual(['From: lena', 'Has the words: boat', 'Subject: ', 'To: '])
  expect(page.all('DateField')).toHaveLength(0)
  await page.press(page.find('Button', 'More'))
  expect(page.all('DateField')).toHaveLength(2)
})

test('the window of the search takes what is typed but not yet searched', async () => {
  const page = await mail()
  await page.fire(page.find('Page'), 'searchchange', 'oars')
  await page.fire(page.find('Page'), 'filter', null)
  expect(labels(page)).toContain('Has the words: oars')
})

test('a rare field in use is not hidden', async () => {
  const page = await mail({ query: 'boat has:attachment' })
  await page.fire(page.find('Page'), 'filter', null)
  expect(page.find('Checkbox', 'Has attachments').props.checked).toBe(true)
})

test('the window says what a filter leaves out, only when there is something', async () => {
  const says = async (query: string) => {
    const page = await mail({ query })
    await page.fire(page.find('Page'), 'filter', null)
    return page.all('Text').some(({ children }) => children.includes('Dates and place are left out of a filter.'))
  }
  expect([await says('boat has:attachment'), await says('boat after:2026-01-31'), await says('boat in:trash')]).toEqual([false, true, true])
})

test('mail of chosen days is found from the times of a search', async () => {
  const page = await mail({ query: 'from:mira newer_than:1m' })
  const times = page.find('Menu', 'Last 30 days')
  expect(times.props.items.map((item) => ('label' in item ? item.label : ''))).toEqual(['Any time', 'Last 7 days', 'Last 30 days', 'Last 6 months', 'Last 12 months', 'Choose dates'])
  await page.fire(times, 'choose', 'dates')
  expect(page.find('TextField', 'From').props.value).toBe('mira')
  await page.fire(page.find('DateField', 'From day'), 'change', '2026-11-01')
  await page.fire(page.find('DateField', 'Before day'), 'change', '2026-12-01')
  await page.press(page.find('Button', 'Search mail'))
  expect(decodeURIComponent(page.visits.findLast(({ path }) => path.includes('q='))?.path ?? '')).toContain('q=from:mira after:2026-11-01 before:2026-12-01')
})

test('chosen days are named, and fall with any time', async () => {
  const page = await mail({ query: 'mira after:2026-11-01 before:2026-12-01' })
  await page.fire(page.find('Menu', 'Chosen dates'), 'choose', 'all')
  expect(page.visits.at(-1)?.path).toBe('/?q=mira')
})

test('a page of hits without a mail goes on by itself, and only the last one says that nothing was found', async () => {
  const pages: Record<string, object> = { one: { rows: [], next: 'two', unsure: false }, two: { rows: [row('80', 'Far boat')], next: null, unsure: false } }
  const start = { query: 'boat', list: { ...list, rows: [], next: 'one' } }
  const answer = (path: string) => pages[new URL(path, 'http://a').searchParams.get('after') ?? '']
  const page = await mail(start, ({ path }) => (path.startsWith('/more') ? { value: JSON.parse(JSON.stringify(answer(path))) } : {}))
  await vi.waitFor(() => expect(page.find('Surface', 'Messages').props.data).toMatchObject({ order: ['80'] }))
  const waiting = await mail(start, ({ path }) => (path.startsWith('/more') ? { errors: { call: 'Too many requests' } } : {}))
  expect(waiting.find('Empty').props.title).toBe('Nothing found so far')
  const before = waiting.visits.length
  await waiting.press(waiting.find('Button', 'Search on'))
  expect(waiting.visits.slice(before).map(({ path }) => path)).toEqual(['/more?q=boat&after=one'])
  const nothing = await mail({ query: 'boat', list: { ...list, rows: [], next: null } })
  expect(nothing.find('Empty').props.title).toBe('Nothing found')
})

test('a later page that brings nothing new is followed too', async () => {
  const pages: Record<string, object> = { one: { rows: [row('5', 'Boat keys')], next: 'two', unsure: false }, two: { rows: [], next: 'three', unsure: false }, three: { rows: [row('80', 'Far boat')], next: null, unsure: false } }
  const answer = (path: string) => pages[new URL(path, 'http://a').searchParams.get('after') ?? '']
  const page = await mail({ query: 'boat', list: { ...list, next: 'one' } }, ({ path }) => (path.startsWith('/more') ? { value: JSON.parse(JSON.stringify(answer(path))) } : {}))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'more', data: '' })
  await vi.waitFor(() => expect(page.find('Surface', 'Messages').props.data).toMatchObject({ order: ['5', '6', '80'] }))
})

test('while old mail is still being read the search says so, and looks again when it is done', async () => {
  let steps = 0
  const page = await mail({ query: 'boat' }, ({ path }) => (path === '/index' ? { value: { complete: ++steps > 2 } } : {}))
  const says = () => page.all('Text').some((node) => String(node.children).includes('still reading your mail'))
  await vi.waitFor(() => expect(says()).toBe(true), 2000)
  const before = page.visits.filter(({ method }) => method === 'get').length
  await vi.waitFor(() => expect(says()).toBe(false), 4000)
  expect(page.visits.filter(({ method }) => method === 'get').length).toBe(before + 1)
})
