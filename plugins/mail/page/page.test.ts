import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import './index.tsx'

const folder = (id: string, kind: string, name = '', unread = 0) => ({ id, kind, name, total: 0, unread })
const frame = {
  person: '1',
  folders: [folder('1', 'inbox', '', 2), folder('2', 'archive'), folder('3', 'spam'), folder('4', 'trash'), folder('9', 'folder', 'Receipts')],
  labels: [{ id: 1, keyword: 'l-trips', name: 'Trips', colour: 'teal', hidden: false }],
  identities: [{ address: 'ada@example.org', name: 'Ada Berg', default: true }],
  signatures: [],
  prefs: { undo_seconds: 10, pane: 'none', after: 'list', reply_all: false, previews: true, layout: 'tabs', categories: ['promotions'], density: 'normal' },
  scheduled: 0,
  snoozed: 0,
  away: false,
  troubles: [],
}
const row = (id: string, subject: string, changes: object = {}) => ({ id, message: `m${id}`, people: ['Lena Park'], address: 'lena@example.com', to: false, drafts: 0, subject, preview: 'In the shed.', section: '', labels: [], count: 1, unread: true, starred: false, files: false, inbox: true, muted: false, at: '2026-12-23T08:00:00Z', until: null, submission: '', trouble: '', ...changes })
const list = { rows: [row('5', 'Boat keys'), row('6', 'Dinner')], next: null }
const doc = (text: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] })
const lena = { name: 'Lena Park', address: 'lena@example.com' }
const ada = { name: 'Ada Berg', address: 'ada@example.org' }
const tom = { name: 'Tom Fischer', address: 'tom@example.net' }
const body = { files: [], reply_to: [], bcc: [], unsubscribe: null, message_id: '<a@example.com>' }
const message = { id: 'm5', from: lena, to: [ada, tom], cc: [], mine: false, at: '2026-12-23T08:00:00Z', read: true, starred: false, draft: false, leaving: false, kind: 'inbox', preview: 'In the shed.', files: false, labels: [], blocked: false, body }
const open = { id: '5', subject: 'Boat keys', labels: [], category: 'primary', messages: [message], hidden: 0, muted: false, until: null, inbox: true, away: null, with_files: false }

const mail = (changes: object = {}, answer?: (visit: Visit) => Reply, locale = 'en') =>
  openPage({ view: 'Mail', data: JSON.parse(JSON.stringify({ frame, place: 'inbox', query: '', unread: false, tabs: [], list, open: null, gone: false, compose: '', ...changes })), visit: answer, locale })
const found = (visits: Visit[], path: string) => visits.filter((visit) => visit.path === path && visit.method === 'post')

test('the list shows people, subject and what is unread', async () => {
  const page = await mail()
  const data = page.find('Surface', 'Messages').props.data as { rows: { who: string; unread: boolean; spoken: string }[] }
  expect(data.rows.map((one) => [one.who, one.unread])).toEqual([['Lena Park', true], ['Lena Park', true]])
  expect(data.rows[0]?.spoken).toContain('Unread, Lena Park, Boat keys')
  expect(page.find('NavItem', 'Inbox').props).toMatchObject({ active: true, count: 2, strong: true })
})

test('what signs show is also said', async () => {
  const signed = row('7', 'Trip', { unread: false, drafts: 1, starred: true, files: true, labels: ['l-trips'] })
  const page = await mail({ list: { rows: [signed], next: null } })
  const data = page.find('Surface', 'Messages').props.data as { rows: { spoken: string }[] }
  expect(data.rows[0]?.spoken).toMatch(/^Lena Park, Draft, Trip, .*, Starred, Attachments, Trips$/)
})

test('archiving takes the row away at once and offers undo', async () => {
  const page = await mail({}, (visit) => (visit.path === '/do' ? { value: { marks: [] } } : {}))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'act', data: { id: '5', act: 'archive' } })
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'archive', talks: ['5'], place: 'inbox' } })
  expect(page.find('Toast').props).toMatchObject({ action: 'Undo' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(found(page.visits, '/undo')).toHaveLength(1)
})

