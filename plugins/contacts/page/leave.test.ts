import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { NOTHING, type FrameData } from './shared/types.ts'

const book = { id: 'b1', name: 'Contacts', description: '', colour: '#427bfa', role: 'owner' as const, owner: 'Anna', usual: true, count: 2, shares: [] }
const frame: FrameData = { books: [book], labels: [{ name: 'Choir', count: 1 }], prefs: { sort: 'first', columns: ['email', 'phone'] }, total: 2, undo: null, has_written: true }
const fields = { ...NOTHING, name: 'Ida Lund', given: 'Ida', family: 'Lund', emails: [{ label: 'work', value: 'ida@example.com' }] }
const person = { id: 1, version: 'v1', book: 'b1', book_name: 'Contacts', can_write: true, fields, photo: false, updated_at: '2026-01-01T00:00:00Z', reference: '/person?book=b1&uid=u1', damaged: false, hidden: false }

const written = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.filter((visit) => visit.method !== 'get')
const edit = (changes: object = {}, visit?: (visit: Visit) => Reply) => openPage({ view: 'EditPerson', data: JSON.parse(JSON.stringify({ frame, person, label: '', book: '', name: '', picture: '', ...changes })), visit })

test('what was typed into a form and not saved is asked about before it is thrown away', async () => {
  const page = await edit()
  const asked = () => page.all('Dialog').some((one) => one.props.title === 'Discard your changes?')
  expect(page.find('Page').props.unsaved).toBe(false)
  await page.change(page.find('TextField', 'Job title'), 'Gardener')
  expect(page.find('Page').props.unsaved).toBe(true)
  for (const leave of [() => page.press(page.find('Button', 'Cancel')), () => page.press(page.find('NavAction', 'New contact'))]) {
    await leave()
    expect([asked(), page.visits]).toEqual([true, []])
    await page.fire(page.find('Dialog', 'Discard your changes?'), 'close', null)
    expect([asked(), page.find('TextField', 'Job title').props.value]).toEqual([false, 'Gardener'])
  }
  await page.press(page.find('Button', 'Cancel'))
  await page.fire(page.find('Dialog', 'Discard your changes?'), 'confirm', null)
  expect(page.visits).toMatchObject([{ method: 'get', path: '/c/1' }])
})

test('a form nobody wrote in is left without a question', async () => {
  const page = await edit()
  await page.press(page.find('Button', 'Cancel'))
  expect(page.all('Dialog').map((one) => one.props.title)).toEqual(['Photo'])
  expect(page.visits).toHaveLength(1)
})

test('a label nobody has yet is made while editing', async () => {
  const page = await edit({ person: null, name: 'Ida' }, () => ({ value: 7 }))
  await page.fire(page.find('MultiSelectField', 'Labels'), 'create', 'Rowing')
  expect(page.find('MultiSelectField', 'Labels').props.values).toEqual(['Rowing'])
  await page.press(page.find('Button', 'Save'))
  expect(page.visits[0]?.data).toMatchObject({ fields: { labels: ['Rowing'] } })
})
