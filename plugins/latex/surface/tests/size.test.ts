import { expect, test } from 'vitest'
import { sizeIn } from '../ui/size.ts'

test('a size that is none is the plain one', () => {
  expect([0, 6, 7, -1, 1.5, Number.NaN].map(sizeIn)).toEqual([0, 6, 2, 2, 2, 2])
})
