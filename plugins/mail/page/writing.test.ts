import type { Reply, Visit } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import { NOTHING, ada, frame, list, doc, lena, tom, message, open, mail, found } from './testkit.ts'

type Page = Awaited<ReturnType<typeof mail>>
const holdClock = () => vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'Date'], shouldAdvanceTime: true, advanceTimeDelta: 1 })
afterEach(() => void vi.useRealTimers())
const chosen = (page: Page, label: string) => page.find('PeopleField', label).props.value.map((one) => one.id)

test('a reply stands below its message, a reply to all goes to everybody else', async () => {
  const page = await mail({ open }, (visit) => (visit.path === '/drafts' ? { value: { draft: 'd1', files: [] } } : {}))
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(page.all('DockWindow')).toHaveLength(0)
  expect(page.all('Text').map((text) => text.children.join(''))).toContain('Reply · To Lena Park')
  await page.press(page.find('Button', 'Change'))
  expect(chosen(page, 'To')).toEqual(['lena@example.com'])
  await page.fire(page.find('Menu', 'More for this message'), 'choose', 'subject')
  expect(page.find('TextField', 'Subject').props.value).toBe('Re: Boat keys')
  await page.fire(page.all('Menu').find((menu) => menu.props.items.some((item) => item.id === 'all')) ?? page.find('Menu'), 'choose', 'all')
  expect([...chosen(page, 'To'), ...chosen(page, 'Cc')]).toContain('tom@example.net')
})

test('an answer whose place was never in sight opens in a window', async () => {
  const page = await mail({ open })
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  expect(page.find('DockWindow', 'Re: Boat keys')).toBeTruthy()
  expect(chosen(page, 'To')).toEqual(['lena@example.com'])
})

test('a window stays while the person is in another app, and leads back to where they were', async () => {
  const page = await mail({ compose: 'lena@example.com', place: 'starred' })
  expect(page.find('DockWindow').props.keep).toEqual({ to: '/?in=starred' })
})

test('the row with Send is the last thing in the window and ends with the bin', async () => {
  const page = await mail({ compose: 'lena@example.com' })
  const foot = page.all('Row').find((one) => one.children.includes(page.find('Button', 'Send').id))
  expect(page.find('DockWindow').children.at(-1)).toBe(foot?.id)
  expect(foot?.children.at(-1)).toBe(page.find('IconButton', 'Discard draft').id)
})

test('one press opens both kinds of copies, and that alone is nothing to save', async () => {
  const page = await mail({ compose: 'lena@example.com' })
  await page.press(page.find('Button', 'Cc/Bcc'))
  expect(page.find('PeopleField', 'Cc').props.autoFocus).toBe(true)
  expect(page.find('PeopleField', 'Bcc').props.autoFocus).toBeFalsy()
  expect(page.all('Button').some((one) => one.children.includes('Cc/Bcc'))).toBe(false)
  expect(page.find('DockWindow').props.unsaved).toBe(false)
})

test('writing without a subject or a forgotten file asks first', async () => {
  const page = await mail({ compose: 'lena@example.com' }, (visit): Reply => (visit.path === '/send' ? { value: { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false } } : visit.path === '/drafts' ? { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } } : {}))
  await page.fire(page.find('RichText', 'Message'), 'change', doc('The list is attached.'))
  await page.press(page.find('Button', 'Send'))
  expect(page.find('Dialog', 'Did you forget the attachment?')).toBeTruthy()
  await page.fire(page.find('Dialog', 'Did you forget the attachment?'), 'confirm', null)
  expect(found(page.visits, '/send')).toHaveLength(1)
  expect(page.all('Toast').at(-1)?.props).toMatchObject({ action: 'Undo' })
  expect(page.all('Button').some((one) => one.children.includes('Undo'))).toBe(false)
})

