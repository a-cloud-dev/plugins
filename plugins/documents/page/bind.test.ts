import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { Binder } from './generated.ts'
import './index.tsx'
import { row, shelf } from './sample.ts'

const binder = (more: Partial<Binder> = {}): Binder => ({ papers: [{ id: 7, name: 'Book.pdf', version: 'v3' }, { id: 8, name: 'Letter.pdf', version: 'v1' }], writable: true, folder: 'Post', ...more })
const leaf = (source: number, page: number, turns = 0) => ({ source, page, turns })
const PLAN = { results: [[leaf(7, 1, 1), leaf(8, 0)], [leaf(7, 0)]], isChanged: true, dropped: 2, canUndo: true }
type Done = { outcome: string; replaced: boolean; made: string[]; loss?: { signature: boolean; files: string[]; bookmarks: boolean } }
const saved: Done = { outcome: 'saved', replaced: true, made: ['Book (2).pdf'] }

const answering = (...answers: Done[]) => ({ method }: { method: string }) => (method === 'post' ? { value: answers.shift() ?? null } : {})

const working = async (data: Binder, answers: Done[], plan = PLAN) => {
  const page = await openPage({ view: 'Binder', data, visit: answering(...answers) })
  await page.fire(page.find('Surface'), 'message', { type: 'plan', data: plan })
  return page
}
type Opened = Awaited<ReturnType<typeof working>>
const save = async (page: Opened) => {
  await page.fire(page.find('Button', 'Save'), 'press', null)
  await page.fire(page.find('Dialog', 'Save the pages?'), 'confirm', null)
}
const sent = (page: Opened) => page.visits.filter(({ method }) => method === 'post').map(({ data }) => data)

test('what is saved is told before, and nothing is sent until then', async () => {
  const page = await working(binder(), [saved])
  expect(page.find('Page').props['unsaved']).toBe(true)
  await page.fire(page.find('Button', 'Save'), 'press', null)
  expect(sent(page)).toEqual([])
  const words = page.all('Text').flatMap(({ children }) => children).join(' ')
  for (const word of ['“Book.pdf” gets a new version (2 pages)', 'New files: 1. They go into the folder “Post”', 'left out: 2', 'stay as they are']) expect(words).toContain(word)

  await page.fire(page.find('Dialog', 'Save the pages?'), 'confirm', null)

  expect(sent(page)).toEqual([{ sources: [{ id: 7, version: 'v3' }, { id: 8, version: 'v1' }], results: [[leaf(0, 1, 1), leaf(1, 0)], [leaf(0, 0)]], anyway: false }])
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/' })
  page.close()
})

test('a document none of whose pages is left is not sent along', async () => {
  const page = await working(binder({ papers: [...binder().papers, { id: 9, name: 'Fax.pdf', version: 'v2' }] }), [saved], { ...PLAN, results: [[leaf(9, 0)]] })
  await save(page)
  expect(sent(page)).toMatchObject([{ sources: [{ id: 7 }, { id: 9 }], results: [[leaf(1, 0)]] }])
  page.close()
})

test('a file that may only be read asks for a folder, and what would be lost is named', async () => {
  const page = await working(binder({ writable: false, folder: null }), [{ outcome: 'loses', replaced: false, made: [], loss: { signature: true, files: ['factur-x.xml', ''], bookmarks: true } }, { outcome: 'asks', replaced: false, made: [] }, saved])
  await save(page)
  const words = page.all('Text').flatMap(({ children }) => children).join(' ')
  for (const word of ['digital signature', 'Enclosed files: factur-x.xml, a file without a name', 'bookmarks']) expect(words).toContain(word)
  await page.fire(page.find('Dialog', 'This does not come along'), 'confirm', null)
  await page.fire(page.find('FilePicker', 'Folder for the new files'), 'choose', { id: 5, write: true })

  expect(sent(page).map((body) => [Reflect.get(body ?? {}, 'anyway'), Reflect.get(body ?? {}, 'folder')])).toEqual([[false, undefined], [true, undefined], [true, '5']])
  page.close()
})

