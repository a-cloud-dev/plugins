import { expect, test, vi } from 'vitest'
import { lasting } from '../timeline/dates.ts'
import { aheadOf, aroundSight, calmly, holding, isShort, type Asked } from '../timeline/held.ts'
import type { Cell, Shown, Words } from '../timeline/types.ts'

const cell = (id: number): Cell => ({ id, file: `f${id}`, version: '1', name: `${id}.jpg`, media: 'image/jpeg', seconds: 0, taken: 0, favourite: false, glance: '' })
const shown = (days: number[], start: number, ids: number[]): Shown => ({ lens: 'all', editable: false, days, total: 9, more: false, start, cells: ids.map(cell), whole: [], correctable: [], words: {} as Words })

test('parts add up until the timeline itself changes', () => {
  const held = holding()

  expect(held.take(shown([5, 9], 0, [1, 2, 3]))).toBe(true)
  expect(held.take(shown([5, 9], 3, [4, 5]))).toBe(false)
  expect([held.at(0)?.id, held.at(4)?.id, held.indexOf(5)]).toEqual([1, 5, 4])
  expect([held.misses(0, 5), held.misses(0, 6)]).toEqual([false, true])

  expect(held.take(shown([5, 8], 0, [2]))).toBe(true)
  expect([held.at(0)?.id, held.at(4)]).toEqual([2, undefined])
})

test('a mark is seen at once, before the server answers', () => {
  const held = holding()
  held.take(shown([5, 9], 0, [1, 2]))

  held.mark(new Set([2]), { favourite: true })

  expect([held.at(0)?.favourite, held.at(1)?.favourite]).toEqual([false, true])
})

test('what is asked for covers what is in sight, also at both ends', () => {
  for (const [from, to] of [[0, 60], [20_000, 20_060], [49_950, 50_000]] as const) {
    const { start, most } = aroundSight(from, to, 50_000)
    expect(start).toBeLessThanOrEqual(from)
    expect(start + most).toBeGreaterThanOrEqual(to)
    expect(start).toBeGreaterThanOrEqual(0)
  }
})

test('fast scrolling asks once for a pause, with the last place', () => {
  vi.useFakeTimers()
  const sent: number[] = []
  let time = 0
  const ask = calmly(600, ({ start }: Asked) => sent.push(start), () => time)
  for (let at = 0; at < 100; at += 1) {
    ask({ start: at, most: 1 })
    time += 10
    vi.advanceTimersByTime(10)
  }
  time += 600
  vi.advanceTimersByTime(600)

  expect(sent.length).toBeLessThanOrEqual(3)
  expect(sent.at(-1)).toBe(99)
  vi.useRealTimers()
})

test('the length of a video is short to read', () => {
  expect([lasting(3), lasting(75), lasting(3725)]).toEqual(['0:03', '1:15', '1:02:05'])
})

test('an album of which more may come asks further before its end is reached', () => {
  expect([isShort(30, 60, true), isShort(30, 60, false), isShort(100, 420, true)]).toEqual([true, false, false])
  expect(aheadOf(60)).toEqual({ start: 0, most: 120 })
  expect(aheadOf(900)).toEqual({ start: 600, most: 360 })
})
