import { expect, test } from 'vitest'
import { countries, homeCountry } from './countries'

test('countries stand in the order of the language they are read in', () => {
  const german = countries('de')
  const labels = german.map(({ label }) => label)
  expect(labels).toContain('Deutschland')
  expect(labels.indexOf('Österreich')).toBeLessThan(labels.indexOf('Polen'))
  expect(countries('en').find(({ value }) => value === 'DE')?.label).toBe('Germany')
  expect(new Set(german.map(({ value }) => value)).size).toBe(german.length)
})

test('the country to begin with is that of the zone, else of the language', () => {
  expect(homeCountry(['en-US'], 'Europe/Berlin')).toBe('DE')
  expect(homeCountry(['en', 'en-US'], 'America/New_York')).toBe('US')
  expect(homeCountry(['en'], 'UTC')).toBe('')
})
