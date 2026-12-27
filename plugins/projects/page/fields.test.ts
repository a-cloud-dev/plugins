import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { cardOf } from './board-model.ts'
import { inOrder } from './latest.ts'
import { localMoment, momentOf } from './own-field.tsx'
import { measured } from './own-columns.ts'
import { joined, namesOf, openedOptions, raised, seconds, spelled, summed, without } from './pairs.ts'
import { config, detail, frame, issue, OWN, panel, project } from './samples.ts'

test('a moment is shown in the time of the reader and kept in the time of the world', () => {
  const { day, time } = localMoment('2027-01-02T09:30')
  expect(momentOf(day, time)).toBe('2027-01-02T09:30')
  expect(momentOf(day, '')).not.toBeNull()
  expect(momentOf('', time)).toBeNull()
  expect(localMoment('')).toEqual({ day: '', time: '' })
})

test('the options of a field are renamed, moved, added and removed', async () => {
  const tide = { id: 5, name: 'Tide', kind: 'select', options: ['High', 'Low'] }
  const data = { frame, project, config: { ...config, fields: [tide] }, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], projects: [], sources: [], servers: [] }
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'fields')
  await page.press(page.find('ListItem', 'Tide'))
  const save = () => page.find('Button', 'Save').props.disabled !== true
  await page.change(page.find('TextField', 'Option 1'), 'Low')
  expect(save()).toBe(false)
  await page.change(page.find('TextField', 'Option 1'), 'Flood')
  await page.press(page.find('IconButton', 'Delete: Low'))
  expect(page.all('Text').some((node) => JSON.stringify(node).includes('Removed from the issues that have it: Low'))).toBe(true)
  await page.press(page.find('Button', 'Add option'))
  await page.change(page.find('TextField', 'Option 2'), 'Slack')
  await page.press(page.find('IconButton', 'Move up: Slack'))
  expect(save()).toBe(true)
  await page.fire(page.find('Form', 'Edit: Tide'), 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'editField', id: 5, name: 'Tide', options: [{ name: 'Slack' }, { name: 'Flood', was: 'High' }] } })
  page.close()
})

const PARTS = ['Hull', 'Hull → Keel', 'Engine', 'Engine → Pump', 'Engine → Filter']

test('a pair is read as it is typed, moves with what is below it and goes with it', () => {
  expect([spelled(' Engine > Pump '), spelled('Engine->Pump'), spelled('Engine'), joined('Engine', '')]).toEqual(['Engine → Pump', 'Engine → Pump', 'Engine', 'Engine'])
  expect(seconds(PARTS, 'Engine')).toEqual(['Pump', 'Filter'])
  expect(summed([...PARTS, 'Rig'])).toBe('Hull (Keel), Engine (Pump, Filter), Rig')
  const options = openedOptions(PARTS, true)
  expect(namesOf(options)).toEqual(PARTS)
  expect(namesOf(raised(options, 2))).toEqual(['Engine', 'Engine → Pump', 'Engine → Filter', 'Hull', 'Hull → Keel'])
  expect(namesOf(raised(options, 4))).toEqual(['Hull', 'Hull → Keel', 'Engine', 'Engine → Filter', 'Engine → Pump'])
  expect(namesOf(without(options, 0))).toEqual(['Engine', 'Engine → Pump', 'Engine → Filter'])
})

test('the second choice shows what belongs to the first', async () => {
  const part = { id: 5, name: 'Part', kind: 'cascade', options: PARTS }
  const data = { frame, project, packed: false, panel: { ...panel, config: { ...config, fields: [part] }, detail: { ...detail, values: { 5: 'Engine' } } } }
  const page = await openPage({ view: 'ProjectIssue', data, visit: () => ({}) })
  expect(page.find('Select', 'Part').props.value).toBe('Engine')
  const below = page.find('Select', 'Part: Engine')
  expect((below.props.options as { value: string }[]).map(({ value }) => value)).toEqual(['', 'Pump', 'Filter'])
  await page.change(below, 'Pump')
  expect(JSON.stringify(page.visits)).toContain('Engine → Pump')
  page.close()
})