test('one key takes back several actions, the newest first', async () => {
  const taken: unknown[] = []
  const page = await mail({}, (visit) => {
    if (visit.path === '/undo') taken.push((visit.data as { act: string }).act)
    return visit.path === '/do' ? { value: { act: (visit.data as { act: string }).act } } : {}
  })
  const press = (key: string) => page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: key })
  await press('s')
  await press('e')
  await press('#')
  for (const _ of taken.concat(1, 2, 3)) await press('z')
  expect(taken).toEqual(['trash', 'archive', 'star'])
  await press('z')
  expect(taken).toHaveLength(3)
  expect(page.find('Toast').props.message).toBe('Nothing to undo')
})

test('a refused action puts the row back', async () => {
  const page = await mail({}, (visit) => (visit.path === '/do' ? { errors: { call: 'Not possible now' } } : {}))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'act', data: { id: '5', act: 'archive' } })
  const data = page.find('Surface', 'Messages').props.data as { rows: unknown[] }
  expect(data.rows).toHaveLength(2)
  expect(page.find('Toast').props.message).toBe('Not possible now')
})

test('keys of the list act on the current message', async () => {
  const page = await mail({}, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  const press = (key: string) => page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: key })
  await press('j')
  await press('#')
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'trash', talks: ['6'] } })
})

test('a label is given from the picker', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  await page.press(page.find('IconButton', 'Label'))
  await page.fire(page.find('CommandPicker', 'Label'), 'choose', 'l-trips')
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'label', value: 'l-trips', talks: ['5'] } })
})

test('a reply stands below its message, a reply to all goes to everybody else', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/drafts' ? { value: { draft: 'd1', files: [] } } : {}))
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(page.all('SidePanel')).toHaveLength(0)
  expect(page.all('Text').map((text) => text.children.join(''))).toContain('Reply · To Lena Park')
  await page.press(page.find('Button', 'Change'))
  expect(page.find('TextField', 'To').props.value).toContain('lena@example.com')
  expect(page.find('TextField', 'To').props.value).not.toContain('tom@example.net')
  await page.fire(page.find('Menu', 'More for this message'), 'choose', 'subject')
  expect(page.find('TextField', 'Subject').props.value).toBe('Re: Boat keys')
  await page.fire(page.all('Menu').find((menu) => menu.props.items.some((item) => item.id === 'all')) ?? page.find('Menu'), 'choose', 'all')
  expect(page.all('TextField').map((field) => field.props.value).join(' ')).toContain('tom@example.net')
})

test('an answer whose place was never in sight opens in the side panel', async () => {
  const page = await mail({ open })
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(page.find('SidePanel', 'Reply')).toBeTruthy()
  expect(page.find('TextField', 'To').props.value).toContain('lena@example.com')
})

test('a phone keeps the most used commands and puts the rest into the menu', async () => {
  const page = await mail({ open })
  expect(page.all('IconButton').map((button) => button.props.label)).toContain('Move to')
  await page.fire(page.find('Surface', 'Messages in this conversation'), 'message', { type: 'narrow', data: true })
  const names = page.all('IconButton').map((button) => button.props.label)
  expect(names).toContain('Archive')
  expect(names).not.toContain('Move to')
  expect(page.all('SearchField')).toHaveLength(0)
  const menu = page.all('Menu').find((one) => one.props.items.some((item) => item.id === 'move'))
  if (menu) await page.fire(menu, 'choose', 'move')
  expect(page.find('CommandPicker', 'Move to').props.open).toBe(true)
})

test('writing without a subject or a forgotten file asks first', async () => {
  const page = await mail({ compose: 'lena@example.com' }, (visit): Reply => (visit.path === '/send' ? { value: { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false } } : visit.path === '/drafts' ? { value: { draft: '3', files: [] } } : {}))
  await page.fire(page.find('RichText', 'Message'), 'change', doc('The list is attached.'))
  await page.press(page.find('Button', 'Send'))
  expect(page.find('Dialog', 'Did you forget the attachment?')).toBeTruthy()
  await page.press(page.find('Button', 'Send anyway'))
  expect(found(page.visits, '/send')).toHaveLength(1)
  expect(page.find('Button', 'Undo')).toBeTruthy()
})

const compose = (answer: (visit: Visit) => Reply) => mail({ compose: 'lena@example.com' }, answer)
const gone = { value: { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false } }

