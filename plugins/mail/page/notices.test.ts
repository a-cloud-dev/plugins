import type { Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { frame, mail } from './testkit.ts'

const own = { id: null, address: '', name: '', trouble: '', copied: true, unread: 2 }
const far = { id: '5', address: 'ada@web.de', name: '', trouble: '', copied: true, unread: 7 }
const there = { ...frame, person: 'mailbox:5', mailboxes: [own, far], may_connect: true }
const texts = (page: Awaited<ReturnType<typeof mail>>) => page.all('Text').map((one) => one.children.join(''))
const words = (page: Awaited<ReturnType<typeof mail>>) => texts(page).join('\n')
const buttons = (page: Awaited<ReturnType<typeof mail>>) => page.all('Button').map((one) => one.children.join(''))
const paths = (visits: Visit[]) => visits.map(({ method, path }) => `${method} ${path}`)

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

test('more than one notice is one card that unfolds, the most urgent first', async () => {
  const troubles = [{ ...trouble, id: 9, kind: 'unsure' }, { ...trouble, id: 1, kind: 'unsent' }]
  const page = await mail({ frame: { ...there, mailboxes: [own, { ...far, trouble: 'refused' }], troubles, stuck: 3, away: true } })
  const titles = () => page.all('Callout').map((one) => one.props.title)
  const refused = 'ada@web.de no longer accepts the password. New mail does not arrive here.'
  expect(titles()).toEqual(['5 things need you'])
  expect(words(page)).toContain(refused)
  expect(words(page)).not.toContain('was not sent')
  expect(buttons(page)).not.toContain('Try again')
  await page.press(page.find('Button', 'Show them'))
  expect(titles()).toEqual(['5 things need you'])
  const list = page.all('Stack').find((one) => page.find('Callout').children.includes(one.id))
  const parts = (list?.children ?? []).map((id) => page.all('Stack').find((one) => one.id === id)).filter((one) => one !== undefined)
  const order = parts.map((part) => page.all('Text').find((one) => part.children[0] === one.id)?.children.join('').slice(0, 21))
  expect(order).toEqual([refused.slice(0, 21), '“Boat” was not sent f', 'We do not know whethe', '3 changes have not re', 'Your absence reply is'])
  await page.press(page.find('Button', 'Try again'))
  expect(paths(page.visits)).toContain('post /stuck?box=5')
  await page.press(page.find('Button', 'Show fewer'))
  expect(words(page)).not.toContain('was not sent')
})

test('changes that do not reach the provider are told and tried again', async () => {
  const page = await mail({ frame: { ...there, stuck: 3 } })
  expect(page.find('Callout').props.title).toBe('3 changes have not reached ada@web.de yet.')
  await page.press(page.find('Button', 'Try again'))
  expect(paths(page.visits)).toContain('post /stuck?box=5')
  await page.press(page.find('Button', 'Take back'))
  expect(paths(page.visits)).toContain('delete /stuck?box=5')
})

test('many changes on their way to the provider are told, a few are not', async () => {
  expect(words(await mail({ frame: { ...there, on_the_way: 19 } }))).not.toContain('on their way')
  expect(words(await mail({ frame: { ...there, on_the_way: 340 } }))).toContain('340 changes are on their way to ada@web.de. With many messages this takes a few minutes.')
  expect(words(await mail({ frame: { ...there, mailboxes: [own, { ...far, trouble: 'refused' }], on_the_way: 340 } }))).not.toContain('on their way')
})

test('an administrator hears that mail is no longer signed', async () => {
  const page = await mail({ frame: { ...frame, alarm: { unsigned: ['example.org'], silent: false, waiting: false } } })
  expect(page.find('Callout').props.title).toContain('Mail from example.org is no longer signed')
  await page.press(page.find('Button', 'Show the entry'))
  expect(page.visits.at(-1)?.path).toBe('/settings?tab=domains')
})

test('an administrator hears that the mail server is not running, and what to look for', async () => {
  const page = await mail({ frame: { ...frame, alarm: { unsigned: [], silent: true, waiting: false } } })
  expect(page.find('Callout').props.title).toContain('mail server of this app is not running')
  expect(words(page)).toContain('PLUGIN_TLS_CERT')
  expect((await mail({})).all('Callout')).toHaveLength(0)
})

test('an administrator hears that mail waits for its signature', async () => {
  const page = await mail({ frame: { ...frame, alarm: { unsigned: [], silent: false, waiting: true } } })
  expect(page.find('Callout').props.title).toContain('could not be signed')
  await page.press(page.find('Button', 'Show the entry'))
  expect(page.visits.at(-1)?.path).toBe('/settings?tab=domains')
})

test('a question without an answer is shown, opened and hidden with one press', async () => {
  const unanswered = [{ message: 'm9', talk: '9', subject: 'Boat keys', people: ['Lena Park'], at: '2026-12-23T08:00:00Z' }]
  const page = await mail({ unanswered })
  expect(page.find('Callout').props.title).toBe('No answer yet from Lena Park: “Boat keys”')
  await page.press(page.find('Button', 'Open'))
  expect(page.visits.at(-1)?.path).toContain('open=9')
  const other = await mail({ unanswered })
  await other.press(other.find('Button', 'Do not remind me'))
  expect(other.visits.find(({ path }) => path === '/unanswered')?.data).toEqual({ message: 'm9' })
})
