import { describe, expect, test } from 'vitest'
import { isMe } from './identity'

describe('isMe', () => {
  const addresses = ['Anna@Example.org', 'anna']

  test('knows the email and the username in any case', () => {
    expect(isMe(addresses, 'anna@example.org')).toBe(true)
    expect(isMe(addresses, 'ANNA')).toBe(true)
  })

  test('refuses others and empty addresses', () => {
    expect(isMe(addresses, 'ben')).toBe(false)
    expect(isMe(addresses, '')).toBe(false)
    expect(isMe([], 'anna')).toBe(false)
  })
})
