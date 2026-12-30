import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData } from './shared/types.ts'

const frame: FrameData = { books: [{ id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner', owner: 'Anna', usual: true, count: 2, shares: [] }], labels: [], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const circle = { people: [{ contact: null, name: 'Berg, Tom', address: 'tom@example.com', count: 3, last: '2026-01-01T00:00:00Z', suits: null, photo: false }] }

const written = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.filter((visit) => visit.method !== 'get')

test('who one writes to has a place only once there is somebody', async () => {
  const names = async (has_written: boolean) => (await openPage({ view: 'Merge', data: JSON.parse(JSON.stringify({ frame: { ...frame, has_written }, suggestions: { groups: [], total: 0, page: 0, pages: 0, dismissed: false } })) })).all('NavItem').map((one) => one.props.label)
  expect(await names(true)).toEqual(expect.arrayContaining(['Frequently contacted', 'Other contacts']))
  const without = await names(false)
  expect(without).toContain('Starred')
  expect(without).not.toContain('Frequently contacted')
  expect(without).not.toContain('Other contacts')
})

test('other contacts are saved with name and address', async () => {
  const page = await openPage({ view: 'Others', data: JSON.parse(JSON.stringify({ frame, circle })) })
  await page.fire(page.find('Table', 'Other contacts'), 'action', { row: 'tom@example.com', action: 'save' })
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/many', data: { text: 'Berg  Tom <tom@example.com>' } })
})

test('who has written to nobody yet reads what will stand here', async () => {
  const page = await openPage({ view: 'Often', data: JSON.parse(JSON.stringify({ frame, circle: { people: [] } })) })
  expect(page.find('Empty', 'Nobody here yet')).toBeTruthy()
})

test('an address that suits a saved contact is added there with one click', async () => {
  const suited = { ...circle.people[0], suits: { id: 1, name: 'Tom Berg' } }
  const page = await openPage({ view: 'Others', data: JSON.parse(JSON.stringify({ frame, circle: { people: [suited] } })) })
  expect(page.all('Table')).toHaveLength(0)
  await page.fire(page.find('ListItem', 'Tom Berg'), 'action', 'add')
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/details', data: { id: 1, address: 'tom@example.com' } })
})

test('a suggestion with two names warns, and all at once leaves it out', async () => {
  const member = (id: number, name: string) => ({ id, name, email: 'bob@example.org', phone: '', company: '', book: 'Contacts', photo: false, fields: NOTHING })
  const group = (sure: boolean) => ({ sure, reason: 'e', shared: 'bob@example.org', members: [member(1, 'Bob Smith'), member(2, 'Robert Smith')], result: NOTHING })
  const open = (sure: number) => openPage({ view: 'Merge', data: JSON.parse(JSON.stringify({ frame, suggestions: { groups: [group(true), group(false)], total: 3, sure, page: 0, pages: 1, dismissed: false } })) })
  const buttons = (page: Awaited<ReturnType<typeof open>>) => page.all('Button').map((one) => one.children.join(''))
  const sorted = (page: Awaited<ReturnType<typeof open>>) => page.all('ListItem').sort((one, other) => String(other.props.description).localeCompare(String(one.props.description)))
  const page = await open(2)
  const rows = sorted(page).map((row) => row.props)
  expect(rows).toMatchObject([
    { title: 'Bob Smith, Robert Smith', description: 'Same email: bob@example.org', actions: [{ id: 'merge', text: 'Merge' }, { id: 'not', label: 'Not the same person' }] },
    { title: 'Bob Smith, Robert Smith', description: 'Names differ · Same email: bob@example.org' },
  ])
  expect(page.all('Callout')).toHaveLength(0)
  await page.press(sorted(page)[1]!)
  expect(page.all('Callout')).toHaveLength(1)
  expect(buttons(page)).toContain('Compare')
  const [first] = sorted(page)
  await page.fire(first!, 'action', 'not')
  expect(written(page).at(-1)).toMatchObject({ path: '/merge/dismiss', data: { ids: [1, 2] } })
  await page.fire(first!, 'action', 'merge')
  expect(written(page).at(-1)).toMatchObject({ path: '/merge', data: { ids: [1, 2] } })
  expect(buttons(page)).toContain('Merge all 2')
  expect(buttons(await open(1)).filter((label) => label.startsWith('Merge all'))).toEqual([])
})

test('an opened pair says on a phone in full why both are suggested', async () => {
  const member = (id: number, name: string) => ({ id, name, email: '', phone: '', company: '', book: 'Contacts', photo: false, fields: NOTHING })
  const group = { sure: false, reason: 'e', shared: 'a.whole.family@example.org', members: [member(1, 'Bob Smith'), member(2, 'Ann Smith')], result: NOTHING }
  const page = await openPage({ view: 'Merge', narrow: true, data: JSON.parse(JSON.stringify({ frame, suggestions: { groups: [group], total: 1, sure: 0, page: 0, pages: 1, dismissed: false } })) })
  await page.press(page.find('ListItem'))
  expect(page.all('Text').map((one) => one.children.join(''))).toContain('Same email: a.whole.family@example.org')
})

const anna = { id: '7', name: 'Anna Berg', account: 'anna' }

test('the directory lists people of the cloud and searches among them', async () => {
  const page = await openPage({ view: 'Directory', data: JSON.parse(JSON.stringify({ frame, q: '', people: [anna] })) })
  expect(page.find('ListItem', 'Anna Berg').props).toMatchObject({ description: 'anna', to: '/directory/7' })
  await page.fire(page.find('Page'), 'searchchange', 'ber')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/directory?q=ber' })
})

const cardOf = (changes: object) => openPage({ view: 'DirectoryCard', data: JSON.parse(JSON.stringify({ frame, card: { colleague: anna, time_zone: 'Asia/Tokyo', saved: [], books: [], is_me: false, ...changes } })) })

test('the card of a colleague offers the contact, or to make one with the name', async () => {
  const fresh = await cardOf({ books: [{ id: 'b9', name: 'Crew', is_theirs: true }] })
  expect(fresh.find('Property', 'User name').props.copy).toBe('anna')
  expect(fresh.find('Property', 'Local time')).toBeTruthy()
  expect(fresh.find('Button', 'Add to contacts').props.to).toBe('/new?name=Anna%20Berg')
  expect(fresh.find('ListItem', 'Crew').props).toMatchObject({ description: 'Anna Berg shares it with you', to: '/?book=b9' })
  const saved = await cardOf({ saved: [{ id: 4, name: 'Anna Berg' }] })
  expect(saved.find('Button', 'Open contact').props.to).toBe('/c/4')
  const mine = await cardOf({ is_me: true })
  expect(() => mine.find('Button', 'Add to contacts')).toThrow()
})
