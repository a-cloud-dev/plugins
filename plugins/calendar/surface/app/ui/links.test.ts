import { expect, test } from 'vitest'
import { piecesOf } from './links'

test('addresses are found without the marks after them', () => {
  expect(piecesOf('Room 4 (https://meet.example/abc).')).toEqual([
    { text: 'Room 4 (', isLink: false },
    { text: 'https://meet.example/abc', isLink: true },
    { text: ').', isLink: false },
  ])
  expect(piecesOf('No link')).toEqual([{ text: 'No link', isLink: false }])
})
