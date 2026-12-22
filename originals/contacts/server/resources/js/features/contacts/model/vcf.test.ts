import { describe, expect, it } from 'vitest'
import { countCards, splitCards } from './vcf'

const card = (name: string) => `BEGIN:VCARD\r\nVERSION:3.0\r\nFN:${name}\r\nEND:VCARD\r\n`

describe('vcf', () => {
  it('counts cards', () => {
    expect(countCards(card('a') + card('b'))).toBe(2)
    expect(countCards('hello')).toBe(0)
  })

  it('splits a long file into parts that keep every card whole', () => {
    const text = [1, 2, 3, 4, 5].map((n) => card(`P${n}`)).join('')
    const parts = splitCards(text, 2)
    expect(parts).toHaveLength(3)
    expect(parts.map(countCards)).toEqual([2, 2, 1])
    expect(parts.join('')).toBe(text)
  })

  it('ignores a byte order mark and text before the first card', () => {
    expect(splitCards(`${String.fromCharCode(0xfeff)}junk\n${card('a')}`, 10).map(countCards)).toEqual([1])
  })

  it('returns nothing for a file without cards', () => {
    expect(splitCards('just text', 10)).toEqual([])
  })
})
