import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { moved } from './parts/Columns.tsx'
import { didText } from './parts/EventList.tsx'
import { waysTo } from './shared/ways.ts'
import { en } from './texts/en.ts'
import { inFields, mailToAll } from './shared/people.ts'
import { acted } from './shared/undo.ts'
import { NOTHING, type FrameData, type Row } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 2, shares: [] }
const frame: FrameData = { books: [book], labels: [{ name: 'Choir', count: 1 }], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const row = (id: number, name: string): Row => ({ id, name, company: '', job: '', email: `${id}@example.com`, phone: '', city: '', labels: [], starred: id === 1, book: 'b1', birthday: '', photo: false })
const query = { q: '', label: '', book: '', view: '', page: 0 }
const found = { rows: [row(1, 'Ida Lund'), row(2, 'Tom Berg')], total: 2, page: 0, pages: 1, letters: [] }
const fields = { ...NOTHING, name: 'Ida Lund', given: 'Ida', family: 'Lund', emails: [{ label: 'work', value: 'ida@example.com' }] }
const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }

const words = (page: Awaited<ReturnType<typeof openPage>>) => page.all('Text').flatMap((node) => node.children).join(' ')

const told = (page: Awaited<ReturnType<typeof openPage>>) => JSON.stringify(['Toast', 'Callout', 'Banner', 'Form', 'Text'].flatMap((type) => page.all(type as 'Text')))

const written = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.filter((visit) => visit.method !== 'get')

const people = (changes: object = {}, visit?: (visit: Visit) => Reply) => openPage({ view: 'People', data: JSON.parse(JSON.stringify({ frame, query, found, ...changes })), visit })
const edit = (changes: object = {}, visit?: (visit: Visit) => Reply) => openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person, label: '', book: '', name: '', ...changes })), visit })

test('the list shows names, starred people with a star, and columns', async () => {
  const page = await people()
  const table = page.find('Table', 'Contacts')
  expect(table.props.rows.map((one) => one.id)).toEqual(['1', '2'])
  expect(table.props.rows.map((one) => one.actions?.[0]?.pressed)).toEqual([true, false])
  expect(table.props.columns.map((column) => column.key)).toEqual(['name', 'email', 'phone'])
})

test('selected people are deleted after a question', async () => {
  const page = await people()
  await page.fire(page.find('Table', 'Contacts'), 'select', ['1', '2'])
  await page.fire(page.find('Menu', 'More actions'), 'choose', 'delete')
  await page.press(page.find('Button', 'Delete'))
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/delete', data: { ids: [1, 2] } })
})

test('an empty list helps to begin', async () => {
  const page = await people({ found: { ...found, rows: [], total: 0 } })
  expect(page.find('Empty', 'No contacts yet')).toBeTruthy()
})

test('who one writes to has a place only once there is somebody', async () => {
  const names = async (has_written: boolean) => (await people({ frame: { ...frame, has_written } })).all('NavItem').map((one) => one.props.label)
  expect(await names(true)).toEqual(expect.arrayContaining(['Frequently contacted', 'Other contacts']))
  const without = await names(false)
  expect(without).toContain('Starred')
  expect(without).not.toContain('Frequently contacted')
  expect(without).not.toContain('Other contacts')
})

test('editing sends only what changed, with the version that was read', async () => {
  const page = await edit()
  await page.fire(page.find('TextField', 'Job title'), 'change', 'Gardener')
  await page.press(page.find('Button', 'Save'))
  expect(page.visits[0]).toMatchObject({ method: 'put', path: '/c/1', data: { patch: { job: 'Gardener' }, version: 'v1', force: false } })
  expect(Object.keys((page.visits[0]?.data as { patch: object }).patch)).toEqual(['job'])
})

test('a change by somebody else is shown and can be overruled', async () => {
  let first = true
  const page = await edit({}, (visit) => {
    if (visit.method !== 'put' || !first) return {}
    first = false
    return { errors: { conflict: 'job' } }
  })
  await page.fire(page.find('TextField', 'Job title'), 'change', 'Gardener')
  await page.press(page.find('Button', 'Save'))
  expect(words(page)).toContain('You both changed: Job title.')
  await page.press(page.find('Button', 'Save my version'))
  expect(page.visits.filter((visit) => visit.method === 'put').at(-1)).toMatchObject({ data: { force: true } })
})

test('what was searched for becomes a name, an email or a number', async () => {
  const page = await edit({ person: null, name: 'Mira Holt' })
  expect(page.find('TextField', 'First name').props.value).toBe('Mira')
  const other = await edit({ person: null, name: 'mira@example.com' })
  expect(other.find('TextField', 'Email').props.value).toBe('mira@example.com')
})

