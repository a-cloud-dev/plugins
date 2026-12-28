import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const NOTES = [{ row: 0, message: 'Two files stay behind.' }, { row: 3, message: 'No date.' }]
const listed = { q: '', offset: 0, error: null, exported: '', page: { issues: [issue(1, 10, 'maya')], total: 1 } }

async function opened(answer: (data: Record<string, unknown> | undefined) => Reply) {
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found: listed, panel: null }, visit: ({ method, path, data }) => (path.endsWith('/columns') ? answer(data) : method === 'post' ? { value: { created: 1, failed: [], notes: NOTES, total: 1, next: null } } : {}) })
  await page.fire(page.all('Menu').find((one) => one.props.items.some(({ id }) => id === 'import'))!, 'choose', 'import')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'up1', name: 'jira.csv', size: 9 }])
  return page
}

const found = { columns: [{ title: 'Summary', field: 'summary', example: 'Rope' }], rows: 1, strangers: [], notes: [], types: [], openDate: null }

test('dates that can be read in two ways are asked for before the import', async () => {
  const page = await opened((data) => ({ value: { ...found, openDate: data?.['dates'] === undefined ? '6/5/2025' : null } }))
  expect(page.find('Section', 'Dates like 6/5/2025')).toBeDefined()
  expect(page.find('Button', 'Import').props.disabled).toBe(true)
  await page.change(page.find('Select', 'Order'), 'month')
  expect(page.find('Button', 'Import').props.disabled).toBe(false)
  expect(page.find('Select', 'Order').props.value).toBe('month')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ dates: 'month' })
  page.close()
})

test('what stays behind is told before the import and after it', async () => {
  const page = await opened(() => ({ value: { ...found, notes: NOTES } }))
  const titles = () => page.all('Text').flatMap(({ children }) => children)
  expect(page.find('Section', 'What changes on the way')).toBeDefined()
  expect(titles()).toEqual(expect.arrayContaining(['Two files stay behind.', 'Row 3: No date.']))
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.find('Section', 'Imported with a change')).toBeDefined()
  expect(titles()).toEqual(expect.arrayContaining(['Two files stay behind.', 'Row 3: No date.']))
  page.close()
})

test('an unknown type shows its guessed level and takes another one', async () => {
  const page = await opened(() => ({ value: { ...found, types: [{ name: 'Epik', level: 0 }, { name: 'Spike', level: 1 }] } }))
  expect(page.find('Select', 'Epik').props.value).toBe('0')
  await page.change(page.find('Select', 'Spike'), '2')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ types: [{ name: 'Epik', level: 0 }, { name: 'Spike', level: 2 }] })
  page.close()
})
