import { expect, test } from 'vitest'
import type { Reply } from '@a-cloud/ui/testing'
import { open, press } from './opened.ts'

const LOOKED_UP_MS = 300
const RENEWED_MS = 3000

const VIEW_OF_KEY = { d: 'day', '1': 'day', w: 'week', '2': 'week', m: 'month', '3': 'month', y: 'year', a: 'list', '5': 'list' }

test('a view opens with each of its keys', async () => {
  const page = await open(() => ({ value: { events: [], next: null, days: [] } }))
  for (const [keys, view] of Object.entries(VIEW_OF_KEY)) {
    await press(page, keys)
    expect([keys, page.find('Calendar').props.view]).toEqual([keys, view])
  }
  for (const keys of ['x', '4']) {
    await press(page, keys)
    expect(page.find('Calendar').props).toMatchObject({ view: 'day', days: 4 })
  }
})

test('the events that came with the page are shown without asking again', async () => {
  const page = await open(() => ({ value: { events: [], next: null } }))
  expect(page.find('Calendar').props.entries.map(({ title }) => title)).toEqual(['Call the harbour'])
  expect(page.visits.filter(({ path }) => path.startsWith('/events'))).toEqual([])
})

test('a load that failed is said until it is tried again', async () => {
  let isDown = true
  const page = await open(({ path }) => (path.startsWith('/events') && isDown ? { errors: { call: 'silent' } } : { value: { events: [], next: null } }), false)
  const again = page.find('Button', 'Try again')
  isDown = false
  await page.press(again)
  expect(page.all('Button').some(({ children }) => children.includes('Try again'))).toBe(false)
})

test.each([
  [{}, []],
  [{ download: 'late' }, ['Your file is ready']],
  [{ visit: 'failed 500' }, []],
])('an export is one click, and its window opens only when the file came late: %j', async (errors, windows) => {
  const page = await open(({ path }): Reply => {
    if (path === '/exports/7') return { errors }
    return { value: path === '/exports' ? { id: 7, share: 1 } : { events: [], next: null } }
  })
  await page.fire(page.find('NavItem', 'Work'), 'choose', 'export')
  expect(page.visits.filter(({ method, path }) => method === 'get' && path === '/exports/7')).toEqual([{ method: 'get', path: '/exports/7', data: undefined, download: 'export' }])
  expect(page.all('Dialog').filter(({ props }) => props.open).map(({ props }) => props.title)).toEqual(windows)
  expect(page.all('Toast').length).toBe('visit' in errors ? 1 : 0)
})

test('the paper is only drawn after somebody asked for it', async () => {
  const page = await open(() => ({ value: { events: [], next: null } }), true, { asked: { view: 'print', find: 'print', settings: 'print' }, remembered: { isPrinting: true, print: true } })
  expect(page.all('Print')).toEqual([])
  await press(page, 'mod+p')
  expect(page.all('Print')).toHaveLength(1)
})

test('with several people of one name nobody is invited, and the form says so', async () => {
  const party = (id: string, name: string) => ({ kind: 'user', id, name, address: id })
  const page = await open(({ path }) => ({ value: path.startsWith('/people') ? [party('oskar', 'Oskar Penhale'), party('oskar2', 'Oskar Lund')] : { events: [], next: null } }))
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch with Oskar')
  await new Promise((resolve) => setTimeout(resolve, LOOKED_UP_MS))
  expect(page.find('PeopleField').props).toMatchObject({ value: [], hint: 'More than one person is called Oskar. Choose who you mean.' })
})

test('the list grows when its end comes into view, asks for what it lacks, and Today starts it anew', async () => {
  const page = await open(() => ({ value: { events: [], next: null } }), true, { asked: { view: 'agenda' } })
  const days = () => page.find('Calendar').props.days
  expect(days()).toBe(42)
  await page.fire(page.find('Calendar'), 'end', null)
  expect(days()).toBe(84)
  expect(page.visits.some(({ path }) => path.startsWith('/events'))).toBe(true)
  const before = page.find('Calendar').id
  await press(page, 't')
  expect([days(), page.find('Calendar').id === before]).toEqual([42, false])
})

test('how the time was spent counts anew when somebody changed an event', async () => {
  const page = await open(({ path }) => ({ value: path.startsWith('/events') ? { events: [], next: null } : [] }))
  await page.fire(page.find('Page'), 'command', 'spent')
  const counted = page.visits.at(-1)?.path ?? ''
  expect(counted).toMatch(/^\/events/)
  await press(page, 'r')
  await new Promise((resolve) => setTimeout(resolve, RENEWED_MS))
  expect(page.visits.filter(({ path }) => path === counted)).toHaveLength(2)
})