test('a long time to call back goes on above the list when the toast is over', async () => {
  holdClock()
  const page = await compose((visit) => (visit.path === '/send' ? { value: { ...gone.value, undo_seconds: 30 } } : {}))
  await page.fire(page.find('RichText', 'Message'), 'change', doc('Rope'))
  await page.press(page.find('Button', 'Send'))
  await page.fire(page.find('Dialog', 'Send without a subject?'), 'confirm', null)
  expect(page.all('Button').some((one) => one.children.includes('Undo'))).toBe(false)
  await vi.advanceTimersByTimeAsync(9500)
  await vi.waitFor(() => expect(page.find('Button', 'Undo')).toBeTruthy())
})

const compose = (answer: (visit: Visit) => Reply) => mail({ compose: 'lena@example.com' }, answer)
const gone = { value: { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false } }

test('sending works while a save is running, and takes the saved draft along', async () => {
  holdClock()
  let pressed: Promise<unknown> | null = null
  const page = await compose((visit) => {
    if (visit.path === '/send') return gone
    if (visit.path !== '/drafts') return {}
    const send = page.find('Button', 'Send')
    pressed ??= page.press(send)
    return { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }
  })
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six?'))
  await vi.advanceTimersByTimeAsync(4000)
  await pressed
  expect(found(page.visits, '/send')).toHaveLength(1)
  expect(found(page.visits, '/drafts')).toHaveLength(1)
  expect(found(page.visits, '/send')[0]).toMatchObject({ data: { draft: '3', subject: 'Rowing' } })
  expect(page.all('DockWindow')).toHaveLength(0)
})

