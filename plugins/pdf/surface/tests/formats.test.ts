import { expect, test } from 'vitest'
import { isRefusedValue, refusalOf, typed } from '../pdf/formats.ts'
import type { Rule } from '../pdf/model.ts'

const rule = (parts: Partial<Rule>): Rule => ({ kind: 'number', pattern: null, comma: false, least: null, most: null, decimals: 2, unit: '', ahead: false, ...parts })

test('a number is written with a comma where the form reads it so', () => {
  const of = (value: string, comma: boolean) => typed({ value: [value], rule: rule({ comma }) })

  expect([of('1200.5', true), of('-0.25', true), of('1200', true), of('1200.5', false)]).toEqual(['1200,5', '-0,25', '1200', '1200.5'])
  expect(typed({ value: ['3.2.2026'], rule: rule({ kind: 'date', comma: true }) })).toBe('3.2.2026')
  expect(of('299.96999999999997', true)).toBe('299,97')
  expect(typed({ value: ['299.96999999999997'], rule: null })).toBe('299.96999999999997')
  expect(typed({ value: [], rule: null })).toBe('')
})

test('a refusal says in both languages what belongs there', () => {
  const said = (parts: Partial<Rule>, cause: string) => refusalOf({ name: 'Tag', hint: null, rule: rule(parts) }, 'abc', cause)

  expect(said({ kind: 'date', pattern: 'dd.mm.yyyy' }, 'format: x')).toEqual(['“abc” does not fit into “Tag”. It takes a date such as DD.MM.YYYY. The field was left as it was.', '„abc“ passt nicht in „Tag“. Dorthin gehört ein Datum wie TT.MM.JJJJ. Das Feld blieb, wie es war.'])
  expect(said({ least: 1, most: 99 }, 'range: x')[1]).toContain('eine Zahl von 1 bis 99')
  expect(said({ least: 0.5, comma: true }, 'range: x')[1]).toContain('eine Zahl ab 0,5')
  expect(said({}, 'format: x')[0]).toContain('a number')
  expect([isRefusedValue('format: x'), isRefusedValue('failed: format: x'), isRefusedValue(null)]).toEqual([true, false, false])
})
