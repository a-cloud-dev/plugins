import { openPage, type Options } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame } from './samples.ts'

type Json = NonNullable<Options['data']>

const names = { projects: [], statuses: [], types: [], people: {} }
const blank = { total: 1400, issues: [], buckets: [], columns: [], lines: [], weeks: [], sprints: [], burndown: [], days: [], stays: [], ahead: [], changes: [], error: null }
const tile = (id: number, kind: string, more: { [key: string]: Json } = {}, groupBy: string | null = null) => ({ ...blank, gadget: { id, title: `Tile ${id}`, kind, query: 'project = WEB', groupBy, across: null }, ...more })
const shown = (gadgets: Json[], mine = true) => openPage({ view: 'Dashboard', data: { frame, names, gadgets, dashboards: [{ id: 5, name: 'Team', mine, ownerName: 'Maya' }], chosen: 5, wall: false } })

type Page = Awaited<ReturnType<typeof shown>>

const actions = (page: Page, title: string) => page.find('Section', title).props.actions?.map(({ label }) => label)
const words = (page: Page) => page.all('Button').map((button) => button.children.join(''))

test('tiles are changed only while the dashboard is being changed', async () => {
  const page = await shown([tile(1, 'list'), tile(2, 'sprint')])
  expect(actions(page, 'Tile 1 (1,400)')).toEqual(['Show issues'])
  expect(actions(page, 'Tile 2')).toEqual([])
  expect(words(page)).not.toContain('Add tile')

  await page.press(page.find('Button', 'Edit'))
  expect(actions(page, 'Tile 1 (1,400)')).toEqual(['Edit'])
  expect(actions(page, 'Tile 2')).toEqual(['Edit'])
  expect(words(page)).toContain('Add tile')

  await page.press(page.find('Button', 'Done'))
  expect(actions(page, 'Tile 2')).toEqual([])
  page.close()
})

test('a dashboard of somebody else offers no change', async () => {
  const page = await shown([tile(1, 'list')], false)
  expect(words(page)).not.toContain('Edit')
  page.close()
})

test('people stand with their names, and issues of nobody do not shrink their bars', async () => {
  const buckets = [{ label: '', count: 900 }, { label: 'Ada', count: 40 }, { label: 'Jonas', count: 10 }]
  const page = await shown([tile(1, 'count', { buckets }, 'assignee')])
  const order = page.find('List', 'Tile 1').children
  const rows = order.flatMap((id) => page.all('ListItem').filter((row) => row.id === id)).map(({ props }) => [props.title, props.meta, props.trailing?.map((mark) => ('value' in mark ? mark.value : null))])
  expect(rows).toEqual([['Ada', '40', [1]], ['Jonas', '10', [0.25]], ['Unassigned', '900', []]])
  page.close()
})
