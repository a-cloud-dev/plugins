import { expect, test } from 'vitest'
import { merged } from './shared/several.ts'
import { inWords } from './shared/visits.ts'

test('pages chosen before the list was narrowed stay chosen', () => {
  expect(merged(['1', '2', '3'], ['2', '4'], ['4'])).toEqual(['1', '3', '4'])
})

test('a change that did not arrive says so in words', () => {
  const t = (key: string) => key
  expect(inWords({ visit: 'failed 0' }, t)).toEqual({ visit: 'act.lost' })
  expect(inWords({ visit: 'failed 500' }, t)).toEqual({ visit: 'act.lost' })
  expect(inWords({ title: 'Taken' }, t)).toEqual({ title: 'Taken' })
  expect(inWords({}, t)).toEqual({})
})
