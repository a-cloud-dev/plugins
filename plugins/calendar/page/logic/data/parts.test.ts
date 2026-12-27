import { expect, test } from 'vitest'
import { sendPart } from './calendars'
import { NOTHING, partsOf } from './parts'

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

test('many short events are cut by their number', () => {
  const short = Array.from({ length: 1000 }, (_, index) => `BEGIN:VEVENT\r\nUID:s${index}\r\nEND:VEVENT\r\n`).join('')
  const counts = partsOf(file(short)).map((part) => part.match(/BEGIN:VEVENT/g)?.length)
  expect(counts).toEqual([400, 400, 200])
})

test('a part that is too much for the server goes in halves, a bad event ends the import', async () => {
  const count = (text: string) => text.match(/BEGIN:VEVENT/g)?.length ?? 0
  const text = file(Array.from({ length: 10 }, (_, index) => event(`e${index}`)).join(''))
  const most = (limit: number) => (piece: string) => (count(piece) > limit ? Promise.reject(new Error('busy')) : Promise.resolve({ ...NOTHING, added: count(piece), skipped: 1 }))
  expect(await sendPart(most(3), text)).toEqual({ ...NOTHING, added: 10, skipped: 4 })
  await expect(sendPart(most(0), text)).rejects.toThrow('busy')
})

test('tasks of a large file come along', () => {
  const task = (n: number) => `BEGIN:VTODO\r\nUID:t${n}\r\nSUMMARY:Task ${n}\r\nEND:VTODO\r\n`
  const parts = partsOf(`BEGIN:VCALENDAR\r\n${Array.from({ length: 900 }, (_, n) => task(n)).join('')}END:VCALENDAR\r\n`)
  expect(parts.length).toBeGreaterThan(1)
  expect(parts.join('').match(/BEGIN:VTODO/g)).toHaveLength(900)
})
