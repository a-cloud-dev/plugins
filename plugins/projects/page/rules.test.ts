import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, detail, frame, OWN, panel, project } from './samples.ts'

type Sent = { rule: { event: string; also: string[]; toStatusId: number | null; days: number[]; steps: { actions: { kind: string; argument: string }[] }[] } }

const berth = { id: 7, name: 'Berth', kind: 'text', options: [] }
const furnished = { ...config, fields: [berth], versions: [{ id: 4, name: 'Spring', released: false, archived: false }] }
const settings = { frame, project, config: furnished, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [{ id: 'maya', name: 'Maya' }] }

const saved = (page: Awaited<ReturnType<typeof openPage>>) => page.visits.findLast((one) => !one.call && one.method !== 'get')

async function begun() {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'rules')
  await page.press(page.find('ListItem', 'Empty rule'))
  await page.change(page.find('TextField', 'Rule name'), 'Work')
  return page
}

test('actions with several parts are filled in and kept as one', async () => {
  const page = await begun()
  const isReady = () => page.find('Button', 'Save').props.disabled !== true
  const choose = (kind: string) => page.change(page.find('Select', 'Then'), kind)
  const argument = async () => {
    await page.fire(page.find('Form', 'New rule'), 'submit', null)
    const [action] = (saved(page)!.data as Sent).rule.steps[0]!.actions
    await page.press(page.find('ListItem', 'Empty rule'))
    await page.change(page.find('TextField', 'Rule name'), 'Work')
    return JSON.parse(action!.argument) as unknown
  }
  await choose('create')
  expect(isReady()).toBe(false)
  await page.change(page.all('TextField').filter((one) => one.props.label === 'Title').at(-1)!, 'Check {key}')
  expect(isReady()).toBe(true)
  expect(await argument()).toEqual({ typeId: 1, summary: 'Check {key}', description: '', tie: 'relates' })
  await choose('link')
  expect(isReady()).toBe(false)
  await page.change(page.find('TextField', 'Issue key'), 'WEB-3')
  expect(await argument()).toEqual({ kind: 'relates', key: 'WEB-3' })
  await choose('log')
  await page.fire(page.find('TextField', 'Time spent'), 'commit', '1h 30m')
  expect(await argument()).toEqual({ minutes: 90, note: '' })
  await choose('value')
  await page.fire(page.find('TextField', 'Berth'), 'commit', 'Pier 7')
  expect(await argument()).toEqual({ field: 7, value: 'Pier 7' })
  page.close()
})

test('a rule by the clock runs on chosen days', async () => {
  const page = await begun()
  await page.change(page.find('Select', 'When'), 'daily')
  await page.change(page.find('Select', 'Then'), 'version')
  await page.fire(page.find('ToggleChip', 'Sunday'), 'change', false)
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone
  const told = () => page.all('Text').filter((one) => one.children.join('').includes(`Days are counted in ${zone}`))
  expect(told()).toHaveLength(1)
  await page.fire(page.find('Form', 'New rule'), 'submit', null)
  const sent = (saved(page)!.data as Sent).rule
  expect(sent).toMatchObject({ hour: 9, zone: Intl.DateTimeFormat().resolvedOptions().timeZone })
  expect([sent.event, sent.days, sent.steps[0]!.actions[0]!.argument]).toEqual(['daily', [0, 1, 2, 3, 4, 5], '4'])
  page.close()
})

test('a rule started by hand stands in the menu of an issue', async () => {
  const shown = { ...panel, detail: { ...detail, rules: [{ id: 9, name: 'Send to the harbour' }] } }
  const page = await openPage({ view: 'ProjectIssue', data: { frame, project, panel: shown }, visit: () => ({}) })
  await page.fire(page.find('Menu', 'More'), 'choose', 'rule:9')
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/issues/1/rules/9' })
  page.close()
})

