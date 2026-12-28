import { expect, test, vi } from 'vitest'
import { askedOf, queryOf } from './shared/query.ts'
import { list, mail } from './testkit.ts'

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

test('a search that left mails out says so at its end and when nothing is left', async () => {
  const words = /only the 50 best/
  const whole = await mail({ query: 'boat', list: { ...list, cut: false } })
  expect(whole.find('Surface', 'Messages').props.data).toMatchObject({ end: '' })
  const cut = await mail({ query: 'boat', list: { ...list, cut: true } })
  expect(cut.find('Surface', 'Messages').props.data).toMatchObject({ end: expect.stringMatching(words) })
  const empty = await mail({ query: 'boat', list: { rows: [], next: null, cut: true } })
  expect(empty.find('Empty').props.body).toMatch(words)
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
