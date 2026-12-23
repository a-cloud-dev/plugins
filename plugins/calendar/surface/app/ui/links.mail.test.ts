import { expect, test } from 'vitest'
import { allReachable, canOpen, mailTo } from './links'

test('a mail to all guests carries every address and the title', () => {
  const address = mailTo(['anna@example.org', 'ben+work@example.org'], 'Lunch & talk?')
  expect(address).toBe('mailto:anna@example.org,ben%2Bwork@example.org?subject=Lunch%20%26%20talk%3F')
  expect(canOpen(address)).toBe(true)
})

test('nothing in an address can add a line of its own to the mail', () => {
  expect(mailTo(['anna@example.org?bcc=eve@example.org'], '')).toBe('mailto:anna@example.org%3Fbcc%3Deve@example.org')
})

test('people known only by the name of their account cannot be written to', () => {
  expect(allReachable(['anna@example.org', 'ben@example.org'])).toBe(true)
  expect(allReachable(['anna@example.org', 'ben'])).toBe(false)
  expect(allReachable(['principal:principals/users/ben@example.org'])).toBe(false)
  expect(allReachable([])).toBe(false)
})