test('an undo asks the server and stays on the page', async () => {
  acted()
  const undo = { step: 's1', action: 'deleted', count: 1, name: 'Ida Lund' }
  const page = await people({ frame: { ...frame, undo } }, (visit) => (visit.path === '/undo' ? { value: { restored: 1, skipped: 0 } } : {}))
  expect(words(page)).toContain('Deleted Ida Lund')
  await page.press(page.find('Button', 'Undo'))
  expect(page.visits.map((visit) => visit.path)).toEqual(['/undo', '/'])
})

test('changes of a device are named in the history, never by a raw key', () => {
  const t = (key: string) => en[key] ?? `raw ${key}`
  for (const kind of ['created', 'changed', 'removed']) expect(didText(t, { action: '', kind, count: 1, name: 'Ida Lund' })).toMatch(/^(Added|Changed|Deleted) Ida Lund$/)
})

test('the page of a person offers the ways to reach them', () => {
  const t = (key: string) => en[key] ?? key
  const full = { ...fields, phones: [{ label: 'fax', value: '030 1' }, { label: 'mobile', value: '+49 1555 01' }], addresses: [{ label: 'home', street: 'Sample Street 1', extended: '', city: 'Lunau', region: '', code: '12345', country: '' }] }
  expect(waysTo(t, full).map((way) => [way.label, way.href.split(/[:?]/)[0]])).toEqual([['Email', 'mailto'], ['Call', 'tel'], ['Message', 'sms'], ['Map', 'https']])
  expect(waysTo(t, NOTHING)).toEqual([])
})

test('notes open for writing only when asked, and labels stand under the name', async () => {
  const page = await openPage({ view: 'Person', data: { frame, person: { ...person, fields: { ...fields, labels: ['Choir'] } } } })
  expect(page.all('TextField')).toHaveLength(0)
  expect(page.find('TitleField').props.value).toBe('Ida Lund')
  expect(page.all('Tag').map((tag) => tag.props.label)).toEqual(['Choir'])
  await page.press(page.find('Button', '+ Notes'))
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'Plays the viola')
  expect(written(page).at(-1)).toMatchObject({ method: 'put', path: '/c/1', data: { patch: { notes: 'Plays the viola' } } })
})

test('a right this version does not know is shown and cannot be chosen', async () => {
  const shares = [{ id: 's1', kind: 'everyone', party: '', name: '', role: 'unknown' }]
  const page = await openPage({ view: 'AddressBooks', data: { frame: { ...frame, books: [{ ...book, shares }] } } })
  await page.press(page.find('Button', 'Share'))
  expect(words(page)).toContain('Everyone')
  expect(words(page)).toContain('Right this version does not know')
  expect(page.all('Select')).toHaveLength(0)
})

const circle = { people: [{ contact: null, name: 'Berg, Tom', address: 'tom@example.com', count: 3, last: '2026-01-01T00:00:00Z', suits: null, photo: false }] }

test('other contacts are saved with name and address', async () => {
  const page = await openPage({ view: 'Others', data: JSON.parse(JSON.stringify({ frame, circle })) })
  await page.fire(page.find('Table', 'Other contacts'), 'action', { row: 'tom@example.com', action: 'save' })
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/many', data: { text: 'Berg  Tom <tom@example.com>' } })
})

test('who has written to nobody yet reads what will stand here', async () => {
  const page = await openPage({ view: 'Often', data: JSON.parse(JSON.stringify({ frame, circle: { people: [] } })) })
  expect(page.find('Empty', 'Nobody here yet')).toBeTruthy()
})

test('a mail to many hides the addresses from each other and copies what is too long', () => {
  expect(mailToAll(['a@example.com', 'b+c@example.com'])).toBe('mailto:?bcc=a%40example.com,b%2Bc%40example.com')
  expect(mailToAll([])).toBeNull()
  const many = Array.from({ length: 3000 }, (_, at) => `person${at}@example.com`)
  expect(mailToAll(many)).toBeNull()
  expect(inFields(many).length).toBeGreaterThan(1)
  expect(inFields(many).join(', ').split(', ')).toEqual(many)
})

test('columns keep the order a person gives them', async () => {
  expect(moved(['email', 'phone', 'city'], ['city'], 'email')).toEqual(['city', 'email', 'phone'])
  expect(moved(['email', 'phone'], ['email'], null)).toEqual(['phone', 'email'])
  const page = await people({ frame: { ...frame, prefs: { sort: 'first', columns: ['phone', 'email'] } } })
  expect(page.find('Table', 'Contacts').props.columns.map((column) => column.key)).toEqual(['name', 'phone', 'email'])
})