test('a message that could not be sent is back in the window', async () => {
  holdClock()
  const page = await compose((visit) => (visit.path === '/send' ? { errors: { call: 'No way out' } } : { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.press(page.find('Button', 'Send'))
  expect(page.find('TextField', 'Subject').props.value).toBe('Rowing')
  expect(page.find('Toast').props.message).toBe('No way out')
})

test('closing keeps the window when the draft could not be saved', async () => {
  const page = await compose((visit) => (visit.path === '/drafts' ? { errors: { call: 'No room left' } } : {}))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('DockWindow'), 'close', null)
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

test('people are suggested, and what is no address is said before sending', async () => {
  const page = await mail({ compose: 'new' }, (visit) => (visit.path.startsWith('/suggest') ? { value: [lena] } : { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.press(page.find('Button', 'Send'))
  expect(page.find('PeopleField', 'To').props.error).toBe('Add at least one recipient.')
  await page.fire(page.find('PeopleField', 'To'), 'search', 'len')
  const { found: offered } = page.find('PeopleField', 'To').props
  expect(offered).toEqual({ query: 'len', people: [{ id: 'lena@example.com', title: 'Lena Park', description: 'lena@example.com' }] })
  const typed = { id: 'tom', title: 'tom', typed: true }
  await page.fire(page.find('PeopleField', 'To'), 'change', [...(offered?.people ?? []), typed])
  expect(page.find('PeopleField', 'To').props.value).toMatchObject([{ title: 'Lena Park' }, { title: 'tom', invalid: true }])
  await page.press(page.find('Button', 'Send'))
  expect(page.find('PeopleField', 'To').props.error).toBe('“tom” is not an email address.')
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: 'x', title: 'Tom Fischer <tom@example.net>', typed: true }])
  expect(page.find('PeopleField', 'To').props.value).toEqual([{ id: 'tom@example.net', title: 'Tom Fischer', description: 'tom@example.net' }])
  expect(page.find('PeopleField', 'To').props.error).toBeUndefined()
})

test('an answer that failed while the next one is written is kept, and said', async () => {
  let isNext = false
  const answer = { type: 'answer', data: '' }
  const page = await mail({ open }, (visit) => {
    if (visit.path === '/drafts') return { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }
    if (visit.path !== '/send') return {}
    if (!isNext) void page.fire(page.find('Surface', 'Lena Park'), 'message', answer)
    isNext = true
    return { errors: { call: 'No way out' } }
  })
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.fire(page.find('Surface', 'Lena Park'), 'message', answer)
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six.'))
  void page.press(page.find('Button', 'Send'))
  await vi.waitFor(() => expect(page.find('Toast').props.message).toBe('“Re: Boat keys” was not sent. It is in the drafts.'), 2000)
  expect(JSON.stringify(found(page.visits, '/drafts')[0]?.data)).toContain('At six.')
  expect(JSON.stringify(page.find('RichText', 'Message').props.value)).not.toContain('At six.')
})

test('two messages are written side by side, and one key never sends the wrong one', async () => {
  const page = await compose((visit) => (visit.path === '/send' ? gone : { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'c' })
  expect(page.all('DockWindow').map((one) => one.props.title).sort()).toEqual(['New message', 'Rowing'])
  const [key] = page.all('Hotkey').filter((one) => one.props.keys === 'mod+enter')
  if (key) await page.press(key)
  expect(found(page.visits, '/send')).toHaveLength(0)
  expect(page.find('Toast').props.message).toContain('Several messages are open')
  await page.fire(page.find('DockWindow', 'New message'), 'close', null)
  await page.press(page.find('Hotkey', 'Send'))
  expect(found(page.visits, '/send')[0]).toMatchObject({ data: { subject: 'Rowing' } })
  expect(page.all('DockWindow')).toHaveLength(0)
})

test('what is being written stays while the person walks on', async () => {
  holdClock()
  const setup = { view: 'Mail', data: { frame, place: 'sent', query: '', searched: [], marked: NOTHING, unread: false, tabs: [], list, open: null, gone: false, compose: '' } }
  const page = await mail({ open }, (visit) => (visit.path === '/?in=sent' ? (setup as Reply) : { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'answer', data: '' })
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six.'))
  await page.go('/?in=sent')
  expect(JSON.stringify(page.find('RichText', 'Message').props.value)).toContain('At six.')
  expect(page.find('DockWindow').props).toMatchObject({ title: 'Re: Boat keys', unsaved: true })
})

test('letters beside the text do nothing to the mails while a window is open', async () => {
  const letters = (page: Awaited<ReturnType<typeof mail>>) => page.all('Hotkey').map((one) => one.props.keys)
  const page = await mail()
  expect(letters(page)).toContain('e')
  await page.press(page.find('Hotkey', 'Write'))
  expect(letters(page)).toEqual(['mod+enter'])
  await page.fire(page.find('DockWindow'), 'size', 'small')
  expect(letters(page)).toContain('e')
  await page.fire(page.find('DockWindow'), 'size', 'normal')
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'lead', data: '' })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'e' })
  expect(found(page.visits, '/do')).toHaveLength(1)
})

test('an answer goes to the last message that arrived, not to one that is still leaving', async () => {
  const leaving = { ...message, id: 'm6', from: ada, mine: true, leaving: true }
  const page = await mail({ open: { ...open, messages: [message, leaving] } }, () => ({ value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.press(page.find('Hotkey', 'Forward'))
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: 'tom@example.net', title: 'Tom Fischer', description: 'tom@example.net' }])
  await page.press(page.find('Button', 'Send'))
  expect(found(page.visits, '/send')[0]).toMatchObject({ data: { quote: { message: 'm5', forward: true } } })
  const only = await mail({ open: { ...open, messages: [leaving] } })
  await only.press(only.find('Hotkey', 'Forward'))
  expect(only.all('DockWindow')).toHaveLength(0)
  expect(only.find('Toast').props.message).toContain('once it is sent')
})

const draft = { draft: '9', from: 'ada@example.org', to: [lena], cc: [], bcc: [], subject: 'Rowing', body: doc('At six.'), files: [], signature: 0, quote: { message: '', answers: '', forward: false } }

test('a draft that is already open comes to the front instead of opening twice', async () => {
  const page = await mail({ place: 'drafts', list: { ...list, rows: list.rows.map((one) => ({ ...one, message: '9' })) } }, (visit) => (visit.path === '/drafts/9' ? { value: draft } : {}))
  const press = () => page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'o' })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'lead', data: '' })
  await press()
  expect(page.find('DockWindow').props.title).toBe('Rowing')
  await page.fire(page.find('DockWindow'), 'size', 'small')
  await press()
  expect(page.all('DockWindow').map((one) => one.props.size)).toEqual(['normal'])
})

