import { expect, test } from 'vitest'
import { linkOf, prefilled } from './ask/prefill.ts'
import { BLANK } from './shared/types.ts'

const choice = (id: string, text: string) => ({ id, text, places: null, goto: '' })
const items = [
  { ...BLANK, id: 'n' },
  { ...BLANK, id: 'd', kind: 'one' as const, options: [choice('x', 'Friday, late'), choice('y', 'Sunday')], other: true },
  { ...BLANK, id: 'm', kind: 'many' as const, options: [choice('a', 'Tea'), choice('b', 'Milk')] },
  { ...BLANK, id: 's', kind: 'scale' as const, low: 0, high: 5 },
  { ...BLANK, id: 'f', kind: 'file' as const },
]

test('a link fills in by the words of a choice or its id, and drops what does not fit', () => {
  expect(prefilled(items, { n: 'Ada', d: 'friday, LATE', m: 'Tea, Milk, Rum', s: '9', f: 'x' })).toEqual({ n: { text: 'Ada' }, d: { picks: ['x'] }, m: { picks: ['a', 'b'] } })
  expect(prefilled(items, { d: 'Monday', s: '0' })).toEqual({ d: { other: 'Monday' }, s: { number: 0 } })
})

test('the link made from answers brings the same answers back', () => {
  const values = { n: { text: 'Ada & Ben' }, d: { picks: ['x'] }, m: { picks: ['a', 'b'] }, s: { number: 0 } }
  const link = linkOf(7, items, values)
  const given: Record<string, string> = {}
  new URL(link, 'https://cloud.example').searchParams.forEach((text, key) => (given[key] = text))
  expect(prefilled(items, given)).toEqual(values)
  expect(linkOf(7, items, {})).toBe('/f/7')
})
