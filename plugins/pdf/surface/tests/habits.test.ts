import { expect, test } from 'vitest'
import { habitOf, setsOf, withSet } from '../pdf/habits.ts'

const FIRST = { texts: ['', '<<1>>'], size: 9, shrink: false }

test('kept settings come back over the first ones', () => {
  expect(habitOf(JSON.stringify({ texts: ['Trip', ''], size: 12 }), FIRST)).toEqual({ texts: ['Trip', ''], size: 12, shrink: false })
})

test('settings that are missing, broken or of another kind stay the first ones', () => {
  for (const kept of [undefined, '{', 'null', '[]', '{"texts":["one"],"size":"12","shrink":1,"more":2}']) expect(habitOf(kept, FIRST)).toEqual(FIRST)
})

test('named settings are sorted, and a name that is there is written over', () => {
  const two = withSet(withSet([], 'Reports', { size: 9 }), 'Letters', { size: 12 })
  expect(two.map(({ name }) => name)).toEqual(['Letters', 'Reports'])
  expect(withSet(two, 'Reports', { size: 14 })).toEqual([two[0], { name: 'Reports', how: { size: 14 } }])
  expect(setsOf(JSON.stringify(two))).toEqual(two)
})

test('broken named settings are left out', () => {
  for (const kept of [undefined, '{', 'null', '{}', '[null,1,{"name":2,"how":{}},{"name":"x"}]']) expect(setsOf(kept)).toEqual([])
})
