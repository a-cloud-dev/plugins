import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import type { ImportRun } from './import-run.tsx'
import './index.tsx'
import { gathered } from './import-notes.tsx'
import { config, frame, issue, project } from './samples.ts'

const listed = { q: '', offset: 0, error: null, exported: '', page: { issues: [issue(1, 10, 'maya')], total: 1 } }
const looked = { columns: [{ title: 'Summary', field: 'summary', example: 'Rope' }], rows: 4, known: 0, failed: [], strangers: [], notes: [], types: [], statuses: [], openDate: null }
const run: ImportRun = { id: 7, name: 'pier.csv', state: 'running', reason: '', done: 200, total: 300, created: 199, known: 0, failed: [], notes: [] }

async function listPage(importing: ImportRun | null, answer: Reply = { value: looked }, role = project.role) {
  return openPage({ view: 'ProjectIssues', data: { frame, project: { ...project, role }, config, people: [{ id: 'maya', name: 'Maya Lind' }], found: listed, importing, panel: null }, visit: ({ method, path }) => (path.endsWith('/columns') ? answer : method === 'post' ? { value: run } : {}) })
}

type Page = Awaited<ReturnType<typeof listPage>>

const texts = (page: Page) => page.all('Text').flatMap(({ children }) => children)

async function picked(page: Page) {
  await page.fire(page.all('Menu').find((one) => one.props.items.some(({ id }) => id === 'import'))!, 'choose', 'import')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'up1', name: 'pier.csv', size: 9 }])
  return page
}

test('the import begins once and the page is asked for its state', async () => {
  const page = await picked(await listPage(null))
  expect(texts(page)).toContain('4 new issues')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  const sent = page.visits.filter(({ path }) => path.endsWith('/import'))
  expect(sent.map(({ data, files }) => [data, files])).toEqual([[{ statuses: true, columns: [{ title: 'Summary', field: 'summary' }], people: [], types: [], stages: [] }, ['up1']]])
  expect(page.visits.at(-1)?.method).toBe('get')
  page.close()
})

test('an import that goes on is shown above the list and can be stopped', async () => {
  const page = await listPage(run)
  expect(page.find('Callout', 'pier.csv is being imported')).toBeDefined()
  expect(page.find('ProgressBar', '200 of 300 rows').props.value).toBeCloseTo(2 / 3)
  await page.press(page.find('Button', 'Show'))
  expect(page.find('Dialog', 'pier.csv is being imported')).toBeDefined()
  await page.press(page.find('Button', 'Stop'))
  expect(page.visits.at(-1)).toMatchObject({ path: '/WEB/import/7', data: { word: 'stop' } })
  page.close()
})

test('a stopped import says what is there and goes on', async () => {
  const page = await listPage({ ...run, state: 'failed', reason: 'You may no longer change issues.' })
  await page.press(page.find('Button', 'Show'))
  expect(texts(page)).toEqual(expect.arrayContaining(['You may no longer change issues.', '199 issues imported', 'What came so far stays. The rest follows when you go on.']))
  await page.press(page.find('Button', 'Go on'))
  expect(page.visits.at(-1)?.data).toMatchObject({ word: 'resume' })
  page.close()
})

test('the result names what was skipped and goes away once it was read', async () => {
  const failed = [{ row: 3, message: 'The title is missing.', n: 2 }]
  const notes = [{ row: 2, message: 'Zoe is not a member.', n: 77 }]
  const page = await listPage({ ...run, state: 'done', done: 300, created: 290, known: 7, failed, notes })
  await page.press(page.find('Button', 'Show'))
  expect(texts(page)).toEqual(expect.arrayContaining(['290 issues imported', '7 issues of the file are here already and stay as they are.', '3 rows skipped', 'Row 3 and 2 more: The title is missing.', 'Row 2 and 77 more: Zoe is not a member.']))
  await page.press(page.find('Button', 'Close'))
  expect(page.visits.at(-1)?.data).toMatchObject({ word: 'close' })
  page.close()
})

test('a file that is here already cannot be imported again', async () => {
  const page = await picked(await listPage(null, { value: { ...looked, known: 4 } }))
  expect(texts(page)).toContain('Everything in this file is here already.')
  expect(page.find('Button', 'Import').props.disabled).toBe(true)
  page.close()
})

test('a file with other names asks for the title and sends what was chosen', async () => {
  const columns = [{ title: 'Zustand', field: '', example: 'Done' }, { title: 'Was', field: '', example: 'Anker putzen' }]
  const page = await picked(await listPage(null, { value: { ...looked, columns, strangers: ['Mia Berg', 'Zoe Park'] } }))
  expect(page.all('Section').some(({ props }) => String(props.hint).startsWith('No column of this file is known here.'))).toBe(true)
  expect(page.find('Button', 'Import').props.disabled).toBe(true)
  await page.change(page.find('Select', 'Was'), 'summary')
  await page.change(page.find('Select', 'Mia Berg'), 'maya')
  expect(page.find('Button', 'Import').props.disabled).toBe(false)
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  const sent = page.visits.find(({ path }) => path.endsWith('/import'))
  expect(sent?.data).toMatchObject({ columns: [{ title: 'Zustand', field: '' }, { title: 'Was', field: 'summary' }], people: [{ name: 'Mia Berg', id: 'maya' }] })
  page.close()
})

test('fields that stay behind are named, what Jira keeps for itself is not', async () => {
  const titles = ['Custom field (Berth)', 'Custom field (Rank)', 'Project key', 'Assignee Id', 'Votes', 'Environment']
  const columns = [...looked.columns, ...titles.map((title) => ({ title, field: '', example: 'x' }))]
  const page = await picked(await listPage(null, { value: { ...looked, columns, rows: 1400 } }))
  expect(texts(page)).toEqual(expect.arrayContaining(['1,400 new issues', '1 of 7 columns are used', 'Not used: Berth, Environment']))
  page.close()
})

test('an unknown status is added or becomes one that is here', async () => {
  const [first] = config.statuses
  const statuses = [{ name: 'Waiting', status: first!.id }, { name: 'Parked', status: first!.id }]
  const page = await picked(await listPage(null, { value: { ...looked, statuses } }))
  expect(page.find('Select', 'Waiting').props.value).toBe('new')
  await page.change(page.find('Select', 'Waiting'), String(first!.id))
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  const sent = () => page.visits.filter(({ path }) => path.endsWith('/import')).at(-1)?.data
  expect(sent()).toMatchObject({ stages: [{ name: 'Waiting', status: first!.id }] })
  page.close()
  const member = await picked(await listPage(null, { value: { ...looked, statuses } }, 2))
  expect(member.find('Select', 'Parked').props.value).toBe(String(first!.id))
  expect(texts(member).some((text) => String(text).startsWith('What the project does not have is left out'))).toBe(true)
  member.close()
})

test('the same remark is told once with the number of its rows', () => {
  const notes = [{ row: 2, message: 'Zoe is not a member.' }, { row: 3, message: 'No link.' }, { row: 9, message: 'Zoe is not a member.' }]
  expect(gathered(notes)).toEqual([{ row: 2, message: 'Zoe is not a member.', n: 1 }, { row: 3, message: 'No link.', n: 0 }])
})
