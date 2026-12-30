import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type Event, type Fields, type FrameData, type Member } from './shared/types.ts'

const endless = 'n'.repeat(24_000)
const long = Array.from({ length: 2000 }, (_, at) => String.fromCodePoint(0x4e00 + at)).join('')
const other = `ß${long}`
const at = '2026-01-01T00:00:00Z'

const filled = (value: string): Fields => {
  const entries = [{ label: value, value }, { label: 'whatsapp', value }]
  const names = Object.keys(NOTHING) as (keyof Fields)[]
  const texts = Object.fromEntries(names.filter((name) => typeof NOTHING[name] === 'string').map((name) => [name, value]))
  const address = { label: value, street: value, extended: value, city: value, region: value, code: value, country: value }
  const lists = { emails: entries, phones: [{ label: 'mobile', value: '1'.repeat(2000) }, ...entries], sites: [{ label: value, value: `https://example.com/${value}` }], chats: entries, relations: entries, custom: entries }
  return { ...NOTHING, ...texts, ...lists, notes: long.repeat(8), birthday: '1990-01-02', dates: [{ label: value, value: '2020-01-02' }], addresses: [address], labels: [value, 'Choir'] }
}

const book = { id: 'b1', name: long.slice(0, 100), description: long.slice(0, 500), colour: '#427bfa', role: 'owner' as const, owner: long.slice(0, 200), usual: true, count: 2, shares: [{ id: 's', kind: 'user' as const, party: '2', name: long.slice(0, 200), role: 'edit' as const }] }
const undo = { step: 's1', action: 'removed', count: 1, name: long }
const frame: FrameData = { books: [book, { ...book, id: 'b2', role: 'edit' }], labels: [{ name: long.slice(0, 100), count: 1 }], prefs: { sort: 'first', columns: ['email', 'phone', 'company', 'labels', 'city', 'birthday'] }, total: 2, undo, has_written: true }
const person = { id: 1, version: 'v1', book: 'b1', book_name: long.slice(0, 100), can_write: true, fields: filled(long), photo: true, updated_at: at, reference: '/person?book=b1&uid=u1', damaged: true, hidden: true }
const row = { id: 1, name: long, company: long, job: long, email: long, phone: '1'.repeat(2000), city: long, labels: [long, long], starred: false, book: 'b1', birthday: '--01-02', photo: true }
const member = (id: number, value: string): Member => ({ id, name: value, email: value, phone: value, company: value, book: long.slice(0, 100), fields: filled(value), photo: true })
const group = { reason: 'email', shared: long, members: [member(1, long), member(2, other)], result: filled(long) }
const event: Event = { id: 1, card: 1, name: long, kind: 'removed', action: 'removed', who: long.slice(0, 200), mine: false, at, book: long.slice(0, 100), restorable: true }
const deed = { ...event, step: 's1', count: 1, undone: false, writable: true }
const pages = { page: 0, pages: 1, total: 1 }
const mailed = { contact: 1, name: long, address: long.slice(0, 254), count: 2, last: at, suits: null, photo: true }

const views: [string, object][] = [
  ['People', { colleagues: [{ id: '1', name: long, account: long }], query: { q: long, label: '', book: '', view: '', page: 0 }, found: { rows: [row], total: 1, page: 0, pages: 1, letters: [{ letter: '一', page: 0 }, { letter: '丁', page: 0 }] } }],
  ['People', { colleagues: [{ id: '1', name: long, account: long }], query: { q: long, label: '', book: '', view: '', page: 0 }, found: { rows: [], total: 0, page: 0, pages: 0, letters: [] } }],
  ['Person', { person }],
  ['Person', { person: { ...person, fields: { ...NOTHING, name: endless, notes: endless } } }],
  ['EditPerson', { person: { ...person, fields: { ...NOTHING, name: endless, notes: endless } }, label: '', book: '', name: '', picture: '' }],
  ['EditPerson', { person, label: '', book: '', name: '', picture: '' }],
  ['Merge', { suggestions: { groups: [group], ...pages, dismissed: false } }],
  ['MergeChosen', { group }],
  ['History', { deeds: { rows: [deed], ...pages } }],
  ['Bin', { events: { rows: [event], ...pages } }],
  ['Often', { circle: { people: [mailed] } }],
  ['Others', { circle: { people: [mailed, { ...mailed, address: other.slice(0, 254), suits: { id: 1, name: long } }] } }],
  ['AddressBooks', {}],
]

test.each(views)('%s stands however long the values are', async (view, data) => {
  const page = await openPage({ view, data: JSON.parse(JSON.stringify({ frame, ...data })), visit: () => ({ value: [] }) })
  expect(page.all('Page')).toHaveLength(1)
  if (view === 'Person') {
    await page.fire(page.find('Menu', 'More actions'), 'choose', 'delete')
    expect(page.all('Page')).toHaveLength(1)
  }
})

test('a label too long for this app stays on the contact when others are chosen', async () => {
  const page = await openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person, label: '', book: '', name: '', picture: '' })), visit: () => ({ value: null }) })
  expect(page.find('MultiSelectField', 'Labels').props.values).toEqual(['Choir'])
  await page.fire(page.find('MultiSelectField', 'Labels'), 'change', [])
  await page.press(page.find('Button', 'Save'))
  expect(page.visits.find((visit) => visit.method === 'put')).toMatchObject({ data: { patch: { labels: [long] } } })
})

test('five hundred values of a kind stand in the form in parts and are all kept', async () => {
  const many = Array.from({ length: 499 }, (_, at) => ({ label: 'home', value: `v${at}@example.com` }))
  const phones = many.map((_, at) => ({ label: 'mobile', value: `+49155500${at}` }))
  const held = { ...person, fields: { ...NOTHING, name: 'Vera Vielfach', emails: many, phones, dates: many.map(() => ({ label: 'other', value: '2020-01-02' })), addresses: many.map(() => ({ ...filled('x').addresses[0], label: 'home' })) } }
  const page = await openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person: held, label: '', book: '', name: '', picture: '' })), visit: () => ({ value: null }) })
  const mails = () => page.all('TextField').filter((one) => one.props.label === 'Email').map((one) => one.props.value)
  expect(mails().sort()).toEqual(many.slice(0, 50).map((one) => one.value).sort())
  await page.press(page.all('Button').filter((one) => one.children.join('') === 'Next').at(-1)!)
  expect(mails().sort()).toEqual(many.slice(50, 100).map((one) => one.value).sort())
  await page.press(page.find('Button', '+ Email'))
  expect(mails()).toContain('')
  await page.fire(page.all('TextField').find((one) => one.props.label === 'Email' && one.props.value === '')!, 'change', 'new@example.com')
  await page.press(page.find('Button', 'Save'))
  const sent = page.visits.find((visit) => visit.method === 'put')?.data as unknown as { patch: { emails: unknown[] } }
  expect(sent.patch.emails).toHaveLength(500)
  expect(Object.keys(sent.patch)).toEqual(['emails'])
}, 30_000)

test('a number without digits is no link', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: { ...person, fields: { ...NOTHING, name: 'Ida', phones: [{ label: 'mobile', value: 'call me' }] } } })), visit: () => ({ value: [] }) })
  expect(page.all('ListItem').map((one) => one.props.to)).toEqual([undefined])
  expect(page.all('Button').map((one) => one.props.to).filter(Boolean)).toEqual([])
})