test('sending works while a save is running, and takes the saved draft along', async () => {
  let pressed: Promise<unknown> | null = null
  const page = await compose((visit) => {
    if (visit.path === '/send') return gone
    if (visit.path !== '/drafts') return {}
    const send = page.find('Button', 'Send')
    expect(send.props.disabled).toBe(false)
    pressed ??= page.press(send)
    return { value: { draft: '3', files: [] } }
  })
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six?'))
  await vi.waitFor(() => expect(found(page.visits, '/send')).toHaveLength(1), 4000)
  await pressed
  expect(found(page.visits, '/drafts')).toHaveLength(1)
  expect(found(page.visits, '/send')[0]).toMatchObject({ data: { draft: '3', subject: 'Rowing' } })
  expect(page.all('SidePanel')).toHaveLength(0)
})

test('a message that could not be sent is back in the window', async () => {
  const page = await compose((visit) => (visit.path === '/send' ? { errors: { call: 'No way out' } } : { value: { draft: '3', files: [] } }))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.press(page.find('Button', 'Send'))
  expect(page.find('TextField', 'Subject').props.value).toBe('Rowing')
  expect(page.find('Toast').props.message).toBe('No way out')
})

test('closing keeps the window when the draft could not be saved', async () => {
  const page = await compose((visit) => (visit.path === '/drafts' ? { errors: { call: 'No room left' } } : {}))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('SidePanel'), 'close', null)
  expect(page.find('TextField', 'Subject').props.value).toBe('Rowing')
  expect(page.find('Toast').props.message).toBe('No room left')
})

test('a draft that could not be discarded is back in the window', async () => {
  const answers = (visit: Visit): Reply => {
    if (visit.method === 'delete') return { errors: { call: 'Too many requests' } }
    return visit.path === '/drafts' ? { value: { draft: 'd1', files: [] } } : {}
  }
  const page = await compose(answers)
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await vi.waitFor(() => expect(found(page.visits, '/drafts')).toHaveLength(1), 4000)
  await page.press(page.find('IconButton', 'Discard draft'))
  expect(page.find('TextField', 'Subject').props.value).toBe('Rowing')
  expect(page.find('Toast').props.message).toBe('Too many requests')
})

test('without a recipient there is nothing to send', async () => {
  const page = await mail({ compose: 'new' })
  expect(page.find('Button', 'Send').props.disabled).toBe(true)
})

test('an attachment opens large from its tile', async () => {
  const files = [{ index: 0, name: 'bay.png', media_type: 'image/png', size: 57000, picture: true, readable: false, key: 'm5-0' }]
  const page = await mail({ open: { ...open, with_files: true, messages: [{ ...message, body: { ...body, files } }] } })
  const tiles = page.find('Surface', 'Attachments')
  expect(tiles.props.data).toEqual({ tiles: [{ key: 'm5-0-picture', name: 'bay.png', size: '57 KB', kind: 'PNG' }] })
  await page.fire(tiles, 'message', { type: 'open', data: 'm5-0-picture' })
  expect(page.find('Image').props.file).toBe('m5-0-picture')
  expect(page.find('FileLink', 'Download').props.file).toBe('m5-0')
})

test('a text attachment shows what is inside', async () => {
  const files = [{ index: 1, name: 'list.txt', media_type: 'text/plain', size: 40, picture: false, readable: true, key: 'm5-1' }]
  const page = await mail({ open: { ...open, messages: [{ ...message, body: { ...body, files } }] } }, (visit) => (visit.path === '/peek' ? { value: { text: 'Rope, lamp', cut: false } } : {}))
  await page.fire(page.find('Surface', 'Attachments'), 'message', { type: 'open', data: 'm5-1' })
  expect(page.find('TextField', 'Content').props.value).toBe('Rope, lamp')
  expect(page.find('FileLink', 'Download').props.file).toBe('m5-1')
})

test('a search without results offers nothing to select', async () => {
  const page = await mail({ query: 'zebra', list: { rows: [], next: null } })
  expect(page.find('Empty', 'Nothing found')).toBeTruthy()
  expect(page.all('Checkbox')).toHaveLength(0)
})

test('an empty inbox says so, in German too', async () => {
  const page = await mail({ list: { rows: [], next: null } }, undefined, 'de')
  expect(page.find('Empty', 'Alles erledigt')).toBeTruthy()
})

