import { describe, expect, it } from 'vitest'
import { percentOf, shouldReport } from './exportProgress'

describe('export progress', () => {
  it('is a whole percent of the announced length and never above 100', () => {
    expect(percentOf(250, 1000)).toBe(25)
    expect(percentOf(1500, 1000)).toBe(100)
  })

  it('is indeterminate without a length', () => {
    expect(percentOf(250, null)).toBeNull()
    expect(percentOf(250, 0)).toBeNull()
  })

  it('reports only when the shown percent changes', () => {
    expect(shouldReport(25, 25)).toBe(false)
    expect(shouldReport(25, 26)).toBe(true)
    expect(shouldReport(null, null)).toBe(false)
  })
})
