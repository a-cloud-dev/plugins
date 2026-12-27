import { expect, test } from 'vitest'
import { lacksBleed, PRESS, quieted, verdict } from '../pdf/press.ts'
import type { Judged } from '../pdf/rules.ts'

const judged = (rule: string, status: Judged['status']): Judged => ({ rule, status, count: 0, places: [] })

test('the verdict names what spoils the print first', () => {
  expect(verdict([judged('fonts', 'failed'), judged('trim', 'manual')])[0]).toBe('One thing would spoil the print.')
  expect(verdict([judged('fonts', 'passed'), judged('trim', 'manual')])[1]).toContain('nichts im Weg')
  expect(verdict([judged('fonts', 'passed')])[0]).toBe('Ready for the printer.')
})

test('every rule of the print check has words in both languages', () => {
  for (const { words, help } of Object.values(PRESS)) for (const said of [...words, ...help]) expect(said.length).toBeGreaterThan(5)
})

test('pages are not listed when the cutting edge is missing on all of them', () => {
  const rule: Judged = { rule: 'trim', status: 'manual', count: 2, places: [{ page: 0, box: null }, { page: 1, box: null }] }
  expect(quieted([rule], 2)[0]?.places).toEqual([])
  expect(quieted([{ ...rule, rule: 'screen' }], 2)[0]?.places).toEqual([])
  expect(quieted([{ ...rule, rule: 'thin' }], 2)[0]?.places).toHaveLength(2)
  expect(quieted([rule], 3)[0]?.places).toHaveLength(2)
})

test('bleed is offered where it is missing and set at once where it is too narrow', () => {
  expect(lacksBleed([judged('bleed', 'failed'), judged('trim', 'passed')])).toBe('narrow')
  expect(lacksBleed([judged('bleed', 'passed'), judged('trim', 'manual')])).toBe('unset')
  expect(lacksBleed([judged('bleed', 'passed'), judged('trim', 'passed')])).toBe('no')
})
