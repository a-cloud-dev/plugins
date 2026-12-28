import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { neighboursOf } from './walk.ts'
import { listedOf } from './nav.ts'
import { board, config, frame, issue, panel, project } from './samples.ts'

test('the keys can be turned off, sending and closing by key stay', async () => {
  const work = { assigned: [], recent: [], due: [], approvals: [], waiting: [] }
  const page = await openPage({ view: 'YourWork', data: { frame, work, names: {} }, visit: () => ({}) })
  expect(page.find('Menu', 'More').props.items).toContainEqual({ id: 'keys', label: 'Use keyboard shortcuts', checked: true })
  await page.fire(page.find('Menu', 'More'), 'choose', 'keys')
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/keys', data: { on: false, back: '/' } })
  page.close()

  const keysOf = async (keys: boolean) => {
    const shown = await openPage({ view: 'ProjectBoard', data: { ...board, frame: { ...frame, keys } } })
    const found = shown.all('Hotkey').map((key) => key.props.keys)
    shown.close()
    return found
  }
  expect(await keysOf(true)).toEqual(expect.arrayContaining(['j', 'c', '.', 'g w']))
  expect((await keysOf(false)).filter((key) => key !== 'escape' && !key.includes('enter'))).toEqual([])
})

test('without a project the first button makes one, with example issues if wanted', async () => {
  const data = { frame: { ...frame, projects: [] }, work: { assigned: [], recent: [], due: [], approvals: [], waiting: [] }, names: { types: [], statuses: [] } }
  const page = await openPage({ view: 'YourWork', data })
  const shown = () => page.all('Dialog').filter((dialog) => dialog.props.open).map((dialog) => dialog.props.title)
  await page.press(page.find('NavAction', 'Create project'))
  expect(shown()).toEqual(['Create project'])
  expect(page.find('TextField', 'Name').props.value).toBe('')
  await page.fire(page.find('Dialog', 'Create project'), 'close', null)
  expect(shown()).toEqual([])
  await page.press(page.find('Button', 'Start with example issues'))
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/projects', data: { name: 'Example project', key: 'EXAM', examples: true } })
  page.close()
})

test('the search over all projects opens an issue beside and changes the status by name in every project', async () => {
  const at = (id: number, projectId: number, statusId: number) => ({ ...issue(id, statusId, null), id, projectId, projectKey: `P${projectId}`, key: `P${projectId}-${id}` })
  const names = { types: [], statuses: [{ id: 1, projectId: 1, name: 'To Do', category: 'todo', position: 0 }, { id: 2, projectId: 1, name: 'Done', category: 'done', position: 1 }, { id: 3, projectId: 2, name: 'Done', category: 'done', position: 1 }, { id: 4, projectId: 3, name: 'Paid', category: 'done', position: 1 }] }
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [at(1, 1, 1), at(2, 2, 3), at(3, 3, 4)], total: 3 } }
  const sent: unknown[] = []
  const visit = ({ path, data }: { path: string; data?: unknown }) => {
    if (path !== '/bulk') return {}
    sent.push(data)
    return { value: { changed: (data as { bulk: { ids: number[] } }).bulk.ids.length, failed: 0 } }
  }
  const page = await openPage({ view: 'Search', data: { frame, names, found, panel: null }, visit })
  await page.fire(page.find('Table', 'Search issues'), 'press', '2')
  expect(page.visits.at(-1)?.path).toBe('/search?issue=P2-2')
  await page.fire(page.find('Table', 'Search issues'), 'select', ['1', '2', '3'])
  const status = page.find('Menu', 'Status')
  expect(status.props.items).toEqual([{ id: 'To Do', label: 'To Do' }, { id: 'Done', label: 'Done' }, { id: 'Paid', label: 'Paid' }])
  await page.fire(status, 'choose', 'Done')
  expect(sent).toEqual([{ bulk: { ids: [1], statusId: 2 } }, { bulk: { ids: [2], statusId: 3 } }])
  expect(page.find('Toast').props.message).toBe('2 changed, 1 failed')
  await page.fire(page.find('Menu', 'View'), 'choose', 'group:project')
  expect(page.all('Section').map((section) => section.props.title).sort()).toEqual(['P1', 'P2', 'P3'])
  page.close()
})

test('the command menu offers what can be done with the open issue', async () => {
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel }, visit: () => ({}) })
  await page.press(page.all('Hotkey').find((key) => key.props.keys === '.')!)
  const options = page.find('CommandPicker').props.options as { id: string; label: string }[]
  const key = panel.detail.issue.key
  expect(options[0]).toEqual({ id: 'here:mine', label: `${key}: Assign to me` })
  expect(options.map(({ id }) => id)).toEqual(expect.arrayContaining(['here:labels', 'here:files', 'here:watch', 'create']))
  await page.fire(page.find('CommandPicker'), 'choose', 'here:priority')
  await page.fire(page.find('CommandPicker', 'Change priority'), 'choose', '4')
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { priority: 4 } })
  page.close()
})

