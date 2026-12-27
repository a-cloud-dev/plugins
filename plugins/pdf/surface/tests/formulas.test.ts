import { expect, test } from 'vitest'
import { formulaFrom, shownFormula } from '../pdf/formulas.ts'

test('a formula is written as people write it', () => {
  expect(formulaFrom('Preis × 1,19', ['Preis'])).toBe('Preis * 1.19')
  expect(formulaFrom('(Mit Steuer − Rabatt) : 2', ['Mit Steuer', 'Rabatt'])).toBe('(Mit\\ Steuer - Rabatt) / 2')
  expect(formulaFrom('Netto-Preis + Netto', ['Netto', 'Netto-Preis'])).toBe('Netto\\-Preis + Netto')
})

test('and shown again the same way', () => {
  expect(shownFormula('Mit\\ Steuer * 1.19', true)).toBe('Mit Steuer * 1,19')
  expect(shownFormula('Mit\\ Steuer * 1.19', false)).toBe('Mit Steuer * 1.19')
  expect(shownFormula('row.0.price + row.1.price', true)).toBe('row.0.price + row.1.price')
})
