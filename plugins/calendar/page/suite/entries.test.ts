import { describe, expect, test } from 'vitest'
import { makeEvent } from '@/app/engine/build'
import { expandEvent } from '@/app/engine/expand'
import type { CalendarInfo, Participant } from '@/app/engine/model'
import { entriesOf, forPaper, keyOf } from './entries.ts'

const DAY = Date.parse('2026-06-17T00:00:00Z')
const HOME: CalendarInfo = { id: 'work', name: 'Work', color: '#d50000', kind: 'personal', owner: null, leavable: false, timeZone: null, isVisible: true, feed: null, rights: { mayReadFreeBusy: true, mayReadItems: true, mayWriteAll: true, mayWriteOwn: true, mayUpdatePrivate: true, mayRSVP: true, mayAdmin: true, mayDelete: true } }
const FOREIGN = { ...HOME, rights: { ...HOME.rights, mayWriteAll: false } }

function entryOf(fields: Parameters<typeof makeEvent>[1], home = HOME) {
  const [main] = expandEvent(makeEvent('e', { start: '2026-06-17T10:00:00', duration: 'PT1H', timeZone: 'Europe/Berlin', ...fields }), DAY, DAY + 86_400_000, { displayZone: 'Europe/Berlin', myAddresses: ['me@example.org'] })
  if (!main) throw new Error('no occurrence')
  const [entry] = entriesOf([{ main, others: [] }], [], { zone: 'Europe/Berlin', range: { fromDay: 0, toDay: 1 }, homes: new Map([['work', home]]), signals: new Map([['work', 'red']]) })
  if (!entry) throw new Error('no entry')
  return entry
}

const me = (roles: Participant['roles'], participationStatus: Participant['participationStatus'] = 'accepted') => ({ me: { email: 'me@example.org', name: 'Me', participationStatus, roles, kind: 'individual' as const } })

describe('events as entries of the calendar', () => {
  test('a timed event becomes instants, an all-day event becomes days with an open end', () => {
    expect(entryOf({ title: 'Call' })).toMatchObject({ title: 'Call', start: '2026-06-17T08:00:00.000Z', end: '2026-06-17T09:00:00.000Z', allDay: false, state: 'firm', editable: true, signal: 'red' })
    expect(entryOf({ start: '2026-06-17T00:00:00', duration: 'P2D', showWithoutTime: true, timeZone: null })).toMatchObject({ start: '2026-06-17', end: '2026-06-19', allDay: true })
  })

  test('only an unsure event loses its filled look and foreign calendars cannot be changed', () => {
    expect(entryOf({ freeBusyStatus: 'free' }).state).toBe('firm')
    expect(entryOf({ status: 'tentative' }).state).toBe('tentative')
    expect(entryOf({}, FOREIGN).editable).toBe(false)
  })

  test('only who organizes a meeting can move it', () => {
    expect(entryOf({ participants: me(['owner', 'attendee']) }).editable).toBe(true)
    expect(entryOf({ participants: me(['attendee']) }).editable).toBe(false)
  })

  test('an open invitation is told from an answered one', () => {
    expect(entryOf({ participants: me(['attendee'], 'needs-action') }).state).toBe('unanswered')
    expect(entryOf({ participants: me(['attendee'], 'declined') })).toMatchObject({ state: 'firm', declined: true })
  })
})

test('what was cancelled or declined is not printed', () => {
  const [held, off, no] = [entryOf({}), entryOf({ status: 'cancelled' }), entryOf({ participants: me(['attendee'], 'declined') })]
  expect(forPaper([held, off, no])).toEqual([held])
})

test('a long key is shortened to one that still differs', () => {
  const [one, other] = [`${'a'.repeat(300)}1${'b'.repeat(100)}`, `${'a'.repeat(300)}2${'b'.repeat(100)}`]
  expect(keyOf('short')).toBe('short')
  expect(keyOf(one).length).toBeLessThanOrEqual(200)
  expect(keyOf(one)).not.toBe(keyOf(other))
})
