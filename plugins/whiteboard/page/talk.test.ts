import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import type { Json } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import './index.tsx'

const saying = (text: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] })
const spot = { x: 5, y: 6, thing: 'n1', across: 0.5, down: 0 }
const remark = (id: number, parent: number | null, more = {}) => ({ id, parent, author: 'Ada', mine: true, body: saying(`words ${id}`), spot, created_at: '2026-12-20T10:00:00Z', edited: false, done: false, reactions: [], ...more })
const board = { file: '7', name: 'Fair.excalidraw', version: 'v1', writable: true, person: 'Ada', me: '1', pictures: [], added: null, remarks: [remark(1, null), remark(2, 1), remark(3, null, { done: true })], thread: null }
const answer = ({ path }: Visit): Reply => (path.endsWith('/remarks') ? { value: { id: 9, missed: true } } : {})
const open = (more = {}) => openPage({ view: 'Editor', data: { ...board, ...more }, visit: answer })
type Shown = Awaited<ReturnType<typeof open>>

const tell = (page: Shown, type: string, data: Json) => {
  const [found] = page.all('Surface')
  if (!found) throw new Error('no board')
  return page.fire(found, 'message', { type, data })
}

test('a comment is written where somebody clicked on the board', async () => {
  const page = await open()
  expect(page.all('SidePanel')).toHaveLength(0)

  await tell(page, 'comment', spot)
  await page.fire(page.find('RichText', 'Write a comment'), 'change', saying('Is it right?'))
  await page.press(page.find('Button', 'Send'))

  expect(page.visits.findLast(({ path }) => path.endsWith('/remarks'))).toMatchObject({ method: 'post', path: '/edit/7/remarks', data: { parent: null, spot, body: saying('Is it right?') } })
  expect(page.find('Toast').props.message).toContain('cannot open this board yet')
  page.close()
})

test('a pin opens its thread, and an answer goes there', async () => {
  const page = await open()
  await tell(page, 'thread', 1)

  await page.fire(page.find('RichText', 'Answer'), 'change', saying('Yes'))
  await page.press(page.find('Button', 'Send'))

  expect(page.visits.findLast(({ path }) => path.endsWith('/remarks'))).toMatchObject({ data: { parent: 1, body: saying('Yes') } })
  page.close()
})

test('a deleted comment can be brought back', async () => {
  const page = await open({ thread: 1 })
  const [first] = page.all('Comment')
  if (first) await page.fire(first, 'action', 'delete')
  await page.fire(page.find('Toast'), 'action', null)

  expect(page.visits.slice(-2)).toMatchObject([{ method: 'delete', path: '/remarks/1' }, { method: 'post', path: '/remarks/1/back' }])
  page.close()
})

test('who may only look changes only their own comments', async () => {
  const page = await open({ writable: false, thread: 1, remarks: [remark(1, null, { mine: false, author: null }), remark(2, 1)] })
  const ids = page.all('Comment').map(({ props }) => JSON.stringify(props.actions).match(/"id":"\w+"/g))

  expect(ids).toEqual([['"id":"go"'], ['"id":"edit"', '"id":"delete"']])
  expect(page.all('Comment')[0]?.props.author).toBe('Somebody who left')
  page.close()
})

test('older comments that do not fit are named', async () => {
  const page = await open({ older: true })
  await tell(page, 'thread', 1)
  expect(page.all('Text').some(({ children }) => JSON.stringify(children).includes('older comments'))).toBe(true)
  page.close()
})
