import { describe, expect, it } from 'vitest'
import { dayOfYmd, ymdOfDay } from '../engine/time'
import { stepAnchor, visibleRange, viewOfKey } from './range'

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

  it('views open with the keys of the yardstick', () => {
    expect(['1', '2', '3', '4', '5', '6', 'd', 'x', 'y', '9', 'q'].map(viewOfKey)).toEqual(['day', 'week', 'month', '4days', 'agenda', 'workweek', 'day', '4days', 'year', undefined, undefined])
  })
})
