import { openPage } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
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

const line = (id: string, name: string): PersonLine => ({ id, name, status })

async function typed(name: string, found: PersonLine[]) {
  const page = await openPage({
    view: 'People',
    data: JSON.parse(JSON.stringify({ frame, to: [], met: null })),
    visit: ({ path }) => (path === '/find-people' ? { value: JSON.parse(JSON.stringify(found)) } : {}),
  })
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: name, title: name, typed: true }])
  await vi.waitFor(() => expect(page.visits.some((visit) => visit.path === '/find-people')).toBe(true))
  await new Promise((done) => setTimeout(done, 20))
  const { value, error } = page.find('PeopleField', 'To').props
  return { page, value, error }
}

test('a name that is typed and fits one person is that person', async () => {
  for (const [name, found] of [['ben cole', [line('2', 'Ben Cole')]], ['Ben Cole', [line('3', 'Ben Coleman'), line('2', 'Ben Cole')]]] as const) {
    const { page, value, error } = await typed(name, [...found])
    expect(value).toEqual([{ id: '2', title: 'Ben Cole' }])
    expect(error).toBeUndefined()
    expect(lookOf(page).begins.people).toEqual(['2'])
  }
})

test('a name that fits several asks which one, and only an unknown one has no account', async () => {
  const several = await typed('Ben', [line('2', 'Ben Cole'), line('3', 'Ben Hart')])
  expect(several.value).toMatchObject([{ title: 'Ben', invalid: true }])
  expect(several.error).toBe('“Ben” fits several people. Type it again and choose one from the list.')
  expect(lookOf(several.page).begins.people).toEqual([])
  expect((await typed('Zoe', [])).error).toBe('Nobody with this name has an account here')
})

test('two people of the very same name are never guessed', async () => {
  const { page, error } = await typed('Ben Cole', [line('2', 'Ben Cole'), line('3', 'Ben Cole')])
  expect(error).toContain('fits several people')
  expect(lookOf(page).begins.people).toEqual([])
})

test('choosing one of them takes the open name away', async () => {
  const { page } = await typed('ben', [line('2', 'Ben Cole'), line('3', 'Ben Hart')])
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: 'ben', title: 'ben', typed: true, invalid: true }, { id: '3', title: 'Ben Hart' }])
  const { value, error } = page.find('PeopleField', 'To').props
  expect(value).toEqual([{ id: '3', title: 'Ben Hart' }])
  expect(error).toBeUndefined()
})
