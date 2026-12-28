import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { keyFrom } from './create-project.tsx'
import { usualType } from './model.ts'
import { frame } from './samples.ts'

const data = { frame, work: { assigned: [], recent: [], due: [], approvals: [], waiting: [] }, names: { types: [], statuses: [] } }

type Page = Awaited<ReturnType<typeof openPage>>
const opened = async (visit?: Parameters<typeof openPage>[0]['visit']) => {
  const page = await openPage({ view: 'YourWork', data, ...(visit ? { visit } : {}) })
  await page.fire(page.find('NavSection', 'Projects'), 'action', null)
  return page
}
const fields = (page: Page) => page.all('TextField').map((field) => field.props.label)
const texts = (page: Page) => page.all('Text').map((text) => text.children.join(''))
const tile = (page: Page, title: string) => page.find('ListItem', title)
const submit = async (page: Page) => {
  const { children } = page.find('Dialog', 'Create project')
  const form = page.all('Form').find(({ id }) => children.includes(id))
  if (form) await page.fire(form, 'submit', null)
}

test('a new project asks for a name and one of two ways to work, each with a picture', async () => {
  const page = await opened()
  expect(fields(page)).toContain('Name')
  expect(fields(page)).not.toContain('Key')
  expect(page.all('Select').map((select) => select.props.label)).not.toEqual(expect.arrayContaining(['Template']))
  expect(tile(page, 'Board').props).toMatchObject({ selected: true, lines: 2, description: 'Work flows through columns.', leading: [{ kind: 'picture', asset: 'way-board.webp' }] })
  expect(tile(page, 'Board with sprints').props).toMatchObject({ selected: false, lines: 2, description: 'Work is planned in rounds of two weeks.', leading: [{ kind: 'picture', asset: 'way-sprints.webp' }] })
  expect(texts(page)).not.toContain('Work flows through columns.')
  await page.change(page.find('TextField', 'Name'), 'New harbour')
  await page.press(tile(page, 'Board with sprints'))
  expect(tile(page, 'Board with sprints').props.selected).toBe(true)
  await submit(page)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/projects', data: { name: 'New harbour', key: 'NEWH', kind: 'scrum' } })
  page.close()
})

test('the key is made from the name and is changed behind a small button', async () => {
  expect(keyFrom('Übergänge', [])).toBe('UEBE')
  expect(keyFrom('Café 7', [])).toBe('CAFE')
  expect(keyFrom('3D Print', [])).toBe('DPRI')
  expect(keyFrom('Website', ['WEBS', 'WEBS2'])).toBe('WEBS3')
  expect(keyFrom('桟橋', [])).toBe('')
  const page = await opened()
  await page.change(page.find('TextField', 'Name'), 'Harbour')
  await page.press(page.find('Button', 'Change'))
  await page.change(page.find('TextField', 'Key'), 'PIER')
  await page.change(page.find('TextField', 'Name'), 'Harbour wall')
  await submit(page)
  expect(page.visits.at(-1)?.data).toMatchObject({ name: 'Harbour wall', key: 'PIER' })
  page.close()
})

test('a name without letters for a key and a refused key show the field', async () => {
  const page = await opened(({ path }) => (path === '/projects' ? { errors: { key: 'Taken.' } } : {}))
  await page.change(page.find('TextField', 'Name'), '桟橋')
  expect(fields(page)).toContain('Key')
  await page.change(page.find('TextField', 'Name'), 'Harbour')
  expect(fields(page)).not.toContain('Key')
  await submit(page)
  expect(page.find('TextField', 'Key').props.error).toBe('Taken.')
  page.close()
})

test('the other templates stay one press away', async () => {
  const page = await opened()
  await page.press(page.find('Button', 'More templates'))
  await page.change(page.find('Select', 'Area'), 'people')
  await page.change(page.find('Select', 'Template'), 'travel')
  expect(tile(page, 'Board').props.selected).toBe(false)
  expect(texts(page)).toContain('From the request to the settled trip.')
  await page.change(page.find('TextField', 'Name'), 'Trips')
  await submit(page)
  expect(page.visits.at(-1)?.data).toMatchObject({ kind: 'travel' })
  page.close()
})

test('a German project starts new issues as Aufgabe', () => {
  const types = ['Epic', 'Story', 'Aufgabe', 'Fehler'].map((name, at) => ({ id: at, name, level: at === 0 ? 0 : 1 }))
  expect(usualType(types)?.name).toBe('Aufgabe')
})
