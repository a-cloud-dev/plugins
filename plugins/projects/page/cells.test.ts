import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, issue, project } from './samples.ts'

const people = [{ id: 'maya', name: 'Maya' }, { id: 'ada', name: 'Ada' }]
const statuses = [...config.statuses, { id: 12, name: 'Checked', category: 'progress', position: 2 }]
const first = { ...issue(1, 10, 'maya'), dueDate: '2026-05-04', points: 3 }
const rows = [first, issue(2, 10, null), { ...issue(3, 11, null), resolved: true }]
const offers = [{ to: [11], issues: [1, 2] }, { to: [], issues: [3] }]
const found = { q: '', offset: 0, error: null, exported: '', page: { issues: rows, total: 3 }, offers }
const own = { id: 9, name: 'Berth', kind: 'text', options: [] }
const list = { frame, project, config: { ...config, statuses, fields: [own] }, people, found, panel: null }

type Page = Awaited<ReturnType<typeof openPage>>
type Asked = { path: string; data?: unknown }

const all = ({ path }: Asked): Reply => (path === '/bulk' ? { value: { changed: 1, failed: 0 } } : {})
const table = (page: Page, label = 'Issues') => page.find('Table', label)
const column = (page: Page, key: string, label?: string) => table(page, label).props.columns.find((entry) => entry.key === key)
const cell = (page: Page, row: number, key: string, label?: string) => {
  const { columns, rows } = table(page, label).props
  return rows.find(({ id }) => id === String(row))?.cells[columns.findIndex((entry) => entry.key === key)]
}
const values = (given: unknown) => (given as { value: string }[] | undefined)?.map(({ value }) => value)
const edit = (page: Page, row: string, column: string, text: string) => page.fire(table(page), 'edit', { row, column, text })
const sent = (page: Page) => page.visits.filter(({ path }) => path === '/bulk').map(({ data }) => data)

test('a status offers the permitted steps and equal rows share them', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list })
  expect(values(column(page, 'status')?.choices)).toEqual(['10', '11'])
  expect(cell(page, 1, 'status')).toEqual({ value: '10' })
  expect(cell(page, 2, 'status')).toEqual({ value: '10' })
  expect(cell(page, 3, 'status')).toMatchObject({ kind: 'chip', label: 'Done' })
  page.close()
})

test('assignee, priority and due date are chosen in their cells', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list, visit: all })
  expect(values(column(page, 'assignee')?.choices)).toEqual(['', 'maya', 'ada'])
  expect(cell(page, 1, 'assignee')).toEqual({ value: 'maya' })
  expect(values(column(page, 'priority')?.choices)).toEqual(['5', '4', '3', '2', '1'])
  expect(cell(page, 1, 'due')).toMatchObject({ day: '2026-05-04' })
  expect(cell(page, 2, 'due')).toEqual({ day: null })
  for (const [key, text] of [['status', '11'], ['assignee', 'ada'], ['assignee', ''], ['priority', '5'], ['due', '2026-06-01'], ['due', '']] as const) await edit(page, '1', key, text)
  expect(sent(page)).toEqual([{ statusId: 11 }, { patch: { assigneeId: 'ada' } }, { patch: { assigneeId: null } }, { patch: { priority: 5 } }, { patch: { dueDate: '2026-06-01' } }, { patch: { dueDate: null } }].map((change) => ({ bulk: { ids: [1], ...change } })))
  page.close()
})

test('a change in a cell is undone with what stood there, and only if nobody changed it since', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: { ...list, found: { ...found, page: { total: 3, issues: [{ ...first, more: { own: [{ name: 'Berth', kind: 'text', value: 'A' }], components: [], versions: [] } }, ...rows.slice(1)] } } }, visit: all })
  await edit(page, '1', 'due', '2026-06-01')
  expect(page.find('Toast').props).toMatchObject({ message: '1 issue changed', action: 'Undo' })
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page).at(-1)).toEqual({ bulk: { ids: [1], patch: { dueDate: '2026-05-04' }, given: { patch: { dueDate: '2026-06-01' } } } })
  await page.fire(page.find('Menu', 'View'), 'choose', 'column:own:Berth')
  await edit(page, '1', 'own:Berth', 'B')
  await page.fire(page.find('Toast'), 'action', null)
  expect(sent(page).at(-1)).toEqual({ bulk: { ids: [1], patch: { values: { 9: 'A' } }, given: { patch: { values: { 9: 'B' } } } } })
  page.close()
})

test('nothing is asked for what did not change', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list, visit: all })
  for (const [key, text] of [['status', '10'], ['assignee', 'maya'], ['priority', '3'], ['due', '2026-05-04']] as const) await edit(page, '1', key, text)
  expect(sent(page)).toEqual([])
  page.close()
})

test('who may only read sees plain cells', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: { ...list, project: { ...project, role: 1 }, found: { ...found, offers: [] } } })
  expect(cell(page, 1, 'status')).toMatchObject({ kind: 'chip' })
  expect(cell(page, 1, 'assignee')).toMatchObject({ kind: 'avatar' })
  expect(cell(page, 1, 'due')).toMatchObject({ kind: 'tag' })
  expect(table(page).props.columns.some((entry) => entry.choices !== undefined)).toBe(false)
  page.close()
})

test('an archived issue is read only among others', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: { ...list, found: { ...found, page: { total: 2, issues: [{ ...first, archived: true }, rows[1]!] }, offers: [{ to: [11], issues: [2] }] } } })
  expect(cell(page, 1, 'assignee')).toMatchObject({ kind: 'avatar' })
  expect(cell(page, 1, 'priority')).toMatchObject([{ kind: 'icon' }, { kind: 'text' }])
  expect(cell(page, 2, 'assignee')).toEqual({ value: '' })
  page.close()
})

