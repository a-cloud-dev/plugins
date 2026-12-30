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
