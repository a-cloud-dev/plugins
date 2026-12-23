import { expect, test } from 'vitest'
import { makeFormatter } from '../schedule/format'
import { parseClockText } from './dateText'

const HALF_PAST_TWO = 14 * 60 + 30

test.each(['en', 'de'])('the field reads back what the grid shows in %s', (locale) => {
  const { timeIn, hour12 } = makeFormatter(locale, 'UTC')
  for (const minutes of [0, 15, 719, 720, 735, HALF_PAST_TWO, 1439]) {
    expect(parseClockText(timeIn(Date.UTC(2024, 0, 1, 0, minutes), 'UTC'), hour12, null)).toBe(minutes)
  }
})

test('both clocks can be typed', () => {
  expect(parseClockText('14:30', true, null)).toBe(HALF_PAST_TWO)
  expect(parseClockText('2.30p', true, null)).toBe(HALF_PAST_TWO)
  expect(parseClockText('2:30pm', false, null)).toBe(HALF_PAST_TWO)
  expect(parseClockText('9', false, HALF_PAST_TWO)).toBe(540)
})

test('without am or pm the time stays in the half of the day it was in', () => {
  expect(parseClockText('3', true, HALF_PAST_TWO)).toBe(900)
  expect(parseClockText('3', true, 600)).toBe(180)
})

test('what is no time is refused', () => {
  for (const text of ['', 'x', '25', '13 pm', '9:75']) expect(parseClockText(text, true, null)).toBeNull()
})
