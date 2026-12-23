import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

test('a long file is imported in pieces, stops at a refusal and goes on from there', async () => {
  let refused = true
  const answer = (from: number): Reply => {
    if (from === 0) return { value: { created: 199, failed: [{ row: 9, message: 'Unknown type.' }], notes: [], total: 300, next: { from: 200, first: 5 } } }
    if (refused) return { errors: { visit: 'Not now.' } }
    return { value: { created: 100, failed: [{ row: 3, message: 'Unknown type.' }], notes: [], total: 300, next: null } }
  }
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [issue(1, 10, 'maya')], total: 1 } }
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null }, visit: ({ method, path, data }) => (path.endsWith('/columns') ? { value: { columns: [], rows: 300 } } : method === 'post' ? answer(Number(data?.['from'])) : {}) })
  const menu = page.all('Menu').find((one) => one.props.items.some(({ id }) => id === 'import'))!
  await page.fire(menu, 'choose', 'import')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'up1', name: 'five.csv', size: 9 }])
  const form = page.all('Form').at(-1)!
  await page.fire(form, 'submit', null)

  expect(page.find('ProgressBar', '200 of 300 rows').props.value).toBeCloseTo(2 / 3)
  expect(page.all('Form').at(-1)?.props.error).toBe('Not now.')
  refused = false
  expect(page.find('Button', 'Go on').props.disabled).toBe(false)
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  const sent = page.visits.filter(({ path }) => path.endsWith('/import'))
  expect(sent.map(({ data, files }) => [data, files])).toEqual([[{ from: 0, first: 0, statuses: true, columns: [] }, ['up1']], [{ from: 200, first: 5, statuses: true, columns: [] }, ['up1']], [{ from: 200, first: 5, statuses: true, columns: [] }, ['up1']]])
  expect(page.all('Text').flatMap((node) => node.children)).toContain('299 issues imported, 2 rows skipped')
  const order = page.find('List', 'Skipped rows').children
  const rows = page.all('ListItem').toSorted((one, other) => order.indexOf(one.id as never) - order.indexOf(other.id as never))
  expect(rows.map((node) => node.props.title).filter((title) => title.startsWith('Row'))).toEqual(['Row 3: Unknown type.', 'Row 9: Unknown type.'])
  page.close()
})

test('closing the dialog stops the import after the running piece', async () => {
  let pieces = 0
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [issue(1, 10, 'maya')], total: 1 } }
  const piece = (): Reply => {
    pieces += 1
    return { value: { created: 200, failed: [], notes: [], total: 1600, next: pieces === 8 ? null : { from: pieces * 200, first: 5 } } }
  }
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null }, visit: ({ method, path }) => (path.endsWith('/columns') ? { value: { columns: [], rows: 1600 } } : method === 'post' ? piece() : {}) })
  await page.fire(page.all('Menu').find((one) => one.props.items.some(({ id }) => id === 'import'))!, 'choose', 'import')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'up1', name: 'five.csv', size: 9 }])
  const dialog = page.find('Dialog', 'Import issues')
  void page.fire(page.all('Form').at(-1)!, 'submit', null)
  await page.fire(dialog, 'close', null)
  expect(page.all('Dialog').filter(({ props }) => props.title === 'Import issues')).toEqual([])
  expect(pieces).toBeLessThan(4)
  page.close()
})

test('a file with other names asks for the summary and sends what was chosen', async () => {
  const columns = [{ title: 'Zustand', field: 'status', example: 'Done' }, { title: 'Was', field: '', example: 'Anker putzen' }]
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [issue(1, 10, 'maya')], total: 1 } }
  const done = { created: 1, failed: [], notes: [], total: 1, next: null }
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null }, visit: ({ method, path }) => (path.endsWith('/columns') ? { value: { columns, rows: 1 } } : method === 'post' ? { value: done } : {}) })
  await page.fire(page.all('Menu').find((one) => one.props.items.some(({ id }) => id === 'import'))!, 'choose', 'import')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'up1', name: 'own.csv', size: 9 }])
  expect(page.find('Button', 'Import').props.disabled).toBe(true)
  await page.change(page.find('Select', 'Was'), 'summary')
  expect(page.find('Button', 'Import').props.disabled).toBe(false)
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toEqual({ from: 0, first: 0, statuses: true, columns: [{ title: 'Zustand', field: 'status' }, { title: 'Was', field: 'summary' }] })
  page.close()
})
