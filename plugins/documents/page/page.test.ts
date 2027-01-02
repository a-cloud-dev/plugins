import { openPage } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import type { Shelf } from './generated.ts'
import './index.tsx'
import { ABOUT, row, shelf } from './sample.ts'
import { addressOf, NOTHING } from './screens/wanted.ts'

const open = (data: Shelf, narrow = false) => openPage({ view: 'Shelf', data, narrow })

afterEach(() => void vi.useRealTimers())

test('without a folder the page says what to do', async () => {
  const page = await open(shelf({ rows: [], total: 0, folders: [] }))

  expect(page.all('List')).toHaveLength(0)
  expect(page.find('Empty').props.title).toBe('Find every document by the words in it')
  page.close()
})

test('a kind nobody has confirmed yet can be looked for', async () => {
  const page = await open(shelf())

  const options = page.find('Select', 'Kind').props.options
  const invoice = options.find(({ label }) => label === 'Invoice')
  await page.fire(page.find('Select', 'Kind'), 'change', invoice?.value ?? '')

  expect(page.visits.at(-1)).toMatchObject({ path: '/', data: { class: 'invoice' } })
  page.close()
})

test('a passage names its page and marks the word', async () => {
  const page = await open(shelf({ rows: [row(1, { passage: { before: 'the ', word: 'harbour', after: ' fee', page: 2 } })] }))

  expect(page.find('ListItem').props).toMatchObject({ description: 'Page 2: the harbour fee', marked: ['harbour'] })
  page.close()
})

test('what could not be read says why', async () => {
  const page = await open(shelf({ rows: [row(1, { state: 'failed', reason: 'locked' })] }))

  expect(page.find('ListItem').props.trailing).toContainEqual({ kind: 'chip', label: 'Protected by a password', signal: 'red' })
  page.close()
})

test('words keep the filters and start on the first part', async () => {
  const page = await open(shelf({ wanted: { ...NOTHING, sender: 3, part: 2 } }))

  await page.fire(page.find('Page'), 'search', 'fee')

  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/', data: { words: 'fee', sender: '3' } })
  expect(page.visits.at(-1)?.data).not.toHaveProperty('part')
  page.close()
})

