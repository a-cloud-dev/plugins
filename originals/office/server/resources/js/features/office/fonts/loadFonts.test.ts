import { describe, expect, test } from 'vitest'
import { fontCatalogue } from './loadFonts'

describe('font catalogue', () => {
  test('has the five document fonts first and every family once', () => {
    const catalogue = fontCatalogue()
    expect(catalogue.slice(0, 7).every((entry) => entry.group === 'standard')).toBe(true)
    expect(new Set(catalogue.map((entry) => entry.name)).size).toBe(catalogue.length)
    expect(catalogue.length).toBeGreaterThanOrEqual(31)
  })
})
