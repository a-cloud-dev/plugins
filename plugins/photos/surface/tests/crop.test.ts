import { expect, test } from 'vitest'
import { cropOf } from '../people/crop.ts'

test('a face stands in the middle of its picture', () => {
  expect(cropOf({ left: 0.4, top: 0.4, width: 0.2, height: 0.2 }, { width: 200, height: 200 })).toEqual({ left: 70, top: 70, side: 60 })
})

test('a face at the edge or as large as the picture stays inside it', () => {
  expect(cropOf({ left: -0.1, top: 0, width: 0.3, height: 0.3 }, { width: 100, height: 100 })).toEqual({ left: 0, top: 0, side: 45 })
  expect(cropOf({ left: 0.8, top: 0, width: 0.3, height: 1 }, { width: 200, height: 100 })).toEqual({ left: 100, top: 0, side: 100 })
})
