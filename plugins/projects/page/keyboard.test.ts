import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { decimal } from './model.ts'
import { board, config, frame, panel, project } from './samples.ts'

test('escape closes the issue beside the board, also for those who turned the single keys off', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, panel, frame: { ...frame, keys: false } } })
  await page.fire(page.all('Hotkey').find((key) => key.props.keys === 'escape')!, 'press', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/WEB/board' })
  page.close()
})

test('the one search of the bar finds issues, opens a key and offers the commands', async () => {
  const page = await openPage({ view: 'ProjectReleases', data: { frame, project, config, releases: [], people: [] }, visit: (): Reply => ({ value: [{ id: 8, key: 'APP-8', summary: 'A lamp elsewhere' }, { id: 7, key: 'WEB-7', summary: 'Mend the lamp' }] }) })
  const bar = () => page.all('Page')[0]!
  const offered = () => bar().props.search!.commands!.map((command) => command.label)
  expect(offered()).toContain('Create issue')
  await page.fire(bar(), 'searchchange', 'lamp')
  expect(offered()[0]).toBe('WEB-7 Mend the lamp')
  await page.fire(bar(), 'command', 'found:WEB-7')
  expect(page.visits.at(-1)?.path).toBe('/WEB/issues/WEB-7')
  await page.fire(bar(), 'search', 'web-12')
  expect(page.visits.at(-1)?.path).toBe('/WEB/issues/WEB-12')
  await page.fire(bar(), 'search', 'two lamps')
  expect(page.visits.at(-1)?.path).toBe('/search?q=two%20lamps')
  page.close()
})

test('on a board the search of the bar narrows the cards', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board })
  const cards = () => page.find('Board').props.cards.length
  const all = cards()
  await page.fire(page.all('Page')[0]!, 'searchchange', 'nothing has this name')
  expect([all > 0, cards()]).toEqual([true, 0])
  expect(page.all('SearchField')).toEqual([])
  page.close()
})

test('on a phone, where the field is folded away, a kept search stands on the page and goes with one press', async () => {
  const page = await openPage({ view: 'ProjectBoard', data: board, narrow: true })
  await page.fire(page.all('Page')[0]!, 'searchchange', 'lamp')
  await page.change(page.find('ToggleChip', 'Search: lamp'), false)
  expect(page.all('Page')[0]!.props.search?.value).toBe('')
  page.close()
})

test('a German reads a comma in halves and thirds, whole numbers stay as they are', () => {
  expect(decimal(12.5, () => 'de')).toBe('12,5')
  expect(decimal(12.5, () => 'en')).toBe('12.5')
  expect(decimal(1200, () => 'de')).toBe('1200')
})
