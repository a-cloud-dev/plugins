import { describe, expect, it } from 'vitest'
import { addressLines, companyLine, initialsOf, listName, telHref, websiteHref } from './display'

describe('display helpers', () => {
  it('builds initials from the first and last word', () => {
    expect(initialsOf('Ada King Lovelace')).toBe('AL')
    expect(initialsOf('ada')).toBe('A')
    expect(initialsOf('')).toBe('?')
  })

  it('falls back to company, email and phone when a card has no name', () => {
    expect(listName({ fullName: '', organization: 'Acme', email: null, phone: null })).toBe('Acme')
    expect(listName({ fullName: ' ', organization: '', email: 'a@b.de', phone: '1' })).toBe('a@b.de')
  })

  it('joins job title and company', () => {
    expect(companyLine('Acme', 'CTO')).toBe('CTO, Acme')
    expect(companyLine('Acme', '')).toBe('Acme')
  })

  it('makes link targets', () => {
    expect(telHref('+49 (170) 123-45')).toBe('tel:+4917012345')
    expect(websiteHref('example.com')).toBe('https://example.com')
    expect(websiteHref('http://x.de')).toBe('http://x.de')
    expect(websiteHref('javascript:alert(1)')).toBeUndefined()
    expect(websiteHref('data:text/html,x')).toBeUndefined()
  })

  it('writes an address as lines', () => {
    expect(addressLines({ street: 'Weg 1', locality: 'Berlin', region: '', postalCode: '10115', country: 'DE' })).toEqual(['Weg 1', '10115 Berlin', 'DE'])
  })
})