test('a step says whom it admits, what fits and what it does afterwards', async () => {
  const step = { id: 20, typeId: null, name: 'Finish', fromStatusId: null, toStatusId: 11, gate: null }
  const page = await openPage({ view: 'ProjectSettings', data: { ...settings, config: { ...furnished, transitions: [step] } }, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'workflow')
  await page.press(page.find('ListItem', 'Any status → Done'))
  const isReady = () => page.find('Button', 'Save').props.disabled !== true
  await page.change(page.find('Select', 'Who may take it'), 'people')
  expect(isReady()).toBe(false)
  await page.change(page.find('MultiSelectField', 'These people'), ['maya'])
  await page.change(page.find('Select', 'But not'), 'mover')
  await page.change(page.find('TextField', 'Only if'), 'priority = High')
  await page.change(page.find('TextField', 'What people read when it does not fit'), 'Too calm')
  await page.press(page.find('Button', 'Add action'))
  expect(isReady()).toBe(false)
  await page.change(page.find('Select', 'Then'), 'resolution')
  expect(page.find('Select', 'Then').props.options.map((option) => option.value)).not.toContain('move')
  expect(isReady()).toBe(true)
  await page.press(page.find('Button', 'Add a pattern'))
  expect(isReady()).toBe(false)
  await page.change(page.find('TextField', 'Pattern'), '^[A-Z]')
  expect(isReady()).toBe(true)
  await page.fire(page.find('Form', 'Any status → Done'), 'submit', null)
  const gate = { shapes: [{ field: 'summary', pattern: '^[A-Z]' }], who: 'people', people: ['maya'], except: 'mover', query: 'priority = High', told: 'Too calm', needs: [], assign: '', actions: [{ kind: 'resolution', argument: 'Done' }] }
  expect(saved(page)?.data).toMatchObject({ change: { action: 'setGate', id: 20, gate } })
  page.close()
})

test('a rule that is called from outside shows its address once', async () => {
  const called = { id: 5, name: 'Alarm', event: 'called', also: [], toStatusId: null, field: null, query: '', steps: [{ scope: 'issue', query: '', otherwise: false, actions: [{ kind: 'delete', argument: '' }] }], days: [], hour: 9, zone: 'UTC', enabled: true, projects: [], home: null }
  const page = await openPage({ view: 'ProjectSettings', data: { ...settings, rules: [called], sources: [], servers: [], projects: [] }, visit: () => ({ value: { url: 'https://cloud.example/hooks/1', secret: 'harbour' } }) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'rules')
  await page.fire(page.find('ListItem', 'Alarm'), 'action', 'address')
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/rules/5/address' })
  expect(page.find('Property', 'Address').props.copy).toBe('https://cloud.example/hooks/1')
  expect(page.find('Property', 'Secret').props.copy).toBe('harbour')
  page.close()
})

test('a step that runs once offers only what needs no issue', async () => {
  const page = await begun()
  const values = (label: string) => page.find('Select', label).props.options.map((option) => option.value)
  expect(values('For')).not.toContain('once')
  await page.change(page.find('Select', 'When'), 'sprintCreated')
  expect(values('For')).toEqual(['once'])
  expect(values('Then')).toEqual(['create', 'notify', 'web'])
  expect(page.all('Select').some((one) => one.props.label === 'Link to this issue')).toBe(false)
  await page.change(page.find('Select', 'Then'), 'notify')
  expect(values('Value')).toEqual(['initiator', 'maya'])
  expect(page.find('Button', 'Add “otherwise”').props.disabled).toBe(true)
  await page.fire(page.find('Form', 'New rule'), 'submit', null)
  const sent = (saved(page)!.data as Sent).rule
  expect(sent.steps).toEqual([{ scope: 'once', query: '', otherwise: false, actions: [{ kind: 'notify', argument: 'initiator' }] }])
  page.close()
})

test('every Monday one issue is a rule that is ready to save', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'rules')
  await page.press(page.find('ListItem', 'Create an issue every Monday'))
  expect(page.find('Button', 'Save').props.disabled).not.toBe(true)
  await page.fire(page.find('Form', 'New rule'), 'submit', null)
  const sent = (saved(page)!.data as Sent).rule
  expect([sent.event, sent.days]).toEqual(['daily', [0]])
  expect(JSON.parse(sent.steps[0]!.actions[0]!.argument)).toMatchObject({ summary: 'Weekly review {today}', tie: '' })
  page.close()
})

test('a rule listens to several events', async () => {
  const page = await begun()
  const has = (label: string) => page.all('Select').some((one) => one.props.label === label)
  expect(has('Status')).toBe(false)
  await page.change(page.find('MultiSelectField', 'Or when'), ['moved', 'commented'])
  await page.change(page.find('Select', 'Status'), String(config.statuses[0]!.id))
  await page.change(page.find('Select', 'Then'), 'flag')
  await page.fire(page.find('Form', 'New rule'), 'submit', null)
  const sent = (saved(page)!.data as Sent).rule
  expect([sent.event, sent.also, sent.toStatusId]).toEqual(['created', ['moved', 'commented'], config.statuses[0]!.id])
  await page.press(page.find('ListItem', 'Empty rule'))
  await page.change(page.find('Select', 'When'), 'manual')
  expect(page.all('MultiSelectField').some((one) => one.props.label === 'Or when')).toBe(false)
  page.close()
})

test('a rule that sets a day says whose days it counts, and only then', async () => {
  const page = await begun()
  const isTold = () => page.all('Text').some((one) => one.children.join('').includes('Days are counted in'))
  expect(isTold()).toBe(false)
  await page.change(page.find('Select', 'Then'), 'due')
  expect(isTold()).toBe(true)
  page.close()
})
