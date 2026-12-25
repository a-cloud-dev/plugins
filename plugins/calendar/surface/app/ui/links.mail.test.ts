import { expect, test } from 'vitest'
import { allReachable } from './links'

test('people known only by the name of their account cannot be written to', () => {
  expect(allReachable(['anna@example.org', 'ben@example.org'])).toBe(true)
  expect(allReachable(['anna@example.org', 'ben'])).toBe(false)
  expect(allReachable(['principal:principals/users/ben@example.org'])).toBe(false)
  expect(allReachable([])).toBe(false)
})