test('a tag is set on all chosen documents', async () => {
  const page = await open(shelf())

  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  await page.fire(page.find('IconButton', 'Add a tag'), 'press', null)
  await page.fire(page.find('TextField', 'Name'), 'change', 'Tax')
  await page.fire(page.find('Dialog', 'Add a tag'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/tags', data: { ids: [1, 2], tag: 'Tax', on: true } })
  page.close()
})

test('a tag taken away in the panel is taken from this document only', async () => {
  const page = await open(shelf({ rows: [row(1, { tags: [4, 6] })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  await page.fire(page.find('MultiSelectField', 'Tags'), 'change', ['4'])

  expect(page.visits.filter(({ method }) => method === 'post')).toMatchObject([{ path: '/tags', data: { ids: [1], tag: 'House', on: false } }])
  page.close()
})

const PROPOSED = { ...ABOUT, amount: 12_990, currency: 'EUR', number: 'R-7', named: 'Seaside Power', class: 'invoice' as const, proposed: ['sender' as const, 'kind' as const, 'amount' as const, 'number' as const], doubted: ['amount' as const] }

test('what was read names the document and stays a proposal', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  expect(page.find('ListItem').props).toMatchObject({ title: 'Seaside Power', description: 'Invoice R-7 · €129.90' })
  expect(page.find('ListItem').props.trailing).toContainEqual({ kind: 'chip', label: 'Proposal', signal: 'indigo' })
  page.close()
})

test('one press confirms every proposal of a document', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  expect(page.all('Callout')).toHaveLength(1)
  await page.fire(page.find('Button', 'Confirm all'), 'press', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/confirmed', data: { ids: [1] } })
  page.close()
})

test('one field is confirmed by itself', async () => {
  const page = await open(shelf({ rows: [row(1, { about: PROPOSED })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  expect(page.all('Icon').map(({ props }) => props.label)).toEqual(['Confirmed'])
  const chip = page.all('ToggleChip').findLast(({ props }) => props.label === 'Proposal')
  if (!chip) throw new Error('no proposal')
  await page.fire(chip, 'change', true)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/fields', data: { ids: [1] } })
  page.close()
})

test('a rule is made from a document', async () => {
  const page = await open(shelf({ rows: [row(1, { sender: 3 })] }))

  await page.fire(page.find('ListItem'), 'press', null)
  await page.fire(page.find('Button', 'Make a rule of it'), 'press', null)
  expect(page.find('Dialog', 'Add a rule').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('MultiSelectField', 'Give a tag'), 'change', ['4'])
  await page.fire(page.find('Dialog', 'Add a rule'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/rules', data: { moment: 'fits', sender: 'Hafenwerk', words: '', kind: '', tag: 'Tax', people: [], days: 0 } })
  page.close()
})

test('a folder is taken out only after the question', async () => {
  const page = await open(shelf())

  await page.fire(page.find('NavItem', 'Post'), 'choose', 'remove')
  expect(page.visits.filter(({ method }) => method === 'delete')).toEqual([])
  await page.fire(page.find('Dialog', 'Post'), 'confirm', null)

  expect(page.visits.findLast(({ method }) => method === 'delete')).toMatchObject({ path: '/folders/9' })
  page.close()
})

test('while documents are waiting the page says how many are done', async () => {
  const page = await open(shelf({ state: { all: 10, waiting: 4, unread: 0, twice: 0, open: 0, aside: 0, due: 0, away: 0, looking: false, ordering: false } }))

  expect(page.find('ProgressBar').props).toMatchObject({ value: 0.6, label: '6 of 10 documents read' })
  page.close()
})

test('the address holds what is asked for and nothing else', () => {
  expect(addressOf(NOTHING)).toBe('/')
  expect(addressOf({ ...NOTHING, words: 'a & b', tag: 4 })).toBe('/?words=a%20%26%20b&tag=4')
})

const inbox = (more: Partial<Shelf> = {}) => shelf({ wanted: { ...NOTHING, show: 'open' }, rows: [row(1, { about: PROPOSED }), row(2, { about: PROPOSED }), row(3)], total: 3, state: { all: 3, waiting: 0, unread: 0, twice: 0, open: 3, aside: 0, due: 0, away: 0, looking: false, ordering: false }, ...more })
type Opened = Awaited<ReturnType<typeof open>>
const press = (page: Opened, keys: string) => {
  const key = page.all('Hotkey').find(({ props }) => props.keys === keys)
  if (!key) throw new Error(`no key ${keys}`)
  return page.fire(key, 'press', null)
}
const paperOf = (page: Opened) => page.find('Surface').props

test('the inbox shows the page of the first document and has the next one ready', async () => {
  const page = await open(inbox())

  expect(paperOf(page)).toMatchObject({ files: { 'paper-1': 'paper-1', 'paper-2': 'paper-2' }, data: { file: 'paper-1', next: 'paper-2' } })
  page.close()
})

test('keys confirm a document, go on to the next and take it back', async () => {
  const page = await open(inbox())

  await press(page, 'enter')
  expect(page.visits.at(-1)).toMatchObject({ path: '/confirmed', data: { ids: [1] } })
  expect(paperOf(page)).toMatchObject({ data: { file: 'paper-2' } })
  expect(page.find('Toast').props).toMatchObject({ message: '1 confirmed', action: 'Undo' })
  await press(page, 'mod+z')

  expect(page.visits.at(-1)).toMatchObject({ path: '/reopened', data: { ids: [1] } })
  expect(paperOf(page)).toMatchObject({ data: { file: 'paper-1' } })
  page.close()
})

test('with several chosen the keys work on all of them', async () => {
  const page = await open(inbox())

  await press(page, 'x')
  await press(page, 'j')
  await press(page, 'x')
  await press(page, 'n')
  const typed = page.all('TextField').filter(({ props }) => props.label === 'Number').at(0)
  if (!typed) throw new Error('no field to type in')
  await page.fire(typed, 'change', '7')
  await page.fire(page.find('Dialog', 'Change: Number'), 'confirm', null)
  expect(page.visits.at(-1)).toMatchObject({ path: '/fields', data: { ids: [1, 2], fields: { number: '7' } } })
  await press(page, 'e')

  expect(page.visits.at(-1)).toMatchObject({ path: '/aside', data: { ids: [1, 2], on: true } })
  expect(paperOf(page)).toMatchObject({ data: { file: 'paper-3' } })
  page.close()
})

test('a letter leads to a field, and a built-in kind has the word of the reader', async () => {
  const page = await open(inbox({ kinds: [{ id: 8, name: '', code: 'reminder', parent: null, colour: null, is_inbox: false }] }))

  await press(page, 'y')
  const options = page.find('CommandPicker').props.options
  expect(options).toContainEqual({ id: '8', label: 'Reminder' })
  expect(options).toHaveLength(13)
  await page.fire(page.find('CommandPicker'), 'choose', '8')

  expect(page.visits.at(-1)).toMatchObject({ path: '/fields', data: { ids: [1], fields: { kind: 'Reminder' } } })
  page.close()
})

test('a phone shows the page alone with a bar below it to confirm', async () => {
  const page = await open(inbox(), true)

  expect(page.all('NavAction')).toHaveLength(1)
  await page.fire(page.all('ListItem').find(({ props }) => props.id === '1') ?? page.find('ListItem'), 'press', null)
  expect(page.all('NavAction')).toHaveLength(0)
  expect(page.all('SidePanel')).toHaveLength(0)
  const texts = page.all('Text').map(({ children }) => children.join(''))
  expect(texts.some((text) => text.startsWith('Invoice R-7 · ') && text.endsWith(' · €129.90')), texts.join(' | ')).toBe(true)
  await page.fire(page.find('Button', 'Confirm'), 'press', null)

  expect(page.visits.at(-1)).toMatchObject({ path: '/confirmed', data: { ids: [1] } })
  expect(paperOf(page)).toMatchObject({ data: { file: 'paper-2' } })
  page.close()
})

test('the first upload asks for a folder', async () => {
  const page = await open(shelf())

  await page.fire(page.find('DropArea'), 'drop', [{ id: 'u1', name: 'a.pdf', size: 3 }])

  expect(page.visits).toEqual([])
  expect(page.find('FilePicker', 'Inbox folder').props).toMatchObject({ open: true, write: 'needed' })
  page.close()
})

const textsOf = (page: Awaited<ReturnType<typeof openPage>>) => page.all('Text').map(({ children }) => children.join(''))

const GOES = { standing: 'ready' as const, folders: ['Hafenwerk', '2025'], name: '2025-08-18 Invoice.pdf', missing: [], open: ['sender' as const] }
const FILING = { name: 'Documents', pattern: '{sender}/{year}/{day} {kind}' }

test('a document shows where it would go only when filing is set up', async () => {
  const off = await open(shelf())
  await off.fire(off.all('ListItem').at(0) ?? off.find('ListItem'), 'press', null)
  expect(textsOf(off)).not.toContain('Proposed place')
  off.close()

  const page = await open(shelf({ filing: FILING, rows: [row(1, { filing: GOES })] }))
  await page.fire(page.find('ListItem'), 'press', null)

  expect(textsOf(page)).toEqual(expect.arrayContaining(['Documents / Hafenwerk / 2025 / 2025-08-18 Invoice.pdf', 'Not confirmed yet: Sender']))
  page.close()
})

test('filing is set up with a folder and words of the own language', async () => {
  const visit = ({ path }: { path: string }) => (path === '/filing/folder' ? { value: 'Documents' } : path === '/filing/tried' ? { value: [GOES] } : {})
  const page = await openPage({ view: 'Shelf', data: shelf({ senders: [], rows: [row(1, { sender: 3 })] }), locale: 'de', visit })
  await page.fire(page.find('NavAction'), 'choose', 'filing')
  const pattern = page.find('TextField', 'Ordner und Name')
  expect(pattern.props.value).toBe('{Absender}/{Jahr}/{Datum} {Art} {Nummer}')
  expect(page.find('Dialog', 'Ablage in Dateien').props.confirm).toMatchObject({ disabled: true })

  await page.fire(page.find('FilePicker', 'Ordner wählen'), 'choose', { id: 12, write: true })
  await page.fire(page.find('TextField', 'Ordner und Name'), 'change', '{Absender}/{Quatsch}')
  expect(page.find('TextField', 'Ordner und Name').props.error).toContain('Klammern')
  await page.fire(page.find('TextField', 'Ordner und Name'), 'change', '{absender}/{Datum}')
  await page.fire(page.find('Dialog', 'Ablage in Dateien'), 'confirm', null)

  expect(page.visits.find(({ method }) => method === 'post')).toMatchObject({ path: '/filing', data: { folder: '12', pattern: '{sender}/{day}', language: 'de' } })
  page.close()
})

test('several documents show their places in one list', async () => {
  const page = await open(shelf({ filing: FILING, rows: [row(1, { filing: GOES }), row(2, { filing: { ...GOES, standing: 'missing', folders: [], name: '', missing: ['date'] } })] }))
  await page.fire(page.find('List'), 'select', ['1', '2'])
  await page.fire(page.find('Menu', 'More'), 'choose', 'filing')

  expect(textsOf(page)).toEqual(expect.arrayContaining(['Letter 1.pdf', 'No place found, missing: Date']))
  page.close()
})

test('an Office file is shown as its text and a picture as a picture', async () => {
  const rows = [row(1, { look: 'words', name: 'Letter.docx' }), row(2, { look: 'picture', name: 'Letter.jpg' })]
  const page = await open(shelf({ rows, wanted: { ...NOTHING, show: 'open' } }))

  expect(paperOf(page)).toMatchObject({ data: { look: 'words' } })
  await press(page, 'j')

  expect(paperOf(page)).toMatchObject({ data: { look: 'picture', text: null } })
  page.close()
})

test('only a file with a picture is asked for one', async () => {
  const page = await open(shelf({ rows: [row(1), row(2, { look: 'words' }), row(3, { state: 'failed', reason: 'damaged' })] }))

  const kinds = [1, 2, 3].map((id) => page.all('ListItem').find(({ props }) => props.id === String(id))?.props.leading?.[0]?.kind)
  expect(kinds).toEqual(['preview', 'sign', 'sign'])
  page.close()
})
