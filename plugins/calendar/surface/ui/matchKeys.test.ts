import { expect, test } from 'vitest'
import { stepOf } from './matchKeys'

test('Enter in the field takes the first match', () => {
  expect(stepOf('Enter', -1, 3, true)).toEqual({ kind: 'pick' })
})

test('Enter without a match is held back, so a half written name does not save the event', () => {
  expect(stepOf('Enter', -1, 0, true)).toEqual({ kind: 'nothing' })
})

test('Enter in an empty field is left to the window', () => {
  expect(stepOf('Enter', -1, 0, false)).toBeNull()
})

test('the arrows go through the matches and back into the field', () => {
  expect(stepOf('ArrowDown', -1, 2, true)).toEqual({ kind: 'match', index: 0 })
  expect(stepOf('ArrowDown', 1, 2, true)).toEqual({ kind: 'match', index: 1 })
  expect(stepOf('ArrowUp', 1, 2, true)).toEqual({ kind: 'match', index: 0 })
  expect(stepOf('ArrowUp', 0, 2, true)).toEqual({ kind: 'field' })
  expect(stepOf('ArrowDown', -1, 0, true)).toBeNull()
})
