import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData } from './shared/types.ts'

const frame: FrameData = { books: [{ id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner', owner: 'Anna', usual: true, count: 2, shares: [] }], labels: [], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const fields = { ...NOTHING, name: 'Ida Lund', given: 'Ida', family: 'Lund', emails: [{ label: 'work', value: 'ida@example.com' }] }
const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }
const told = (page: Awaited<ReturnType<typeof openPage>>) => JSON.stringify(['Toast', 'Callout', 'Banner', 'Form', 'Text'].flatMap((type) => page.all(type as 'Text')))
const written = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.filter((visit) => visit.method !== 'get')

test('a note two people changed keeps my words, shows theirs and asks', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person })), visit: (visit) => (visit.method === 'put' ? { errors: { conflict: 'notes' } } : {}) })
  await page.press(page.find('Button', '+ Notes'))
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'mine')
  expect(told(page)).toContain('Somebody else changed this contact')
  expect(page.find('TextField', 'Notes').props.value).toBe('mine')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/c/1' })
})

test('a book is shared with who is suggested, never with a typed name', async () => {
  const page = await openPage({ view: 'AddressBooks', data: { frame }, visit: () => ({ value: [{ kind: 'user', id: '7', name: 'Mira Holm' }] }) })
  await page.press(page.find('Button', 'Share'))
  await page.fire(page.find('PeopleField', 'Add a person or group'), 'search', 'mir')
  const field = page.find('PeopleField', 'Add a person or group')
  expect(field.props.found).toEqual({ query: 'mir', people: [{ id: 'user:7', title: 'Mira Holm', description: 'Person' }] })
  await page.fire(field, 'change', [{ id: 'mir', title: 'mir', typed: true, invalid: true }])
  expect(written(page)).toHaveLength(0)
  await page.fire(field, 'change', [{ id: 'user:7', title: 'Mira Holm' }])
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/books/b1/shares', data: { kind: 'user', party: '7', role: 'view' } })
})

test('a contact that is gone says so and leads back', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: null })) })
  expect(page.find('Empty', 'This contact is not here any more').props.body).toContain('deleted')
  await page.press(page.find('Button', 'Back to the contacts'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/' })
})

test('a note begun before somebody else wrote is never saved over theirs', async () => {
  const data = (notes: string) => JSON.parse(JSON.stringify({ frame, person: { ...person, fields: { ...fields, notes } } }))
  const page = await openPage({ view: 'Person', data: data(''), visit: ({ method }) => (method === 'get' ? { data: data('theirs') } : {}) })
  const saved = () => written(page).filter((visit) => visit.path === '/c/1')
  await page.press(page.find('Button', '+ Notes'))
  await page.press(page.find('IconButton', 'Star'))
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'mine')
  expect(saved()).toHaveLength(0)
  expect(told(page)).toContain('Somebody else changed this contact')
  await page.press(page.find('Button', 'Save my version'))
  expect(saved().at(-1)?.data).toMatchObject({ patch: { notes: 'mine' } })
})

test('a note that was begun is there again after the page was loaded anew, on its own contact only', async () => {
  const note = JSON.stringify({ person: 1, before: '', text: 'Plays the vio' })
  const at = (id: number, notes = '') => openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: { ...person, id, fields: { ...fields, notes } } })), remembered: { note } })
  const page = await at(1)
  expect(page.find('TextField', 'Notes').props.value).toBe('Plays the vio')
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'Plays the viola')
  expect(written(page).at(-1)).toMatchObject({ method: 'put', path: '/c/1', data: { patch: { notes: 'Plays the viola' } } })
  expect((await at(2)).all('TextField')).toHaveLength(0)
  expect(told(await at(1, 'theirs'))).toContain('Somebody else changed this contact')
})

test('a visit that did not arrive says so in words, never with its code', async () => {
  for (const [code, words] of [['failed 0', 'No connection. Try again.'], ['failed 500', 'That did not work. Please try again.']] as const) {
    const visit = ({ method }: { method: string }) => (method === 'get' ? {} : { errors: { visit: code } })
    const exchange = await openPage({ view: 'Exchange', data: JSON.parse(JSON.stringify({ frame, label: '', book: '' })), visit })
    await exchange.fire(exchange.find('Form', 'Export'), 'submit', null)
    expect(told(exchange)).toContain(words)
    await exchange.fire(exchange.find('Form', 'Import'), 'submit', null)
    expect(exchange.find('Form', 'Import').props.error).toBe(words)
    const books = await openPage({ view: 'AddressBooks', data: JSON.parse(JSON.stringify({ frame })), visit })
    await books.press(books.find('Button', 'New address book'))
    await books.fire(books.find('Form', 'New address book'), 'submit', null)
    expect(books.find('Form', 'New address book').props.error).toBe(words)
    expect(told(exchange) + told(books)).not.toContain(code)
  }
})
