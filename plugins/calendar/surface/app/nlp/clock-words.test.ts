import { expect, test } from 'vitest'
import { formatLocal, parseLocal } from '../engine/time'
import { makeFormatter } from '@/ui/schedule/format'
import { parseQuick } from './parse'

const read = (text: string, language: 'en' | 'de') => {
  const { title, startLocal, endLocal, allDay } = parseQuick(text, parseLocal('2026-12-24T09:00:00'), language)
  const said = (at: number | null) => (at === null ? '' : formatLocal(at).slice(0, 16))
  return [title, said(startLocal), said(endLocal), allDay ? 'day' : 'time']
}

test.each([
  ['Yoga 30. Dezember 15 Uhr', '2026-12-30T15:00', ''],
  ['Yoga 30. Dez 9 Uhr', '2026-12-30T09:00', ''],
  ['Yoga 30. Dezember 15 bis 17 Uhr', '2026-12-30T15:00', '2026-12-30T17:00'],
  ['Yoga 30. Dezember 15.30 Uhr', '2026-12-30T15:30', ''],
  ['Yoga 30.12. 15 Uhr', '2026-12-30T15:00', ''],
  ['Yoga am 3.1. 9.30 Uhr', '2027-01-03T09:30', ''],
  ['Yoga morgen 18:30 bis 19 Uhr', '2026-12-25T18:30', '2026-12-25T19:00'],
])('an hour after a German date is no year: %s', (text, start, end) => {
  expect(read(text, 'de')).toEqual(['Yoga', start, end, 'time'])
})

test('two hours after an English date are no year', () => {
  expect(read('Yoga Dec 30 15-16', 'en')).toEqual(['Yoga', '2026-12-30T15:00', '2026-12-30T16:00', 'time'])
})

test('a year stays a year, and a number that is no date stays in the title', () => {
  expect(read('Yoga 30. Dezember 27', 'de')).toEqual(['Yoga', '2027-12-30T00:00', '', 'day'])
  expect(read('Version 3.40. testen morgen 9 Uhr', 'de')[0]).toBe('Version 3.40. testen')
})

test('a day of another year is shown with its year', () => {
  const { dayLong, dayMedium } = makeFormatter('en', 'UTC')
  const year = new Date().getUTCFullYear()
  const day = (of: number) => Date.UTC(of, 5, 15) / 86_400_000
  expect(dayLong(day(year))).not.toContain(String(year))
  expect(dayLong(day(year + 1))).toContain(String(year + 1))
  expect(dayMedium(day(year - 1))).toContain(String(year - 1))
})
