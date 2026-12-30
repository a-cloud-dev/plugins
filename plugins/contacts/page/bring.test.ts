import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FrameData, Report } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 2, shares: [] }
const frame: FrameData = { books: [book], labels: [{ name: 'Choir', count: 1 }], prefs: { sort: 'first', columns: ['email'] }, total: 2, undo: null, has_written: false }
const seen = (place: number, name: string, state: string, like_name = '') => ({ place, name, company: '', email: '', phone: '', state, like: null, like_name })
const report: Report = {
  id: 7,
  name: 'people.vcf',
  book: 'b1',
  book_name: 'Contacts',
  label: '',
  begun: false,
  looked: 3,
  fresh: 1,
  same: 1,
  place: 0,
  total: 3,
  created: 0,
  skipped: 0,
  failed: [],
  step: 's1',
  done: false,
  undone: false,
  alike: 0,
  sight: { rows: [seen(1, 'Ida Lund', 'new'), seen(2, 'Ben Holm', 'other_name', 'B. Holm'), seen(3, '', 'nameless')], page: 0, pages: 1 },
}
const plain = (data: object) => JSON.parse(JSON.stringify(data))
const importing = (changes: object, visit?: (visit: Visit) => Reply) => openPage({ view: 'Importing', data: plain({ frame, report: { ...report, ...changes } }), visit })
test('a phone shows below each name whether the person is there', async () => {
  const page = await openPage({ view: 'Importing', data: plain({ frame, report }), narrow: true })
  expect(page.find('Table', 'People in this file').props.rows?.[1]?.cells[0]).toMatchObject({ text: 'Ben Holm', below: 'Looks like B. Holm' })
})

const exchange = (problem = '', visit?: (visit: Visit) => Reply) => openPage({ view: 'Exchange', data: plain({ frame, problem, label: '', book: '' }), visit })
const exported = (visit?: (visit: Visit) => Reply) => openPage({ view: 'Exported', data: plain({ frame, state: { id: 4, format: 'vcard', place: 2, total: 2, count: 2, done: true } }), visit })
const written = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.filter((visit) => visit.method !== 'get')

test('a file is chosen from Files or this device and looked at', async () => {
  const page = await exchange()
  await page.press(page.find('Button', 'Choose from Files'))
  await page.fire(page.find('FilePicker'), 'choose', { id: '31' })
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/import', data: { file: '31' } })
  await page.fire(page.find('FileField'), 'change', [{ id: 'u1', name: 'a.vcf', size: 3, type: 'text/vcard' }])
  expect(written(page).at(-1)).toMatchObject({ method: 'post', path: '/import', data: { file: '' }, files: ['u1'] })
})

test('a file that cannot be read says why at the field', async () => {
  const page = await exchange('', (visit) => (visit.method === 'post' ? { errors: { files: 'No contacts in it' } } : {}))
  await page.fire(page.find('FileField'), 'change', [{ id: 'u1', name: 'a.vcf', size: 3, type: 'text/vcard' }])
  expect(page.find('FileField').props.error).toBe('No contacts in it')
  const opened = await exchange('It is gone')
  expect(opened.find('FileField').props.error).toBe('It is gone')
})

test('nothing is taken in before the person says so', async () => {
  const page = await importing({})
  expect(written(page)).toEqual([])
  const cells = JSON.stringify(page.find('Table', 'People in this file').props.rows)
  for (const words of ['Ida Lund', 'New', 'Looks like B. Holm', 'Entry 3', 'No name, email or phone number.']) expect(cells).toContain(words)
  expect(page.find('Checkbox', 'Leave out people I already have').props.checked).toBe(true)
  expect(page.find('Button', 'Import 1 contact')).toBeTruthy()
  await page.fire(page.find('Checkbox', 'Leave out people I already have'), 'change', false)
  await page.fire(page.find('Select', 'Give everyone a label'), 'change', 'Choir')
  await page.press(page.find('Button', 'Import 2 contacts'))
  expect(written(page)[0]).toMatchObject({ method: 'post', path: '/import/7', data: { book: 'b1', label: 'Choir', without_alike: false } })
})

test('a large file is compared in steps, and one with nobody new has nothing to import', async () => {
  const page = await importing({ looked: 1 })
  expect(written(page)).toMatchObject([{ method: 'post', path: '/import/7/next' }])
  expect(page.find('Button', 'Import')).toBeTruthy()
  const nobody = await importing({ fresh: 0, same: 3 })
  expect(nobody.find('Button', 'Import').props.disabled).toBe(true)
})

test('a look is given up', async () => {
  const page = await importing({})
  await page.press(page.find('Button', 'Cancel'))
  expect(written(page)).toMatchObject([{ method: 'delete', path: '/import/7' }])
})

test('an import can be undone and leads to its own duplicates', async () => {
  const done = { begun: true, done: true, sight: null, created: 3, alike: 1 }
  const page = await importing(done, (visit) => (visit.path === '/undo' ? { value: { restored: 3, skipped: 0 } } : {}))
  await page.press(page.find('Button', 'Look at duplicates'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/merge?of=s1' })
  await page.press(page.find('Button', 'Undo this import'))
  expect(written(page)).toMatchObject([{ method: 'post', path: '/undo', data: { step: 's1' } }])
  const undone = await importing({ ...done, undone: true })
  expect(undone.all('Button').map((button) => button.children.join())).not.toContain('Undo this import')
})

test('an export is kept in a folder of Files', async () => {
  const page = await exported((visit) => (visit.path === '/export/4/save' ? { value: { node: '55', name: 'contacts.vcf', folder: 'Lists' } } : {}))
  await page.press(page.find('Button', 'Save to Files'))
  await page.fire(page.find('FilePicker'), 'choose', { id: '9' })
  expect(written(page)).toMatchObject([{ method: 'post', path: '/export/4/save', data: { folder: '9' } }])
  expect(page.find('FileLink', 'Open in Files').props).toMatchObject({ node: 55 })
  expect(page.find('Button', 'Save to another folder')).toBeTruthy()
})
