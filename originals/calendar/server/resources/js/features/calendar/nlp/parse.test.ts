import { describe, expect, test } from 'vitest'
import { formatLocal, parseLocal } from '../engine/time'
import { parseQuick } from './parse'

const now = parseLocal('2026-12-16T09:30:00')
const show = (value: number | null) => (value === null ? null : formatLocal(value))

describe('quick creation parsing', () => {
  test('German sentence with person, day, time and place', () => {
    const parsed = parseQuick('Mittag mit Ben morgen 13 Uhr im Café Nord', now, 'de')
    expect(parsed).toMatchObject({ title: 'Mittag mit Ben', location: 'Café Nord', participants: ['Ben'], allDay: false, language: 'de' })
    expect(show(parsed.startLocal)).toBe('2026-12-17T13:00:00')
  })

  test('English sentence', () => {
    const parsed = parseQuick('Lunch with Ben tomorrow 1pm at Cafe Nord', now, 'en')
    expect(parsed).toMatchObject({ title: 'Lunch with Ben', location: 'Cafe Nord', participants: ['Ben'], language: 'en' })
    expect(show(parsed.startLocal)).toBe('2026-12-17T13:00:00')
  })

  test('every second Tuesday 10:00 standup', () => {
    const parsed = parseQuick('every second Tuesday 10:00 standup', now, 'en')
    expect(parsed.recurrence).toEqual({ frequency: 'weekly', interval: 2, byDay: [{ day: 'tu' }] })
    expect(parsed.title).toBe('standup')
    expect(show(parsed.startLocal)).toBe('2026-12-22T10:00:00')
  })

  test('German recurrence and range', () => {
    const weekly = parseQuick('Jeden Montag 9 Uhr Teamrunde', now, 'de')
    expect(weekly.recurrence).toEqual({ frequency: 'weekly', interval: 1, byDay: [{ day: 'mo' }] })
    expect(weekly.title).toBe('Teamrunde')
    const range = parseQuick('Zahnarzt am 3. Januar um 14:30 bis 15:15', now, 'de')
    expect(show(range.startLocal)).toBe('2027-01-03T14:30:00')
    expect(show(range.endLocal)).toBe('2027-01-03T15:15:00')
    expect(range.title).toBe('Zahnarzt')
  })

  test('a date without a time becomes an all-day event', () => {
    const parsed = parseQuick('Workshop übermorgen ganztägig', now, 'de')
    expect(parsed.allDay).toBe(true)
    expect(show(parsed.startLocal)).toBe('2026-12-18T00:00:00')
    expect(parsed.title).toBe('Workshop')
  })

  test('plain text keeps the title and no time', () => {
    const parsed = parseQuick('Steuererklärung', now, 'de')
    expect(parsed.title).toBe('Steuererklärung')
    expect(parsed.startLocal).toBeNull()
  })

  test('monthly weekday rule', () => {
    const parsed = parseQuick('jeden ersten Montag im Monat Vorstandssitzung 17 Uhr', now, 'de')
    expect(parsed.recurrence).toEqual({ frequency: 'monthly', byDay: [{ day: 'mo', nthOfPeriod: 1 }] })
  })
})
