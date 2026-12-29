import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { doc, frame, mail, message, open } from './testkit.ts'

const own = { id: null, address: '', name: '', trouble: '', copied: true, unread: 2 }
const far = { id: '5', address: 'ada@web.de', name: '', trouble: '', copied: true, unread: 7 }
const there = { ...frame, person: 'mailbox:5', mailboxes: [own, far], may_connect: true }
const hint = { text: 'First allow IMAP at web.de.', link: 'https://hilfe.web.de/' }
const account = { id: 5, address: 'ada@web.de', name: '', state: 'asking', trouble: '', server: 'imap.web.de', outlet: 'smtp.web.de', login: 'ada@web.de', is_fixed: true, hint, fetched_at: null, copied: false, count: 0, skipped: 0 }

const setup = (accounts: object[], answer?: (visit: Visit) => Reply, changes: object = {}, tab = 'accounts', more: object = {}) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame: { ...frame, may_connect: true, ...changes }, tab, filters: [], forwards: [], absence: { enabled: false, subject: '', text: '', start: null, end: null, known: false }, templates: [], imports: [], subscriptions: [], accounts, inherited: [], ...more })), visit: answer })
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

const web = { address: 'ada@web.de', name: 'Ada Berg', default: true }
const writable = { ...there, identities: [web] }
const texts = (page: Awaited<ReturnType<typeof mail>>) => page.all('Text').map((one) => one.children.join(''))
const draft = { draft: '9', line: '', from: 'alias@web.de', to: [], cc: [], bcc: [], subject: 'Oars', body: doc('Hi'), quote: { message: '', forward: false, answers: '' }, files: [], talk: '9' }
const sent = { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false }

