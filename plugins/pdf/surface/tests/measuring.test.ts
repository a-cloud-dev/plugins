import { expect, test } from 'vitest'
import type { Point } from '../pdf/model.ts'
import { areaOf, isDone, lengthOf, ownPlan, planOf, ratioOf, readingOf, straightened, type Plan } from '../pdf/measuring.ts'
import { spansOf } from '../pdf/layout.ts'

const MM = 72 / 25.4
const plan: Plan = { ratio: 50, unit: 'm', places: 2, snap: true }
const square: Point[] = [[0, 0], [40 * MM, 0], [40 * MM, 40 * MM], [0, 40 * MM]]

test('a plan of 1 : 50 turns five centimetres into two and a half metres', () => {
  const wall: Point[] = [[10, 10], [10 + 50 * MM, 10]]
  expect(readingOf('distance', wall, plan, (words) => words[1])).toBe('2,50 m')
  expect(readingOf('distance', wall, { ...plan, ratio: 100_000 }, (words) => words[0])).toBe('5,000.00 m')
  expect(readingOf('area', square, plan, (words) => words[1])).toBe('4,00 m²')
  expect(lengthOf(square, true)).toBeCloseTo(160)
  expect(areaOf(square)).toBeCloseTo(1600)
})

test('a known distance gives the scale', () => {
  expect(ratioOf(50, 2.5, 'm')).toBe(50)
  expect(ratioOf(0, 2.5, 'm')).toBe(0)
  expect(ratioOf(50, Number('x'), 'm')).toBe(0)
})

test('a click on the last or the first corner ends the path', () => {
  expect(isDone('perimeter', square, [1, 40 * MM])).toBe(true)
  expect(isDone('area', square, [1, 1])).toBe(true)
  expect(isDone('perimeter', square, [1, 1])).toBe(false)
  expect(isDone('area', square.slice(0, 2), [1, 1])).toBe(false)
})

test('with shift a line runs straight or at 45 degrees', () => {
  expect(straightened([0, 0], [100, 6])[1]).toBeCloseTo(0)
  const [x, y] = straightened([0, 0], [100, 90])
  expect(x).toBeCloseTo(y)
})

test('broken settings fall back', () => {
  expect(planOf({ habits: { measure: '{"ratio":-3,"unit":"parsec","places":9}' } })).toEqual({ ratio: 1, unit: 'cm', places: 4, snap: true })
})

test('pages are named in spans', () => {
  expect(spansOf([4, 1, 2, 0, 8])).toBe('1-3, 5, 9')
})

test('the scale of the file is offered only when it differs', () => {
  expect(ownPlan({ real: 0.1000000004, unit: 'm' }, plan)).toEqual({ ratio: 100, unit: 'm' })
  expect(ownPlan({ real: 0.05, unit: 'm' }, plan)).toBeNull()
  expect(ownPlan({ real: 1, unit: 'parsec' }, plan)).toBeNull()
  expect(ownPlan(null, plan)).toBeNull()
})
