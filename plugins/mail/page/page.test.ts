import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import { frame, row, list, body, message, open, mail, found } from './testkit.ts'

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

test('a phone keeps the most used commands and puts the rest into the menu', async () => {
  const page = await mail({ open })
  expect(page.all('IconButton').map((button) => button.props.label)).toContain('Move to')
  await page.resize(true)
  const names = page.all('IconButton').map((button) => button.props.label)
  expect(names).toContain('Archive')
  expect(names).not.toContain('Move to')
  const menu = page.all('Menu').find((one) => one.props.items.some((item) => item.id === 'move'))
  if (menu) await page.fire(menu, 'choose', 'move')
  expect(page.find('CommandPicker', 'Move to').props.open).toBe(true)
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

test('a search marks its words and is narrowed with a press', async () => {
  const page = await mail({ query: 'boat is:unread', marked: ['boat'] })
  expect(page.find('Surface', 'Messages').props.data).toMatchObject({ marked: ['boat'] })
  expect(page.find('ToggleChip', 'Unread').props.pressed).toBe(true)
  await page.fire(page.find('ToggleChip', 'Has attachments'), 'change', true)
  expect(page.visits.at(-1)?.path).toBe('/?q=boat%20is%3Aunread%20has%3Aattachment')
  await page.fire(page.find('ToggleChip', 'Unread'), 'change', false)
  expect(page.visits.at(-1)?.path).toBe('/?q=boat')
})

test('a search is narrowed to a sender and a time, and widened again', async () => {
  const menu = (page: Awaited<ReturnType<typeof mail>>, label: string) => page.find('Menu', label)
  const page = await mail({ query: '"red keys" subject:(boat house)', list: { rows: [row('1', 'Keys'), row('2', 'Shed', { people: ['Lena', '', 'Tom'] })], next: null } })
  const names = menu(page, 'From').props.items.map((item) => item.label)
  expect(names).toEqual(['Lena Park', 'Tom'])
  await page.fire(menu(page, 'From'), 'choose', String(names.indexOf('Lena Park')))
  expect(decodeURIComponent(page.visits.at(-1)?.path ?? '')).toBe('/?q="red keys" subject:(boat house) from:"Lena Park"')
  const narrowed = await mail({ query: 'von:"Lena Park" boat newer_than:7d' })
  await narrowed.fire(menu(narrowed, 'Last 7 days'), 'choose', '1y')
  expect(decodeURIComponent(narrowed.visits.at(-1)?.path ?? '')).toBe('/?q=von:"Lena Park" boat newer_than:1y')
  await narrowed.fire(menu(narrowed, 'From: Lena Park'), 'choose', 'all')
  expect(decodeURIComponent(narrowed.visits.at(-1)?.path ?? '')).toBe('/?q=boat newer_than:7d')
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

test('the way out of a newsletter is a button', async () => {
  const way = 'https://example.net/leave?id=7'
  const page = await mail({ open: { ...open, messages: [{ ...message, body: { ...body, unsubscribe: way } }] } })
  expect(page.find('Button', 'Unsubscribe from this sender').props.to).toBe(way)
})

test('without an address nothing is offered that cannot work', async () => {
  const nobody = { ...frame, identities: [] }
  const page = await mail({ frame: nobody, list: { rows: [], next: null }, compose: 'lena@example.com' })
  expect(page.find('Empty').props.title).toBe('You have no mail address yet.')
  expect([page.all('NavAction'), page.all('DockWindow')].map((some) => some.length)).toEqual([0, 0])
  expect(page.find('Page').props.search).toBeUndefined()
  const old = await mail({ frame: nobody, open })
  await old.fire(old.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(old.all('RichText')).toHaveLength(0)
  expect(old.find('Callout').props.title).toContain('You have no mail address yet.')
})

test('a phone shows only the tabs above the list until something is ticked', async () => {
  const page = await mail({ tabs: [{ name: 'promotions', unread: 2 }] })
  expect(page.all('ToggleChip')).toHaveLength(1)
  await page.resize(true)
  expect([page.all('Tabs').length, page.all('ToggleChip').length, page.all('Button').filter((one) => one.children.includes('Select all')).length]).toEqual([1, 0, 0])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'choose', data: { id: '5' } })
  expect(page.all('Tabs')).toHaveLength(0)
  await page.press(page.find('IconButton', 'Clear the selection'))
  expect(page.all('Tabs')).toHaveLength(1)
})

test('changing one message of a mail to oneself changes both copies', async () => {
  const page = await mail({ open: { ...open, messages: [{ ...message, twin: 'm9' }] } }, (visit) => (visit.path === '/do' ? { value: { marks: [] } } : {}))
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'star', data: '' })
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { messages: ['m5', 'm9'] } })
})

