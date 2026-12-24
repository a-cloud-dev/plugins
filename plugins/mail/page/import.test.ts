import { openPage, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { frame } from './testkit.ts'

const row = (changes: object = {}) => ({ id: 3, name: 'All mail.mbox', state: 'running', part: 40, added: 1200, known: 0, broken: 0, made_at: '2026-12-24T08:00:00Z', ...changes })
const setup = (imports: object[], visit?: (visit: Visit) => object) =>
  openPage({ view: 'Setup', data: JSON.parse(JSON.stringify({ frame, tab: 'import', filters: [], templates: [], subscriptions: [], imports, absence: { enabled: false, subject: '', text: '', start: null, end: null } })), locale: 'en', visit })

test('choosing a file starts the import with what was wanted', async () => {
  const page = await setup([], () => ({ value: {} }))
  await page.fire(page.find('Select', 'Messages without a place of their own go to'), 'change', 'inbox')
  await page.fire(page.find('FileField', 'Files with mail'), 'change', [{ id: 'f1', name: 'All mail.mbox', size: 10, type: 'application/mbox' }])
  expect(page.visits.find((visit) => visit.path === '/imports')).toMatchObject({ method: 'post', data: { inbox: true, label: false }, files: ['f1'] })
})

test('a running import shows how far it is, and asks before it stops', async () => {
  const page = await setup([row()], () => ({ value: {} }))
  expect(page.find('ProgressBar', 'Importing All mail.mbox').props.value).toBe(0.4)
  await page.press(page.find('Button', 'Stop'))
  expect(page.visits.filter((visit) => visit.method === 'delete')).toHaveLength(0)
  expect(page.find('Dialog', 'Stop this import?')).toBeTruthy()
})

test('an import that stopped goes on with one press', async () => {
  const page = await setup([row({ state: 'stopped' })], () => ({ value: {} }))
  await page.press(page.find('Button', 'Go on'))
  expect(page.visits.some((visit) => visit.path === '/imports/3/again')).toBe(true)
})