test('the list shows own fields as columns, sorts by them and never drops a chosen one', async () => {
  const more = { reporter: 'Maya Lind', sprint: 'Sprint 3', components: ['Pier'], versions: [], own: [{ name: 'Unit cost', kind: 'number', value: 12.5 }, { name: 'Crew', kind: 'people', value: ['Maya Lind', 'Jonas Berg'] }] }
  const found = { q: 'ORDER BY "Unit cost" DESC', offset: 0, error: null, exported: '', page: { issues: [{ ...issue(1, 10, 'maya'), more }], total: 1 } }
  const fields = ['Unit cost', 'Crew'].map((name, at) => ({ id: at + 1, name, kind: at === 0 ? 'number' : 'people', options: [] }))
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config: { ...config, fields }, people: [], found, panel: null }, visit: () => ({}) })
  const menu = () => page.all('Menu').find(({ props }) => props.label === 'Columns')!
  const table = () => page.find('Table', 'Issues').props
  expect(table().columns.map(({ title }) => title)).not.toContain('Unit cost')
  for (const name of ['Unit cost', 'Crew', 'Reporter', 'Sprint', 'Components', 'Fix versions']) await page.fire(menu(), 'choose', menu().props.items.find(({ label }) => label === name)!.id)
  expect(table().columns.map(({ title }) => title)).toEqual(['Summary', 'Unit cost', 'Crew', 'Components', 'Sprint', 'Reporter', 'Priority', 'Status', 'Assignee'])
  expect(table().columns.some(({ hideOnNarrow }) => hideOnNarrow)).toBe(false)
  expect(table().columns[1]!.align).toBe('end')
  expect(table().rows[0]!.cells.slice(1, 6)).toEqual(['12.5', [{ kind: 'tag', label: 'Maya Lind' }, { kind: 'tag', label: 'Jonas Berg' }], [{ kind: 'tag', label: 'Pier' }], 'Sprint 3', 'Maya Lind'])
  const { column } = table().sort!
  expect(table().columns.find(({ key }) => key === column)?.title).toBe('Unit cost')
  await page.fire(page.find('Table', 'Issues'), 'sort', { column, descending: false })
  expect(decodeURIComponent(page.visits.at(-1)!.path.replaceAll('+', ' '))).toContain('ORDER BY "Unit cost" ASC')
  await page.fire(page.find('ToggleChip', 'Edit in place'), 'change', true)
  const at = table().columns.findIndex(({ title }) => title === 'Unit cost')
  expect(table().rows[0]!.cells[at]).toEqual({ text: '12.5', edit: true })
  await page.fire(page.find('Table', 'Issues'), 'edit', { row: '1', column, text: '13,5' })
  expect(JSON.stringify(page.visits)).toContain('"values":{"1":13.5}')
  await page.fire(page.find('Table', 'Issues'), 'edit', { row: '1', column, text: 'much' })
  expect(page.all('Toast')).toHaveLength(1)
  page.close()
})

test('a card shows the own fields the board has chosen', () => {
  const more = { reporter: null, sprint: null, components: ['Pier', 'Dock'], versions: [], own: [{ name: 'Unit cost', kind: 'number', value: 12.5, unit: '€' }, { name: 'Crew', kind: 'people', value: ['Maya Lind', 'Jonas Berg'] }] }
  const words = { 'prj.locale': 'en' } as Record<string, string>
  const look = { types: config.types, t: (key: string) => words[key] ?? key, fields: ['components', 'own:Unit cost', 'own:Crew', 'own:Gone'] }
  const { marks } = cardOf(look, { reporterId: null, ...issue(1, 10, 'maya'), more })
  expect(marks.flatMap((mark) => ('text' in mark ? [mark.text] : []))).toEqual(['WEB-1', 'Pier, Dock', 'Unit cost: 12.50\u00a0€', 'Crew: Maya Lind, Jonas Berg'])
})

test('choices made while one is still being sent go out in order, the newest last', async () => {
  const sent: string[] = []
  const line = inOrder<string[]>()
  const send = async (next: string[], before: string[]) => {
    await new Promise((resolve) => setTimeout(resolve, 5))
    sent.push(`${before.join('+')}>${next.join('+')}`)
  }
  const all = [line([], ['a'], send), line([], ['a', 'b'], send), line([], ['a', 'b', 'c'], send)]
  expect(await Promise.all(all)).toEqual([true, false, false])
  expect(sent).toEqual(['>a', 'a>a+b+c'])
  expect(await line(['a'], [], send)).toBe(true)
  expect(sent.at(-1)).toBe('a>')
})

test('people who watch are added one after the other', async () => {
  const people = [{ id: 'jonas', name: 'Jonas Berg' }, { id: 'aiko', name: 'Aiko Mori' }]
  const data = { frame, project, panel: { ...panel, people, detail: { ...panel.detail, watchers: [] } } }
  const page = await openPage({ view: 'ProjectIssue', data })
  await page.press(page.all('Button').find((button) => JSON.stringify(button).includes('More fields (')) ?? page.find('Button', 'More fields'))
  const field = () => page.find('MultiSelectField', 'Watchers')
  await page.fire(field(), 'change', ['jonas', 'aiko'])
  const sent = page.visits.flatMap(({ path, data }) => (path.endsWith('/watch') ? [(data as { person: string }).person] : []))
  expect(sent).toEqual(['jonas', 'aiko'])
})

test('a number is written with its unit as the reader writes it', () => {
  const german = () => 'de'
  expect(measured(1249.5, '€', german)).toBe('1.249,50\u00a0€')
  expect(measured(1200, '€', german)).toBe('1.200\u00a0€')
  expect(measured(2.5, 'kg', german)).toBe('2,5\u00a0kg')
  expect(measured(2.5, undefined, german)).toBe('2,5')
})

test('a number field has a unit, given with it or changed later', async () => {
  const weight = { id: 9, name: 'Weight', kind: 'number', options: ['kg'] }
  const data = { frame, project, config: { ...config, fields: [weight] }, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [], projects: [], sources: [], servers: [] }
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'fields')
  await page.change(page.find('Select', 'Kind'), 'number')
  await page.change(page.find('TextField', 'Unit'), '€')
  await page.change(page.find('TextField', 'New field'), 'Price')
  await page.press(page.find('Button', 'Add'))
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'addField', name: 'Price', kind: 'number', options: ['€'] } })
  await page.change(page.find('Select', 'Kind'), 'text')
  await page.press(page.find('ListItem', 'Weight'))
  await page.change(page.find('TextField', 'Unit'), 't')
  await page.fire(page.find('Form', 'Edit: Weight'), 'submit', null)
  expect(page.visits.at(-1)?.data).toMatchObject({ change: { action: 'editField', id: 9, options: [{ name: 't' }] } })
  page.close()
})
