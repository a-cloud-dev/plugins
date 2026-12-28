import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { paragraph, text } from './shared/doc.ts'

const saying = (words: string) => ({ type: 'doc', content: [paragraph(text(words))] })

const data = {
  frame: { spaces: [], space: null, page: 7, post: false, tree: [], crumbs: [], shortcuts: [] },
  id: 7,
  me: 'Ada',
  room: 3,
  draft: { title: 'Plan', doc: saying('one'), base: 1, version: 1, saved_at: null, publish_at: null },
  with: [],
  old: null,
  published: true,
  status: null,
  images: [],
  others: [],
  blocks: [],
  offers: [],
}

const answer = ({ method, path }: Visit): Reply => {
  if (!path.startsWith('/pages/7/room')) return {}
  return { value: method === 'get' ? { version: 2, saved: 0 } : { saved_at: '2026-01-01T00:00:00Z' } }
}

const edit = () => openPage({ view: 'EditPage', data, visit: answer })

const sent = (visits: Visit[]) => visits.filter((one) => one.method === 'put' && one.path === '/pages/7/room').map((one) => one.data?.doc)

const isClosed = (visits: Visit[]) => visits.some((one) => one.method === 'get' && one.path === '/pages/7')

test('a letter typed in the moment of closing is stored although the page hears of it late', async () => {
  const page = await edit()
  void page.press(page.find('IconButton', 'Close'))
  await page.fire(page.find('RichText'), 'change', saying('ones'))
  expect(isClosed(page.visits)).toBe(true)
  const closed = page.visits.findIndex((one) => one.path === '/pages/7')
  expect(sent(page.visits.slice(0, closed)).at(-1)).toEqual(saying('ones'))
  page.close()
})

test('closing does not wait until the text has reached the draft', async () => {
  const page = await edit()
  await page.press(page.find('IconButton', 'Close'))
  expect(isClosed(page.visits)).toBe(true)
  expect(page.visits.filter((one) => one.path.startsWith('/pages/7/room?'))).toEqual([])
  page.close()
})

test('a text that could not be stored keeps the editor open', async () => {
  const page = await openPage({ view: 'EditPage', data, visit: answer, saves: () => false })
  await page.press(page.find('IconButton', 'Close'))
  expect(isClosed(page.visits)).toBe(false)
  expect(page.find('Button', 'Publish').props.disabled ?? false).toBe(false)
  page.close()
})
