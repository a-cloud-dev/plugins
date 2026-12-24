import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { localMoment, momentOf } from './own-field.tsx'
import { joined, namesOf, openedOptions, raised, seconds, spelled, summed, without } from './pairs.ts'
import { config, detail, frame, OWN, panel, project } from './samples.ts'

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
