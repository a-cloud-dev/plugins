import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const recent = [
  { file: '4', name: 'Trip.docx', kind: 'document', seen: '2026-12-01T10:00:00Z', pinned: true },
  { file: '5', name: 'Costs.xlsx', kind: 'sheet', seen: '2026-12-02T10:00:00Z', pinned: false },
]

test('a new document goes to the folder used last', async () => {
  const page = await openPage({ view: 'Start', data: { kind: null, recent: [], folder: { id: '9', name: 'Letters' } } })

  await page.fire(page.find('Surface'), 'message', { type: 'new', data: 'document' })

  expect(page.visits).toEqual([{ method: 'post', path: '/new', data: { kind: 'document', template: null, name: null, folder: '9', language: 'en' } }])
  page.close()
})

test('without a folder the first new file asks for one', async () => {
  const page = await openPage({ view: 'Start', data: { kind: 'sheet', recent: [], folder: null } })

  await page.fire(page.find('Surface'), 'message', { type: 'new', data: 'sheet' })
  await page.fire(page.all('FilePicker').find((picker) => picker.props.open === true) ?? page.find('FilePicker'), 'choose', { id: 12, write: true })

  expect(page.visits).toEqual([{ method: 'post', path: '/new', data: { kind: 'sheet', template: null, name: null, folder: '12', language: 'en' } }])
  page.close()
})

test('New offers the three kinds, and to open a file there already is', async () => {
  const page = await openPage({ view: 'Start', data: { kind: 'sheet', recent: [], folder: { id: '9', name: 'Letters' } } })
  const action = page.find('NavAction')
  expect(action.props.label).toBe('New')
  expect((action.props.items as { id: string }[]).map(({ id }) => id)).toEqual(['document', 'sheet', 'slides', 'file'])

  await page.fire(action, 'choose', 'slides')
  await page.fire(page.find('NavAction'), 'choose', 'file')

  expect(page.visits).toEqual([{ method: 'post', path: '/new', data: { kind: 'slides', template: null, name: null, folder: '9', language: 'en' } }])
  expect(page.all('FilePicker').find((picker) => picker.props.open === true)?.props.kind).toBe('file')
  page.close()
})

test('files are listed and pinned', async () => {
  const page = await openPage({ view: 'Start', data: { kind: null, recent, folder: null } })

  await page.fire(page.find('ListItem', 'Costs.xlsx'), 'action', 'pin')

  expect(page.all('ListItem').map((item) => item.props.title).sort()).toEqual(['Costs.xlsx', 'Trip.docx'])
  expect(page.visits).toEqual([{ method: 'post', path: '/recent/5/pin', data: { pinned: true } }])
  page.close()
})

test('a template gives the new file its name', async () => {
  const page = await openPage({ view: 'Start', data: { kind: null, recent: [], folder: { id: '9', name: 'Letters' } } })

  await page.fire(page.find('Surface'), 'message', { type: 'new', data: 'sheet:budget' })

  expect(page.visits).toEqual([{ method: 'post', path: '/new', data: { kind: 'sheet', template: 'budget', name: 'Budget', folder: '9', language: 'en' } }])
  page.close()
})

test('a folder Office may only read is not taken, and the question stays', async () => {
  const page = await openPage({ view: 'Start', data: { kind: 'sheet', recent: [], folder: null } })
  const asked = () => page.all('FilePicker').find((picker) => picker.props.open === true)

  await page.fire(page.find('Surface'), 'message', { type: 'new', data: 'sheet' })
  await page.fire(asked() ?? page.find('FilePicker'), 'choose', { id: 12, write: false })

  expect(page.visits).toEqual([])
  expect(page.find('Toast').props.message).toContain('only read')
  expect(asked()?.props.write).toBe('needed')
  page.close()
})

test('the search asks for every file ever opened, and more are shown on request', async () => {
  const old = { file: '9', name: 'Harbour plan.docx', kind: 'document', seen: '2024-12-01T10:00:00Z', pinned: false }
  const page = await openPage({
    view: 'Start',
    data: { kind: 'document', recent, more: true, folder: null },
    visit: ({ path, data }) => (path === '/recent' ? { value: (data as { words: string }).words ? { recent: [old], more: false } : { recent: [...recent, old], more: false } } : {}),
  })
  const titles = () => page.all('ListItem').map((item) => String(item.props.title)).sort()
  await page.fire(page.find('Button', 'Show more'), 'press', null)
  expect(titles()).toEqual(['Costs.xlsx', 'Harbour plan.docx', 'Trip.docx'])
  expect(() => page.find('Button', 'Show more')).toThrow()

  await page.fire(page.find('Page'), 'searchchange', 'harbour')
  expect(titles()).toEqual(['Harbour plan.docx'])
  expect(page.all('Surface')).toHaveLength(0)
  expect(page.visits.map(({ path, data }) => [path, data])).toEqual([
    ['/recent', { kind: 'document', words: '', limit: 200 }],
    ['/recent', { kind: 'document', words: 'harbour', limit: 100 }],
  ])
  page.close()
})
