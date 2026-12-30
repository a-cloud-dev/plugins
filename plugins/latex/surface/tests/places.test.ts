import { expect, test } from 'vitest'
import { troublesIn } from '../tex/log.ts'
import { lineNow, placeOfNear } from '../tex/places.ts'
import { plainly } from '../tex/plain.ts'

test('an error is marked at the word where TeX stopped, not at the last one that looks the same', () => {
  expect(placeOfNear('We \\foo and again \\foo here', 'We \\foo', '\\foo')).toBe(3)
  expect(placeOfNear('We \\foo and again \\foo here', '...oo and again \\foo', '\\foo')).toBe(18)
  expect(placeOfNear('Something else', 'We \\foo', '\\foo')).toBe(-1)
})

test('an error stays at its line when lines came in above while the pages were set', () => {
  const before = ['a', 'b', 'wrong', 'c']
  expect(lineNow(before, before, 3)).toBe(3)
  expect(lineNow(before, ['new', 'a', 'b', 'wrong', 'c'], 3)).toBe(4)
  expect(lineNow(before, ['a', 'b', 'right', 'c'], 3)).toBe(3)
  expect(lineNow(['', '', 'x', ''], ['', '', '', 'x', ''], 2)).toBe(2)
})

test('the end of a run that broke off is said in plain words', () => {
  const [only] = troublesIn('(./main.tex\n!  ==> Fatal error occurred, no output PDF file produced!\n')
  expect(only && plainly(only)?.[0]).toContain('The typesetting stopped here.')
})
