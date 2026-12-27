import { expect, test } from 'vitest'
import { kitView, rangeOf, stepOf } from './views.ts'

test('the views of the calendar map to the views of the kit', () => {
  expect(kitView('4days', 7, true)).toMatchObject({ view: 'day', days: 4 })
  expect(kitView('3days', 7, false)).toEqual({ view: 'day', days: 3, weekStart: 7 })
  expect(kitView('workweek', 7, true)).toMatchObject({ view: 'week', weekStart: 1, hiddenWeekdays: [6, 7] })
  expect(kitView('week', 7, true)).toEqual({ view: 'week', weekStart: 7 })
  expect(kitView('week', 7, false)).toMatchObject({ hiddenWeekdays: [6, 7] })
  expect(kitView('agenda', 1, true)).toMatchObject({ view: 'list' })
})

test('three days begin with the chosen one and turn by three', () => {
  expect(rangeOf('3days', 100, 1)).toEqual({ fromDay: 100, toDay: 103 })
  expect([stepOf('3days', 100, 1), stepOf('3days', 100, -1)]).toEqual([103, 97])
})
