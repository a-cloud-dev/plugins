import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { frame, mail, message, open } from './testkit.ts'

const own = { id: null, address: '', trouble: '', copied: true, unread: 2 }
const far = { id: 5, address: 'ada@web.de', trouble: '', copied: true, unread: 7 }
const there = { ...frame, person: 'mailbox:5', mailboxes: [own, far], may_connect: true }
const hint = { text: 'First allow IMAP at web.de.', link: 'https://hilfe.web.de/' }
const account = { id: 5, address: 'ada@web.de', state: 'asking', trouble: '', server: 'imap.web.de', login: 'ada@web.de', hint, fetched_at: null, copied: false, count: 0, skipped: 0 }

const setup = (accounts: object[], answer?: (visit: Visit) => Reply, changes: object = {}) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame: { ...frame, may_connect: true, ...changes }, tab: 'accounts', filters: [], forwards: [], absence: { enabled: false, subject: '', text: '', start: null, end: null, known: false }, templates: [], imports: [], subscriptions: [], accounts })), visit: answer })
const items = (page: Awaited<ReturnType<typeof mail>>) => ['Your mailbox', 'ada@web.de'].map((label) => page.find('NavItem', label)).map((item) => `${item.props.label} ${item.props.count ?? ''} ${item.props.to} ${item.props.active === true}`)
const words = (page: Awaited<ReturnType<typeof mail>>) => page.all('Text').map((one) => one.children.join('')).join('\n')
const buttons = (page: Awaited<ReturnType<typeof mail>>) => page.all('Button').map((one) => one.children.join(''))
const paths = (visits: Visit[]) => visits.map(({ method, path }) => `${method} ${path}`)

test('without a connected mailbox nothing changes', async () => {
  const page = await mail()
  expect(page.all('NavSection').map((one) => one.props.title)).not.toContain('Mailboxes')
  expect(page.find('NavItem', 'Starred').props.to).toBe('/?in=starred')
})

test('every mailbox has a line of its own with its unread mail', async () => {
  const page = await mail({ frame: { ...frame, mailboxes: [own, far] } })
  expect(items(page)).toEqual(['Your mailbox 2 / true', 'ada@web.de 7 /?box=5 false'])
})

test('a connected mailbox keeps itself in every address', async () => {
  const page = await mail({ frame: there })
  expect(items(page)).toEqual(['Your mailbox 2 / false', 'ada@web.de 7 /?box=5 true'])
  expect(page.find('NavItem', 'Starred').props.to).toBe('/?box=5&in=starred')
  expect(page.find('Page').props.settings).toBe('/settings?box=5&tab=general')
  const later = await mail()
  expect(later.find('NavItem', 'Starred').props.to).toBe('/?in=starred')
})

test('what is done in a connected mailbox is done there', async () => {
  const unread = { ...open, messages: [{ ...message, read: false }] }
  const page = await mail({ frame: there, open: unread }, () => ({ value: {} }))
  await page.press(page.find('IconButton', 'Archive'))
  const asked = paths(page.visits).filter((path) => path.includes('/do'))
  expect(asked.length).toBeGreaterThan(1)
  expect(asked.every((path) => path === 'post /do?box=5')).toBe(true)
})

test('nothing is written from a connected mailbox', async () => {
  const page = await mail({ frame: there, open })
  expect(page.all('NavAction')).toEqual([])
  expect(buttons(page)).not.toContain('Reply')
  expect(buttons(page)).not.toContain('Forward')
  expect(page.all('NavSection').find((one) => one.props.title === 'Folders')?.props.action).toBeUndefined()
})

test('a mailbox whose password is no longer accepted says so', async () => {
  const page = await mail({ frame: { ...there, mailboxes: [own, { ...far, trouble: 'refused' }] } })
  expect(page.find('Callout').props.title).toBe('ada@web.de no longer accepts the password. New mail does not arrive here.')
  await page.press(page.find('Button', 'Enter the password'))
  expect(page.visits.at(-1)?.path).toBe('/settings?box=5&tab=accounts')
})

test('the tab for other mailboxes is there once they are allowed', async () => {
  const tabs = async (may_connect: boolean) => {
    const page = await setup([], undefined, { may_connect })
    return JSON.stringify(page.find('Tabs').props.items).includes('accounts')
  }
  expect([await tabs(false), await tabs(true)]).toEqual([false, true])
})

test('an address is enough to begin', async () => {
  const page = await setup([], ({ path }) => (path === '/mailboxes' ? { value: 5 } : {}))
  await page.fire(page.find('TextField', 'E-mail address'), 'change', ' ada@web.de ')
  await page.fire(page.find('Form'), 'submit', null)
  expect(page.visits.find((visit) => visit.path === '/mailboxes')?.data).toEqual({ address: 'ada@web.de' })
  expect(page.find('TextField', 'E-mail address').props.value).toBe('')
})

test('the way to the password is told and the password goes to its mailbox only', async () => {
  const page = await setup([account], () => ({ value: null }))
  expect(words(page)).toContain('First allow IMAP at web.de.')
  expect(page.find('Button', 'Open the instructions').props.to).toBe('https://hilfe.web.de/')
  const area = page.find('Surface', 'Enter the password')
  expect(area.props.data).toMatchObject({ isUnfound: false, title: 'ada@web.de' })
  await page.fire(area, 'message', { type: 'key', data: { password: 'word', server: '', login: '' } })
  const sent = page.visits.find((visit) => visit.path === '/mailboxes/5/password')
  expect(sent?.data).toEqual({ password: 'word', server: '', login: '' })
})

test('servers are asked for only when they were not found', async () => {
  const page = await setup([{ ...account, state: 'unfound', server: '', hint: null }])
  expect(page.find('Surface').props.data).toMatchObject({ isUnfound: true, login: 'ada@web.de' })
  const closed = await setup([{ ...account, state: 'unfound', trouble: 'microsoft', hint: null }])
  expect(closed.all('Surface')).toEqual([])
  expect(words(closed)).toContain('Microsoft')
})

test('a server without a way in is not called silent', async () => {
  expect(words(await setup([{ ...account, trouble: 'unsuited' }]))).toContain('no way to sign in')
  expect(words(await setup([{ ...account, trouble: 'unreachable' }]))).toContain('does not answer')
})

test('it says how far it is, and disconnecting is asked first', async () => {
  const page = await setup([{ ...account, state: 'on', count: 1240 }])
  expect(words(page)).toContain('1,240 messages so far, the newest first')
  expect(page.find('Button', 'Open').props.to).toBe('/?box=5')
  await page.press(page.find('Button', 'Disconnect'))
  expect(paths(page.visits)).not.toContain('delete /mailboxes/5')
  const yes = page.all('Button').findLast((button) => button.props.variant === 'danger')
  if (yes) await page.press(yes)
  expect(paths(page.visits)).toContain('delete /mailboxes/5')
})
