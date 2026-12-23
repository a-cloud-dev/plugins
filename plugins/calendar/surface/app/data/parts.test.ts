import { expect, test } from 'vitest'
import { partsOf } from './parts'

const zone = 'BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nEND:VTIMEZONE\r\n'
const event = (uid: string, extra = '') => `BEGIN:VEVENT\r\nUID:${uid}\r\n${extra}DESCRIPTION:${'x'.repeat(900)}\r\nEND:VEVENT\r\n`
const file = (events: string) => `BEGIN:VCALENDAR\r\n${zone}${events}END:VCALENDAR\r\n`

test('a small file stays as it is', () => {
  const text = file(event('one'))
  expect(partsOf(text)).toEqual([text])
})

test('a big file is cut, no event is lost and a series stays together', () => {
  const events = Array.from({ length: 600 }, (_, index) => event(`e${index}`)).join('')
  const parts = partsOf(file(event('series') + events + event('series', 'RECURRENCE-ID:20270302T090000Z\r\n')))
  expect(parts.length).toBeGreaterThan(1)
  expect(parts.every((part) => part.length < 250_000 && part.includes(zone))).toBe(true)
  expect(parts.join('').match(/BEGIN:VEVENT/g)?.length).toBe(602)
  expect(parts.filter((part) => part.includes('UID:series\r\n')).length).toBe(1)
})
