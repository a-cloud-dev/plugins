import { describe, expect, it } from 'vitest'
import { parseBirthday, yearlessInput } from './birthday'

describe('birthday input', () => {
  it('turns a day and month into the yearless form and keeps full dates', () => {
    expect(parseBirthday('12.4.')).toBe('--04-12')
    expect(parseBirthday('04-12')).toBe('--04-12')
    expect(parseBirthday('1990-04-12')).toBe('1990-04-12')
  })

  it('empties on blank text and rejects nonsense', () => {
    expect(parseBirthday('  ')).toBeNull()
    expect(parseBirthday('13-40')).toBeUndefined()
    expect(parseBirthday('soon')).toBeUndefined()
  })

  it('shows a yearless birthday as month and day', () => {
    expect(yearlessInput('--0412')).toBe('04-12')
    expect(yearlessInput('--04-12')).toBe('04-12')
    expect(yearlessInput('--0412', 'de')).toBe('12.04.')
  })
})
