import { expect, test } from 'vitest'
import { colourParam, themedRows } from './colours.tsx'

test('a chosen colour is sent as the deck keeps it', () => {
  expect(colourParam('5E6AD2')).toBe('#5E6AD2')
  expect(colourParam('accent1')).toBe('accent1')
  expect(colourParam('accent1|40')).toEqual({ scheme: 'accent1', lumMod: 60, lumOff: 40 })
  expect(colourParam('accent1|-25')).toEqual({ scheme: 'accent1', lumMod: 75 })
})

test('white only gets darker and black only lighter', () => {
  const rows = themedRows(['FFFFFF', '000000', 'EEECE1', '1F497D', '5E6AD2'])
  expect(rows).toHaveLength(6)
  expect(rows.slice(1).every((row) => row[0]?.[0].includes('|-'))).toBe(true)
  expect(rows.slice(1).every((row) => !row[1]?.[0].includes('|-'))).toBe(true)
  expect(rows[1]?.[4]?.[1]).toBe('DFE1F6')
})
