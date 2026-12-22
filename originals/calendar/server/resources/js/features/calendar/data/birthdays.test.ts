import { describe, expect, it } from 'vitest'
import { birthdayEvent } from './birthdays'

describe('birthdays as calendar events', () => {
  it('become read-only all-day events of the birthdays calendar with a link to the contact', () => {
    const event = birthdayEvent({ id: 'c1', uid: 'u 1', addressBookId: 'book', name: 'Ada Lovelace', date: '2026-12-10', age: 211 }, 'Open contact')
    expect(event.calendarId).toBe('birthdays')
    expect(event.showWithoutTime).toBe(true)
    expect(event.start).toBe('2026-12-10T00:00:00')
    expect(event.duration).toBe('P1D')
    expect(event.title).toBe('Ada Lovelace (211)')
    expect(event.links['contact']?.href).toBe('/contacts?book=book&uid=u%201')
  })

  it('leave the age out when the birth year is unknown', () => {
    expect(birthdayEvent({ id: 'c2', uid: 'u2', addressBookId: 'book', name: 'Grace', date: '2026-12-09', age: null }, 'Open').title).toBe('Grace')
  })
})
