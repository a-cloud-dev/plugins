import { expect, test } from 'vitest'
import { clockOf, minutesIn } from './minutes.ts'

test('a time of day goes to minutes and back', () => {
  expect([clockOf(0), clockOf(545), clockOf(1439)]).toEqual(['00:00', '09:05', '23:59'])
  expect(['00:00', '09:05', '23:59'].map(minutesIn)).toEqual([0, 545, 1439])
})