test('a filter needs a condition and an action', async () => {
  const setup = { frame, tab: 'filters', filters: [], templates: [], subscriptions: [], absence: { enabled: false, subject: '', text: '', start: null, end: null } }
  const page = await openPage({ view: 'Setup', data: JSON.parse(JSON.stringify(setup)), locale: 'en' })
  await page.press(page.find('Button', 'New filter'))
  expect(page.find('Button', 'Save').props.disabled).toBe(true)
  await page.fire(page.find('TextField', 'From'), 'change', 'news@example.net')
  await page.fire(page.find('Checkbox', 'Star it'), 'change', true)
  await page.press(page.find('Button', 'Save'))
  expect(found(page.visits, '/filters')[0]).toMatchObject({ data: { conditions: { from: 'news@example.net' }, actions: { star: true } } })
})

test('tabs name their unread mail, and a conversation is moved between them', async () => {
  const page = await mail({ tabs: [{ name: 'promotions', unread: 3 }] }, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  expect(page.find('Tabs', 'Kinds of mail').props.items.map((item) => item.label)).toEqual(['Primary', 'Promotions (3)'])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'v' })
  await page.fire(page.find('CommandPicker', 'Move to'), 'choose', 'category:promotions')
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'category', value: 'promotions', talks: ['5'] } })
})

test('the absence stays on when switching it off fails', async () => {
  const absence = { enabled: true, subject: 'Away', text: 'Back on Monday.', start: null, end: null }
  const setup = { frame, tab: 'absence', filters: [], templates: [], subscriptions: [], absence }
  const page = await openPage({ view: 'Setup', data: JSON.parse(JSON.stringify(setup)), locale: 'en', visit: (visit) => (visit.path === '/absence' ? { errors: { call: 'Not now' } } : {}) })
  await page.fire(page.find('Switch'), 'change', false)
  expect(page.visits.find((visit) => visit.path === '/absence')).toMatchObject({ data: { enabled: false } })
  expect(page.find('Switch').props.checked).toBe(true)
  expect(page.find('Toast').props.message).toBe('Not now')
})

test('a message that failed while the next one is written is kept, and said', async () => {
  let isNext = false
  const page = await compose((visit) => {
    if (visit.path === '/drafts') return { value: { draft: '3', files: [] } }
    if (visit.path !== '/send') return {}
    if (!isNext) void page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'c' })
    isNext = true
    return { errors: { call: 'No way out' } }
  })
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  void page.press(page.find('Button', 'Send'))
  await vi.waitFor(() => expect(page.find('Toast').props.message).toBe('“Rowing” was not sent. It is in the drafts.'), 2000)
  expect(found(page.visits, '/drafts')[0]).toMatchObject({ data: { subject: 'Rowing' } })
  expect(page.find('TextField', 'Subject').props.value).toBe('')
})

test('an undo that failed can be tried again', async () => {
  let tries = 0
  const page = await mail({}, (visit) => {
    if (visit.path === '/do') return { value: { marks: [] } }
    if (visit.path !== '/undo') return {}
    tries += 1
    return tries === 1 ? { errors: { call: 'Not now' } } : { value: true }
  })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'act', data: { id: '5', act: 'archive' } })
  await page.press(page.find('Hotkey', 'Undo'))
  expect(page.find('Toast').props.message).toBe('Not now')
  await page.press(page.find('Hotkey', 'Undo'))
  expect(tries).toBe(2)
  expect(page.find('Toast').props.message).toContain('Undone')
})

test('changing everything tells why it stopped', async () => {
  const page = await mail({ list: { ...list, next: 'more' } }, (visit) => (visit.path === '/everything' ? { errors: { call: 'Too many requests' } } : {}))
  await page.fire(page.find('Checkbox', 'Select all'), 'change', true)
  const menu = page.all('Menu').find((one) => (one.props.items as { id: string }[]).map(({ id }) => id).join() === 'read,archive,trash')
  if (!menu) throw new Error('no menu')
  await page.fire(menu, 'choose', 'read')
  expect(page.find('Toast').props.message).toBe('Too many requests')
})

test('an open message is drawn as it was sent, and signs work as keys', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/do' ? { value: { marks: [] } } : {}))
  expect(page.find('MailBody').props.message).toBe('m5')
  await page.press(page.find('Hotkey', 'Report spam'))
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'spam', talks: ['5'] } })
})
