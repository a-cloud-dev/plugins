import { expect, test } from 'vitest'
import { copiedAs, isPlain, listed, lossWords } from './keeping.ts'

test('what gets lost is named with its number', () => {
  expect(lossWords({ kind: 'pivots', count: 2 })).toEqual(['2 pivot tables', '2 PivotTables'])
  expect(lossWords({ kind: 'pictures', count: 1 })).toEqual(['1 picture', '1 Bild'])
  expect(lossWords({ kind: 'macros', count: 1 })).toEqual(['the macros', 'die Makros'])
  expect(listed(['1 Bild', '2 Formen', 'die Makros'], 'und')).toBe('1 Bild, 2 Formen und die Makros')
})

test('files that cannot be written go on as a workbook or presentation', () => {
  expect(copiedAs('Budget.ODS')).toBe('xlsx')
  expect(copiedAs('Vortrag.pptm')).toBe('pptx')
  expect(copiedAs('Bericht.docx')).toBe('')
  expect(isPlain('liste.csv')).toBe(true)
  expect(isPlain('liste.xlsx')).toBe(false)
})