test('the page of an issue leads to the one before and the one after in the list it was opened from', async () => {
  const issues = [issue(1, 10, null), issue(2, 10, null), issue(3, 11, null)]
  const list = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found: { q: '', offset: 0, error: null, exported: '', page: { issues, total: 3 } }, panel: null } })
  list.close()
  expect(neighboursOf('WEB-9')).toBeNull()
  expect(neighboursOf('WEB-1')).toEqual({ at: 1, total: 3, before: undefined, after: 'WEB-2' })
})

test('a saved filter is subscribed to for days of the week and left again', async () => {
  const filter = { id: 4, name: 'Lamps', query: 'labels = lamp', ownerName: 'Maya', mine: false, days: [] as number[] }
  const found = { q: 'labels = lamp', offset: 0, page: { issues: [], total: 0 }, error: null, exported: '' }
  const open = async (days: number[]) => {
    const page = await openPage({ view: 'Search', data: { frame: { ...frame, filters: [{ ...filter, days }] }, names: { projects: [], statuses: [], types: [], people: {} }, found } })
    const menu = page.all('Menu').find((one) => one.props.items.some((item) => 'id' in item && item.id === 'days'))!
    await page.fire(menu, 'choose', 'days')
    return page
  }
  const fresh = await open([])
  await fresh.change(fresh.find('ToggleChip', 'Friday'), false)
  await fresh.fire(fresh.all('Form').at(-1)!, 'submit', null)
  expect(fresh.visits.find((visit) => visit.path === '/filters/4/subscription')).toMatchObject({ method: 'put', data: { days: [0, 1, 2, 3] } })
  fresh.close()

  const held = await open([0])
  await held.press(held.find('Button', 'Unsubscribe'))
  expect(held.visits.find((visit) => visit.path === '/filters/4/subscription')?.data).toEqual({ days: [] })
  held.close()
})

test('without a project every page that needs one leads to the first', async () => {
  const bare = { ...frame, projects: [] }
  const sheet = { from: '2026-12-21', everyone: false, person: 'maya', name: 'Maya', project: '', lines: [], days: [0, 0, 0, 0, 0, 0, 0] }
  const page = await openPage({ view: 'Timesheet', data: { frame: bare, sheet, exported: false, panel: null } })
  expect(page.all('Button').map((button) => JSON.stringify(button)).some((text) => text.includes('Log time'))).toBe(false)
  await page.press(page.find('Button', 'Start with example issues'))
  expect(page.all('Dialog').some((dialog) => dialog.props.open)).toBe(true)
  page.close()
})

test('an area narrows the templates and takes the first of them', async () => {
  const page = await openPage({ view: 'YourWork', data: { frame: { ...frame, projects: [] }, work: { assigned: [], recent: [], due: [], approvals: [], waiting: [] }, names: { types: [], statuses: [] } } })
  await page.press(page.find('NavAction', 'Create project'))
  await page.press(page.find('Button', 'More templates'))
  const kinds = () => (page.find('Select', 'Template').props as { options: { value: string }[] }).options.map(({ value }) => value)
  expect(kinds()).toHaveLength(73)
  expect(new Set(kinds()).size).toBe(73)

  await page.change(page.find('Select', 'Area'), 'people')

  expect(kinds()).toEqual(['hiring', 'onboarding', 'leaving', 'appraisals', 'training', 'travel', 'lessons', 'absences'])
  expect(page.find('Select', 'Template').props.value).toBe('hiring')
  await page.change(page.find('Select', 'Template'), 'travel')
  await page.change(page.find('Select', 'Area'), '')
  expect(page.find('Select', 'Template').props.value).toBe('travel')
  page.close()
})

test('a star puts a project first and hides none, and the open one always stands in the menu', async () => {
  const projects = Array.from({ length: 9 }, (_, at) => ({ ...frame.projects[0]!, id: at + 1, key: `P${at + 1}`, name: `Project ${at + 1}`, starred: at === 7 }))
  expect(listedOf(projects, projects[8]).map(({ name }) => name)).toEqual(['Project 8', 'Project 1', 'Project 2', 'Project 3', 'Project 4', 'Project 5', 'Project 9'])
  const page = await openPage({ view: 'ProjectIssue', data: { frame: { ...frame, projects }, project: projects[8], panel } })
  expect(page.find('NavItem', 'Project 9').props.active).toBe(true)
  page.close()
})
