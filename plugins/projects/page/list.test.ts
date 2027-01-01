import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { changeOf } from './bulk-fields.tsx'
import { choices, config, frame, issue, openPart, OWN, project } from './samples.ts'
import { undoOf } from './undo.ts'

const pointed = { ...issue(1, 10, 'maya'), reporterId: null, points: 3, labels: ['pier'] }
const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [pointed, issue(2, 10, null)], total: 2 } }
const list = { frame, project, config, people: [], found, panel: null }
const settings = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], sources: [], servers: [] }

type Page = Awaited<ReturnType<typeof openPage>>
const view = (page: Page) => page.find('Menu', 'View')
const part = (page: Page, id: string) => choices(view(page).props.items).find((item) => item.id === id)!

test('grouping, order and columns are in one View menu that says what is chosen', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list })
  expect(choices(view(page).props.items).map((item) => item.label)).toEqual(['Group by', 'Sort by', 'Columns'])
  expect(page.all('Select').filter((select) => ['Group by', 'Sort by'].includes(select.props.label))).toHaveLength(0)
  await page.fire(view(page), 'choose', 'group:assignee')
  expect(part(page, 'group').label).toBe('Group by: Assignee')
  expect(choices(part(page, 'group').items).filter((item) => item.checked).map((item) => item.label)).toEqual(['Assignee'])
  await page.fire(view(page), 'choose', 'order:due ASC')
  expect(decodeURIComponent(page.visits.at(-1)!.path.replaceAll('+', ' '))).toContain('ORDER BY due ASC')
  page.close()
})

test('a phone has the filter, the number, the view and the actions, without columns', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list, narrow: true })
  expect(choices(view(page).props.items).map((item) => item.id)).toEqual(['group', 'order'])
  expect(page.all('Popover').map((popover) => popover.props.label)).toEqual(['Filter'])
  page.close()
})

test('my issues are one press away, as on the board', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list })
  await page.change(page.find('ToggleChip', 'My issues'), true)
  expect(decodeURIComponent(page.visits.at(-1)!.path.replaceAll('+', ' '))).toContain('assignee = currentUser()')
  page.close()
  const mine = await openPage({ view: 'ProjectIssues', data: { ...list, found: { ...found, q: 'assignee = currentUser()' } } })
  expect(mine.find('ToggleChip', 'My issues').props.pressed).toBe(true)
  expect(mine.all('Popover').some((popover) => popover.props.label === 'Assignee')).toBe(true)
  await mine.change(mine.find('ToggleChip', 'My issues'), false)
  expect(mine.visits.at(-1)?.path).toBe('/WEB/issues')
  mine.close()
})

test('the bar of chosen rows takes the place of the filters, so no row moves', async () => {
  for (const [name, data, rows] of [['ProjectIssues', list, ['Table', 'Issues']], ['Search', { frame, names: config, found, panel: null }, ['Table', 'Search issues']]] as const) {
    const page = await openPage({ view: name, data })
    expect(page.find('SelectionBar').props).toMatchObject({ count: 0, rests: 'here' })
    await page.fire(page.find(rows[0], rows[1]), 'select', ['1'])
    expect(page.find('SelectionBar').props).toMatchObject({ count: 1, rests: 'here' })
    page.close()
  }
})

test('points are written in their cell without a mode, by those who may change issues', async () => {
  const page = await openPage({ view: 'ProjectIssues', data: list })
  await page.fire(view(page), 'choose', 'column:points')
  const table = () => page.find('Table', 'Issues').props
  const at = table().columns.findIndex((column) => column.key === 'points')
  expect(table().rows[0]!.cells[at]).toEqual({ text: '3', edit: true })
  await page.fire(page.find('Table', 'Issues'), 'edit', { row: '1', column: 'points', text: '2,5' })
  expect(page.visits.find(({ path }) => path === '/bulk')?.data).toMatchObject({ bulk: { ids: [1], patch: { points: 2.5 } } })
  page.close()
  const reader = await openPage({ view: 'ProjectIssues', data: { ...list, project: { ...project, role: 1 } } })
  await reader.fire(view(reader), 'choose', 'column:points')
  expect(reader.find('Table', 'Issues').props.rows[0]!.cells[at]).toBe('3')
  reader.close()
})

test('labels are changed for many at once and can be taken back', () => {
  const change = changeOf(['labels'], { labels: ['pier', 'paint'] }, { fields: [] })
  expect(change).toEqual({ patch: { labels: ['pier', 'paint'] } })
  expect(undoOf([{ ids: [1], change }], [pointed])).toEqual([{ ids: [1], change: { patch: { labels: ['pier'] } }, given: change }])
})

test('the search over all projects changes due date, priority and labels too', async () => {
  const page = await openPage({ view: 'Search', data: { frame, names: config, found, panel: null } })
  await page.fire(page.find('Table', 'Search issues'), 'select', ['1', '2'])
  const more = page.all('Menu').find((menu) => menu.props.items.some((item) => item.id === 'fields'))!
  await page.fire(more, 'choose', 'fields')
  const offered = page.find('MultiSelectField', 'Fields to change').props.options.map((option) => option.label)
  expect(offered).toEqual(expect.arrayContaining(['Priority', 'Due date', 'Labels', 'Assignee']))
  expect(offered).not.toContain('Status')
  page.close()
})

test('what is half filled in stays while another part of the settings is looked at', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: () => ({}) })
  const name = () => page.all('TextField').find((field) => field.props.label === 'Name' && field.props.maxLength === 80 && field.props.required)!
  await page.change(name(), 'New harbour')
  await openPart(page, 'components')
  await page.change(page.find('TextField', 'New component'), 'Pier')
  await openPart(page, 'details')
  expect(name().props.value).toBe('New harbour')
  await openPart(page, 'components')
  expect(page.find('TextField', 'New component').props.value).toBe('Pier')
  await openPart(page, 'rules')
  await page.press(page.all('ListItem').find((row) => row.props.title === 'Empty rule')!)
  await page.change(page.find('TextField', 'Rule name'), 'Remind me')
  await openPart(page, 'details')
  await openPart(page, 'rules')
  expect(page.find('TextField', 'Rule name').props.value).toBe('Remind me')
  for (const button of page.all('Button').filter((button) => button.children.join('') === 'Cancel')) await page.press(button)
  await openPart(page, 'details')
  await openPart(page, 'rules')
  expect(page.all('TextField').some((field) => field.props.value === 'Remind me')).toBe(false)
  page.close()
})

test('the backlog keeps the place of its filters for the bar of chosen rows', async () => {
  const backlog = { issues: [pointed], sprints: [], epics: [], asked: { text: '', mine: false, epic: '', version: 0, shown: 100 }, total: 0, points: 0 }
  const page = await openPage({ view: 'ProjectBacklog', data: { frame, project: { ...project, kind: 'scrum' }, config, backlog, people: [], panel: null } })
  expect(page.find('SelectionBar').props).toMatchObject({ count: 0, rests: 'here' })
  await page.fire(page.find('List', 'Backlog'), 'select', ['1'])
  expect(page.find('SelectionBar').props).toMatchObject({ count: 1, rests: 'here' })
  page.close()
})
