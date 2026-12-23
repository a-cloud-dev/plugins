import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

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
  await page.change(page.find('Tabs', 'Settings'), 'components')
  await page.fire(page.all('ListItem').find((item) => item.props.title === 'Pier')!, 'action', 'edit')

  const gets = 'Gets new issues without an assignee'
  expect(page.all('Checkbox').some((box) => box.props.label === gets)).toBe(false)
  await page.change(page.find('Select', 'Lead'), 'jonas')
  await page.change(page.find('Checkbox', gets), true)
  await page.press(page.find('Button', 'Save'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'editComponent', id: 7, name: 'Pier', leadId: 'jonas', assigns: true } })
  page.close()
})
