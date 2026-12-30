import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData } from './shared/types.ts'

const frame: FrameData = { books: [{ id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner', owner: 'Anna', usual: true, count: 2, shares: [] }], labels: [], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const form = () => openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person: null, label: '', book: '', name: '', picture: '' })) })
type Page = Awaited<ReturnType<typeof form>>
const focused = (page: Page) => page.all('TextField').filter((one) => one.props.autoFocus).map((one) => one.props.label)

test('a field one adds is ready to type in', async () => {
  const page = await form()
  expect(focused(page)).toEqual(['First name'])
  await page.fire(page.find('TextField', 'Email'), 'change', 'zora@example.com')
  await page.press(page.find('Button', '+ Email'))
  const emails = page.all('TextField').filter((one) => one.props.label === 'Email')
  expect(emails.map((one) => [one.props.value, one.props.autoFocus === true]).sort()).toEqual([['', true], ['zora@example.com', false]])
  await page.press(page.find('Button', '+ Address'))
  expect(focused(page)).toContain('Street and number')
})

test('a further field opens ready to type in, and the list to choose from stays closed', async () => {
  const page = await form()
  const choose = async (id: string) => {
    await page.press(page.find('Button', 'Add more fields'))
    await page.fire(page.all('CommandPicker')[0]!, 'choose', id)
    expect(page.all('CommandPicker')[0]?.props.open ?? false).toBe(false)
  }
  await choose('nickname')
  expect(focused(page)).toContain('Nickname')
  await choose('sites')
  expect(focused(page)).toContain('Website')
})

test('a button to remove says what it removes', async () => {
  const page = await form()
  await page.fire(page.find('TextField', 'Email'), 'change', 'zora@example.com')
  expect(page.all('IconButton').map((one) => one.props.label)).toEqual(expect.arrayContaining(['Remove: zora@example.com', 'Remove: Phone']))
})

test('a question before something is thrown away is a window with its own name', async () => {
  const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields: { ...NOTHING, name: 'What? Now', given: 'What?', family: 'Now' }, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person })) })
  await page.fire(page.find('Menu', 'More actions'), 'choose', 'delete')
  expect(page.all('Dialog').map((one) => [one.props.title, one.props.description])).toEqual([['Delete “What? Now”?', 'The contact stays in the bin for 30 days.']])
  await page.fire(page.find('Dialog'), 'close', null)
  expect(page.all('Dialog')).toHaveLength(0)
  expect(page.visits.filter((visit) => visit.method !== 'get')).toHaveLength(0)
})
