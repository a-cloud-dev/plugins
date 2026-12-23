import { expect, test } from 'vitest'
import { Typed } from './keys.ts'

test('a number and Enter jump to that slide', () => {
  const typed = new Typed()
  expect(typed.read({ key: '1', held: false }, 19)).toBeNull()
  expect(typed.read({ key: '2', held: false }, 19)).toBeNull()
  expect(typed.read({ key: 'Enter', held: false }, 19)).toEqual({ step: 'to', value: 11 })
  expect(typed.read({ key: 'Enter', held: false }, 19)).toEqual({ step: 'next' })
})

test('a number past the end stops at the last slide', () => {
  const typed = new Typed()
  typed.read({ key: '9', held: false }, 5)
  expect(typed.read({ key: 'Enter', held: false }, 5)).toEqual({ step: 'to', value: 5 })
})

test('Ctrl+P takes the pen and P goes back', () => {
  const typed = new Typed()
  expect(typed.read({ key: 'p', held: true }, 5)).toEqual({ pen: 'pen' })
  expect(typed.read({ key: 'P', held: false }, 5)).toEqual({ step: 'back' })
})
