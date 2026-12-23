import { expect, test } from 'vitest'
import { dataOf, numberOf } from './DataGrid.tsx'

test('numbers are read in both ways of writing', () => {
  expect(numberOf('1.234,5')).toBe(1234.5)
  expect(numberOf('1,234.5')).toBe(1234.5)
  expect(numberOf('4,3')).toBe(4.3)
  expect(numberOf('4.3')).toBe(4.3)
  expect(numberOf(' ')).toBeNull()
  expect(numberOf('viel')).toBeNull()
})

test('a sheet becomes categories and series', () => {
  expect(dataOf([['', 'Umsatz', 'Kosten'], ['Q1', '3', '2'], ['Q2', '4,5', '']])).toEqual({ categories: ['Q1', 'Q2'], series: [{ name: 'Umsatz', values: [3, 4.5] }, { name: 'Kosten', values: [2, null] }] })
})
