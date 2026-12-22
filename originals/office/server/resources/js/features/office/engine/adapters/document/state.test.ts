import { describe, expect, test } from 'vitest'
import { fontName, fontSize, highlightName, textColor } from './state'

describe('document formatting state readers', () => {
  test('reads font name, size, text color and highlight with clean defaults', () => {
    expect(fontName({})).toBe('Inter')
    expect(fontName({ format: { font: 'Source Sans 3' } })).toBe('Source Sans 3')
    expect(fontSize({})).toBe(11)
    expect(fontSize({ format: { size: 14.4 } })).toBe(14)
    expect(textColor({ format: { color: 'auto' } })).toBeNull()
    expect(textColor({ format: { color: '5e6ad2' } })).toBe('#5e6ad2')
    expect(textColor({ format: { color: '#1f2023' } })).toBe('#1f2023')
    expect(highlightName({ format: { highlight: null } })).toBeNull()
    expect(highlightName({ format: { highlight: 'none' } })).toBeNull()
    expect(highlightName({ format: { highlight: 'yellow' } })).toBe('yellow')
  })
})
