import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { Frame, PersonLine } from './generated.ts'

const status = { emoji: '', words: '', until: null, presence: 'available' }
const frame: Frame = { me: '1', name: 'Ada', rooms: [], status, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }
const ben: PersonLine = { id: '2', name: 'Ben', status }

const open = (answers: boolean[]) => openPage({
  view: 'People',
  data: JSON.parse(JSON.stringify({ frame, to: [], met: null })),
  visit: ({ path }) => {
    if (!path.startsWith('/people?with=')) return {}
    return answers.shift() ? { data: JSON.parse(JSON.stringify({ frame, to: [ben], met: null })) } : { errors: { connection: 'gone' } }
  },
})
type Opened = Awaited<ReturnType<typeof open>>

const lookOf = (page: Opened) => {
  const told = page.all('Surface').map((surface) => ({ surface, begins: JSON.parse(JSON.stringify(surface.props.data)).begins }))
  const writing = told.find(({ begins }) => begins !== null)
  if (!writing) throw new Error('nothing to write in')
  return writing
}
const choose = (page: Opened) => page.fire(page.find('PeopleField', 'To'), 'change', [{ id: '2', title: 'Ben' }])
const asked = (page: Opened) => page.visits.filter((visit) => visit.path === '/people?with=2').length

test('a chat that could not be looked up is asked for once more, and then the message may go', async () => {
  const page = await open([false, true])
  await choose(page)
  expect(lookOf(page).begins).toMatchObject({ look: 'failed', people: ['2'] })
  await page.fire(lookOf(page).surface, 'message', { type: 'lookup', data: null })
  expect(asked(page)).toBe(2)
  expect(lookOf(page).begins.look).toBe('known')
})

test('a chat that cannot be looked up twice stays failed and keeps the people', async () => {
  const page = await open([false, false])
  await choose(page)
  await page.fire(lookOf(page).surface, 'message', { type: 'lookup', data: null })
  expect(asked(page)).toBe(2)
  expect(lookOf(page).begins).toMatchObject({ look: 'failed', people: ['2'] })
})
