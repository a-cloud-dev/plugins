import { expect, test } from 'vitest'
import { parseLocal } from '../engine/time'
import { parseQuick } from './parse'

const now = parseLocal('2026-12-24T04:00:00')
const read = (text: string, language: 'en' | 'de' = 'en') => {
  const { title, startLocal, recurrence } = parseQuick(text, now, language)
  return [title, startLocal === null ? null : new Date(startLocal).toISOString().slice(0, 16), recurrence?.until?.slice(0, 10) ?? recurrence?.count ?? null]
}

test('a series ends on the day that is written', () => {
  expect(read('Walk every day until Dec 27 at 5am')).toEqual(['Walk', '2026-12-24T05:00', '2026-12-27'])
  expect(read('Training jeden Montag bis 1. März um 18 Uhr', 'de')).toEqual(['Training', '2026-12-28T18:00', '2027-03-01'])
  expect(read('Yoga daily 7am till January 8')).toEqual(['Yoga', '2026-12-24T07:00', '2027-01-08'])
})

test('a series ends after so many times', () => {
  expect(read('Course every Friday 10:00 5 times')).toEqual(['Course', '2026-12-25T10:00', 5])
  expect(read('Kurs täglich 10 Uhr 8 mal', 'de')).toEqual(['Kurs', '2026-12-24T10:00', 8])
})

test('hours after "bis" are the end of the event, not of the series', () => {
  expect(read('Dienst jeden Montag von 9 bis 12 Uhr', 'de')).toEqual(['Dienst', '2026-12-28T09:00', null])
  expect(read('Shift every Monday 9 until 12')[2]).toBe(null)
})
