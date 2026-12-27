import { expect, test } from 'vitest'
import { uuid } from './uuid'

test('a name of a task is a random UUID also where the page has no secure origin', () => {
  const made = Array.from({ length: 50 }, uuid)
  expect(made.every((one) => /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(one))).toBe(true)
  expect(new Set(made).size).toBe(50)
})
