import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { ada, frame, mail, message, open } from './testkit.ts'

const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }
const setup = (tab: string, imports: object[] = []) => openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame, tab, filters: [], forwards: [], templates: [], subscriptions: [], inherited: [], imports, absence })), locale: 'en' })
const folders = frame.folders.map((folder) => ({ ...folder, total: 0, unread: 0 }))

test('an empty mailbox tells a new person the own address', async () => {
  const page = await mail({ frame: { ...frame, folders }, list: { rows: [], next: null } })
  expect(page.find('Empty').props.body).toContain('Mail to ada@example.org appears here by itself.')
})

test('the settings show the own address, ready to copy', async () => {
  const page = await setup('general')
  expect(page.find('Property', 'Ada Berg').props.copy).toBe('ada@example.org')
})

test('a finished import leads to its messages', async () => {
  const done = { id: 3, name: 'All mail.mbox', state: 'done', size: 900, before: 0, part: 100, last: true, added: 2000, known: 0, broken: 0, made_at: '2026-12-24T08:00:00Z' }
  const page = await setup('accounts', [done, { ...done, id: 4, added: 0, known: 5 }])
  await page.press(page.find('Button', 'Show in All mail'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/?in=all' })
})

test('a message on its way out leaves its address out of the narrow head', async () => {
  const page = await mail({ open: { ...open, messages: [{ ...message, from: ada, mine: true, leaving: true }] } })
  const heads = page.all('Surface').map(({ props }) => JSON.parse(JSON.stringify(props.data)).head).filter(Boolean)
  expect(heads.map(({ address, leaving }) => [address, leaving !== ''])).toEqual([['', true]])
})
