import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { addressTitle, domainTitle } from './shared/format.ts'
import { body, frame, mail, message, open, row } from './testkit.ts'

type Page = Awaited<ReturnType<typeof mail>>
const LONG = 'W'.repeat(5000)
const stranger = { name: LONG, address: `${LONG}@example.com` }
const crowd = Array.from({ length: 3000 }, (_, at) => ({ name: LONG.slice(0, 600), address: `${at}@example.com` }))
const file = { index: 0, name: `${LONG}.txt`, media_type: `text/${LONG}`, size: 9, picture: false, inside: false, ready: true, readable: true, key: 'm5-0' }
const leave = { link: `https://example.com/${LONG}`, at_once: true, state: '' }
const origin = { from: `${LONG}.example`, mailed: LONG, signed: LONG, open: true, forged: false }
const event = { title: LONG, place: LONG, organizer: LONG, address: stranger.address, start: '2026-12-29T08:00:00Z', end: '2026-12-29T09:00:00Z', whole_day: false, repeats: true, is_guest: true, answer: '', called_off: false, outdated: false, clashes: [{ title: LONG, start: '2026-12-29T08:00:00Z', end: '2026-12-29T09:00:00Z' }] }
const letter = { ...message, from: stranger, to: crowd, cc: crowd, preview: LONG, files: true, body: { ...body, files: Array.from({ length: 300 }, (_, at) => ({ ...file, index: at, key: `m5-${at}` })), bcc: crowd, reply_to: crowd, unsubscribe: leave, invitation: 0, origin } }
const talk = { ...open, subject: LONG, with_files: true, messages: [letter] }
const line = row('5', LONG, { people: [LONG, LONG], address: stranger.address, preview: LONG, files: true, tiles: [{ message: 'm5', index: 0, name: file.name }] })
const draft = { draft: '3', line: 'l', from: 'ada@example.org', to: crowd, cc: crowd, bcc: crowd, subject: LONG, body: { type: 'doc', content: [] }, quote: { message: '', forward: false, answers: '' }, files: [{ message: 'm5', index: 0, name: file.name, size: 9 }], talk: '5' }
const answers = (visit: Visit): Reply => {
  if (visit.path === '/peek') return { value: { text: 'Rope', cut: false } }
  if (visit.path.startsWith('/invitation')) return { value: { missing: false, event } }
  if (visit.path.startsWith('/suggest')) return { value: [stranger] }
  if (visit.path.startsWith('/more')) return { value: { rows: [line], next: null } }
  if (visit.method === 'get') return {}
  return { value: { draft: '3', line: 'l', files: [], split: false, lost: [], marks: [] } }
}
const opened = (changes: object = {}) => mail({ open: talk, list: { rows: [line], next: null }, ...changes }, answers)
const tell = (page: Page, name: string, type: string, data: string | object = '') => {
  const one = page.all('Surface').find((surface) => surface.props.name === name)
  if (!one) throw new Error(`no surface ${name}`)
  return page.fire(one, 'message', { type, data: data as never })
}
const menu = (page: Page, id: string) => {
  const one = page.all('Menu').find((some) => some.props.items.some((item) => item.id === id))
  if (!one) throw new Error(`no menu with ${id}`)
  return page.fire(one, 'choose', id)
}
const page = (view: string, data: object) => openPage({ view, data: JSON.parse(JSON.stringify(data)), visit: answers, locale: 'en' })

test.each<[string, () => Promise<unknown>]>([
  ['the list', () => mail({ list: { rows: [line], next: null } }, answers)],
  ['a message that did not arrive', () => mail({ frame: { ...frame, troubles: [{ id: 1, mailbox: 5, from: LONG, kind: 'unsent', subject: LONG, people: crowd.map((one) => one.name), reason: LONG }] } }, answers)],
  ['a conversation with an invitation', () => opened()],
  ['who it went to', async () => tell(await opened(), 'letters', 'facts')],
  ['leaving a newsletter', async () => tell(await opened(), 'letters', 'leave')],
  ['leaving by a broken address', async () => tell(await opened({ open: { ...talk, messages: [{ ...letter, body: { ...letter.body, unsubscribe: { ...leave, link: `mailto:%zz${LONG}` } } }] } }), 'letters', 'leave')],
  ['a sender who pretends', () => opened({ open: { ...talk, messages: [{ ...letter, body: { ...letter.body, origin: { ...origin, forged: true } } }] } })],
  ['a file', async () => {
    const found = await opened()
    await found.fire(found.find('Attachments'), 'open', 'm5-0')
    return found
  }],
  ['an answer', async () => tell(await opened(), 'letters', 'answer')],
  ['an answer to all', async () => menu(await opened(), 'all')],
  ['a mail passed on', async () => menu(await opened(), 'forward')],
  ['blocking the sender', async () => menu(await opened(), 'block')],
  ['a filter for the sender', async () => menu(await opened(), 'filter')],
  ['an address in the text', async () => tell(await opened(), 'mail', 'write', `mailto:${LONG}@example.com?subject=${LONG}`)],
  ['a draft', async () => tell(await mail({ place: 'drafts', list: { rows: [line], next: null } }, (visit) => (visit.path.startsWith('/drafts') ? { value: draft } : answers(visit))), 'list', 'open', '5')],
  ['what is suggested while searching', async () => {
    const found = await opened()
    await found.fire(found.find('Page'), 'searchchange', 'WW')
    await new Promise((done) => setTimeout(done, 400))
  }],
  ['the newsletters', async () => {
    const letters = [true, false].map((at_once, at) => ({ address: `${at}${stranger.address}`, name: LONG, link: leave.link, last_at: '2026-12-23T08:00:00Z', blocked: false, count: 4, at_once, left: '', ignored: false }))
    const absence = { enabled: false, subject: '', text: '', start: null, end: null, known: false }
    const settings = await page('Setup', { frame, tab: 'filters', filters: [], forwards: [], templates: [], imports: [], subscriptions: letters, absence })
    const ask = settings.all('Button').find((one) => !one.props.disabled && one.props.to === undefined)
    if (!ask) throw new Error('nothing to leave with')
    await settings.press(ask)
  }],
  ['the original', () => page('Original', { person: '1', subject: LONG, from: stranger, to: crowd, at: '2026-12-23T08:00:00Z', text: LONG, cut: false, file: 'original', checks: [], facts: [], message: 'm5', talk: '5' })],
])('the longest a sender can choose never stops %s', async (_, run) => {
  await expect(run()).resolves.not.toThrow()
})

test('a shortened address always keeps the domain, which decides who it is', () => {
  const trick = addressTitle(`support@bank.example.${LONG}@evil.example`, 60)
  expect(trick).toHaveLength(60)
  expect(trick).toMatch(/^support@bank\.example\.W+…@evil\.example$/)
  expect(addressTitle(`support@bank.example.${LONG}.evil.example`, 60)).toMatch(/^…@…W+\.evil\.example$/)
  expect(addressTitle(`bank.example.${LONG}.evil.example`, 60)).toMatch(/^…W+\.evil\.example$/)
  expect(domainTitle(`bank.example.${LONG}.evil.example`, 60)).toMatch(/^…W+\.evil\.example$/)
  expect(addressTitle('lena@example.com', 60)).toBe('lena@example.com')
})
