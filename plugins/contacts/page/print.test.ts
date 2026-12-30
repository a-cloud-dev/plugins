import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { inParcels, onPaper, parted } from './shared/paper.ts'
import { NOTHING, type FrameData } from './shared/types.ts'

const frame: FrameData = { books: [], labels: [], prefs: { sort: 'first', columns: [] }, total: 150, undo: null, has_written: false }
const query = { q: '', label: 'Choir', book: '', view: '', page: 0 }
const person = (name: string) => ({ ...NOTHING, name })
const sheet = (data: object, visit: (visit: Visit) => object) => openPage({ view: 'Print', data: JSON.parse(JSON.stringify({ frame, query, ids: [], ...data })), visit: (one) => ({ value: visit(one) }) as never })

test('all pages of a label are loaded before one can print', async () => {
  const page = await sheet({}, ({ path }) => ({ people: [person(path.includes('page=1') ? 'Tom' : 'Ida')], pages: 2, total: 150 }))
  await expect.poll(() => page.visits.length).toBe(2)
  expect(page.visits.map((visit) => visit.path)).toEqual(['/print/cards?label=Choir', '/print/cards?label=Choir&page=1'])
  await expect.poll(() => page.find('Button', 'Print').props.disabled).toBe(false)
})

test('selected people are printed in the order of the list', async () => {
  const row = (id: number) => ({ id, name: 'Ida', company: '', job: '', email: '', phone: '', city: '', labels: [], starred: false, book: '', birthday: '', photo: false })
  const found = { rows: [row(1), row(2), row(3)], total: 3, page: 0, pages: 1, letters: [] }
  const page = await openPage({ view: 'People', data: JSON.parse(JSON.stringify({ colleagues: [], frame, query, found })) })
  await page.fire(page.find('Table', 'Choir'), 'select', ['3', '1'])
  await page.fire(page.find('Menu', 'More actions'), 'choose', 'print')
  expect(page.visits.at(-1)?.path).toBe('/print?ids=1%2C3')
})

test('chosen people are asked for a hundred at a time', () => {
  expect(parted(Array.from({ length: 250 }, (_, at) => at)).map((part) => part.length)).toEqual([100, 100, 50])
})

test('a contact on paper has its details by name, and large ones travel in parcels', () => {
  const words = (key: string) => key
  const paper = onPaper(words, { ...NOTHING, company: 'Harbour Ltd', phones: [{ label: 'work', value: '555' }], notes: 'n'.repeat(60_000) })
  expect([paper.name, paper.lines]).toEqual(['Harbour Ltd', [['kind.work', '555']]])
  expect(inParcels([paper, paper, paper]).map((parcel) => parcel.length)).toEqual([1, 1, 1])
  expect(inParcels([])).toEqual([])
})
