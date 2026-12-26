import { expect, test } from 'vitest'
import { cells, icsOfCsv, UnreadableCsv } from './csv'

const HEAD = 'Subject,Start Date,Start Time,End Date,End Time,All Day Event,Description,Location,Private'
const linesOf = (body: string, head = HEAD) => icsOfCsv(`${head}\n${body}`, 'Europe/Berlin').ics.split('\r\n')

test('quotes hold commas, line breaks and quotes', () => {
  expect(cells('a,"b, ""c""\nd",e\r\n\r\nf,g,h')).toEqual([['a', 'b, "c"\nd', 'e'], ['f', 'g', 'h']])
})

test('an event with a time, a whole day and a private one', () => {
  const lines = linesOf('Team meeting,03/02/2027,2:30 PM,03/02/2027,3:30 PM,False,"Budget, plans",Room 4,True\nTrip,03/05/2027,,03/06/2027,,True,,,')
  expect(lines).toContain('DTSTART;TZID=Europe/Berlin:20270302T143000')
  expect(lines).toContain('DTEND;TZID=Europe/Berlin:20270302T153000')
  expect(lines).toContain('DESCRIPTION:Budget\\, plans')
  expect(lines).toContain('CLASS:PRIVATE')
  expect(lines).toContain('DTSTART;VALUE=DATE:20270305')
  expect(lines).toContain('DTEND;VALUE=DATE:20270307')
})

test('days come first when a date can only be read that way, and with dots', () => {
  expect(linesOf('A,02/03/2027,09:00,,\nB,25/03/2027,09:00,,')).toContain('DTSTART;TZID=Europe/Berlin:20270302T090000')
  expect(linesOf('Zahnarzt;02.03.2027;09:00', 'Subject;Start Date;Start Time')).toContain('DTEND;TZID=Europe/Berlin:20270302T100000')
})

test('one broken date does not turn the others around', () => {
  expect(linesOf('A,12/24/2026,09:00,,\nB,99/99/2026,09:00,,')).toContain('DTSTART;TZID=Europe/Berlin:20261224T090000')
})

test('the same file gives the same ids, equal rows two events, bad rows are counted', () => {
  const body = `${HEAD}\nA,03/02/2027,09:00\nA,03/02/2027,09:00\nB,02/31/2027,09:00\n,03/02/2027,09:00`
  const first = icsOfCsv(body, 'UTC')
  const ids = first.ics.match(/^UID:.*$/gm)
  expect(first.skipped).toBe(2)
  expect(new Set(ids).size).toBe(2)
  expect(icsOfCsv(body, 'UTC').ics.match(/^UID:.*$/gm)).toEqual(ids)
})

test('a file of something else is refused', () => {
  expect(() => icsOfCsv('Name,Price\nTea,3', 'UTC')).toThrow(UnreadableCsv)
})
