import { expect, test } from 'vitest'
import { home, nothing, open } from './opened.ts'

const why = { broken: 0, nameless: 0, large: 0, full: 0, hidden: 0, other: 0 }
type Page = Awaited<ReturnType<typeof open>>

async function importing(steps: object[]) {
  let at = 0
  const page = await open((visit) => {
    if (visit.path.includes('/import/')) return { value: JSON.parse(JSON.stringify(steps[at++] ?? null)) }
    return visit.path === '/calendars' ? { value: [JSON.parse(JSON.stringify(home('work', 'Work')))] } : nothing(visit)
  })
  const item = page.all('NavItem').find(({ props }) => props.label === 'Work')
  if (!item) throw new Error('no calendar')
  await page.fire(item, 'choose', 'import')
  return page
}

const texts = (page: Page) => page.all('Text').flatMap(({ children }) => children)
const choose = (page: Page, size: number) => page.fire(page.find('FileField'), 'change', [{ id: 'f1', name: 'load.ics', size }])

test('what was left out is said with its reasons', async () => {
  const page = await importing([
    { isCalendar: true, done: { added: 0, updated: 0, skipped: 2, why: { ...why, large: 2 } }, zones: [], parts: [[[0, 9]], [[9, 18]]] },
    { added: 600, updated: 0, skipped: 1, why: { ...why, broken: 1 } },
    { added: 400, updated: 200, skipped: 0, why },
  ])
  await choose(page, 900_000)
  expect(texts(page)).toEqual(expect.arrayContaining(['Events added: 1,000, changed: 200', 'Skipped: 3', 'Could not be read: 1', 'Single event too large: 2']))
})

test('a file beyond 16 MB is refused before it is sent on', async () => {
  const page = await importing([])
  await choose(page, 17 * 1024 * 1024)
  expect(page.find('FileField').props.error).toBe('The file is larger than 16 MB. Split it into several files.')
  expect(page.visits.some(({ path }) => path.includes('/import/'))).toBe(false)
})

const EMPTY = 'There are no events in this file. Choose an .ics or .csv file that a calendar saved.'

test('a calendar file without events says so and lets one choose another', async () => {
  const page = await importing([{ isCalendar: true, done: { added: 0, updated: 0, skipped: 0, why }, zones: [], parts: [] }])
  await choose(page, 90)
  expect(page.find('FileField').props.error).toBe(EMPTY)
})

test('a file that is no calendar says what to choose instead', async () => {
  const page = await importing([{ isCalendar: false, done: { added: 0, updated: 0, skipped: 0, why }, zones: [], parts: [] }, { text: 'Only a letter.', next: null }])
  await choose(page, 90)
  expect(page.find('FileField').props.error).toBe(EMPTY)
})
