import { expect, test } from 'vitest'
import { open, press } from './opened.ts'

const HOUR = 3_600_000
const LOOKED_UP_MS = 450
const pause = () => new Promise((resolve) => setTimeout(resolve, LOOKED_UP_MS))
const oskar = { kind: 'user', id: '3', name: 'Oskar Penhale', address: 'oskar' }

async function invited(visible = true) {
  const from = Math.floor(Date.now() / HOUR) * HOUR - 24 * HOUR
  const page = await open(({ path }) => {
    if (path.startsWith('/people')) return { value: [oskar] }
    if (path.startsWith('/guests')) return { value: [oskar] }
    if (path.startsWith('/busy')) return { value: [{ id: 'me', visible: true, intervals: [] }, { id: '3', visible, intervals: visible ? [{ startMs: from, endMs: from + 72 * HOUR, status: 'busy' }] : [] }] }
    return { value: { events: [], next: null } }
  }, true, { work: [1, 2, 3, 4, 5].map((day) => ({ day, start: 540, end: 1020 })) })
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Regatta with Oskar tomorrow at 10:00')
  await pause()
  await page.press(page.find('Button', 'More options'))
  await pause()
  return page
}

const buttons = (page: Awaited<ReturnType<typeof invited>>) => page.all('Button').flatMap(({ children }) => children.filter((child) => typeof child === 'string'))
const started = (page: Awaited<ReturnType<typeof invited>>) => [page.find('DateField').props.value, page.find('TimeField', 'Start').props.value]

test('beside a busy guest stands the next time for all, and one press takes it', async () => {
  const page = await invited()
  const before = started(page)
  const next = buttons(page).find((label) => label.endsWith('works for everyone'))
  expect(next).toBeDefined()
  await page.press(page.find('Button', next))
  expect(started(page)).not.toEqual(before)
  expect(page.find('TextField', 'Add title').props.value).toBe('Regatta with Oskar')
  await pause()
  expect(buttons(page).some((label) => label.endsWith('works for everyone'))).toBe(false)
})

test('a time is found for the event in the form, which keeps its title, guests and length', async () => {
  const page = await invited()
  const before = started(page)
  const next = buttons(page).find((label) => label.endsWith('works for everyone')) ?? ''
  await page.press(page.find('Button', 'Find a time'))
  expect(page.all('TextField')).toHaveLength(0)
  expect(page.find('PeopleField').props.value.map(({ title }) => title)).toEqual(['Oskar Penhale'])
  expect(page.find('Select', 'Duration').props.value).toBe('60')
  const [first] = page.find('List', 'Suggested times').children
  const offered = page.all('ListItem').find(({ id }) => id === first)
  if (!offered) throw new Error('no time is offered')
  const words = (text: unknown) => String(text).replace(/ works for everyone$| – .*$/, '').replaceAll(/[ ,·]+/g, ' ')
  expect(words(offered.props.title)).toBe(words(next))
  await page.press(offered)
  expect(page.find('TextField', 'Add title').props.value).toBe('Regatta with Oskar')
  expect(started(page)).not.toEqual(before)
  expect(page.all('ListItem').some(({ props }) => props.title === 'Oskar Penhale')).toBe(true)
})

test('nothing is promised for a guest whose times are not visible', async () => {
  const page = await invited(false)
  expect(buttons(page).some((label) => label.endsWith('works for everyone'))).toBe(false)
  expect(buttons(page)).toContain('Find a time')
})
