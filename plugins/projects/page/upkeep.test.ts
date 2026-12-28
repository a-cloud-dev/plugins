import { changeOf } from './bulk-fields.tsx'
import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { openPart } from './samples.ts'

const rights = { comment: 1, sprints: 3, archive: 3, remove: 3 }
const project = { id: 1, key: 'WEB', name: 'Website', description: '', leadId: 'maya', leadName: 'Maya', color: '#1a73e8', kind: 'scrum', archived: false, starred: false, role: 3, rights, openIssues: 1 }
const people = [{ id: 'maya', name: 'Maya' }, { id: 'jonas', name: 'Jonas' }]
const config = { types: [], statuses: [], transitions: [], columns: [], components: [{ id: 7, name: 'Pier', description: null, leadId: null, assigns: null }], versions: [], members: [], fields: [], sprints: [], security: [] }
const data = { frame: { me: 'maya', projects: [project], filters: [] }, project, config, boards: [], people, rules: [], runs: [], shared: { from: null, key: null, with: [], hidden: 0 }, days_off: { weekdays: [5, 6], dates: ['2026-12-25'] } }

test('working days are switched one by one and holidays are added and removed', async () => {
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  const off = page.all('ToggleChip').filter((chip) => !chip.props.pressed).map((chip) => chip.props.label)
  expect(off.sort()).toEqual(['Saturday', 'Sunday'])

  const sent = () => page.visits.at(-1)?.data
  await page.change(page.find('ToggleChip', 'Saturday'), true)
  expect(sent()).toMatchObject({ project: { daysOff: { weekdays: [6], dates: ['2026-12-25'] } } })
  await page.change(page.find('DateField', 'Add a holiday'), '2027-01-01')
  expect(sent()).toMatchObject({ project: { daysOff: { dates: ['2026-12-25', '2027-01-01'] } } })
  await page.press(page.find('IconButton', 'Remove holiday: Dec 25, 2026'))
  expect(sent()).toMatchObject({ project: { daysOff: { weekdays: [5, 6], dates: [] } } })
  page.close()
})

test('a component gets a lead who takes its new issues', async () => {
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  await openPart(page, 'components')
  await page.fire(page.all('ListItem').find((item) => item.props.title === 'Pier')!, 'action', 'edit')

  const gets = 'Gets new issues without an assignee'
  expect(page.all('Checkbox').some((box) => box.props.label === gets)).toBe(false)
  await page.change(page.find('Select', 'Lead'), 'jonas')
  await page.change(page.find('Checkbox', gets), true)
  await page.press(page.find('Button', 'Save'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'editComponent', id: 7, name: 'Pier', leadId: 'jonas', assigns: true } })
  page.close()
})

test('own work names who waits for an answer and shows an issue due soon only once', async () => {
  const issue = (id: number, dueDate: string | null) => ({ id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', summary: `Issue ${id}`, typeId: 1, statusId: 10, priority: 3, assigneeId: 'maya', assigneeName: 'Maya', dueDate, startDate: null, points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, resolved: false, flagged: false, createdAt: 0, updatedAt: 0 })
  const waiting = [{ id: 1, key: 'WEB-1', project: 'WEB', summary: 'Issue 1', author: 'Jonas', text: 'Ready?', at: 0, mentioned: true }]
  const page = await openPage({ view: 'YourWork', data: { frame: data.frame, names: { types: [], statuses: [] }, work: { assigned: [issue(1, '2020-01-01'), issue(2, null)], due: [issue(1, '2020-01-01')], recent: [], approvals: [{ id: 7, name: 'Summer', projectKey: 'WEB', project: 'Harbour', releaseDate: '2027-02-01', total: 4, done: 1 }], waiting } } })
  const asked = page.find('ListItem', 'Summer')
  expect(asked.props).toMatchObject({ to: '/WEB/releases/7', description: expect.stringContaining('Harbour · 1 of 4') })
  await page.fire(asked, 'action', 'approved')
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/WEB/releases/7/approval', data: { state: 'approved', back: '/' } })

  expect(page.find('List', 'Waiting for your answer')).toBeDefined()
  expect(page.all('ListItem').some((item) => item.props.description === 'Jonas to you: Ready?')).toBe(true)
  expect(page.find('Table', 'Overdue or due within 7 days').props.rows.map((row) => row.id)).toHaveLength(1)
  expect(page.find('Table', 'Assigned to you').props.rows).toHaveLength(1)
  page.close()
})

test('three questions stand first and the others come on a press', async () => {
  const waiting = [1, 2, 3, 4].map((id) => ({ id, key: `WEB-${id}`, project: 'WEB', summary: `Issue ${id}`, author: 'Jonas', text: 'Ready?', at: 0, mentioned: true }))
  const page = await openPage({ view: 'YourWork', data: { frame: data.frame, names: { types: [], statuses: [] }, work: { assigned: [], due: [], recent: [], approvals: [], waiting } } })
  expect(page.all('ListItem')).toHaveLength(3)
  expect(page.find('Section', 'Waiting for your answer').props.actions).toMatchObject([{ label: 'Show all (4)' }])
  await page.fire(page.find('Section', 'Waiting for your answer'), 'action', 'all')
  expect(page.all('ListItem')).toHaveLength(4)
  expect(page.find('Section', 'Waiting for your answer').props.actions ?? []).toEqual([])
  page.close()
})

test('several fields are changed at once, own ones too, and an empty one is cleared', () => {
  const fields = [{ id: 4, name: 'Cost', kind: 'number', options: [] }, { id: 5, name: 'Pier', kind: 'select', options: ['East'] }]
  const draft = { status: '10', priority: '5', dueDate: '', 'own:4': '12.5', 'own:5': 'East', points: '3' }

  expect(changeOf(['status', 'priority', 'dueDate', 'own:4', 'own:5'], draft, { fields })).toEqual({ statusId: 10, patch: { priority: 5, dueDate: null, values: { 4: 12.5, 5: 'East' } } })
  expect(changeOf(['sprint'], {}, { fields })).toEqual({ sprintId: null })
  expect(changeOf(['status', 'resolution', 'affectedVersions'], { status: '10', resolution: 'Duplicate', affectedVersions: ['7'] }, { fields })).toEqual({ statusId: 10, patch: { resolution: 'Duplicate', affectedIds: [7] } })
  expect(changeOf(['affectedVersions'], {}, { fields })).toEqual({ patch: { affectedIds: [] } })
  expect(changeOf(['status'], {}, { fields })).toEqual({})
  expect(changeOf(['components', 'versions', 'security'], { components: ['7', '8'], versions: ['2'] }, { fields })).toEqual({ patch: { componentIds: [7, 8], versionIds: [2], securityId: null } })
})
