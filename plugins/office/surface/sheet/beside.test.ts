import { expect, test } from 'vitest'
import { beside } from './beside.ts'

const CELL = { left: 100, top: 100, width: 64, height: 20 }

test('a card stands right of its cell, below it without room, above it at the end', () => {
  expect(beside(CELL, [800, 600], [280, 90])).toEqual({ left: 172, top: 100 })
  expect(beside(CELL, [375, 600], [220, 90])).toEqual({ left: 100, top: 124 })
  expect(beside({ ...CELL, left: 300 }, [375, 600], [220, 90])).toEqual({ left: 147, top: 124 })
  expect(beside({ ...CELL, left: 300, top: 560 }, [375, 600], [220, 90])).toEqual({ left: 147, top: 466 })
  expect(beside({ ...CELL, top: 560 }, [800, 600], [280, 90])).toEqual({ left: 172, top: 502 })
  expect(beside(CELL, [800, 600], [280, 90], true)).toEqual({ left: 100, top: 124 })
})
