import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { FrameData, Row } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 1, shares: [] }
const frame: FrameData = { books: [book], labels: [], prefs: { sort: 'first', columns: [] }, total: 1, undo: null, has_written: false }
const row: Row = { id: 1, name: 'Ida Lund', company: '', job: '', email: '', phone: '+49 1555 1', city: '', labels: [], starred: false, book: 'b1', birthday: '', photo: false }
const fresh = (visit?: (visit: Visit) => Reply) => openPage({ view: 'EditPerson', visit, data: JSON.parse(JSON.stringify({ frame, person: null, label: '', book: '', name: '', picture: '' })) })

test('a new contact begins with a person sign, not with a question mark', async () => {
  const page = await fresh()
  expect(page.find('Avatar').props.name).toBeUndefined()
  await page.change(page.find('TextField', 'First name'), 'Ida')
  expect(page.find('Avatar').props.name).toBe('Ida')
})

test('the type stands on the line of its field, with a label like it', async () => {
  const types = (await fresh()).all('Select').filter((one) => one.props.label === 'Type')
  expect(types.map((one) => one.props.compact)).toEqual([undefined, undefined])
})

test('two numbers of a new contact reach the server with their types', async () => {
  const page = await fresh((visit) => (visit.path === '/c' ? { value: 7 } : {}))
  await page.change(page.find('TextField', 'First name'), 'Ida')
  await page.change(page.find('TextField', 'Phone'), '+49 1555 1')
  await page.press(page.find('Button', '+ Phone'))
  const second = page.all('TextField').find((one) => one.props.label === 'Phone' && one.props.value === '')
  if (!second) throw new Error('no second number')
  await page.change(second, '+49 30 2')
  await page.press(page.find('Button', 'Save'))
  expect(page.visits.find((visit) => visit.path === '/c')?.data).toMatchObject({ fields: { phones: [{ label: 'mobile', value: '+49 1555 1' }, { label: 'home', value: '+49 30 2' }] } })
})

test('the picture of a person is large enough on a phone', async () => {
  const page = await openPage({ view: 'People', narrow: true, data: JSON.parse(JSON.stringify({ colleagues: [], frame, query: { q: '', label: '', book: '', view: '', page: 0 }, found: { rows: [row], total: 1, page: 0, pages: 1, letters: [] } })) })
  expect(page.find('ListItem', 'Ida Lund').props.leading).toMatchObject([{ kind: 'avatar', size: 'medium' }])
})

test('on a phone an address has the whole line, its type stands below', async () => {
  const inRow = async (narrow: boolean) => {
    const page = await openPage({ view: 'EditPerson', narrow, data: JSON.parse(JSON.stringify({ frame, person: null, label: '', book: '', name: '', picture: '' })) })
    const field = page.find('TextField', 'Email')
    const holder = page.all('Stack').find((one) => one.children.includes(field.id))
    return page.all('Row').some((one) => one.children.includes(holder?.id ?? field.id))
  }
  expect([await inRow(false), await inRow(true)]).toEqual([true, false])
})

test('on a phone the type comes with the first letter and stays when it is taken away again', async () => {
  const page = await openPage({ view: 'EditPerson', narrow: true, data: JSON.parse(JSON.stringify({ frame, person: null, label: '', book: '', name: '', picture: '' })) })
  const types = () => page.all('Select').filter((one) => one.props.label === 'Type').length
  expect(types()).toBe(0)
  await page.change(page.find('TextField', 'Phone'), '+')
  expect(types()).toBe(1)
  await page.change(page.find('TextField', 'Phone'), '')
  expect(types()).toBe(1)
  await page.press(page.find('Button', '+ Email'))
  expect(types()).toBe(3)
})

test('a photo is taken from Files without losing what was typed', async () => {
  const page = await fresh(({ method, path }) => (method === 'get' && path.includes('picture=') ? { data: JSON.parse(JSON.stringify({ frame, person: null, label: '', book: '', name: '', picture: '12' })) } : {}))
  await page.fire(page.find('TextField', 'First name'), 'change', 'Ida')
  await page.press(page.find('Button', 'Photo from Files'))
  await page.fire(page.find('FilePicker'), 'choose', { id: '12' })
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/new?picture=12', only: ['picture'] })
  expect(page.find('TextField', 'First name').props.value).toBe('Ida')
  expect(page.find('Surface', 'Photo').props.files).toEqual({ photo: 'picked' })
})