test('what is written in a connected mailbox stays with it, also when another one is shown', async () => {
  const answer = ({ path }: Visit): Reply => (path.startsWith('/send') ? { value: sent } : path.startsWith('/drafts/') ? { value: draft } : path.startsWith('/drafts') ? { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } } : path.startsWith('/cancel') ? { value: { draft: '3' } } : {})
  const page = await mail({ frame: writable, compose: 'lena@example.com' }, answer)
  expect(texts(page)).toContain('From Ada Berg <ada@web.de>')
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At noon'))
  await page.press(page.find('Button', 'Send'))
  await page.fire(page.find('Dialog', 'Send without a subject?'), 'confirm', null)
  const written = page.visits.find((visit) => visit.path === '/send?box=5')
  expect(written?.data).toMatchObject({ from: 'ada@web.de' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(paths(page.visits)).toContain('post /cancel?box=5')
  expect(paths(page.visits)).toContain('get /drafts/3?box=5')
})

test('an answer in a connected mailbox names its address before anything is written', async () => {
  const page = await mail({ frame: writable, open: { ...open, messages: [{ ...message, to: [web] }] } })
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.press(page.find('Button', 'Reply'))
  expect(texts(page)).toContain('From Ada Berg <ada@web.de>')
  expect(page.find('NavAction').props.label).toBe('Write')
})

test('the own mailbox names its address too and asks for no other', async () => {
  const page = await mail({ compose: 'lena@example.com' }, ({ path }) => (path.startsWith('/send') ? { value: sent } : {}))
  expect(texts(page)).toContain('From Ada Berg <ada@example.org>')
  await page.press(page.find('Button', 'Send'))
  await page.fire(page.find('Dialog', 'Send without a subject?'), 'confirm', null)
  expect(paths(page.visits)).toContain('post /send')
})

test('a draft written elsewhere under another address goes out from this one', async () => {
  const page = await mail({ frame: writable, compose: '9' }, () => ({ value: draft }))
  expect(paths(page.visits)).toContain('get /drafts/9?box=5')
  expect(texts(page)).toContain('From Ada Berg <ada@web.de>')
})

const trouble = { id: 7, mailbox: 5, from: 'ada@web.de', subject: 'Boat', people: ['lena@example.com'], reason: 'The password was not accepted.', details: '' }

test('a mail that may have gone out leaves the choice to the person', async () => {
  const page = await mail({ frame: { ...frame, troubles: [{ ...trouble, kind: 'unsure', reason: '' }] } })
  expect(page.find('Callout').props.title).toBe('We do not know whether “Boat” went out from ada@web.de.')
  expect(texts(page).join()).toContain('could arrive twice')
  await page.press(page.find('Button', 'Send again'))
  expect(paths(page.visits)).toContain('post /troubles/7/again')
  await page.press(page.find('Button', 'Leave it'))
  expect(paths(page.visits)).toContain('delete /troubles/7')
})

test('a mail the provider refused says why and can be sent again', async () => {
  const page = await mail({ frame: { ...frame, troubles: [{ ...trouble, kind: 'unsent' }] } })
  expect(page.find('Callout').props.title).toBe('“Boat” was not sent from ada@web.de. The password was not accepted.')
  expect(buttons(page)).toEqual(expect.arrayContaining(['Send again', 'Hide']))
  const own = await mail({ frame: { ...frame, troubles: [{ ...trouble, mailbox: null, from: '', kind: 'undelivered' }] } })
  expect(own.find('Callout').props.title).toContain('was not delivered to lena@example.com')
  expect(buttons(own)).not.toContain('Send again')
})

test('the words of the server are shown only on wish', async () => {
  const page = await mail({ frame: { ...frame, troubles: [{ ...trouble, kind: 'unsent', details: '553 5.7.1 not owned by you' }] } })
  expect(texts(page).join()).not.toContain('553')
  await page.press(page.find('Button', 'Details'))
  expect(texts(page)).toContain('553 5.7.1 not owned by you')
  const none = await mail({ frame: { ...frame, troubles: [{ ...trouble, kind: 'unsent' }] } })
  expect(buttons(none)).not.toContain('Details')
})

test('several notices of one kind are one line that unfolds', async () => {
  const troubles = [1, 2, 3].map((id) => ({ ...trouble, id, kind: 'unsent', subject: `Boat ${id}` }))
  const page = await mail({ frame: { ...frame, troubles: [...troubles, { ...trouble, id: 9, kind: 'unsure' }] } })
  const titles = () => page.all('Callout').map((one) => String(one.props.title)).sort()
  expect(titles()).toEqual(['3 messages were not sent.', 'We do not know whether “Boat” went out from ada@web.de.'])
  await page.press(page.find('Button', 'Show them'))
  expect(titles()).toHaveLength(5)
  expect(titles().filter((title) => /“Boat \d” was not sent/.test(title))).toHaveLength(3)
  await page.press(page.find('Button', 'Show fewer'))
  expect(titles()).toHaveLength(2)
})

test('changes that do not reach the provider are told and tried again', async () => {
  const page = await mail({ frame: { ...there, stuck: 3 } })
  expect(page.find('Callout').props.title).toBe('3 changes have not reached ada@web.de yet.')
  await page.press(page.find('Button', 'Try again'))
  expect(paths(page.visits)).toContain('post /stuck?box=5')
  await page.press(page.find('Button', 'Take back'))
  expect(paths(page.visits)).toContain('delete /stuck?box=5')
})

test('the trash of a connected mailbox says what happens at the provider', async () => {
  const page = await mail({ frame: there, place: 'trash' })
  expect(texts(page).join()).toContain('disappear only here')
  await page.press(page.find('Button', 'Empty trash'))
  expect(page.find('Dialog').props.description).toContain('at your provider too')
})

const labels = (page: Awaited<ReturnType<typeof mail>>) => page.all('Surface').map((one) => one.props.label)

test('the password of a mailbox can be entered again at any time', async () => {
  const page = await setup([{ ...account, state: 'on' }], () => ({ value: null }))
  expect(labels(page)).not.toContain('Enter the password')
  await page.fire(page.find('Menu', 'More'), 'choose', 'key')
  const area = page.find('Surface', 'Enter the password')
  expect(area.props.data).toMatchObject({ isUnfound: false, isOpen: false })
  await page.fire(area, 'message', { type: 'key', data: { password: 'new', server: '', login: '', outlet: '' } })
  expect(page.visits.find((visit) => visit.path === '/mailboxes/5/password')?.data).toMatchObject({ password: 'new' })
  expect(labels(page)).not.toContain('Enter the password')
})

test('the outgoing server is asked for where nobody knows it', async () => {
  const open = async (changes: object) => (await setup([{ ...account, ...changes }])).find('Surface', 'Enter the password').props.data
  expect(await open({ is_fixed: false, server: 'imap.boats.example', outlet: 'smtp.boats.example', hint: null })).toMatchObject({ isUnfound: false, isOpen: true, outlet: 'smtp.boats.example', why: 'The password goes to imap.boats.example and to the server for outgoing mail that stands below.' })
  expect(await open({ server: 'imap.ionos.de', outlet: 'smtp.ionos.de', hint: null })).toMatchObject({ isOpen: false, why: 'The password goes to imap.ionos.de, smtp.ionos.de.' })
  expect(await open({})).toMatchObject({ isOpen: false, why: 'The password goes to imap.web.de, smtp.web.de.' })
  expect(await open({ is_fixed: false, outlet: '', state: 'unfound', server: '', hint: null })).toMatchObject({ isUnfound: true, why: 'The password goes to both servers that you enter here.' })
})

test('a mailbox whose password is no longer accepted says so', async () => {
  const page = await mail({ frame: { ...there, mailboxes: [own, { ...far, trouble: 'refused' }] } })
  expect(page.find('Callout').props.title).toBe('ada@web.de no longer accepts the password. New mail does not arrive here.')
  await page.press(page.find('Button', 'Enter the password'))
  expect(page.visits.at(-1)?.path).toBe('/settings?box=5&tab=accounts')
})

test('mailboxes are named beside the import once they are allowed', async () => {
  const last = async (may_connect: boolean) => {
    const page = await setup([], undefined, { may_connect })
    return [page.find('Tabs').props.items, page.all('TextField').length]
  }
  expect(JSON.stringify(await last(false))).toContain('"Import"')
  expect((await last(false))[1]).toBe(0)
  expect(JSON.stringify(await last(true))).toContain('"Mailboxes and import"')
  expect((await last(true))[1]).toBe(1)
})

test('the settings have five tabs, and what belongs together stands together', async () => {
  const titles = async (tab: string, changes: object = {}) => {
    const page = await setup([], undefined, changes, tab)
    return { tabs: JSON.parse(JSON.stringify(page.find('Tabs').props.items)).map((one: { id: string }) => one.id), sections: page.all('Section').map((one) => one.props.title).sort() }
  }
  expect((await titles('writing')).tabs).toEqual(['general', 'writing', 'labels', 'filters', 'accounts'])
  expect((await titles('writing')).sections).toEqual(['Absence', 'Signatures', 'Templates'])
  expect((await titles('filters')).sections).toEqual(['Filters', 'Forwarding', 'Subscriptions'])
  expect((await titles('accounts')).sections).toEqual(['Bring your mail along', 'Connect a mailbox'])
  const inside = { person: 'mailbox:5' }
  expect((await titles('writing', inside)).tabs).toEqual(['general', 'labels', 'filters', 'accounts'])
  expect((await titles('filters', inside)).sections).toEqual(['Filters'])
  expect((await titles('accounts', inside)).sections).toEqual(['Connect a mailbox'])
})

test('a further mailbox is asked for only on request and never beside one that is being connected', async () => {
  const on = { ...account, state: 'on' }
  const page = await setup([on])
  expect(page.all('TextField')).toEqual([])
  await page.press(page.find('Button', 'Connect another mailbox'))
  expect(page.all('TextField')).toHaveLength(1)
  const busy = await setup([on, { ...account, id: 6 }])
  expect(busy.all('TextField')).toEqual([])
  expect(buttons(busy)).not.toContain('Connect another mailbox')
  expect(buttons(busy)).toContain('Cancel')
})

test('a mailbox is called by the name it was given', async () => {
  const page = await setup([{ ...account, state: 'on' }], () => ({ value: null }))
  await page.fire(page.find('Menu', 'More'), 'choose', 'name')
  await page.fire(page.find('TextField', 'Name'), 'change', 'Club')
  await page.fire(page.all('Form').at(-1) ?? page.find('Form'), 'submit', null)
  expect(page.visits.find((visit) => visit.path === '/mailboxes/5/name')?.data).toEqual({ name: 'Club' })
  const named = await setup([{ ...account, state: 'on', name: 'Club' }])
  expect(words(named).split('\n')).toEqual(expect.arrayContaining(['Club', 'ada@web.de']))
  const bar = await mail({ frame: { ...frame, mailboxes: [own, { ...far, name: 'Club' }] } })
  expect(bar.find('NavItem', 'Club').props.to).toBe('/?box=5')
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
  await page.fire(area, 'message', { type: 'key', data: { password: 'word', server: '', login: '', outlet: '' } })
  const sent = page.visits.find((visit) => visit.path === '/mailboxes/5/password')
  expect(sent?.data).toEqual({ password: 'word', server: '', login: '', outlet: '' })
})

test('servers are asked for only when they were not found', async () => {
  const page = await setup([{ ...account, state: 'unfound', server: '', hint: null }])
  expect(page.find('Surface', 'Enter the password').props.data).toMatchObject({ isUnfound: true, login: 'ada@web.de' })
  const closed = await setup([{ ...account, state: 'unfound', trouble: 'microsoft', hint: null }])
  expect(closed.all('Surface').map((one) => one.props.label)).not.toContain('Enter the password')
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
  await page.fire(page.find('Menu', 'More'), 'choose', 'part')
  expect(paths(page.visits)).not.toContain('delete /mailboxes/5')
  const yes = page.all('Button').findLast((button) => button.props.variant === 'danger')
  if (yes) await page.press(yes)
  expect(paths(page.visits)).toContain('delete /mailboxes/5')
})

const left = { id: 'left1', address: 'ada@example.org', name: '', trouble: '', copied: true, unread: 1 }
const inherited = [{ id: 1, key: 'left1', address: 'ada@example.org' }]

test('mail that was handed over lies beside the own and works like it', async () => {
  const page = await mail({ frame: { ...frame, person: 'mailbox:left1', mailboxes: [own, left], stuck: 1 }, place: 'trash' })
  expect(page.find('NavItem', 'ada@example.org').props).toMatchObject({ to: '/?box=left1', active: true })
  expect(page.all('NavSection').find((one) => one.props.title === 'Folders')?.props.action).toBe('New folder')
  expect(page.all('Callout')).toEqual([])
  expect(words(page)).not.toContain('at your provider')
})

test('mail that was handed over can be opened and deleted, also where nobody may connect a mailbox', async () => {
  const page = await setup([], () => ({}), { may_connect: false, mailboxes: [own, left] }, 'accounts', { inherited })
  expect(page.find('Section', 'Handed over to you')).toBeDefined()
  await page.fire(page.find('ListItem', 'ada@example.org'), 'action', 'open')
  expect(paths(page.visits)).toContain('get /?box=left1')
  await page.fire(page.find('ListItem', 'ada@example.org'), 'action', 'remove')
  await page.press(page.find('Button', 'Delete'))
  expect(paths(page.visits)).toContain('delete /inherited/1')
  const none = await setup([])
  expect(none.all('Section').map((one) => one.props.title)).not.toContain('Handed over to you')
})
