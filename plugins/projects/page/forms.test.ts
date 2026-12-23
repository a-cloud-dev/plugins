import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { isComplete } from './fill-form.tsx'
import { moved, PLAIN } from './form-editor.tsx'
import './index.tsx'
import { de, en } from './messages/index.ts'
import { config, frame, OWN, project } from './samples.ts'

const asked = {
  id: 7, name: 'Order a sign', intro: 'We answer within a week.', project: 'Website', open: true, inside: false, components: [],
  questions: [{ field: 'summary', title: 'What should it say?', needed: true }, { field: 'own:4', title: '', needed: true }, { field: 'priority', title: '', needed: false }],
  fields: [{ id: 4, name: 'Pier', kind: 'select', options: ['East', 'West'] }],
  entries: [{ key: 'WEB-9', summary: 'Mind the step', at: 1803891630, status: 'In Progress', category: 'progress' }],
}

test('a form asks in its own words, waits for required answers and shows the own requests', async () => {
  const page = await openPage({ view: 'FillForm', data: { frame: { ...frame, projects: [] }, form: asked, sent: false }, visit: () => ({}) })
  const send = () => page.find('Button', 'Send')
  expect(send().props.disabled).toBe(true)
  await page.change(page.find('TextField', 'What should it say?'), 'Welcome')
  expect(send().props.disabled).toBe(true)
  await page.change(page.find('Select', 'Pier (required)'), 'East')
  expect(send().props.disabled).toBe(false)
  await page.change(page.find('Select', 'Priority'), '4')
  const request = page.find('ListItem', 'Mind the step').props
  expect([request.to, request.trailing?.[0]]).toEqual([undefined, { kind: 'chip', label: 'In Progress', signal: 'blue' }])
  await page.fire(page.find('Form', 'Order a sign'), 'submit', null)
  expect(page.visits.at(-1)).toEqual({ method: 'post', path: '/forms/7', data: { answers: { summary: 'Welcome', 'own:4': 'East', priority: 4 } } })
  page.close()

  const done = await openPage({ view: 'FillForm', data: { frame, form: asked, sent: true }, visit: () => ({}) })
  expect(done.all('Form').some((form) => form.props.label === 'Order a sign')).toBe(false)
  await done.press(done.find('Button', 'Send another'))
  expect(done.find('TextField', 'What should it say?').props.value).toBe('')
  done.close()
})

test('files go along with the answers and a required file is waited for', async () => {
  const form = { ...asked, fields: [], questions: [{ field: 'summary', title: 'What?', needed: true }, { field: 'files', title: 'A picture', needed: true }] }
  const page = await openPage({ view: 'FillForm', data: { frame, form, sent: false }, visit: () => ({}) })
  await page.change(page.find('TextField', 'What?'), 'Welcome')
  expect(page.find('Button', 'Send').props.disabled).toBe(true)
  await page.fire(page.find('FileField', 'A picture (required)'), 'change', [{ id: 'up1', name: 'quay.png', size: 5 }])
  await page.fire(page.find('Form', 'Order a sign'), 'submit', null)
  expect(page.visits.at(-1)).toMatchObject({ path: '/forms/7', data: { answers: { summary: 'Welcome' } }, files: ['up1'] })
  page.close()
})

test('a form is put together from questions and saved', async () => {
  const data = { frame, project, config: { ...config, fields: asked.fields }, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, people: [] }
  const page = await openPage({ view: 'ProjectSettings', data, visit: () => ({}) })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'forms')
  await page.press(page.find('Button', 'New form'))
  await page.change(page.find('TextField', 'Form name'), 'Order a sign')
  await page.change(page.find('Select', 'Ask for a field'), 'own:4')
  await page.fire(page.find('Menu', 'More: Pier'), 'choose', 'up')
  await page.change(page.find('TextField', 'Pier'), 'Where?')
  await page.change(page.find('Switch', 'Everyone signed in may use it'), true)
  await page.fire(page.find('Form', 'New form'), 'submit', null)
  const questions = [{ field: 'summary', title: '', needed: true }, { field: 'own:4', title: 'Where?', needed: false }, { field: 'description', title: '', needed: false }]
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/WEB/forms', data: { form: { name: 'Order a sign', typeId: 1, everyone: true, open: true, questions } } })
  page.close()
})

test('every field a form can ask for has a name in both languages', () => {
  const named = (texts: Record<string, string>) => Object.values(PLAIN).filter((key) => key in texts)
  expect([named(en), named(de)]).toEqual([Object.values(PLAIN), Object.values(PLAIN)])
})

test('required answers may not be blank and questions keep their order', () => {
  const question = (field: string, needed: boolean) => ({ field, title: '', needed })
  expect(isComplete([question('summary', true)], { summary: '  ' })).toBe(false)
  expect(isComplete([question('own:1', true)], { 'own:1': [] })).toBe(false)
  expect(isComplete([question('own:1', true), question('dueDate', false)], { 'own:1': 0 })).toBe(true)
  expect(moved([question('a', false), question('b', false), question('c', false)], 2, -1).map((one) => one.field)).toEqual(['a', 'c', 'b'])
})
