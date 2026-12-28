import { expect, test } from 'vitest'
import { askedOf, queryOf } from './shared/query.ts'
import { mail } from './testkit.ts'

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