test('the search offers the people and steps of each project', async () => {
  const other = { ...project, id: 2, key: 'OPS', role: 1 }
  const third = { ...project, id: 3, key: 'SEA' }
  const issues = [first, { ...issue(5, 20, null), key: 'OPS-5', projectId: 2, projectKey: 'OPS' }, { ...issue(6, 30, 'kim'), key: 'SEA-6', projectId: 3, projectKey: 'SEA' }, rows[1]!]
  const names = { types: config.types, statuses: [...statuses.map((status) => ({ ...status, projectId: 1 })), { id: 20, projectId: 2, name: 'New', category: 'todo', position: 0 }, { id: 30, projectId: 3, name: 'Afloat', category: 'todo', position: 0 }, { id: 31, projectId: 3, name: 'Ashore', category: 'done', position: 1 }] }
  const data = { frame: { ...frame, projects: [project, other, third] }, names, crews: [{ projects: [1], people }, { projects: [3], people: [{ id: 'kim', name: 'Kim' }] }], found: { ...found, page: { issues, total: 4 }, offers: [{ to: [11], issues: [1, 2] }, { to: [31], issues: [6] }] }, panel: null }
  const page = await openPage({ view: 'Search', data })
  const seen = 'Search issues'
  expect(cell(page, 1, 'assignee', seen)).toEqual({ value: 'maya' })
  expect(cell(page, 5, 'assignee', seen)).toMatchObject({ kind: 'text', text: 'Unassigned' })
  expect(values((cell(page, 6, 'assignee', seen) as { choices: unknown }).choices)).toEqual(['', 'kim'])
  expect(values((cell(page, 6, 'status', seen) as { choices: unknown }).choices)).toEqual(['30', '31'])
  page.close()
})

test('somebody who left the project stays named in the cell', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: { ...list, found: { ...found, page: { total: 2, issues: [{ ...first, assigneeId: 'gone', assigneeName: 'Kim' }, rows[1]!, rows[2]!] } } } })
  expect(values((cell(page, 1, 'assignee') as { choices: unknown }).choices)).toEqual(['', 'maya', 'ada', 'gone'])
  page.close()
})

test('a changed issue keeps its place and says quietly that it no longer fits', async () => {
  const changed = { ...first, statusId: 11, resolved: true }
  const after = { ...found, page: { issues: rows.slice(1), total: 2 }, kept: [1], staying: [changed], unfit: [1], offers }
  const data = { ...list, found: { ...found, q: 'status = "To Do"' } }
  const next = { ...data, found: { ...after, q: data.found.q } }
  const page = await openPage({ view: 'ProjectIssues', data, visit: (asked) => (asked.method === 'get' && asked.path.includes('keep=1') ? { data: next } : all(asked)) })
  await page.fire(page.find('Menu', 'View'), 'choose', 'group:status')
  await page.fire(page.find('Table', 'To Do'), 'edit', { row: '1', column: 'status', text: '11' })
  expect(page.visits.at(-1)?.path).toContain('keep=1')
  const held = page.find('Table', 'To Do').props.rows
  expect(held.map(({ id }) => id)).toEqual(['1', '2'])
  expect(held[0]!.cells[0]).toContainEqual({ kind: 'tag', label: 'No longer fits' })
  expect(JSON.stringify(held[1]!.cells[0])).not.toContain('No longer')
  await page.fire(page.find('Table', 'To Do'), 'press', '2')
  expect(page.visits.at(-1)?.path).toContain('keep=1')
  page.close()
})

test('an issue opened while a change is under way stays open', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list, visit: all })
  await page.fire(table(page), 'press', '2')
  await edit(page, '1', 'priority', '5')
  expect(page.visits.at(-1)?.path).toMatch(/issue=WEB-2.*keep=1/)
  page.close()
})

test('news of others meanwhile do not take the row away before the change is answered', async () => {
  const without = { ...list, found: { ...found, page: { issues: rows.slice(1), total: 2 } } }
  const answers = [without, { ...list, found: { ...found, page: { issues: [rows[2]!, rows[1]!], total: 2 }, kept: [1], staying: [{ ...first, priority: 5 }], unfit: [1] } }]
  const page = await openPage({ view: 'ProjectIssues', data: list, visit: (asked) => (asked.method === 'get' ? { data: asked.path.includes('keep=1') ? answers[1]! : without } : all(asked)) })
  await edit(page, '1', 'priority', '5')
  expect(table(page).props.rows.map(({ id }) => id)).toEqual(['1', '3', '2'])
  page.close()
})

test('undo is offered for a status only if the way back is open', async () => {
  const moved = { ...found, page: { total: 3, issues: [{ ...first, statusId: 11, resolved: true }, ...rows.slice(1)] } }
  const shown = (to: number) => ({ ...list, found: { ...moved, kept: [1], offers: [{ to: [to], issues: [1] }] } })
  for (const [to, toast] of [[12, { message: '1 issue changed' }], [10, { message: '1 issue changed', action: 'Undo' }]] as const) {
    const page = await openPage({ view: 'ProjectIssues', data: list, visit: (asked) => (asked.method === 'get' ? { data: shown(to) } : all(asked)) })
    await edit(page, '1', 'status', '11')
    expect(page.find('Toast').props).toEqual(toast)
    page.close()
  }
})
