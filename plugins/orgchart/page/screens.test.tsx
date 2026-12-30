import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { columnsOf } from './shared/made-up.ts'
import type { Board, Card, Exchange, Frame } from './shared/types.ts'
import './index.tsx'

const frame: Frame = { id: 4, name: 'Harbour works', charts: [{ id: 4, name: 'Harbour works' }], is_administrator: true, may_edit: true, may_share: true, part: 'all', own: null, today: '2026-12-30' }
const columns = columnsOf([
  ['Mara Lindqvist', 'Director', 'Management', -1],
  ['Jonas Barkholt', 'Head of Production', 'Production', 0],
  ['Elif Yildirim', 'Head of Sales', 'Sales', 0],
  ['Moritz Lohmann', 'Clerk', 'Production', 1],
  ['', 'Welder', 'Production', 1],
])
const board: Board = { frame, show: 'chart', at: null, columns, card: null }
const sitting = { person: null, name: 'Moritz Lohmann', address: 'moritz@example.org', phone: '+49 40 5550 110', place: 'Kiel', since: '2020-02-01' }
const card: Card = {
  seat: 4, title: 'Clerk', department: 'Production', place: '', roles: ['First aid'], holders: [sitting],
  lead: { seat: 2, label: 'Jonas Barkholt', title: 'Head of Production' }, second: null, deputy: null, stands_in: [],
  may_change: true, is_own: false, mine: null, may_own: false, waiting: [],
}
const done = { step: 's1', seat: 4, planned: null }
type Page = Awaited<ReturnType<typeof openPage>>
const titles = (page: Page) => page.all('ListItem').map(({ props }) => props.title).sort()
const told = (page: Page) => page.all('Toast').map(({ props }) => props.message)

test('dragging sends the move, and one press takes it back', async () => {
  const page = await openPage({ view: 'Board', data: board, visit: ({ call }) => (call ? { value: done } : {}) })
  await page.fire(page.find('Surface'), 'message', { type: 'move', data: { seat: 4, lead: 3 } })
  expect(page.visits.findLast(({ method }) => method === 'put')).toMatchObject({ path: '/c/4/seats/4', data: { patch: { lead: 3 } } })
  expect(told(page)).toEqual(['Moritz Lohmann moved to Elif Yildirim'])
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/c/4/undo', data: { step: 's1' } })
  page.close()
})

test('a move below oneself is not even sent', async () => {
  const page = await openPage({ view: 'Board', data: board })
  await page.fire(page.find('Surface'), 'message', { type: 'move', data: { seat: 2, lead: 4 } })
  expect(page.visits.filter(({ method }) => method === 'put')).toEqual([])
  page.close()
})

test('an undo that would overwrite somebody says so and offers the newest state', async () => {
  const why = 'This was changed again since, so it cannot be undone'
  const page = await openPage({ view: 'Board', data: board, visit: ({ call, path }) => (path.endsWith('/undo') ? { errors: { error: why } } : call ? { value: done } : {}) })
  await page.fire(page.find('Surface'), 'message', { type: 'move', data: { seat: 4, lead: 3 } })
  await page.fire(page.find('Toast'), 'action', null)
  expect(told(page)).toEqual([why])
  expect(page.find('Toast').props.action).toBe('Show the newest')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/c/4?at=4' })
  page.close()
})

test('a person is found by title', async () => {
  const page = await openPage({ view: 'Board', data: board })
  await page.fire(page.find('Page'), 'searchchange', 'head sales')
  expect(page.find('Page').props.search?.hits?.map(({ label }) => label)).toEqual(['Elif Yildirim'])
  page.close()
})

test('the phone walks down, up and into the card', async () => {
  const page = await openPage({ view: 'Board', data: board, narrow: true })
  expect(titles(page)).toEqual(['Elif Yildirim', 'Jonas Barkholt', 'Mara Lindqvist'])
  await page.press(page.find('ListItem', 'Jonas Barkholt'))
  expect(titles(page)).toEqual(['Jonas Barkholt', 'Mara Lindqvist', 'Moritz Lohmann', 'Welder'])
  await page.press(page.find('ListItem', 'Moritz Lohmann'))
  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/c/4?at=4' })
  await page.press(page.find('ListItem', 'Mara Lindqvist'))
  expect(titles(page)).toEqual(['Elif Yildirim', 'Jonas Barkholt', 'Mara Lindqvist'])
  page.close()
})

