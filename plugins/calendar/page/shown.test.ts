import { expect, test } from 'vitest'
import { pathOf } from './shown.ts'

test('an address holds only what was asked', () => {
  expect(pathOf({ event: null, at: 12, title: 'Tea & cake' })).toBe('/?at=12&title=Tea%20%26%20cake')
})
