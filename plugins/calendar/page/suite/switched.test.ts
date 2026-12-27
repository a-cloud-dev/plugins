import { expect, test } from 'vitest'
import { switched } from './switched.ts'

const DAY = 1440

test('a timed event becomes the days it touches, and comes back in the morning with its usual length', () => {
  expect(switched({ start: 5 * DAY + 600, end: 5 * DAY + 660, allDay: false }, 45)).toEqual({ start: 5 * DAY, end: 6 * DAY, allDay: true })
  expect(switched({ start: 5 * DAY + 1380, end: 6 * DAY + 60, allDay: false }, 45)).toEqual({ start: 5 * DAY, end: 7 * DAY, allDay: true })
  expect(switched({ start: 5 * DAY, end: 6 * DAY, allDay: true }, 45)).toEqual({ start: 5 * DAY + 540, end: 5 * DAY + 585, allDay: false })
})

test('an event that ends at midnight stays on its one day', () => {
  expect(switched({ start: 5 * DAY + 1380, end: 6 * DAY, allDay: false }, 30).end).toBe(6 * DAY)
})
