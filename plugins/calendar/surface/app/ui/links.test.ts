import { expect, test } from 'vitest'
import { canOpen, piecesOf } from './links'

test('addresses are found without the marks after them', () => {
  expect(piecesOf('Room 4 (https://meet.example/abc).')).toEqual([
    { text: 'Room 4 (', isLink: false },
    { text: 'https://meet.example/abc', isLink: true },
    { text: ').', isLink: false },
  ])
  expect(piecesOf('No link')).toEqual([{ text: 'No link', isLink: false }])
})

test('only addresses the host opens are offered as links', () => {
  expect(['https://meet.example.test/a', 'mailto:mia@example.test', 'tel:+49301234'].every(canOpen)).toBe(true)
  expect(['http://example.test', 'javascript:alert(1)', 'example.test'].some(canOpen)).toBe(false)
})
