import { expect, test } from 'vitest'
import { EVENT_DEFAULTS, type CalendarEvent, type Participant, type ParticipationStatus } from '../engine/model'
import { answeredFrom } from './proposal'

const ben = (participationStatus: ParticipationStatus): Record<string, Participant> => ({ ben: { name: 'Ben', email: 'ben', roles: ['attendee'], participationStatus, kind: 'individual' } })
const day = (number: number) => `2027-03-0${number}T09:00:00`
const EVENT: CalendarEvent = {
  ...EVENT_DEFAULTS,
  id: 'a',
  uid: 'a',
  calendarId: 'mine',
  start: day(2),
  participants: ben('accepted'),
  recurrenceRules: [{ frequency: 'daily', count: 5 }],
  excludedRecurrenceRules: [],
  recurrenceOverrides: { [day(3)]: { excluded: true }, [day(5)]: { participants: ben('tentative') }, [day(6)]: { title: 'Elsewhere' } },
  sequence: 0,
  updated: '',
}
const no = { participationStatus: 'declined', note: '', proposed: null } as const

test('the page shows an answer from one date on as the server will keep it', () => {
  const [change] = answeredFrom(EVENT, day(4), (email) => email === 'ben', no)
  const after = change?.after
  const at = (key: string) => (after?.recurrenceOverrides[key]?.participants ?? after?.participants)?.ben?.participationStatus
  expect([day(2), day(4), day(5), day(6)].map(at)).toEqual(['accepted', 'declined', 'declined', 'declined'])
  expect(after?.recurrenceOverrides[day(3)]?.excluded).toBe(true)
  expect(after?.recurrenceOverrides[day(6)]).toEqual({ title: 'Elsewhere' })
  expect(after?.recurrenceRules).toEqual(EVENT.recurrenceRules)
})

test('from the first date on it is an answer for the whole series', () => {
  const [change] = answeredFrom(EVENT, day(2), (email) => email === 'ben', no)
  expect(Object.keys(change?.after?.recurrenceOverrides ?? {})).toHaveLength(3)
  expect(change?.after?.participants.ben?.participationStatus).toBe('declined')
})