test('only what was changed in the window is sent', async () => {
  const page = await openPage({ view: 'Board', data: { ...board, at: 4, card }, visit: ({ call, method }) => (call ? { value: method === 'get' ? card : done } : {}) })
  await page.fire(page.find('SidePanel'), 'action', 'edit')
  await page.change(page.find('TextField', 'Roles'), 'First aid, May order')
  await page.fire(page.find('Dialog'), 'confirm', null)
  expect(page.visits.findLast(({ method }) => method === 'put')?.data).toEqual({ patch: { roles: ['First aid', 'May order'] }, day: '' })
  page.close()
})

test('somebody who has a position is offered as second lead', async () => {
  const jonas = { id: '2', name: 'Jonas Barkholt', seat: 2 }
  const page = await openPage({ view: 'Board', data: { ...board, at: 3 }, visit: ({ call, path }) => (call ? { value: path.includes('/people?') ? [jonas] : done } : {}) })
  await page.press(page.find('NavAction'))
  await page.fire(page.find('PeopleField', 'Who has this position'), 'search', 'jonas')
  await page.change(page.find('PeopleField', 'Who has this position'), [{ id: '2', title: 'Jonas Barkholt' }] as never)
  expect(page.find('Callout').props.title).toContain('Jonas Barkholt')
  expect(page.find('Dialog').props.confirm?.disabled).toBe(true)
  await page.press(page.all('Button').filter(({ children }) => children.join('').includes('second'))[0] ?? page.find('Callout'))
  expect(page.visits.findLast(({ method }) => method === 'put')).toMatchObject({ path: '/c/4/seats/2', data: { patch: { second: 3 } } })
  page.close()
})

test('whoever may not edit is offered nothing to change', async () => {
  const page = await openPage({ view: 'Board', data: { ...board, frame: { ...frame, may_edit: false, may_share: false, is_administrator: false, part: 'nothing' }, at: 4, card: { ...card, may_change: false } }, locale: 'de' })
  expect(page.all('NavAction')).toEqual([])
  expect(page.find('SidePanel').props.actions ?? []).toEqual([])
  expect((page.find('SidePanel').props.menu ?? []).map(({ id }) => id)).toEqual(['copy'])
  page.close()
})

const lead: Frame = { ...frame, may_edit: false, may_share: false, is_administrator: false, part: 'below', own: 2 }
const answers = ({ call, method }: { call?: boolean; method: string }) => (call ? { value: method === 'get' ? card : done } : {})

test('a lead corrects phone and place, and is offered nothing more', async () => {
  const mine = { ...columns, mine: [3, 4] }
  const page = await openPage({ view: 'Board', data: { ...board, frame: lead, columns: mine, at: 4, card }, visit: answers })
  expect(page.all('NavAction')).toEqual([])
  expect((page.find('SidePanel').props.menu ?? []).map(({ id }) => id)).toEqual(['copy'])
  await page.fire(page.find('SidePanel'), 'action', 'edit')
  expect(page.all('PeopleField').map(({ props }) => props.label)).not.toContain('Who has this position')
  expect(page.all('TextField').map(({ props }) => props.label).sort()).toEqual(['Phone', 'Place'])
  await page.change(page.find('TextField', 'Phone'), '12 34')
  await page.fire(page.find('Dialog'), 'confirm', null)
  expect(page.visits.findLast(({ method }) => method === 'put')?.data).toEqual({ patch: { holders: [{ ...sitting, phone: '12 34' }] }, day: '' })
  page.close()
})

test('changes are shown only to those who change something', async () => {
  const places = async (part: string) => {
    const page = await openPage({ view: 'Board', data: { ...board, frame: { ...lead, part } } })
    const found = page.all('NavItem').map(({ props }) => props.label)
    page.close()
    return found
  }
  expect(await places('below')).toContain('Changes')
  expect(await places('nothing')).not.toContain('Changes')
})

