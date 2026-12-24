import { expect, test } from 'vitest'
import { changesOf, momentIn, shapeOf, spanFrom } from './meeting.ts'

test('a planned meeting is shown in the time of this place, and only what was touched is sent', () => {
  expect(new Date(momentIn('2027-07-01T09:00:00', 'Asia/Tokyo')).toISOString()).toBe('2027-07-01T00:00:00.000Z')
  expect(new Date(momentIn('2027-03-28T12:00:00', 'Europe/Berlin')).toISOString()).toBe('2027-03-28T10:00:00.000Z')
  const now = { title: 'Crane', about: 'Plan', people: [{ id: '2', name: 'Ben' }], others: [], zone: 'Asia/Tokyo', local_start: '2027-07-01T09:00:00', local_end: '2027-07-01T09:45:00', repeat: null, all_day: false }
  const first = shapeOf(now)
  expect(first.minutes).toBe('45')
  const span = (shape: typeof first) => spanFrom(shape.day, shape.time, Number(shape.minutes))!
  expect(span(first).starts_at).toBe('2027-07-01T00:00:00.000Z')
  expect(changesOf(first, first, span(first))).toEqual({})
  const longer = { ...first, minutes: '60', repeat: 'weekly' }
  const sent = changesOf(first, longer, span(longer))
  expect(Object.keys(sent).sort()).toEqual(['repeat', 'when'])
  expect(sent.when?.ends_at).toBe('2027-07-01T01:00:00.000Z')
})
