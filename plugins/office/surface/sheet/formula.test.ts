import { expect, test } from 'vitest'
import { callAt, canPoint, closed, references, turnAbsolute, wordAt } from './formula.ts'
import { areaName, areaOf, letters, sheetPrefix } from './names.ts'

test('columns are named as in every spreadsheet', () => {
  expect([0, 25, 26, 701, 702, 16_383].map(letters)).toEqual(['A', 'Z', 'AA', 'ZZ', 'AAA', 'XFD'])
  expect(areaName([0, 1, 1_048_575, 3])).toBe('B:D')
  expect(areaName([1, 0, 4, 16_383])).toBe('2:5')
  expect(areaOf('$C$3:A1')).toEqual([0, 0, 2, 2])
  expect(areaOf('B:D')).toEqual([0, 1, 1_048_575, 3])
  expect(sheetPrefix('Plan 2')).toBe("'Plan 2'!")
  expect(sheetPrefix('Übersicht')).toBe('Übersicht!')
})

test('references are found, words and texts are not', () => {
  const found = references('=SUMME(B2:B9;\'Jahr 1\'!$C$4)+LOG10(A1)&"C3"')
  expect(found.map(({ sheet, area }) => [sheet, areaName(area)])).toEqual([
    [null, 'B2:B9'],
    ['Jahr 1', 'C4'],
    [null, 'A1'],
  ])
  expect(references('A1 is a cell')).toEqual([])
})

test('a click adds a cell only where one may stand', () => {
  expect(canPoint('=', 1, true)).toBe(true)
  expect(canPoint('=SUMME(', 7, true)).toBe(true)
  expect(canPoint('=SUMME(A1;', 10, true)).toBe(true)
  expect(canPoint('=1,', 3, true)).toBe(false)
  expect(canPoint('=IF(A1,', 7, false)).toBe(true)
  expect(canPoint('=A1', 3, true)).toBe(false)
  expect(canPoint('="a+', 4, true)).toBe(false)
  expect(canPoint('Sum+', 4, true)).toBe(false)
})

test('F4 goes round the four ways to fix a cell', () => {
  let held = { text: '=B2*2', caret: 3 }
  const seen: string[] = []
  for (let time = 0; time < 4; time += 1) {
    held = turnAbsolute(held.text, held.caret) ?? held
    seen.push(held.text)
  }
  expect(seen).toEqual(['=$B$2*2', '=B$2*2', '=$B2*2', '=B2*2'])
})

test('the function being written is known', () => {
  expect(wordAt('=SVER', 5)).toEqual({ word: 'SVER', from: 1 })
  expect(wordAt('=SUMME(', 7)).toBeNull()
  expect(callAt('=WENN(A1>2;SUMME(B1;B2);', 24, true)).toEqual({ name: 'WENN', argument: 2 })
  expect(callAt('=SUM(A1,(2+', 11, false)).toEqual({ name: 'SUM', argument: 1 })
})

test('a forgotten bracket is closed', () => {
  expect(closed('=SUM(A1:A3')).toBe('=SUM(A1:A3)')
  expect(closed('=SUM(A1,')).toBe('=SUM(A1,')
  expect(closed('(open')).toBe('(open')
})