test('more than fits is said before anything is sent', async () => {
  const long = Array.from({ length: 501 }, (_, page) => leaf(7, page))
  const page = await working(binder(), [], { ...PLAN, results: [long] })
  await page.fire(page.find('Button', 'Save'), 'press', null)
  expect(page.find('Toast').props['message']).toContain('500 pages at most')
  await page.fire(page.find('Surface'), 'message', { type: 'plan', data: { ...PLAN, results: long.slice(0, 51).map((one) => [one]) } })
  await page.fire(page.find('Button', 'Save'), 'press', null)
  expect(page.find('Toast').props['message']).toContain('More than 50 files')
  expect(sent(page)).toEqual([])
  page.close()
})

test('changes are not thrown away without a question, and a refusal is said', async () => {
  const page = await working(binder(), [{ outcome: 'guarded', replaced: false, made: [] }])
  await save(page)
  expect(page.find('Toast').props['message']).toContain('locked it against changes')
  await page.fire(page.find('AppHeader'), 'back', null)
  expect(page.visits).toHaveLength(1)
  await page.fire(page.find('Dialog', 'Discard the changes?'), 'confirm', null)
  expect(page.visits).toHaveLength(2)
  page.close()
})

test('several chosen documents are joined, but no picture and no locked file', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [row(1), row(2), row(3, { look: 'picture' }), row(4, { reason: 'locked' })] }) })
  await page.fire(page.find('List'), 'select', ['1', '2'])
  await page.fire(page.find('Menu', 'More'), 'choose', 'bind')
  expect(page.visits.at(-1)).toMatchObject({ path: '/pages', data: { ids: '1,2' } })
  for (const other of ['3', '4']) {
    await page.fire(page.find('List'), 'select', ['1', other])
    expect(JSON.stringify(page.find('Menu', 'More').props.items)).not.toContain('Join')
  }
  page.close()
})

test('a password is taken off, and a wrong one is said beside the field', async () => {
  const visit = answering({ outcome: 'locked', replaced: false, made: [] }, { outcome: 'loses', replaced: false, made: [], loss: { signature: true, files: [], bookmarks: false } }, { ...saved, made: [] })
  const page = await openPage({ view: 'Shelf', data: shelf({ wanted: { ...shelf().wanted, one: 4 }, rows: [row(4, { state: 'failed', reason: 'locked' })] }), visit })
  expect(page.all('Button').some(({ children }) => children.includes('Edit pages'))).toBe(false)
  await page.fire(page.find('Button', 'Remove password'), 'press', null)
  const field = () => page.find('TextField', 'Password of the file')
  expect(field().props['secret']).toBe(true)
  await page.fire(field(), 'change', 'wrong')
  await page.fire(page.find('Dialog', 'Remove password'), 'confirm', null)
  expect(field().props['error']).toBe('The password does not fit.')
  await page.fire(field(), 'change', 'right')
  await page.fire(page.find('Dialog', 'Remove password'), 'confirm', null)
  expect(page.all('Text').flatMap(({ children }) => children).join(' ')).toContain('digital signature')
  await page.fire(page.find('Dialog', 'This does not come along'), 'confirm', null)

  expect(page.visits.filter(({ method }) => method === 'post').at(-1)).toMatchObject({ path: '/documents/4/unlocked', data: { version: 'v1', password: 'right', anyway: true } })
  expect(page.all('Dialog').some(({ props }) => props['title'] === 'Remove password' && props['open'] === true)).toBe(false)
  page.close()
})

test('what was already written is named when the rest could not be', async () => {
  const told = { partly: 'still has all its pages. Already new: Book (2).pdf', short: 'All pages are in its earlier version in Files. Already new: Book (2).pdf' }
  for (const [outcome, words] of Object.entries(told)) {
    const page = await working(binder(), [{ ...saved, outcome }])
    await save(page)
    expect(page.find('Toast').props['message']).toContain(words)
    expect(page.visits.some(({ method }) => method === 'get')).toBe(false)
    page.close()
  }
})
