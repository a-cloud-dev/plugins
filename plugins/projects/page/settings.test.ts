import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { board, config, frame, issue, OWN, project, openPart } from './samples.ts'

test('a security level is set up in place and chosen for a new issue', async () => {
  const people = [{ id: 'maya', name: 'Maya' }]
  const settings = await openPage({ view: 'ProjectSettings', data: { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people }, visit: () => ({}) })
  await openPart(settings, 'security')
  await settings.press(settings.find('Button', 'Add security level'))
  await settings.change(settings.find('TextField', 'Level name'), 'Salaries')
  await settings.fire(settings.find('PeopleField', 'People'), 'change', [{ id: 'maya', title: 'Maya' }])
  await settings.fire(settings.find('Form', 'Security levels'), 'submit', null)
  expect(settings.visits.at(-1)).toMatchObject({ method: 'post', path: '/WEB/config', data: { change: { action: 'setSecurity', level: { id: null, name: 'Salaries', least: null, people: ['maya'], standard: false } } } })
  settings.close()

  const secret = { ...issue(1, 10, null), securityId: 3 }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, board: { ...board.board, issues: [secret] } }, visit: ({ method }): Reply => (method === 'get' ? { value: { types: config.types, people, security: config.security } } : { value: { key: 'WEB-9' } }) })
  expect(page.find('Board', 'Website').props.cards[0]?.marks?.map((mark) => ('label' in mark ? mark.label : ''))).toContain('Not visible to everyone')
  await page.press(page.find('NavAction', 'Create issue'))
  await page.change(page.find('TextField', 'Title'), 'Raise')
  await page.change(page.find('Select', 'Visible to'), '3')
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.find((entry) => entry.method === 'post')).toMatchObject({ data: { issue: { summary: 'Raise', securityId: 3 } } })
  page.close()
})

test('the labels a type starts with are found and made in the same field as on an issue', async () => {
  const layout = { needs: [], hidden: [], template: null, start: { priority: null, assignee: null, labels: ['deck'] } }
  const types = config.types.map((type, at) => (at === 0 ? { ...type, layout } : type))
  const page = await openPage({ view: 'ProjectSettings', data: { frame, project, config: { ...config, types }, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }, visit: () => ({}) })
  await openPart(page, 'types')
  await page.press(page.all('ListItem').find((item) => item.props.title === types[0]!.name)!)
  await page.fire(page.find('MultiSelectField', 'Labels of new issues'), 'create', 'night')
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'editType', layout: { start: { labels: ['deck', 'night'] } } } })
  page.close()
})

test('a type gets its own workflow and new steps belong to it', async () => {
  const ways = [{ id: 20, typeId: null, name: 'Done', fromStatusId: null, toStatusId: 11, gate: null }]
  const show = (transitions: { id: number; typeId: number | null; name: string; fromStatusId: null; toStatusId: number; gate: null }[]) => openPage({ view: 'ProjectSettings', data: { frame, project, config: { ...config, transitions }, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }, visit: () => ({}) })
  const shared = await show(ways)
  await openPart(shared, 'workflow')
  await shared.change(shared.find('Select', 'Workflow of'), '1')
  await shared.press(shared.find('Button', 'Give it its own workflow'))
  expect(shared.visits.at(-1)?.data).toMatchObject({ change: { action: 'ownWorkflow', typeId: 1, own: true } })
  shared.close()

  const own = await show([...ways, { id: 21, typeId: 1, name: 'Done', fromStatusId: null, toStatusId: 11, gate: null }])
  await openPart(own, 'workflow')
  await own.change(own.find('Select', 'Workflow of'), '1')
  const graph = own.find('Graph', 'Drawing of the workflow')
  expect(graph.props.edges).toEqual([{ source: 'any', target: '11' }])
  await own.fire(graph, 'connect', { from: '10', to: '11' })
  const added = { change: { action: 'addTransition', typeId: 1, fromStatusId: 10, toStatusId: 11 } }
  expect(own.visits.at(-1)?.data).toMatchObject(added)
  await own.fire(graph, 'move', { id: 'any', x: 40, y: -8 })
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'placeStatus', id: null, at: [40, -8] } })
  await own.fire(graph, 'disconnect', { from: 'any', to: '11' })
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'removeTransition', id: 21 } })
  await own.fire(graph, 'add', { x: 5, y: 6 })
  await own.change(own.find('TextField', 'Name of the status'), 'Review')
  await own.press(own.all('Button').filter((button) => button.props.type === 'submit' && !button.props.disabled).at(-1)!)
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'addStatus', name: 'Review', at: [5, 6] } })
  await own.fire(graph, 'open', '10')
  expect(own.find('TextField', 'Status: To Do')).toBeDefined()

  await own.change(own.find('ToggleChip', 'As a drawing'), false)
  await own.change(own.find('MultiSelectField', 'From To Do to'), ['11'])
  expect(own.visits.at(-1)?.data).toMatchObject(added)
  own.close()
})

