import { describe, expect, test } from 'vitest'
import { parseQuick } from '../nlp/parse'
import { quickFacts } from './pageActions'

const NOON = Date.UTC(2026, 5, 17, 12)
const typed = { start: 0, end: 60, allDay: false }
const quick = (title: string, own?: Parameters<typeof quickFacts>[0]['own']) => ({ x: 0, y: 0, side: 'right' as const, interval: typed, minutes: 60, title, calendarId: 'a', people: [], own })
const factsOf = (title: string, own?: Parameters<typeof quickFacts>[0]['own']) => quickFacts(quick(title, own), parseQuick(title, NOON, 'en'))

describe('what a new event is made of', () => {
  test('is read from the sentence as long as nothing was chosen', () => {
    const facts = factsOf('Standup every day at 9am')
    expect(facts.repeat).toBe('daily')
    expect(facts.interval.start % 1440).toBe(540)
  })

  test('a chosen time, place and repetition win over the sentence', () => {
    const interval = { start: 1440, end: 1500, allDay: false }
    const facts = factsOf('Standup every day at 9am', { interval, location: 'Pier 4', repeat: 'none' })
    expect(facts).toMatchObject({ interval, location: 'Pier 4', repeat: 'none', rule: undefined })
  })

  test('an emptied place stays empty', () => {
    expect(factsOf('Lunch', { location: '' }).location).toBe('')
  })
})
