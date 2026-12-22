import { describe, expect, test } from 'vitest'
import { excerpt, highlightParts, termState, trimTerm } from './search'

describe('room search text', () => {
  test('a term is trimmed and needs two characters', () => {
    expect(trimTerm('  design   review ')).toBe('design review')
    expect(termState(' a ')).toBe('short')
    expect(termState('ab')).toBe('ready')
  })

  test('every occurrence is marked regardless of case and special characters are literal', () => {
    expect(highlightParts('Plan the plan (v1.0)', 'plan').map((part) => [part.text, part.hit])).toEqual([['Plan', true], [' the ', false], ['plan', true], [' (v1.0)', false]])
    expect(highlightParts('cost: 5+5=10', '5+5').filter((part) => part.hit).map((part) => part.text)).toEqual(['5+5'])
  })

  test('a term that is too short marks nothing', () => {
    expect(highlightParts('anything', 'a')).toEqual([{ text: 'anything', hit: false }])
  })

  test('a long message is cut around the first hit with ellipses', () => {
    const body = `${'x'.repeat(200)} needle ${'y'.repeat(200)}`
    const cut = excerpt(body, 'needle')
    expect(cut.startsWith('…')).toBe(true)
    expect(cut.endsWith('…')).toBe(true)
    expect(cut).toContain('needle')
    expect(cut.length).toBeLessThan(body.length)
    expect(excerpt('short text', 'text')).toBe('short text')
  })
})
