import { expect, test } from 'vitest'
import { added, countsOf } from './dayCounts'

test('days are summed over the calendars that are shown', () => {
  const found = { calendars: { a: { '20879': 1, '20880': 2 }, b: { '20880': 3 }, c: { '20881': 9 } } }

  const counts = countsOf(found, (id) => id !== 'c')

  expect([...counts]).toEqual([[20879, 1], [20880, 5]])
})

test('the pages of a year are summed day by day', () => {
  const sum = added({ calendars: { a: { '1': 1, '2': 1 } } }, { calendars: { a: { '2': 4 }, b: { '3': 1 } }, next: '9' })
  expect(sum).toEqual({ calendars: { a: { '1': 1, '2': 5 }, b: { '3': 1 } } })
})
