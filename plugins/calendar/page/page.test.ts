import { expect, test } from 'vitest'
import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { makeEvent } from '@/app/engine/build'
import './index.tsx'

const DAY = 86_400
const LOOKED_UP_MS = 300
const RIGHTS = { mayReadFreeBusy: true, mayReadItems: true, mayWriteAll: true, mayWriteOwn: true, mayUpdatePrivate: true, mayRSVP: true, mayAdmin: true, mayDelete: true }
const SETTINGS = { weekStart: 1, showWeekends: true, showWeekNumbers: false, work: [], declining: null, secondZone: null, clocks: [], defaultReminder: null, reminders: {}, eventMinutes: 60, quickMeetings: false, hourHeight: 48, defaultView: 'week', phoneView: '3days', clock: 'auto' }

const today = () => new Date().toISOString().slice(0, 10)

function open(visit: (visit: Visit) => Reply, isDrawn = true, { asked = {}, remembered = {} }: { asked?: Record<string, string | null>; remembered?: Record<string, boolean> } = {}) {
  const now = Math.floor(Date.now() / 1000)
  const event = { ...makeEvent('call', { title: 'Call the harbour', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work' }
  const span = isDrawn ? 60 : 0
  const data = { me: { id: '1', name: 'Mara', addresses: ['mara'], mail: null, isNew: false }, calendars: [{ id: 'work', name: 'Work', color: '#d50000', kind: 'personal', owner: null, leavable: false, timeZone: null, isVisible: true, feed: null, rights: RIGHTS }], settings: SETTINGS, drawn: { from: now - span * DAY, to: now + span * DAY, range: { events: [event], next: isDrawn ? null : 'more' } }, tasks: [], asked, exported: false, seen: 0 }
  return openPage({ view: 'Calendar', data: JSON.parse(JSON.stringify(data)), visit, remembered })
}

async function press(page: Awaited<ReturnType<typeof open>>, keys: string) {
  const found = page.all('Hotkey').find(({ props }) => props.keys === keys)
  if (!found) throw new Error(`nothing listens to ${keys}`)
  await page.fire(found, 'press', null)
}

test('the events that came with the page are shown without asking again', async () => {
  const page = await open(() => ({ value: { events: [], next: null } }))
  expect(page.find('Calendar').props.entries.map(({ title }) => title)).toEqual(['Call the harbour'])
  expect(page.visits.filter(({ path }) => path.startsWith('/events'))).toEqual([])
})

test('a load that failed is said until it is tried again', async () => {
  let isDown = true
  const page = await open(({ path }) => (path.startsWith('/events') && isDown ? { errors: { call: 'silent' } } : { value: { events: [], next: null } }), false)
  const again = page.find('Button', 'Try again')
  isDown = false
  await page.press(again)
  expect(page.all('Button').some(({ children }) => children.includes('Try again'))).toBe(false)
})

test('the paper is only drawn after somebody asked for it', async () => {
  const page = await open(() => ({ value: { events: [], next: null } }), true, { asked: { view: 'print', find: 'print', settings: 'print' }, remembered: { isPrinting: true, print: true } })
  expect(page.all('Print')).toEqual([])
  await press(page, 'mod+p')
  expect(page.all('Print')).toHaveLength(1)
})

test('with several people of one name nobody is invited, and the form says so', async () => {
  const party = (id: string, name: string) => ({ kind: 'user', id, name, address: id })
  const page = await open(({ path }) => ({ value: path.startsWith('/people') ? [party('oskar', 'Oskar Penhale'), party('oskar2', 'Oskar Lund')] : { events: [], next: null } }))
  await press(page, 'c')
  await page.change(page.find('TextField', 'Add title and time'), 'Lunch with Oskar')
  await new Promise((resolve) => setTimeout(resolve, LOOKED_UP_MS))
  expect(page.find('PeopleField').props).toMatchObject({ value: [], hint: 'More than one person is called Oskar. Choose who you mean.' })
})
