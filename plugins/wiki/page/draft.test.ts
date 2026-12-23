import { expect, test } from 'vitest'
import { pauseFor, told } from './shared/draft.ts'
import { fits, type Kept } from './shared/unsent.ts'

test('a lost connection is never told as a code, a real reason is', () => {
  expect(told('failed 0')).toBe('')
  expect(told('failed 502')).toBe('')
  expect(told('The page is archived')).toBe('The page is archived')
})

test('whoever writes without a pause is saved after some seconds', () => {
  expect(pauseFor(0)).toBe(1200)
  expect(pauseFor(7500)).toBe(500)
  expect(pauseFor(9000)).toBe(0)
})

test('unsent words come back only to the same person, page and state of the draft', () => {
  const kept: Kept = { page: 7, me: '1', since: null, title: 'Crane', doc: null, files: [] }
  expect(fits(kept, { page: 7, me: '1', since: null })).toBe(true)
  expect(fits(kept, { page: 8, me: '1', since: null })).toBe(false)
  expect(fits(kept, { page: 7, me: '2', since: null })).toBe(false)
  expect(fits(kept, { page: 7, me: '1', since: '2026-12-23T10:00:00Z' })).toBe(false)
  expect(fits(null, { page: 7, me: '1', since: null })).toBe(false)
})