test('a new position keeps its day', async () => {
  const page = await openPage({ view: 'Board', data: board, visit: ({ call }) => (call ? { value: { step: '', seat: 0, planned: 7 } } : {}) })
  await page.press(page.find('NavAction'))
  await page.change(page.find('TextField', 'Title'), 'Driver')
  await page.change(page.find('DateField', 'From day (empty: now)'), '2027-02-01')
  await page.fire(page.find('Dialog'), 'confirm', null)
  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/c/4/seats', data: { patch: { title: 'Driver' }, day: '2027-02-01' } })
  expect(told(page)[0]).toContain('This will show from')
  expect(page.visits.filter(({ path }) => path.includes('at=0'))).toEqual([])
  page.close()
})

test('only whoever may call a waiting change off is offered it', async () => {
  const waiting = [{ id: 1, day: '2027-02-01', by: 'Ada Berg', problem: '', may_cancel: false }]
  const page = await openPage({ view: 'Board', data: { ...board, at: 4, card: { ...card, waiting } } })
  expect(page.all('Button').map(({ children }) => children.join(''))).not.toContain('Cancel this change')
  page.close()
})

test('the preview of a list tells what will change and what does not fit', async () => {
  const preview: Exchange['preview'] = {
    id: 9, name: 'company.csv', step: '', taken: 0, rows: 3,
    added: [{ line: 2, label: 'Nora Falk', title: 'Clerk', differences: [] }], added_count: 1,
    changed: [{ line: 3, label: 'Moritz Lohmann', title: 'Lead', differences: [{ field: 'title', before: 'Clerk', after: 'Lead' }] }], changed_count: 1,
    same_count: 1, problems: [{ line: 4, kind: 'circle', value: 'Jonas Barkholt' }], problem_count: 1, doubles: [], double_count: 0,
  }
  const page = await openPage({ view: 'Exchange', data: { frame, preview } })
  expect(titles(page).join('\n')).toContain('Nora Falk')
  expect(JSON.stringify(page.all('ListItem').map(({ props }) => props))).toContain('Title: Clerk → Lead')
  expect(JSON.stringify(page.all('ListItem').map(({ props }) => props))).toContain('there would be a circle')
  await page.press(page.all('Button').filter(({ children }) => children.join('').startsWith('Take over'))[0] ?? page.find('Exchange' as never))
  expect(page.visits.findLast(({ method }) => method === 'post')?.path).toBe('/c/4/import/9')
  page.close()
})

test('whoever is perhaps there already can be joined before the list is taken over', async () => {
  const double = { line: 2, name: 'Ben Cole', address: 'b.cole@elsewhere.example', seat: 4, title: 'Store', held: '', joined: false }
  const preview: Exchange['preview'] = { id: 9, name: 'list.csv', step: '', taken: 0, rows: 2, added: [], added_count: 2, changed: [], changed_count: 0, same_count: 0, problems: [], problem_count: 0, doubles: [double, { ...double, line: 3 }], double_count: 2 }
  const page = await openPage({ view: 'Exchange', data: { frame, preview } })
  const box = page.all('Checkbox').find(({ props }) => String(props['label']).startsWith('Row 2')) ?? page.find('Exchange' as never)
  expect(box.props['label']).toBe('Row 2 is the same person as Ben Cole, Store')
  await page.change(box, true)
  const sent = () => page.visits.findLast(({ method }) => method === 'put')
  expect(sent()).toMatchObject({ path: '/c/4/import/9/same', data: { line: 2, joined: true } })
  await page.press(page.all('Button').filter(({ children }) => children.join('') === 'All are the same')[0] ?? box)
  expect(sent()).toMatchObject({ data: { line: null, joined: true } })
  page.close()
})

test('a chart that is too large for one answer is asked for in parts', async () => {
  const first = { ...columnsOf([['Mara Lindqvist', 'Director', 'Management', -1]]), total: 2 }
  const rest = { ...columnsOf([['Jonas Barkholt', 'Head of Production', 'Production', 0]]), ids: [2], total: 2 }
  const page = await openPage({ view: 'Board', data: { ...board, columns: first }, narrow: true, visit: ({ path }) => (path === '/c/4/columns?from=1' ? { value: rest } : {}) })
  expect(titles(page)).toEqual(['Jonas Barkholt', 'Mara Lindqvist'])
  page.close()
})
