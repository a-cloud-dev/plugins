import { expect, test } from 'vitest'
import { spotOf, type Room } from './spot.ts'

const phone = { width: 375, height: 812 }
const at = (left: number, top: number, width: number, height: number): Room => ({ left, top, right: left + width, bottom: top + height, width, height })
const long = at(0, 0, 340, 2000)

test('a list opens below its button when there is room', () => {
  expect(spotOf(at(20, 100, 60, 30), at(0, 0, 200, 300), phone)).toEqual({ left: 20, top: 132, maxHeight: 672 })
})

test('a list without room below opens above its button', () => {
  expect(spotOf(at(20, 700, 60, 30), at(0, 0, 200, 300), phone)).toEqual({ left: 20, top: 398, maxHeight: 300 })
})

test('a list too long for either side takes the side with more room', () => {
  expect(spotOf(at(170, 700, 60, 60), long, phone)).toEqual({ left: 27, top: 8, maxHeight: 690 })
  expect(spotOf(at(170, 60, 60, 60), long, phone)).toEqual({ left: 27, top: 122, maxHeight: 682 })
})

test('a list beside its entry moves up until it ends in the window', () => {
  expect(spotOf(at(20, 700, 60, 30), at(0, 0, 200, 300), phone, true)).toEqual({ left: 80, top: 504, maxHeight: 300 })
  expect(spotOf(at(20, 700, 60, 30), long, phone, true)).toEqual({ left: 27, top: 8, maxHeight: 796 })
})
