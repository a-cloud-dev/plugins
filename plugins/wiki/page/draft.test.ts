import { expect, test } from 'vitest'
import { told } from './shared/draft.ts'

test('a lost connection is never told as a code, a real reason is', () => {
  expect(told('failed 0')).toBe('')
  expect(told('failed 502')).toBe('')
  expect(told('The page is archived')).toBe('The page is archived')
})