test('settings from another project are shown as such and can be left', async () => {
  const props = { project, config, boards: [], rules: [], runs: [], forms: [], people: [] }
  const other = { ...project, id: 2, key: 'OPS', name: 'Operations' }
  const own = await openPage({ view: 'ProjectSettings', data: { ...props, frame: { ...frame, projects: [project, other] }, shared: OWN }, visit: () => ({}) })
  const pick = own.all('Select').find((select) => select.props.label === 'Settings from' && select.props.options.length === 2)
  await own.change(pick!, 'OPS')
  await own.press(own.find('Button', 'Use these settings'))
  expect(own.visits.at(-1)?.data).toMatchObject({ change: { action: 'follow', project: 'OPS' } })
  own.close()

  const page = await openPage({ view: 'ProjectSettings', data: { ...props, frame, shared: { from: 'Operations', key: 'OPS', with: [], hidden: 0 }, days_off: { weekdays: [], dates: [] }, drawing: {} }, visit: () => ({}) })
  await openPart(page, 'workflow')
  expect(page.all('Select').some((select) => select.props.label === 'Workflow of')).toBe(false)
  await page.press(page.find('Button', 'Use own settings'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'follow', project: null } })
  page.close()
})

test('a rule holds for further projects, and one from elsewhere can only be left', async () => {
  const other = { ...project, id: 2, key: 'OPS', name: 'Operations' }
  const viewed = { ...project, id: 3, key: 'LAW', name: 'Law', role: 1 }
  const rule = { id: 5, name: 'Sort', event: 'created', also: [], toStatusId: null, field: null, query: '', enabled: true, steps: [{ scope: 'issue', query: '', otherwise: false, actions: [{ kind: 'flag', argument: '' }] }], days: [], projects: [2], home: null }
  const foreign = { ...rule, id: 6, name: 'Tidy', projects: [], home: 'Harbour' }
  const page = await openPage({ view: 'ProjectSettings', data: { frame: { ...frame, projects: [project, other, viewed] }, project, config, boards: [], rules: [rule, foreign], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }, visit: () => ({}) })
  await openPart(page, 'rules')
  expect(page.find('ListItem', 'Sort').props.description).toContain('Also in 1 project')
  expect(page.find('ListItem', 'Tidy').props.description).toContain('From Harbour')
  await page.fire(page.find('ListItem', 'Tidy'), 'action', 'leave')
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/rules/6/projects/WEB' })
  await page.press(page.find('ListItem', 'Sort'))
  const reach = page.find('MultiSelectField', 'Also in these projects')
  expect(reach.props.options.map((option) => option.label)).toEqual(['Operations (OPS)'])
  await page.change(reach, [])
  await page.fire(page.find('Form', 'Edit rule'), 'submit', null)
  expect(page.visits.findLast((one) => one.method === 'put')).toMatchObject({ method: 'put', path: '/rules/5', data: { rule: { name: 'Sort', projects: [] } } })
  page.close()
})

test('nothing goes without a question, and the issues of a status go to another one', async () => {
  const daily = { id: 5, name: 'Late', event: 'daily', also: [], toStatusId: null, field: null, query: 'due < now()', enabled: true, steps: [{ scope: 'issue', query: '', otherwise: false, actions: [{ kind: 'flag', argument: '' }] }], days: [], projects: [], home: null }
  const page = await openPage({ view: 'ProjectSettings', data: { frame, project, config, boards: [], rules: [daily], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }, visit: () => ({}) })
  await openPart(page, 'workflow')
  const [first, ...others] = config.statuses
  const before = page.visits.length
  await page.fire(page.all('ListItem').find((item) => item.props.title === first!.name)!, 'action', 'delete')
  expect(page.visits).toHaveLength(before)
  const heir = page.find('Select', 'Move its issues to')
  expect(heir.props.options.map((option) => option.label)).toEqual(others.map((status) => status.name))
  await page.change(heir, String(others.at(-1)!.id))
  await page.press(page.find('Button', 'Delete'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'deleteStatus', id: first!.id, heir: others.at(-1)!.id } })
  await openPart(page, 'rules')
  await page.fire(page.find('ListItem', 'Late'), 'action', 'run')
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/rules/5/run' })
  const ran = page.visits.length
  await page.fire(page.find('ListItem', 'Late'), 'action', 'drop')
  expect(page.visits).toHaveLength(ran)
  await page.press(page.find('Button', 'Delete'))
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/rules/5' })
  await page.fire(page.find('ListItem', 'Late'), 'action', 'copy')
  expect(page.find('TextField', 'Rule name').props.value).toBe('Late (copy)')
  page.close()
})
