import { expect, test } from 'vitest'
import { linesOf, ownChord } from './chords.ts'
import { LAST_COL, LAST_ROW } from './names.ts'

const held = { key: '', code: '', ctrlKey: true, metaKey: false, shiftKey: false, altKey: false }
const cell = { ranges: [[2, 2, 2, 2]] as const, inTable: false }
const pressed = (key: string, more: object = {}, locale: 'en' | 'de' = 'de', chosen: Parameters<typeof linesOf>[1] = cell) => ownChord({ ...held, key, ...more }, locale, () => chosen)

test('the keys of Excel do in a sheet what they do there, on a German keyboard too', () => {
  expect(pressed('!', { code: 'Digit1', shiftKey: true })?.params).toEqual({ format: '#,##0.00' })
  expect(pressed('%', { code: 'Digit5', shiftKey: true })?.id).toBe('home.percent')
  expect(pressed('5', { code: 'Digit5' })?.id).toBe('home.strikethrough')
  expect(pressed('F', { shiftKey: true })?.id).toBe('home.bold')
  expect(pressed('F', { shiftKey: true }, 'en')?.id).toBe('ui.formatCells')
  expect(pressed('F5', { ctrlKey: false })?.id).toBe('ui.goTo')
  expect(pressed('b')).toBeNull()
})

test('plus and minus ask about cells, whole rows and columns go at once', () => {
  expect(pressed('-')?.id).toBe('ui.deleteCells')
  expect(pressed('+')?.id).toBe('ui.insertCells')
  expect(pressed('+', { shiftKey: true, code: 'Equal' })?.id).toBe('ui.insertCells')
  expect(pressed('-', {}, 'de', { ...cell, ranges: [[3, 0, 4, LAST_COL]] })?.id).toBe('home.deleteRows')
  expect(pressed('+', {}, 'de', { ...cell, ranges: [[0, 1, LAST_ROW, 1]] })?.id).toBe('home.insertColumns')
  expect(pressed('-', {}, 'de', { ...cell, inTable: true })?.id).toBe('home.deleteRows')
})
