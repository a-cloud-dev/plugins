import { describe, expect, it } from 'vitest'
import { birthdayText, labelText } from './labels'

describe('labels', () => {
  it('translates known types and prettifies custom ones', () => {
    const say = (key: string) => `[${key}]`
    expect(labelText('cell', say)).toBe('[con.type.mobile]')
    expect(labelText('Work', say)).toBe('[con.type.work]')
    expect(labelText('weekend house', say)).toBe('Weekend house')
    expect(labelText('', say)).toBe('[con.type.other]')
  })

  it('writes birthdays with and without a year', () => {
    expect(birthdayText('1990-03-05', 'en')).toBe('March 5, 1990')
    expect(birthdayText('--03-05', 'en')).toBe('March 5')
    expect(birthdayText('garbage', 'en')).toBe('garbage')
  })
})
