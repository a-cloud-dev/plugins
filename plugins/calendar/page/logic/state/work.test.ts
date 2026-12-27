import { expect, test } from 'vitest'
import { isWorkable, withDay, workingHoursOf } from './work'

const monday = [{ day: 1, start: 540, end: 720 }, { day: 1, start: 780, end: 1020 }]

test('every day has hours of its own, also two spans', () => {
  const work = withDay(monday, 5, [{ day: 5, start: 480, end: 840 }])
  expect(workingHoursOf(work)).toEqual({ 1: [[540, 720], [780, 1020]], 5: [[480, 840]] })
  expect(withDay(work, 1, [])).toEqual([{ day: 5, start: 480, end: 840 }])
})

test('spans that overlap or end too early are not saved', () => {
  expect(isWorkable(monday)).toBe(true)
  expect(isWorkable([...monday, { day: 1, start: 700, end: 760 }])).toBe(false)
  expect(isWorkable([{ day: 2, start: 600, end: 600 }])).toBe(false)
})
