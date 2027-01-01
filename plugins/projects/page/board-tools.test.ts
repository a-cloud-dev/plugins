import { openPage } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import './index.tsx'
import { board, choices, project } from './samples.ts'

const HOUR = 3600
const NOW = Date.parse('2026-12-28T06:00:00Z')
const at = (days: number) => NOW / 1000 + days * 24 * HOUR + 3 * HOUR
const sprint = (endsAt: number) => ({ id: 7, name: 'Sprint 7', goal: '', state: 'active', startsAt: at(0), endsAt, capacity: null })
const opened = (endsAt: number, more = {}) => openPage({ view: 'ProjectBoard', data: { ...board, project: { ...project, kind: 'scrum' }, board: { ...board.board, setup: { ...board.board.setup, kind: 'scrum' }, sprints: [sprint(endsAt)] }, ...more } })
type Page = Awaited<ReturnType<typeof opened>>
const menu = (page: Page) => choices(page.find('Menu', 'Board actions').props.items)
const said = (page: Page) => page.all('Text').map((text) => text.children.join(''))
const isLoud = (page: Page) => page.all('Button').some((button) => button.children.includes('Complete sprint'))

afterEach(() => vi.useRealTimers())

test('a sprint of two weeks that starts today has 14 days left and is completed from the menu until its end is near', async () => {
  vi.useFakeTimers({ now: NOW, toFake: ['Date'] })
  const page = await opened(at(14))
  expect(said(page)).toContain('Sprint 7 · 14 days left')
  expect(isLoud(page)).toBe(false)
  expect(menu(page).map((item) => item.label)).toContain('Complete sprint')
  page.close()

  const last = await opened(at(0))
  expect(said(last)).toContain('Sprint 7 · Ends today')
  expect(isLoud(last)).toBe(true)
  expect(menu(last).map((item) => item.label)).not.toContain('Complete sprint')
  last.close()

  const over = await opened(at(-2))
  expect(said(over)).toContain('Sprint 7 · 2 days over')
  over.close()
})

test('grouping is one entry of the menu and names what is chosen', async () => {
  const page = await opened(at(14))
  expect(page.all('Select').some(({ props }) => props.label === 'Group by')).toBe(false)
  const entry = () => menu(page).find((item) => item.id === 'group')
  expect(entry()).toMatchObject({ label: 'Group by: No grouping' })
  await page.fire(page.find('Menu', 'Board actions'), 'choose', 'group:assignee')
  expect(entry()).toMatchObject({ label: 'Group by: Assignee' })
  page.close()
})

test('a column says only once what it is called', async () => {
  const page = await opened(at(14))
  expect(page.all('Board')[0]?.props.columns.map((column) => column.add)).toEqual(board.board.columns.map(() => 'Create issue'))
  page.close()
})
