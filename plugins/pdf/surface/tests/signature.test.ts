import { expect, test } from 'vitest'
import { drawnOf, textOf } from '../pdf/signature.ts'

test('a kept signature comes back as it was drawn', () => {
  const kept = textOf({ strokes: [[[0.123, 4.56], [9, 10]]], wide: 9, high: 10 })

  expect(drawnOf(kept)).toEqual({ strokes: [[[0.1, 4.6], [9, 10]]], wide: 9, high: 10 })
  expect(drawnOf(textOf({ text: 'Ada Example' }))).toEqual({ text: 'Ada Example' })
})

test('nothing kept or something broken is no signature', () => {
  expect(drawnOf(null)).toBeNull()
  expect(drawnOf('{')).toBeNull()
})
