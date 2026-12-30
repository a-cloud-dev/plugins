import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { makeEvent } from '@/engine/build'
import { nothing, open, today } from './opened.ts'

const calendar = (id: string, isDefault: boolean) => ({ id, name: id === 'work' ? 'Work' : 'Errands', color: '#d50000', kind: 'calendar', rights: { mayReadFreeBusy: true, mayReadItems: true, mayWriteAll: true, mayWriteOwn: true, mayUpdatePrivate: true, mayRSVP: true, mayShare: true, mayDelete: true }, isDefault, isVisible: true, holdsEvents: true, owner: null, leavable: false, timeZone: null, feed: null })

const about = { title: 'Offer for Lena', to: '/apps/mail/7' }

const answer = (visit: Visit): Reply => (visit.path.startsWith('/begin/names') ? { value: [{ id: '4', name: 'Lena Holt' }] } : {})

const event = (values?: Record<string, unknown>) => openPage({ view: 'BeginEvent', data: { me: { id: '1', name: 'Anna', addresses: [], mail: null, isNew: false }, calendars: [calendar('errands', false), calendar('work', true)], settings: { clock: '24' } }, visit: answer, ...(values ? { begun: { what: 'event', values: JSON.parse(JSON.stringify(values)) } } : {}) })

test('what another app knows fills the form of an event, and nothing is sent before the person saves', async () => {
  const page = await event({ title: 'Offer', people: ['4', 'kim@example.com'], from: { at: '2027-01-14T14:00', zone: 'Europe/Berlin' }, place: 'Harbour', text: 'As said', about, files: [{ id: 'p1', name: 'Offer.pdf', size: 3, type: 'application/pdf' }] })
  expect(page.visits.filter(({ method }) => method !== 'get')).toEqual([])
  expect(page.find('TextField', 'Title').props.value).toBe('Offer')
  expect(page.find('TimeField', 'End time').props.value).toBe('15:00')
  expect(page.all('ListItem').map((row) => row.props.title).sort()).toEqual(['Lena Holt', 'kim@example.com'])
  expect(page.find('BegunFiles').props.files).toHaveLength(1)
  expect(page.find('Button', 'From: Offer for Lena').props.to).toBe('/apps/mail/7')
  expect(page.all('Text')).toEqual([])
  await page.fire(page.find('Form', 'New event'), 'submit', null)
  expect(page.visits.filter(({ method }) => method === 'post')).toMatchObject([{ path: '/begin/event', data: { calendarId: 'work', title: 'Offer', startDate: '2027-01-14', startTime: '14:00', endTime: '15:00', timeZone: 'Europe/Berlin', guests: ['4', 'kim@example.com'], files: ['p1'], about } }])
})

test('a time that was not given is shown as a proposal, and a whole day stays one', async () => {
  const bare = await event({ title: 'Call' })
  expect(bare.find('Text', 'No time was given. This one is a proposal.')).toBeTruthy()
  const day = await event({ title: 'Fair', from: { day: '2027-02-02' } })
  expect(day.find('Checkbox', 'All day').props.checked).toBe(true)
  expect(day.all('TimeField')).toEqual([])
  expect(day.find('DateField', 'End').props.value).toBe('2027-02-02')
})

test('a task takes a day only when one was given, and keeps the way back', async () => {
  const lists = { lists: [calendar('work', true)], settings: { clock: '24' } }
  const bare = await openPage({ view: 'BeginTask', data: lists, begun: { what: 'task', values: { title: 'Answer', about } } })
  expect(bare.find('DateField', 'Due').props.value).toBe('')
  await bare.fire(bare.find('Form', 'New task'), 'submit', null)
  expect(bare.visits.filter(({ method }) => method === 'post')).toMatchObject([{ path: '/begin/task', data: { calendarId: 'work', title: 'Answer', dueDate: '', about } }])
})

test('a meeting offers to write to its guests, in a mail or a message, with the way back', async () => {
  const guest = { name: 'Kim', email: 'kim@example.com', kind: 'individual' as const, roles: ['attendee' as const], participationStatus: 'needs-action' as const, note: '', proposed: null, isHere: false }
  const meeting = { ...makeEvent('row', { title: 'Rowing', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC', participants: { 'kim@example.com': guest } }), calendarId: 'work' }
  const page = await open(nothing, true, { events: [meeting] })
  await page.fire(page.find('Calendar'), 'open', page.find('Calendar').props.entries[0]?.id ?? '')
  const offered = page.find('Menu', 'More').props.items.filter((item) => 'begin' in item)
  expect(offered).toMatchObject([{ begin: { what: 'mail', with: { title: 'Rowing', people: ['kim@example.com'] } } }, { begin: { what: 'message' } }])
  expect(JSON.stringify(offered)).toContain('/?event=row%40a.cloud&at=')
})