const offline = (visit: Visit): Reply => (visit.method === 'get' ? {} : { errors: { call: 'failed 0' } })

test('without a connection nothing typed is lost and nothing is called saved', async () => {
  const page = await edit({ person: null, name: 'Nora Reed' }, offline)
  await page.fire(page.find('TextField', 'Job title'), 'change', 'Gardener')
  await page.press(page.find('Button', 'Save'))
  expect(page.visits).toHaveLength(1)
  expect(page.find('TextField', 'Job title').props.value).toBe('Gardener')
  expect(told(page)).toContain(en['failed.offline'])
})

test('a note that could not be saved stays open with its text', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: { ...person, fields: { ...fields, notes: 'Old' } } })), visit: offline })
  await page.fire(page.find('Section', 'Notes'), 'action', 'edit')
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'New words')
  expect(page.find('TextField', 'Notes').props.value).toBe('New words')
  expect(told(page)).toContain(en['failed.offline'])
})

test('a right that is gone is named', async () => {
  const page = await people({}, (visit) => (visit.method === 'get' ? {} : { errors: { call: 'failed 403' } }))
  await page.fire(page.find('Table', 'Contacts'), 'action', { id: '2', action: 'star' })
  expect(told(page)).toContain(en['failed.right'])
})

test('an address that suits a saved contact is added there with one click', async () => {
  const suited = { ...circle.people[0], suits: { id: 1, name: 'Tom Berg' } }
  const page = await openPage({ view: 'Others', data: JSON.parse(JSON.stringify({ frame, circle: { people: [suited] } })) })
  expect(page.all('Table')).toHaveLength(0)
  await page.fire(page.find('ListItem', 'Tom Berg'), 'action', 'add')
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/details', data: { id: 1, address: 'tom@example.com' } })
})

test('a contact gets a new label on its own page, even as the first one', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame: { ...frame, labels: [] }, person: { ...person, hidden: true } })) })
  expect(page.find('StatusChip', 'Hidden')).toBeTruthy()
  await page.fire(page.find('NameField', 'New label'), 'save', 'Rowing')
  expect(written(page).at(-1)).toMatchObject({ method: 'put', path: '/c/1', data: { patch: { labels: ['Rowing'] } } })
})

test('a long action goes on by itself and adds up what was done', async () => {
  const answers: Reply['value'][] = [{ restored: 40, skipped: 1, rest: { step: 's', again: 'a', ids: [7, 8] } }, { restored: 2, skipped: 0 }]
  acted()
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ frame: { ...frame, undo: { step: 's', action: 'deleted', count: 42, name: '' } }, query, found })), visit: (visit) => (visit.path === '/undo' ? { value: answers.shift() } : {}) })
  await page.press(page.find('Button', 'Undo'))
  expect(written(page).map((visit) => visit.data)).toEqual([{ step: 's' }, { step: 's', again: 'a', ids: [7, 8] }])
  expect(told(page)).toContain('42')
})

test('a number found in a mail is added with one press and leaves the list', async () => {
  const mail = [{ label: 'mobile', value: '+49 1555 0012345' }]
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: { ...person, fields: { ...fields, emails: [{ label: 'work', value: 'ada@example.com' }] } } })), visit: (visit) => (visit.path === '/c/1/numbers' ? { value: mail } : {}) })
  await page.fire(page.find('ListItem', '+49 1555 0012345'), 'action', 'add')
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/details', data: { id: 1, address: '+49 1555 0012345', label: 'mobile' } })
  expect(page.all('ListItem').some((item) => JSON.stringify(item).includes('0012345'))).toBe(false)
})

test('a long action that breaks off says so and shows what was done already', async () => {
  let calls = 0
  const page = await people({}, (visit) => {
    if (visit.path !== '/star') return {}
    calls += 1
    return calls === 1 ? { value: { rest: { ids: [2], on: true, step: 's' } } } : { errors: { call: 'failed 0' } }
  })
  await page.fire(page.find('Table'), 'action', { row: '1', action: 'star' })
  expect(calls).toBe(2)
  expect(told(page)).toContain('No connection')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get' })
})

