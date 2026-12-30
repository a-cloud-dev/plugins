import { expect, test } from 'vitest'
import { stepped } from '../ui/size.ts'

test('the letters stay between the smallest and the largest', () => {
  expect(stepped(2, 1)).toBe(3)
  expect(stepped(0, -1)).toBe(0)
  expect(stepped(6, 1)).toBe(6)
  expect(stepped(200, 0)).toBe(6)
})
