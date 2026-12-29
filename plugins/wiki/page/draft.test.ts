import { expect, test } from 'vitest'
import { mornings } from './shared/clock.ts'
import { pauseFor, told } from './shared/draft.ts'
import { isToday } from './shared/format.ts'
import { isLong, later } from './shared/together.ts'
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
  const at = new Date(2026, 11, 24, 14, 32).toISOString()
  expect(isToday(at, new Date(2026, 11, 24, 18).getTime())).toBe(true)
  expect(isToday(at, new Date(2026, 11, 25, 9).getTime())).toBe(false)
})

test('a text is too long by its bytes, not by its letters', () => {
  const page = (letter: string, count: number) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: letter.repeat(count) }] }] })
  expect(isLong(page('a', 230_000))).toBe(false)
  expect(isLong(page('a', 236_000))).toBe(true)
  expect(isLong(page('ü', 120_000))).toBe(true)
})

test('a page can wait for tomorrow or for Monday, never for the same morning twice', () => {
  const named = (day: number) => mornings(new Date(2026, 11, day, 17)).map(({ name, at }) => [name, new Date(at).getDate(), new Date(at).getHours()])
  expect(named(29)).toEqual([['tomorrow', 30, 8], ['monday', 4, 8]])
  expect(named(27)).toEqual([['tomorrow', 28, 8]])
  expect(named(28)).toEqual([['tomorrow', 29, 8], ['monday', 4, 8]])
})
