import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { config, frame, OWN, project } from './samples.ts'

const settings = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }

test('a page with something unsaved says so until it is saved or dropped', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: () => ({}) })
  const isUnsaved = () => page.all('Page')[0]!.props.unsaved === true
  expect(isUnsaved()).toBe(false)
  await page.change(page.find('TextField', 'Description'), 'Boats and berths')
  expect(isUnsaved()).toBe(true)
  await page.change(page.find('TextField', 'Description'), project.description)
  expect(isUnsaved()).toBe(false)
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'rules')
  await page.press(page.find('ListItem', 'Empty rule'))
  expect(isUnsaved()).toBe(false)
  await page.change(page.find('TextField', 'Rule name'), 'Work')
  expect(isUnsaved()).toBe(true)
  await page.press(page.all('Button').filter((button) => button.children.includes('Cancel')).at(-1)!)
  expect(isUnsaved()).toBe(false)
  page.close()
})

test('a new issue that is not made yet counts as unsaved', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: () => ({}) })
  const isUnsaved = () => page.all('Page')[0]!.props.unsaved === true
  await page.press(page.find('NavAction', 'Create issue'))
  expect(isUnsaved()).toBe(false)
  await page.change(page.find('TextField', 'Summary'), 'Berth 4 has no light')
  expect(isUnsaved()).toBe(true)
  await page.fire(page.find('Dialog', 'Create issue'), 'close', null)
  expect(isUnsaved()).toBe(false)
  await page.press(page.find('NavAction', 'Create issue'))
  expect(page.find('TextField', 'Summary').props.value).toBe('Berth 4 has no light')
  await page.press(page.all('Button').filter((button) => button.children.includes('Cancel')).at(1)!)
  await page.press(page.find('NavAction', 'Create issue'))
  expect(page.find('TextField', 'Summary').props.value).toBe('')
  page.close()
})
