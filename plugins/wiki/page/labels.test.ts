import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const space = { id: 1, key: 'HARB', name: 'Harbour', emoji: '', colour: '#336699', role: 'admin', archived: false, starred: false, watching: false }
const row = { id: 5, title: 'Crane', emoji: '', above: null, editor: 'Ada', edited_at: null, labels: null }
const data = { frame: { spaces: [space], space, page: null, tree: [], crumbs: [], shortcuts: [] }, filter: { q: '', sort: '', count: null }, rows: [row], more: false }
const answer = ({ path }: Visit): Reply => (path === '/spaces/HARB/labels' ? { value: ['pier'] } : { value: null })

test('a label that is not there yet is made in the same field that finds the others', async () => {
  const page = await openPage({ view: 'SpacePages', data, visit: answer })
  await page.fire(page.find('List', 'All pages'), 'select', ['5'])
  await page.press(page.find('Button', 'Labels'))
  const field = () => page.find('MultiSelectField', 'Labels')
  expect(field().props.options).toEqual([{ value: 'pier', label: 'pier' }])
  await page.fire(field(), 'change', ['pier'])
  await page.fire(field(), 'create', 'Night shift')
  expect(field().props.values).toEqual(['pier', 'night-shift'])
  await page.press(page.find('Button', 'Add'))
  expect(page.visits.find((one) => one.path === '/several')?.data).toEqual({ action: 'label', labels: ['pier', 'night-shift'], pages: [5] })
  page.close()
})
