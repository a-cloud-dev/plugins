import { expect, test } from 'vitest'
import { snippet } from './panes/Find.tsx'

test('a hit is shown with the words around it', () => {
  expect(snippet('Erste Zeile\nEin Gedanke, der im Gedächtnis bleibt', { para: 1, start: 4, end: 11 })).toEqual(['Ein ', 'Gedanke', ', der im Gedächtnis bleibt'])
})

test('a hit far into a line is cut in front', () => {
  expect(snippet('0123456789012345678901234567890', { para: 0, start: 20, end: 21 })[0]).toBe('…234567890123456789')
})
