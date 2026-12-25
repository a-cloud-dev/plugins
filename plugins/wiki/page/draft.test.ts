import { expect, test } from 'vitest'
import { pauseFor, told } from './shared/draft.ts'
import { since } from './shared/format.ts'
import { isLong, later, titleLeft } from './shared/together.ts'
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

test('the editor tells when it was last saved, by whomever', () => {
  const [early, late] = ['2026-12-24T10:00:00Z', '2026-12-24T10:00:00.500Z']
  expect(later(null, null)).toBe(null)
  expect(later(early, null)).toBe(early)
  expect(later(null, early)).toBe(early)
  expect(later(early, late)).toBe(late)
  expect(later(late, early)).toBe(late)
  const words = () => 'en'
  const at = new Date(2026, 11, 24, 14, 32).toISOString()
  expect(since(words, at, new Date(2026, 11, 24, 18).getTime())).toMatch(/^2:32\sPM$/)
  expect(since(words, at, new Date(2026, 11, 25, 9).getTime())).toContain('Dec 24, 2026')
})

test('a text is too long by its bytes, not by its letters', () => {
  const page = (letter: string, count: number) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: letter.repeat(count) }] }] })
  expect(isLong(page('a', 230_000))).toBe(false)
  expect(isLong(page('a', 236_000))).toBe(true)
  expect(isLong(page('ü', 120_000))).toBe(true)
})

test('a title on its way comes back to the same room, for a minute', () => {
  const left = { room: 7, title: 'Berths of May', at: 1000 }
  expect(titleLeft(left, 7, 2000)).toBe('Berths of May')
  expect(titleLeft(left, 8, 2000)).toBeNull()
  expect(titleLeft(left, 7, 61_000)).toBeNull()
  expect(titleLeft(null, 7, 2000)).toBeNull()
})
