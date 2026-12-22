import { describe, expect, test } from 'vitest'
import { dayText, endOfDay, startOfDay } from './dates'

describe('vacation dates', () => {
  test('a day text becomes the first and the last second of that local day', () => {
    const start = startOfDay('2026-12-24')
    const end = endOfDay('2026-12-24')
    expect(start).not.toBeNull()
    expect((end ?? 0) - (start ?? 0)).toBe(86_399)
    expect(dayText(start)).toBe('2026-12-24')
    expect(dayText(end)).toBe('2026-12-24')
  })

  test('empty or broken text means no limit', () => {
    expect(startOfDay('')).toBeNull()
    expect(endOfDay('soon')).toBeNull()
    expect(dayText(null)).toBe('')
  })
})
