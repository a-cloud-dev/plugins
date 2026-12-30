import { expect, test } from 'vitest'
import { fitted, isDark, isMissing } from '../timeline/making.ts'
import type { Cell } from '../timeline/types.ts'

test('a preview is at most 1600 points long and never larger than the picture', () => {
  expect(fitted({ width: 4032, height: 3024 })).toEqual({ width: 1600, height: 1200 })
  expect(fitted({ width: 3024, height: 4032 })).toEqual({ width: 1200, height: 1600 })
  expect(fitted({ width: 640, height: 480 })).toEqual({ width: 640, height: 480 })
})

test('a black first frame of a video is no preview', () => {
  expect(isDark(new Uint8ClampedArray([3, 4, 5, 255, 0, 0, 0, 255]))).toBe(true)
  expect(isDark(new Uint8ClampedArray([3, 4, 5, 255, 200, 0, 0, 255]))).toBe(false)
})

test('previews are made only of what the cloud does not draw', () => {
  const of = (media: string) => isMissing({ media } as Cell)
  expect(['image/heic', 'image/avif', 'video/mp4', 'image/jpeg', 'image/png'].map(of)).toEqual([true, true, true, false, false])
})
