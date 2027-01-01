import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { columnsOf } from './shared/made-up.ts'
import type { Export, Frame } from './shared/types.ts'
import './index.tsx'

const frame: Frame = { id: 4, name: 'Harbour works', charts: [], is_administrator: false, may_edit: false, may_share: false, part: 'nothing', own: null, today: '2026-12-30' }
const columns = columnsOf([
  ['Mara Lindqvist', 'Director', 'Management', -1],
  ['Jonas Barkholt', 'Head of Production', 'Production', 0],
])
const data: Export = { frame, columns, from: null, kept: [], made: false }
type Page = Awaited<ReturnType<typeof openPage>>
const menu = (page: Page, label: string) => page.find('Menu', label)
const posts = (page: Page) => page.visits.filter(({ method }) => method === 'post')
const make = (page: Page, kind: string) => page.fire(page.find('Surface'), 'message', { type: 'made', data: { kind, file: 'up1' } })

test('a drawing is made first and then saved on the device', async () => {
  const page = await openPage({ view: 'Export', data })
  await page.fire(menu(page, 'Save on this device'), 'choose', 'pdf')
  expect(posts(page)).toEqual([])
  await make(page, 'pdf')
  expect(posts(page)).toMatchObject([{ path: '/c/4/export', data: { kind: 'pdf' }, download: 'made' }])
  await make(page, 'pdf')
  expect(posts(page)).toHaveLength(1)
  page.close()
})

test('a file that comes late is offered to press', async () => {
  const page = await openPage({ view: 'Export', data: { ...data, made: true }, visit: () => ({ errors: { download: 'late' } }) })
  await page.fire(menu(page, 'Save on this device'), 'choose', 'csv')
  expect(page.find('FileLink').props).toMatchObject({ file: 'made' })
  expect(page.all('Toast')).toEqual([])
  page.close()
})

test('the first time it asks for a folder and then saves there', async () => {
  const page = await openPage({ view: 'Export', data, visit: ({ data: sent }) => (JSON.stringify(sent ?? {}).includes('folder') ? { props: { kept: [{ kind: 'csv', file: '12', name: 'Harbour works.csv' }] } } : { errors: { folder: 'where' } }) })
  await page.fire(menu(page, 'Save in Files'), 'choose', 'csv')
  expect(page.find('FilePicker').props.open).toBe(true)
  await page.fire(page.find('FilePicker'), 'choose', { id: 9, write: true })
  expect(posts(page).at(-1)).toMatchObject({ path: '/c/4/export/files', data: { kind: 'csv', folder: '9' } })
  expect(page.find('FilePicker').props.open).toBe(false)
  page.close()
})

test('a picture that would be too large says what to do', async () => {
  const page = await openPage({ view: 'Export', data })
  await page.fire(menu(page, 'Save on this device'), 'choose', 'png')
  await page.fire(page.find('Surface'), 'message', { type: 'failed', data: 'large' })
  expect(page.find('Toast').props.message).toContain('too large')
  page.close()
})
