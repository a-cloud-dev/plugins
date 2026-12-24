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

  test('full names stay together', () => {
    expect(parseQuick('Lunch with Ben Sample and Mia tomorrow 1pm', now, 'en').participants).toEqual(['Ben Sample', 'Mia'])
    expect(parseQuick('Lunch with Sandra Undset & Amanda tomorrow 1pm', now, 'en').participants).toEqual(['Sandra Undset', 'Amanda'])
    expect(parseQuick('Call with cara.land@outside.example and Ben tomorrow 1pm', now, 'en')).toMatchObject({ participants: ['cara.land@outside.example', 'Ben'], location: '' })
    expect(parseQuick('Mittag mit Ben Muster, Mia Sommer morgen 13 Uhr', now, 'de').participants).toEqual(['Ben Muster', 'Mia Sommer'])
  })

  test('a date without a time becomes an all-day event', () => {
    const parsed = parseQuick('Workshop übermorgen ganztägig', now, 'de')
    expect(parsed.allDay).toBe(true)
    expect(show(parsed.startLocal)).toBe('2026-12-18T00:00:00')
    expect(parsed.title).toBe('Workshop')
  })

  test.each([
    ['Review tomorrow 14-15', 'Review', '14:00', '15:00'],
    ['Lunch with Anna tomorrow 12-13 at Cafe Nord', 'Lunch with Anna', '12:00', '13:00'],
    ['Mittag mit Anna morgen 12-13 im Café Nord', 'Mittag mit Anna', '12:00', '13:00'],
    ['Zahnarzt morgen 9:30–10:15', 'Zahnarzt', '09:30', '10:15'],
    ['Teamrunde morgen 9 bis 10 Uhr', 'Teamrunde', '09:00', '10:00'],
    ['Call tomorrow 9-10am', 'Call', '09:00', '10:00'],
    ['Call tomorrow 2-3pm', 'Call', '14:00', '15:00'],
  ])('hours from and to: %s', (text, title, from, to) => {
    const parsed = parseQuick(text, now, 'en')
    expect(parsed).toMatchObject({ title, allDay: false })
    expect([show(parsed.startLocal), show(parsed.endLocal)]).toEqual([`2026-12-17T${from}:00`, `2026-12-17T${to}:00`])
  })

  test.each([
    ['Lunch every Friday 12-14 at Cafe Nord', 'Lunch', '2026-12-18T12:00:00', '2026-12-18T14:00:00'],
    ['Training jeden Montag 18-20', 'Training', '2026-12-21T18:00:00', '2026-12-21T20:00:00'],
    ['Focus every Friday 9:30-11:15', 'Focus', '2026-12-18T09:30:00', '2026-12-18T11:15:00'],
  ])('hours of a repeated event: %s', (text, title, from, to) => {
    const parsed = parseQuick(text, now, 'en')
    expect(parsed).toMatchObject({ title, allDay: false })
    expect([show(parsed.startLocal), show(parsed.endLocal)]).toEqual([from, to])
  })

  test('numbers that are no hours stay in the title', () => {
    expect(parseQuick('Read chapter 2-3', now, 'en')).toMatchObject({ title: 'Read chapter 2-3', startLocal: null })
    expect(parseQuick('Read pages 30-45 tomorrow', now, 'en')).toMatchObject({ title: 'Read pages 30-45', allDay: true })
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
