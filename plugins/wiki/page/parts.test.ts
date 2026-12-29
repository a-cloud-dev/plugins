import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const space = { id: 1, key: 'HARB', name: 'Harbour', emoji: '', colour: '#336699', role: 'edit', archived: false, starred: false, watching: false }
const frame = { spaces: [space], space, page: null, post: false, tree: [], crumbs: [], shortcuts: [] }
const row = { id: 7, title: 'Crane', emoji: '', above: null, editor: 'Ada', edited_at: null, labels: null }
const part = { page: 1, from: 101, to: 200, total: 319 }
const open = (view: string, data: object) => openPage({ view, data: { frame, part, ...data }, visit: (_: Visit): Reply => ({}) })

test('all pages are turned, and a new order begins at the first part', async () => {
  const shown = await open('SpacePages', { filter: { q: '', sort: '', page: '1' }, rows: [row] })
  const list = shown.find('List', 'All pages')
  expect(list.props.page).toEqual({ from: 101, to: 200, total: 319 })
  await shown.fire(list, 'page', 'next')
  await expect.poll(() => shown.visits.at(-1)?.path).toBe('/spaces/HARB/pages?page=2')
  await shown.fire(shown.find('Select', 'Order'), 'change', 'new')
  await expect.poll(() => shown.visits.at(-1)?.path).toBe('/spaces/HARB/pages?sort=new')
  shown.close()
})

test('ones own pages are turned within their list', async () => {
  const page = { id: 7, title: 'Crane', emoji: '', space: 'Harbour', space_id: 1, at: '2026-12-20T10:00:00Z', editor: null, seen: null, version: 1, summary: '' }
  const shown = await open('Mine', { show: 'starred', pages: [page] })
  await shown.fire(shown.find('List'), 'page', 'previous')
  expect(shown.visits.at(-1)?.path).toBe('/mine?show=starred')
  shown.close()
})