test('what is typed without a pause is saved while typing goes on', async () => {
  const page = await mail({ compose: 'new' }, () => ({ value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  const until = Date.now() + 2600
  while (Date.now() < until) {
    await page.fire(page.find('RichText', 'Message'), 'change', doc(`At six ${Date.now()}`))
    await new Promise((resolve) => setTimeout(resolve, 100))
  }
  expect(found(page.visits, '/drafts').length).toBeGreaterThan(0)
  await vi.waitFor(() => expect(page.find('DockWindow').props.unsaved).toBe(false), 2000)
})

test('a half written recipient never keeps the rest from being saved', async () => {
  const page = await mail({ compose: 'new' }, () => ({ value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  const half = { id: 'halfname', title: 'halfname', typed: true }
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: 'lena@example.com', title: 'Lena Park', description: 'lena@example.com' }, half])
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six.'))
  await page.fire(page.find('DockWindow'), 'close', null)
  expect(found(page.visits, '/drafts')[0]).toMatchObject({ data: { to: [{ address: 'lena@example.com' }] } })
  expect((found(page.visits, '/drafts')[0]?.data as { to: object[] }).to).toHaveLength(1)
  expect(page.find('Toast').props.message).toContain('without “halfname”')
})

test('closing names the half written recipient when the draft saved itself before', async () => {
  const page = await mail({ compose: 'new' }, () => ({ value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: 'halfname', title: 'halfname', typed: true }])
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six.'))
  await vi.waitFor(() => expect(page.find('DockWindow').props.unsaved).toBe(false), 3000)
  await page.fire(page.find('DockWindow'), 'close', null)
  expect(page.find('Toast').props.message).toContain('without “halfname”')
})

test('a draft with nothing but a hidden copy is kept', async () => {
  holdClock()
  const page = await mail({ compose: 'new' }, () => ({ value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }))
  await page.press(page.find('Button', 'Cc/Bcc'))
  await page.fire(page.find('PeopleField', 'Bcc'), 'change', [{ id: 'lena@example.com', title: 'Lena Park', description: 'lena@example.com' }])
  await page.fire(page.find('DockWindow'), 'close', null)
  expect(found(page.visits, '/drafts')).toHaveLength(1)
})

test('a draft written on in two windows is told to be two drafts now', async () => {
  const page = await mail({ compose: 'new' }, () => ({ value: { draft: '3', line: 'l', files: [], split: true, lost: ['plan.pdf'] } }))
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At six.'))
  await vi.waitFor(() => expect(page.find('Toast').props.message).toContain('a draft of its own, without plan.pdf'), 3000)
  await page.fire(page.find('RichText', 'Message'), 'change', doc('At seven.'))
  await vi.waitFor(() => expect(found(page.visits, '/drafts').at(-1)).toMatchObject({ data: { draft: '3', line: 'l' } }), 3000)
})

test('a draft that is refused is not sent again every second', async () => {
  let tries = 0
  const page = await compose((visit) => {
    if (visit.path !== '/drafts') return {}
    tries += 1
    return { errors: { call: 'No' } }
  })
  await page.fire(page.find('RichText', 'Message'), 'change', doc('Rope'))
  await vi.waitFor(() => expect(tries).toBe(1), 2000)
  await new Promise((done) => setTimeout(done, 2500))
  expect(tries).toBe(1)
  await vi.waitFor(() => expect(tries).toBe(2), 4000)
}, 10000)

test('after a reload the open drafts are back where they were', async () => {
  const saved = { draft: '9', line: 'l', files: [], split: false, lost: [] }
  const answer = (visit: Visit): Reply => (visit.path === '/drafts' ? { value: saved } : visit.path === '/drafts/8?line=l' ? { value: draft } : {})
  const page = await mail({ compose: 'lena@example.com' }, answer)
  await page.fire(page.find('RichText', 'Message'), 'change', doc('First half'))
  await vi.waitFor(() => expect(found(page.visits, '/drafts')).toHaveLength(1), 3000)
  const again = await mail({ compose: 'lena@example.com' }, answer, 'en', { 'windows.drafts': '8.l' })
  await vi.waitFor(() => expect(again.all('DockWindow').map((one) => one.props.title)).toEqual([draft.subject]))
})
