import { expect, test } from 'vitest'
import { daysBetween, GAP, HEAD, layOut, rangeBetween, spotOf, step } from '../timeline/layout.ts'
import { marksOf, monthAt, monthsOf } from '../timeline/months.ts'

const wide = layOut([19_000, 10, 18_999, 1, 18_900, 300], 1436)
const day = (year: number, month: number) => Date.UTC(year, month, 5) / 86_400_000

test('a wide window gets more columns than a phone and both fill the width', () => {
  const phone = layOut([19_000, 10], 374)

  expect([wide.columns, phone.columns]).toEqual([8, 3])
  expect(wide.columns * wide.size + (wide.columns - 1) * GAP).toBeCloseTo(1436)
  expect(phone.columns * phone.size + (phone.columns - 1) * GAP).toBeCloseTo(374)
})

test('every picture has its own place below the head of its day', () => {
  const places = new Set(Array.from({ length: wide.total }, (_, index) => JSON.stringify(spotOf(wide, index))))

  expect(places.size).toBe(311)
  expect(spotOf(wide, 0)).toMatchObject({ left: 0, top: HEAD })
  expect(spotOf(wide, 8).top).toBeCloseTo(HEAD + wide.size + GAP)
  expect(spotOf(wide, 10)).toMatchObject({ left: 0, top: (wide.days[1]?.top ?? 0) + HEAD })
})

test('the range in sight holds exactly what overlaps it', () => {
  for (let top = 0; top < wide.height; top += 97) {
    const { from, to } = rangeBetween(wide, top, top + 500)
    for (let index = 0; index < wide.total; index += 1) {
      const spot = spotOf(wide, index)
      const isSeen = spot.top < top + 500 && spot.top + spot.size > top
      if (isSeen) expect(index >= from && index < to).toBe(true)
    }
    expect(to - from).toBeLessThanOrEqual(8 * 5)
  }
})

test('nothing to show is no mistake', () => {
  const empty = layOut([], 800)

  expect(empty).toMatchObject({ total: 0, height: 0 })
  expect(rangeBetween(empty, 0, 500)).toEqual({ from: 0, to: 0 })
  expect(daysBetween(empty, 0, 500)).toEqual([])
})

test('short days stand beside each other as long as there is room', () => {
  const layout = layOut([90, 2, 80, 3, 70, 3, 60, 1, 50, 20, 40, 1], 1436)

  expect(layout.days.map(({ column }) => column)).toEqual([0, 2, 5, 0, 0, 0])
  expect(new Set(layout.days.slice(0, 3).map(({ top }) => top)).size).toBe(1)
  expect(spotOf(layout, 2)).toMatchObject({ left: 2 * (layout.size + GAP), top: HEAD })
  expect(rangeBetween(layout, 0, 100)).toEqual({ from: 0, to: 8 })
  expect(step(layout, 1, 'ArrowDown')).toBe(8)
  expect(step(layout, 8, 'ArrowUp')).toBe(0)
  expect(step(layout, 7, 'ArrowRight')).toBe(8)
})

test('the arrows walk over the ends of days', () => {
  expect(step(wide, 1, 'ArrowDown')).toBe(9)
  expect(step(wide, 7, 'ArrowDown')).toBe(9)
  expect(step(wide, 9, 'ArrowDown')).toBe(10)
  expect(step(wide, 10, 'ArrowUp')).toBe(8)
  expect(step(wide, 0, 'ArrowLeft')).toBe(0)
  expect(step(wide, 310, 'ArrowRight')).toBe(310)
  expect(step(wide, 5, 'End')).toBe(310)
})

test('months are found from a place and of two crowded years the longer one is named', () => {
  const layout = layOut([day(2025, 4), 100, day(2025, 1), 5, day(2024, 11), 5, day(2019, 1), 400], 1436)
  const months = monthsOf(layout)

  expect(months.map(({ year, month }) => [year, month])).toEqual([[2025, 4], [2025, 1], [2024, 11], [2019, 1]])
  expect(monthAt(months, 0)).toBe(0)
  expect(monthAt(months, months[2]?.top ?? 0)).toBe(2)
  expect(monthAt(months, layout.height)).toBe(3)
  expect(marksOf(months, layout.height, 600, 16).map(({ year }) => year)).toEqual([2025, 2019])
  expect(marksOf(months, layout.height, 60, 40).map(({ year }) => year)).toEqual([2019])
})
