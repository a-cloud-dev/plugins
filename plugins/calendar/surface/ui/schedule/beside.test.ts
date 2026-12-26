import { expect, test } from 'vitest'
import { besideEntry, isTooWide } from './beside'

const block = (left: number, width: number) => ({ getBoundingClientRect: () => ({ left, right: left + width, width, top: 90 }) }) as Element
const point = { x: 5, y: 6 }

test('a card stands beside its event, on the side with room', () => {
  expect(besideEntry(block(100, 120), point, 1000)).toEqual({ x: 228, y: 90, side: 'right' })
  expect(besideEntry(block(800, 120), point, 1000)).toEqual({ x: 792, y: 90, side: 'left' })
})

test('an event as wide as the page is opened where it was pressed', () => {
  expect(besideEntry(block(0, 900), point, 1000)).toEqual(point)
  expect(besideEntry(null, point, 1000)).toEqual(point)
})

test('a column of the whole page leaves no room beside it', () => {
  expect(isTooWide(320, 375)).toBe(true)
  expect(isTooWide(170, 1440)).toBe(false)
})