test('the list shows faces and leads to a mail and a call, the navigation counts', async () => {
  const seen = { ...row(1, 'Ida Lund'), photo: true, phone: '+49 1555 001' }
  const page = await people({ found: { ...found, rows: [seen, row(2, 'Tom Berg')] } })
  const [first, second] = page.find('Table', 'Contacts').props.rows
  expect(first?.cells[0]).toMatchObject([{ kind: 'avatar', file: 'photo-1' }, { text: 'Ida Lund' }])
  expect(first?.cells[1]).toMatchObject([{ text: '1@example.com', to: 'mailto:1@example.com' }])
  expect(first?.cells[2]).toMatchObject([{ text: '+49 1555 001', to: 'tel:+491555001' }])
  expect(second?.cells[0]).not.toMatchObject([{ file: 'photo-2' }, {}])
  expect(second?.cells[2]).toBe('')
  expect(page.find('NavItem', 'Choir').props.count).toBe(1)
  expect(page.find('NavItem', 'Contacts').props.count).toBe(2)
})

test('every way to reach a person is a link and can be copied', async () => {
  const shown = { ...fields, phones: [{ label: 'mobile', value: '+49 1555 001' }] }
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person: { ...person, fields: shown } })) })
  expect(page.all('Button').map((node) => node.props.to).filter(Boolean).sort()).toEqual(['mailto:ida@example.com', 'sms:+491555001', 'tel:+491555001'])
  const ways = page.all('Property').map((node) => [node.props.to, node.props.copy])
  expect(ways).toHaveLength(2)
  expect(ways).toEqual(expect.arrayContaining([['mailto:ida@example.com', 'ida@example.com'], ['tel:+491555001', '+49 1555 001']]))
})

test('the navigation counts contacts however many there are', async () => {
  const many = { ...frame, total: 33_507, labels: [{ name: 'Choir', count: 10_000 }], books: [{ ...book, count: 33_507 }, { ...book, id: 'b2', name: 'Work', count: 9999 }] }
  const page = await people({ frame: many })
  expect(['Choir', 'Work'].map((name) => page.find('NavItem', name).props.count)).toEqual([10_000, 9999])
})

test('an export that cannot begin says why', async () => {
  const page = await openPage({ view: 'Exchange', data: JSON.parse(JSON.stringify({ frame, label: '', book: '' })), visit: (visit) => (visit.path === '/export' ? { errors: { '': 'There is nothing to export' } } : {}) })
  await page.fire(page.find('Form', 'Export'), 'submit', null)
  expect(told(page)).toContain('There is nothing to export')
})

test('a note two people changed keeps my words, shows theirs and asks', async () => {
  const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame, person })), visit: (visit) => (visit.method === 'put' ? { errors: { conflict: 'notes' } } : {}) })
  await page.press(page.find('Button', '+ Notes'))
  await page.fire(page.find('TextField', 'Notes'), 'commit', 'mine')
  expect(told(page)).toContain('Somebody else changed this contact')
  expect(page.find('TextField', 'Notes').props.value).toBe('mine')
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/c/1' })
})

test('what was typed into a form and not saved comes back to its own contact only', async () => {
  const written = { place: '/c/1/edit', title: 'Ida Lund', version: 'v1', before: fields, fields: { ...fields, job: 'Gardener' }, photo: null }
  const open = (id: number) => openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person: { ...person, id }, label: '', book: '', name: '' })), remembered: { unsaved: JSON.stringify(written) } })
  const page = await open(1)
  expect(page.find('TextField', 'Job title').props.value).toBe('Gardener')
  await page.press(page.find('Button', 'Discard'))
  expect(page.find('TextField', 'Job title').props.value).toBe('')
  expect((await open(2)).find('TextField', 'Job title').props.value).toBe('')
})

test('an empty merge page offers the dismissed ones only when there are some', async () => {
  const open = (dismissed: boolean) => openPage({ view: 'Merge', data: JSON.parse(JSON.stringify({ frame, suggestions: { groups: [], total: 0, page: 0, pages: 0, dismissed } })) })
  expect((await open(false)).all('Empty')).toHaveLength(1)
  expect((await open(false)).all('Button')).toHaveLength((await open(true)).all('Button').length - 1)
  const page = await open(true)
  await page.press(page.find('Button', 'Show dismissed suggestions again'))
  expect(page.visits).toContainEqual(expect.objectContaining({ method: 'delete', path: '/merge/dismiss' }))
})

test('an undo is offered only on the page it happened on, and only for what was done in this window', async () => {
  const offers = async (id: number, step: string) => {
    const undo = { step, action: 'created', count: 1, name: 'Ida Lund' }
    const page = await openPage({ view: 'Person', data: JSON.parse(JSON.stringify({ frame: { ...frame, undo }, person: { ...person, id } })) })
    return words(page).includes('Created Ida Lund')
  }
  await offers(1, 'before')
  acted()
  await offers(2, 'before')
  expect(await offers(2, 'elsewhere')).toBe(false)
  acted()
  expect([await offers(1, 'mine'), await offers(2, 'mine'), await offers(1, 'mine')]).toEqual([true, false, true])
})
