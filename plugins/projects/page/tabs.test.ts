import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { choices, config, frame, OWN, project } from './samples.ts'

const settings = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], sources: [], servers: [] }
const calendar = { view: 'week', day: '2026-03-18', issues: [], cut: false, undated: [], undatedTotal: 0, sprints: [], releases: [] }

type Page = Awaited<ReturnType<typeof openPage>>

const tabs = (page: Page) => page.find('Tabs', 'Website').props.items.map((item) => item.label)
const more = (page: Page) => page.all('Menu').find((menu) => menu.props.label === 'More')!
const rows = (page: Page) => page.all('ListItem').filter((row) => row.props.id?.startsWith('part-'))

test('a project shows its daily tabs and keeps the rest under More', async () => {
  for (const [kind, daily] of [['kanban', ['Board', 'Issues', 'Calendar']], ['scrum', ['Sprint board', 'Backlog', 'Issues', 'Calendar']]] as const) {
    const page = await openPage({ view: 'ProjectCalendar', data: { frame, project: { ...project, kind }, config, calendar, panel: null } })
    expect(tabs(page)).toEqual(daily)
    expect(choices(more(page).props.items).map((item) => item.label)).toEqual(['Summary', 'Roadmap', 'Releases', 'Reports', 'Settings'])
    await page.fire(more(page), 'choose', 'reports')
    expect(page.visits.at(-1)?.path).toBe('/WEB/reports')
    page.close()
  }
})

test('a view from More stands among the tabs while it is open', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings })
  expect(tabs(page)).toEqual(['Board', 'Issues', 'Calendar', 'Settings'])
  expect(page.find('Tabs', 'Website').props.active).toBe('settings')
  expect(choices(more(page).props.items).map((item) => item.label)).toEqual(['Summary', 'Roadmap', 'Releases', 'Reports'])
  page.close()
})

test('the settings are a list at the left in three groups, without a second row of tabs', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings })
  expect(page.all('Tabs')).toHaveLength(1)
  expect(rows(page).map((row) => row.props.title)).toEqual(expect.arrayContaining(['Details', 'Members', 'Workflow', 'Boards', 'Automation']))
  expect(page.all('Section').map((section) => section.props.title)).toEqual(expect.arrayContaining(['People', 'Work', 'Automation and links']))
  expect(rows(page).filter((row) => row.props.selected).map((row) => row.props.title)).toEqual(['Details'])
  await page.press(rows(page).find((row) => row.props.id === 'part-workflow')!)
  expect(rows(page).filter((row) => row.props.selected).map((row) => row.props.id)).toEqual(['part-workflow'])
  page.close()
})

test('on a phone the list comes first and a pressed part leads back to it', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, narrow: true })
  const column = () => page.find('ListColumn', 'Settings')
  expect(column().props.open).not.toBe(true)
  await page.press(rows(page).find((row) => row.props.id === 'part-members')!)
  expect(column().props.open).toBe(true)
  await page.fire(column(), 'back', null)
  expect(column().props.open).not.toBe(true)
  page.close()
})

test('on a phone the round button stands over lists and boards, not over settings', async () => {
  const starts = async (view: string, data: Parameters<typeof openPage>[0]['data'], narrow: boolean) => {
    const page = await openPage({ view, data, narrow })
    const found = page.all('NavAction').length
    page.close()
    return found
  }
  const lists = { frame, project, config, calendar, panel: null }
  expect([await starts('ProjectCalendar', lists, true), await starts('ProjectSettings', settings, true), await starts('ProjectSettings', settings, false)]).toEqual([1, 0, 1])
})
