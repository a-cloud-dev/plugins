import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import type { Json } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import './index.tsx'

const board = { file: '7', name: 'Fair.excalidraw', version: 'v1', writable: true, person: 'Ada', me: '1', pictures: [], added: null, remarks: [], thread: null, votings: [], clock: null, template: null }
const answer = ({ path }: Visit): Reply => (path === '/new' ? { value: '9' } : {})
const open = (view: string, data: Record<string, Json>) => openPage({ view, data, visit: answer })
type Shown = Awaited<ReturnType<typeof open>>
const tell = (page: Shown, type: string, data: Json) => page.fire(page.find('Surface'), 'message', { type, data })

test('a template makes a board with its name and is then put on it', async () => {
  const page = await open('Start', { recent: [] })
  await page.press(page.find('Button', 'Mind map'))

  expect(page.visits.slice(-2)).toMatchObject([{ method: 'post', path: '/new', data: { name: 'Mind map' } }, { method: 'get', path: '/edit/9/as/mind' }])
  page.close()
})

test('a voting starts with what the board offers', async () => {
  const page = await open('Editor', board)
  await tell(page, 'begin', { question: 'First?', each: 3, things: ['a', 'b'] })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/edit/7/votings', data: { question: 'First?', each: 3, things: ['a', 'b'] } })

  const before = page.visits.length
  await tell(page, 'begin', { question: '', each: 3, things: [] })
  expect(page.visits).toHaveLength(before)
  expect(page.find('Toast').props.message).toContain('nothing to vote on')
  page.close()
})

test('votes and the timer go to the server', async () => {
  const page = await open('Editor', board)
  await tell(page, 'vote', { id: 4, thing: 'a', count: 2 })
  await tell(page, 'end', 4)
  await tell(page, 'time', { left: 60, runs: false })
  await tell(page, 'time', null)

  expect(page.visits.slice(-4)).toMatchObject([
    { method: 'put', path: '/votings/4/vote', data: { thing: 'a', count: 2 } },
    { method: 'post', path: '/votings/4/end' },
    { method: 'put', path: '/edit/7/clock', data: { left: 60, runs: false } },
    { method: 'delete', path: '/edit/7/clock' },
  ])
  page.close()
})

test('a picture of the board goes into the folder somebody chose, and asks again where it is refused', async () => {
  let kept = false
  const page = await openPage({ view: 'Editor', data: board, visit: ({ path }) => (path === '/edit/7/export' && kept ? { value: 'Fair.png' } : path === '/edit/7/export' ? { errors: { folder: 'no' } } : {}) })
  const picker = () => page.find('FilePicker', 'Where should it go?')
  await tell(page, 'export', { upload: 'u1', way: 'png' })
  expect(picker().props.open).toBe(true)

  await page.fire(picker(), 'choose', { id: '3' })
  expect(picker().props.open).toBe(true)
  kept = true
  await page.fire(picker(), 'choose', { id: '4' })

  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/edit/7/export', data: { name: 'Fair', ending: 'png', folder: '4' }, files: ['u1'] })
  expect(picker().props.open).toBe(false)
  expect(page.find('Toast').props.message).toBe('Fair.png is in your files.')
  page.close()
})
