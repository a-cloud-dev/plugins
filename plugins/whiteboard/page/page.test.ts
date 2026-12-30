import { openPage } from '@a-cloud/ui/testing'
import type { Json } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import './index.tsx'
import { stateOf } from './screens/Bar.tsx'

const recent = [
  { file: '1', name: 'Fair.excalidraw', seen: '2026-12-01T10:00:00Z', pinned: true },
  { file: '2', name: 'Trip.excalidraw', seen: '2026-12-01T09:00:00Z', pinned: false },
]
const board = { file: '7', name: 'Fair.excalidraw', version: 'v1', writable: true, person: 'Ada', me: '1', pictures: ['p1'], added: null }
type Shown = Awaited<ReturnType<typeof openPage>>
const surface = (page: Shown) => page.all('Surface')[0]
const tell = (page: Shown, type: string, data: Json) => {
  const found = surface(page)
  if (!found) throw new Error('no board')
  return page.fire(found, 'message', { type, data })
}

test('boards are listed by name, pinned and forgotten', async () => {
  const page = await openPage({ view: 'Start', data: { recent } })

  expect(page.all('ListItem').map(({ props }) => props.title).sort()).toEqual(['Fair', 'Trip'])
  await page.fire(page.find('ListItem', 'Trip'), 'action', 'pin')
  await page.fire(page.find('ListItem', 'Fair'), 'action', 'forget')

  expect(page.visits).toEqual([
    { method: 'post', path: '/recent/2/pin', data: { pinned: true } },
    { method: 'delete', path: '/recent/1' },
  ])
  page.close()
})

test('without a board one sentence says what to do', async () => {
  const page = await openPage({ view: 'Start', data: { recent: [] } })

  expect(page.all('List')).toHaveLength(0)
  expect(page.all('Text')).toHaveLength(1)
  page.close()
})

test('the board gets its file and its pictures', async () => {
  const page = await openPage({ view: 'Editor', data: board })

  expect(surface(page)?.props.files).toEqual({ content: 'content', 'picture p1': 'picture p1' })
  expect(surface(page)?.props.data).toMatchObject({ file: '7', version: 'v1', writable: true, me: '1' })
  page.close()
})

test('the page warns before leaving only while something is unsaved', async () => {
  const page = await openPage({ view: 'Editor', data: board })
  const state = { undo: true, redo: false, writes: true, state: 'open', saved: 'waiting', losing: true }

  await tell(page, 'state', state)
  const before = page.find('Page').props.unsaved
  await tell(page, 'state', { ...state, saved: 'saved', losing: false })

  expect([before, page.find('Page').props.unsaved]).toEqual([true, false])
  page.close()
})

test('a picture is chosen in Files and only pictures are offered', async () => {
  const page = await openPage({ view: 'Editor', data: board })

  await tell(page, 'pick', { id: 'q1' })
  const picker = page.all('FilePicker').find(({ props }) => props.open)

  expect(picker?.props.accept).toEqual(['image/*'])
  if (picker) await page.fire(picker, 'choose', { id: '9', name: 'Hill.jpg' })
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/edit/7/with/9' })
  page.close()
})

test.each([
  [{ state: 'cut', saved: 'waiting', writes: true }, 'cut'],
  [{ state: 'open', saved: 'failed', writes: true }, 'failed'],
  [{ state: 'open', saved: 'saved', writes: false }, 'looking'],
  [{ state: 'stopped', saved: 'saved', writes: false }, 'stopped'],
  [{ state: 'odd', saved: 'saved', writes: true }, 'opening'],
])('the bar says how it stands: %o', (told, state) => expect(stateOf({ undo: false, redo: false, losing: false, ...told })).toBe(state))
