import { expect, test } from 'vitest'
import { atFirst, isWithin, pathOf, placeOf } from './shown.ts'

test('an address holds only what was asked', () => {
  expect(pathOf({ event: null, at: 12, title: 'Tea & cake' })).toBe('/?at=12&title=Tea%20%26%20cake')
})

test('a link of the calendar itself is told from one that comes from elsewhere', () => {
  expect(isWithin({ settings: '1' })).toBe(true)
  expect(isWithin({ view: 'week', event: null })).toBe(true)
  expect(isWithin({ event: 'a', at: 12, settings: null })).toBe(false)
})

test('a link that does something keeps the days in view, any other visit starts with today', () => {
  const shown = { ...atFirst('en', 'week', false), view: 'month' as const, day: 20000 }
  expect(placeOf(shown, { settings: '1' })).toEqual({ view: 'month', day: 20000, isSideOpen: true })
  expect(placeOf(shown, {})).toBeNull()
  expect(placeOf({ ...shown, day: null }, { settings: '1' })).toBeNull()
})

test('before the calendar is drawn the bar knows the usual view, on a phone the list', () => {
  expect(atFirst('en', 'month', false).view).toBe('month')
  expect(atFirst('en', 'fortnight', false).view).toBe('week')
  expect(atFirst('en', 'month', true)).toMatchObject({ view: 'agenda', isRound: true, isSideOpen: false })
})
