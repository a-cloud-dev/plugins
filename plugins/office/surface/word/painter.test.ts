import { expect, test } from 'vitest'
import { added, taken } from './painter.ts'
import { tilesOf } from './places.ts'

test('changes that touch are painted as one', () => {
  expect(added([{ top: 0, bottom: 10 }, { top: 40, bottom: 50 }], { top: 5, bottom: 20 })).toEqual([{ top: 0, bottom: 20 }, { top: 40, bottom: 50 }])
})

test('what is on the screen is painted first, the rest waits', () => {
  const cut = taken([{ top: 0, bottom: 2000 }], { top: 700, bottom: 1500 })

  expect(cut).toEqual({ strip: { top: 700, bottom: 1212 }, rest: [{ top: 0, bottom: 700 }, { top: 1212, bottom: 2000 }] })
})

test('a page off the screen is painted in whole strips', () => {
  expect(taken([{ top: 0, bottom: 1123 }], { top: 1500, bottom: 2300 })?.strip).toEqual({ top: 0, bottom: 512 })
  expect(taken([{ top: 0, bottom: 1123 }], { top: 381.5, bottom: 1200 })?.strip.top).toBe(381)
})

test('a tall page is drawn in tiles, and only near the window', () => {
  const at = { page: 0, left: 0, top: 0, width: 375, height: 5000 }

  expect(tilesOf(at, 2, 0, 900)).toEqual([{ page: 0, index: 0, top: 0, height: 2048 }])
  expect(tilesOf(at, 2, 4200, 5000).map(({ top, height }) => [top, height])).toEqual([[8192, 1808]])
})
