import { expect, test } from 'vitest'
import { habitOf } from '../pdf/habits.ts'

const FIRST = { texts: ['', '<<1>>'], size: 9, shrink: false }

test('kept settings come back over the first ones', () => {
  expect(habitOf(JSON.stringify({ texts: ['Trip', ''], size: 12 }), FIRST)).toEqual({ texts: ['Trip', ''], size: 12, shrink: false })
})

test('settings that are missing, broken or of another kind stay the first ones', () => {
  for (const kept of [undefined, '{', 'null', '[]', '{"texts":["one"],"size":"12","shrink":1,"more":2}']) expect(habitOf(kept, FIRST)).toEqual(FIRST)
})
