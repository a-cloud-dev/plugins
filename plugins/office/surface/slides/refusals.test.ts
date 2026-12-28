import { expect, test } from 'vitest'
import { refusal } from './refusals.ts'

const german = (text: string): string => refusal(text)[1]

test('a chosen picture without an even background is not told to be chosen', () => {
  expect(german('invalid parameters for `picture.removeBackground`: no background found: select a picture whose edges show its background')).toBe('In diesem Bild ist kein einheitlicher Hintergrund zu finden.')
})

test('a picture that is too large for removing the background says what helps', () => {
  expect(german('invalid parameters for `picture.removeBackground`: 9000×9000 pixels is too large; compress the picture first')).toBe('Dieses Bild ist zu groß. Komprimiere es zuerst.')
})

test('without a chosen object it says to choose one', () => {
  expect(german('select a picture first')).toBe('Wähle zuerst ein Objekt aus.')
})