test('changing everything tells why it stopped', async () => {
  const page = await mail({ list: { ...list, next: 'more' } }, (visit) => (visit.path === '/everything' ? { errors: { call: 'Too many requests' } } : {}))
  await page.press(page.find('Button', 'Select all'))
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

test('marking an open conversation unread goes back to the list, beside the list it stays', async () => {
  const lists = (visits: Visit[]) => visits.filter((visit) => visit.method === 'get' && !visit.path.includes('open=')).length
  const page = await mail({ open }, () => ({ value: {} }))
  await page.press(page.find('Hotkey', 'Mark as unread'))
  expect(lists(page.visits)).toBe(1)
  const beside = await mail({ open, frame: { ...frame, prefs: { ...frame.prefs, pane: 'right' } } }, () => ({ value: {} }))
  await beside.press(beside.find('Hotkey', 'Mark as unread'))
  expect(lists(beside.visits)).toBe(0)
})

test('the navigation takes any count, and nothing unread shows none', async () => {
  const inbox = async (unread: number) => {
    const page = await mail({ frame: { ...frame, folders: [{ ...frame.folders[0], unread }] } })
    return [page.find('NavItem', 'Inbox').props.count, page.find('Page').props.tabTitle]
  }
  expect((await inbox(0))[0]).toBeUndefined()
  const [count, title] = await inbox(2500000)
  expect(count).toBe(2500000)
  expect(title).toBe('Inbox (2,500,000)')
})

test('who is important can be said where the inbox is sorted by it', async () => {
  const menu = (page: Awaited<ReturnType<typeof mail>>) => page.all('Menu').find((one) => one.props.items.some((item) => item.id === 'mute')) ?? page.find('Menu')
  const choices = (page: Awaited<ReturnType<typeof mail>>) => menu(page).props.items.map((one) => one.id)
  expect(choices(await mail({ open }))).not.toContain('important')
  const page = await mail({ open, frame: { ...frame, prefs: { ...frame.prefs, layout: 'priority' } } }, () => ({ value: {} }))
  expect(choices(page)).toContain('unimportant')
  await page.fire(menu(page), 'choose', 'important')
  expect(found(page.visits, '/do').at(-1)).toMatchObject({ data: { act: 'important', talks: ['5'] } })
  expect(page.find('Toast').props).toMatchObject({ message: 'Mail from this sender now counts as important', action: 'Undo' })
})

test('the one search field finds words, suggests people and opens the options', async () => {
  const page = await mail({}, (visit) => (visit.path.startsWith('/suggest') ? { value: [{ name: 'Lena Park', address: 'lena@example.com' }] } : {}))
  await page.fire(page.find('Page'), 'search', ' boat ')
  expect(page.visits.at(-1)?.path).toBe('/?q=boat')
  await page.fire(page.find('Page'), 'searchchange', 'len')
  await vi.waitFor(() => expect(page.find('Page').props.search?.commands?.[0]?.label).toBe('Mail from Lena Park (lena@example.com)'))
  await page.fire(page.find('Page'), 'command', 'from-0')
  expect(page.visits.at(-1)?.path).toBe('/?q=from%3Alena%40example.com')
  await page.fire(page.find('Page'), 'filter', null)
  expect(page.find('Dialog', 'Search options')).toBeTruthy()
})

test('the search offers mails while typing and earlier searches before', async () => {
  const page = await mail({}, (visit) => (visit.path.startsWith('/more') ? { value: { rows: [row('5', 'Boat keys', { people: ['Lena Park', ''] })], next: null } } : visit.path === '/searched' ? { value: ['boat', 'harbour'] } : visit.path.startsWith('/suggest') ? { value: [] } : {}))
  const labels = () => page.find('Page').props.search?.commands?.map((one) => one.label)
  expect(labels()).toEqual(['harbour', 'Forget earlier searches', 'Write'])
  await page.fire(page.find('Page'), 'searchchange', 'boat')
  await vi.waitFor(() => expect(labels()?.[0]).toBe('Boat keys – Lena Park, me'))
  expect(page.visits.some((visit) => visit.path === '/more?q=subject%3A%22boat%22')).toBe(true)
  await page.fire(page.find('Page'), 'command', 'mail-0')
  expect(page.visits.at(-1)?.path).toBe('/?in=all&open=5')
  await page.fire(page.find('Page'), 'command', 'again-0')
  expect(page.visits.at(-1)?.path).toBe('/?q=harbour')
  await vi.waitFor(() => expect(labels()?.slice(0, 2)).toEqual(['boat', 'harbour']))
  await page.fire(page.find('Page'), 'command', 'forget')
  expect(labels()).toEqual(['Write'])
})

test('a message to one person offers no answer to all', async () => {
  const page = await mail({ open: { ...open, messages: [{ ...message, to: message.to.slice(0, 1), cc: [] }] } })
  const items = page.all('Menu').flatMap((menu) => menu.props.items.map((item) => item.id))
  expect(items).toContain('forward')
  expect(items).not.toContain('all')
})
