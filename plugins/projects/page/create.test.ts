import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame } from './samples.ts'

const text = (words: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words }] }] })
const people = [{ id: 'maya', name: 'Maya' }]
const layout = { needs: [], hidden: [], template: text('Steps'), start: { priority: 4, assignee: 'me', values: { 2: 'North' } } }
const types = [{ id: 1, name: 'Bug', icon: 'bug_report', color: '#d93025', level: 1, layout }]
const options = { me: 'maya', types, people, fields: [{ id: 2, name: 'Berth', kind: 'text', options: [] }] }

async function opened(given = options) {
  const page = await openPage({ view: 'Goals', data: { frame, goals: [], closed: false, people: [], detail: null }, visit: (visit): Reply => ({ value: visit.method === 'get' ? given : { id: 9, key: 'WEB-9' } }) })
  await page.press(page.find('NavAction', 'Create issue'))
  const sent = () => page.visits.find((visit) => visit.path === '/WEB/issues')?.data
  return { page, sent }
}

test('a new issue asks for title and description, and the rest is one line already filled', async () => {
  const { page, sent } = await opened()
  const selects = page.all('Select').filter(({ props }) => props.compact).map(({ props }) => ({ label: props.label, compact: props.compact, value: props.value }))
  expect(selects).toHaveLength(2)
  expect(selects).toEqual(expect.arrayContaining([
    { label: 'Project', compact: true, value: 'WEB' },
    { label: 'Type', compact: true, value: '1' },
  ]))
  expect(page.find('PeopleField', 'Assignee').props).toMatchObject({ most: 1, value: [{ id: 'maya', title: 'Maya' }] })
  expect(page.all('Select').some(({ props }) => props.label === 'Priority')).toBe(false)
  expect(page.all('TextField').some(({ props }) => props.label === 'Berth')).toBe(false)
  expect(page.find('RichText', 'Description').props).toMatchObject({ variant: 'field', value: text('Steps') })

  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))
  expect(sent()).toMatchObject({ issue: { summary: 'Lamp', typeId: 1, assigneeId: 'maya', priority: 4, values: { 2: 'North' }, description: text('Steps') } })
  page.close()
})

test('priority and filled fields of the type are under more fields', async () => {
  const { page, sent } = await opened()
  await page.press(page.find('Button', 'More fields'))
  expect(page.find('TextField', 'Berth').props.value).toBe('North')
  await page.change(page.find('Select', 'Priority'), '5')
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))
  expect(sent()).toMatchObject({ issue: { priority: 5 } })
  page.close()
})

test('a template that was emptied stays empty', async () => {
  const { page, sent } = await opened()
  await page.fire(page.find('RichText', 'Description'), 'change', null)
  expect(page.find('RichText', 'Description').props.value).toBe(null)
  await page.change(page.find('TextField', 'Title'), 'Lamp')
  await page.press(page.find('Hotkey', 'Create'))
  expect(sent()).toMatchObject({ issue: { description: null } })
  page.close()
})
