import { expect, test } from 'vitest'
import { countsOf } from './dayCounts'

test('days are summed over the calendars that are shown', () => {
  const found = { calendars: { a: { '20879': 1, '20880': 2 }, b: { '20880': 3 }, c: { '20881': 9 } } }

  const counts = countsOf(found, (id) => id !== 'c')

  expect([...counts]).toEqual([[20879, 1], [20880, 5]])
})
