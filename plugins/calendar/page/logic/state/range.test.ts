import { describe, expect, it } from 'vitest'
import { dayOfYmd, ymdOfDay } from '../engine/time'
import { LIST_DAYS, longerList, stepAnchor, visibleRange } from './range'

describe('the year view', () => {
  it('the year view spans January 1st to the day after December 31st', () => {
    const range = visibleRange('year', dayOfYmd(2026, 7, 14), 1)
    expect(range.fromDay).toBe(dayOfYmd(2026, 1, 1))
    expect(range.toDay).toBe(dayOfYmd(2027, 1, 1))
  })

  it('steps by whole years', () => {
    expect(ymdOfDay(stepAnchor('year', dayOfYmd(2026, 2, 28), 1))).toEqual({ year: 2027, month: 2, day: 28 })
    expect(ymdOfDay(stepAnchor('year', dayOfYmd(2024, 2, 29), -1))).toEqual({ year: 2023, month: 2, day: 28 })
  })
})

it('the list grows to a year in a few steps', () => {
  let days = LIST_DAYS
  let steps = 0
  for (; longerList(days) > days; steps += 1) days = longerList(days)
  expect([days, steps]).toEqual([366, 4])
  expect(visibleRange('agenda', 100, 1, days)).toEqual({ fromDay: 100, toDay: 466 })
})
