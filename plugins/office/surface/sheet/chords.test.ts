import { expect, test } from 'vitest'
import { lineChord, linesOf, ownChord } from './chords.ts'
import { LAST_COL, LAST_ROW } from './names.ts'

const held = { key: '', code: '', ctrlKey: true, metaKey: false, shiftKey: false, altKey: false }
const cell = { ranges: [[2, 2, 2, 2]] as const, inTable: false }
const pressed = (key: string, more: object = {}, locale: 'en' | 'de' = 'de') => ownChord({ ...held, key, ...more }, locale)
const lines = (key: string, more: object = {}, chosen: Parameters<typeof linesOf>[1] = cell) => {
  const what = lineChord({ ...held, key, ...more })
  return what && linesOf(what, chosen)
}

test('the keys of Excel do in a sheet what they do there, on a German keyboard too', () => {
  expect(pressed('!', { code: 'Digit1', shiftKey: true })?.params).toEqual({ format: '#,##0.00' })
  expect(pressed('%', { code: 'Digit5', shiftKey: true })?.id).toBe('home.percent')
  expect(pressed('5', { code: 'Digit5' })?.id).toBe('home.strikethrough')
  expect(pressed('F', { shiftKey: true })?.id).toBe('home.bold')
  expect(pressed('F', { shiftKey: true }, 'en')?.id).toBe('ui.formatCells')
  expect(pressed('F5', { ctrlKey: false })?.id).toBe('ui.goTo')
  expect(pressed('b')).toBeNull()
  expect(pressed(',')).toEqual({ id: 'ui.above', params: undefined })
  expect(pressed(';', { shiftKey: true })?.params).toEqual({ value: true })
  expect(pressed(';', {}, 'en')).toBeNull()
  expect(pressed("'", {}, 'en')?.id).toBe('ui.above')
  expect(pressed('"', { shiftKey: true, code: 'Digit2' })?.params).toEqual({ value: true })
})

test('plus and minus ask about cells, whole rows and columns go at once', () => {
  expect(lines('-')).toBe('ui.deleteCells')
  expect(lines('+')).toBe('ui.insertCells')
  expect(lines('+', { shiftKey: true, code: 'Equal' })).toBe('ui.insertCells')
  expect(lines('-', {}, { ...cell, ranges: [[3, 0, 4, LAST_COL]] })).toBe('home.deleteRows')
  expect(lines('+', {}, { ...cell, ranges: [[0, 1, LAST_ROW, 1]] })).toBe('home.insertColumns')
  expect(lines('-', {}, { ...cell, inTable: true })).toBe('home.deleteRows')
})
