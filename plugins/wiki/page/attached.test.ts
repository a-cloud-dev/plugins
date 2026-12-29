import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

const ada = { id: '1', name: 'Ada' }
const space = { id: 1, key: 'HARB', name: 'Harbour', emoji: '', colour: '#336699', role: 'edit', archived: false, starred: false, watching: false }
const page = { id: 7, title: 'Crane', emoji: '', cover: '', cover_at: null, state: 'current', published: true, role: 'edit', version: 1, me: ada, owner: ada, editor: ada, with: [], edited_at: '2026-12-20T10:00:00Z', posted_at: null, status: null, starred: false, watching: false, following: null, restricted: false, draft: false, news_since: null }
const plan = { id: 4, name: 'plan.pdf', media_type: 'application/pdf', size: 1200, blob: 'b', picture: false, person: ada, created_at: '2026-12-20T10:00:00Z', older: [{ id: 3, size: 900, person: ada, created_at: '2026-12-19T10:00:00Z' }] }
const data = {
  frame: { spaces: [space], space, page: 7, post: false, tree: [], crumbs: [], shortcuts: [] },
  page, doc: null, comments: [], comments_cut: false, commenting: false,
  attachments: [plan], labels: [], reactions: [], images: [], blocks: [], children: [], backlinks: [], asks: [], banner: false, home: null,
}
const open = () => openPage({ view: 'WikiPageView', data, visit: (_: Visit): Reply => ({}) })

test('a file is attached right from the menu of the page', async () => {
  const shown = await open()
  await shown.fire(shown.find('Menu', 'More actions'), 'file', { id: 'attach', files: [{ id: 'up-1', name: 'plan.pdf', size: 1 }] })
  expect(shown.visits.at(-1)).toMatchObject({ method: 'post', path: '/pages/7/attachments' })
  shown.close()
})

test('the versions of a file stand in a window, the newest first', async () => {
  const shown = await open()
  await shown.fire(shown.find('Attachments', 'Attachments'), 'choose', { id: 'versions', file: '4' })
  const names = (shown.find('Attachments', 'Versions').props.files as { name: string }[]).map((file) => file.name)
  expect(names).toEqual(['Version 2', 'Version 1'])
  shown.close()
})

test('a removed file can be brought back at once', async () => {
  const shown = await open()
  await shown.fire(shown.find('Attachments', 'Attachments'), 'remove', '4')
  await shown.fire(shown.find('Toast'), 'action', null)
  expect(shown.visits.map((one) => `${one.method} ${one.path}`).slice(-2)).toEqual(['delete /attachments/4', 'put /attachments/4/restore'])
  shown.close()
})
