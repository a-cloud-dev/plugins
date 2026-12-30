import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import type { Json } from '@a-cloud/ui'
import { expect, test } from 'vitest'
import './index.tsx'

const board = { file: '7', name: 'Fair.excalidraw', version: 'v1', writable: true, person: 'Ada', me: '1', pictures: [], added: null, remarks: [], thread: null, older: false, voting: null, clock: null, template: null }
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

const state = { undo: false, redo: false, writes: true, state: 'open', saved: 'saved', losing: false }

test('what was not sent goes with the board that is opened again, and the page warns until it arrived', async () => {
  const page = await open('Editor', board)
  await tell(page, 'state', { ...state, state: 'closed', losing: true })
  await tell(page, 'again', '{"batch":"a.1"}')
  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/edit/7' })
  expect(page.find('Page').props.unsaved).toBe(true)

  await tell(page, 'state', { ...state, state: 'opening' })
  expect(page.surfaced.filter(({ type }) => type === 'carried')).toMatchObject([{ data: ['{"batch":"a.1"}'] }])
  await tell(page, 'carried', null)
  expect(page.find('Page').props.unsaved).toBe(false)
  page.close()
})

test('a board that cannot be opened again stays as it is', async () => {
  const page = await openPage({ view: 'Editor', data: board, visit: ({ path }) => (path === '/edit/7/seen' ? { errors: { call: 'failed 404' } } : {}) })
  const before = page.visits.length
  await tell(page, 'state', { ...state, state: 'closed', losing: true })
  await tell(page, 'again', '{"batch":"a.1"}')
  await tell(page, 'fresh', { id: 'q1' })

  expect(page.find('Page').props.unsaved).toBe(true)
  expect(page.surfaced.filter(({ type }) => type === 'carried')).toEqual([])
  expect(page.visits.slice(before).filter(({ method }) => method === 'get')).toEqual([])
  expect(page.surfaced.find(({ type }) => type === 'answer')?.data).toEqual({ id: 'q1', answer: null })
  expect(page.find('Toast').props.message).toContain('keep a copy')
  page.close()
})

test('a copy goes into the files, where needed into a chosen folder, and is opened from there', async () => {
  let isKnown = false
  const page = await openPage({ view: 'Editor', data: board, visit: ({ path }) => (path === '/bring' ? (isKnown ? { value: '12' } : { errors: { folder: 'choose' } }) : {}) })
  await tell(page, 'copy', 'up1')
  const picker = page.all('FilePicker').find(({ props }) => props.open)
  isKnown = true
  if (picker) await page.fire(picker, 'choose', { id: '5', name: 'Boards' })

  expect(page.visits.filter(({ path }) => path === '/bring')).toMatchObject([{ data: { folder: null }, files: ['up1'] }, { data: { folder: '5' }, files: ['up1'] }])
  expect(page.surfaced.map(({ type }) => type)).toContain('kept')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/edit/12' })
  page.close()
})

test('unsent work waits through a board that could not be opened, and joins what comes later', async () => {
  const page = await open('Editor', board)
  const carried = () => page.surfaced.filter(({ type }) => type === 'carried').map(({ data }) => data)
  await tell(page, 'state', { ...state, state: 'closed', losing: true })
  await tell(page, 'again', 'first')
  await tell(page, 'stopped', null)
  await tell(page, 'again', null)
  expect(page.find('Page').props.unsaved).toBe(true)
  await tell(page, 'again', 'second')
  await tell(page, 'again', 'second')
  await tell(page, 'state', { ...state, state: 'opening' })

  expect(carried()).toEqual([['first'], ['first', 'second']])
  page.close()
})

test('a copy ends the waiting of unsent work', async () => {
  const page = await openPage({ view: 'Editor', data: board, visit: ({ path }) => (path === '/bring' ? { value: '12' } : {}) })
  await tell(page, 'again', 'first')
  await tell(page, 'copy', 'up1')
  expect(page.find('Page').props.unsaved).toBe(false)
  page.close()
})

test('a template leaves the address once it is laid', async () => {
  const page = await open('Editor', { ...board, template: 'mind' })
  await tell(page, 'laid', null)
  expect(page.visits.findLast(({ method }) => method === 'get')).toMatchObject({ path: '/edit/7' })
  page.close()
})
