import { expect, test } from 'vitest'
import { Pace, shownTime } from './pace.ts'

test('every slide gets the time it was shown, a slide seen twice the sum', () => {
  const pace = new Pace()
  pace.enter(0, 1000)
  pace.enter(0, 2000)
  pace.enter(1, 5000)
  pace.enter(0, 7000)
  expect([pace.slide(8000), pace.all(8000)]).toEqual([5000, 7000])
  expect(pace.steps(8400)).toEqual([
    ['transition.timing', { index: 0, after: 5000 }],
    ['transition.timing', { index: 1, after: 2000 }],
    ['show.setup', { useTimings: true }],
  ])
})

test('a pause counts nothing and holds over a change of the slide', () => {
  const pace = new Pace()
  pace.enter(0, 0)
  pace.hold(2000)
  expect([pace.held, pace.slide(9000)]).toEqual([true, 2000])
  pace.enter(1, 10000)
  expect([pace.held, pace.slide(12000)]).toEqual([true, 0])
  pace.hold(12000)
  expect([pace.held, pace.slide(13000), pace.all(13000)]).toEqual([false, 1000, 3000])
})

test('again starts the slide at zero and leaves the others', () => {
  const pace = new Pace()
  pace.enter(0, 0)
  pace.enter(1, 3000)
  pace.again(8000)
  expect([pace.slide(9000), pace.all(9000)]).toEqual([1000, 4000])
})

test('nothing shown changes nothing, a glance counts as one second', () => {
  expect(new Pace().steps(1000)).toEqual([])
  const pace = new Pace()
  pace.enter(2, 0)
  expect(pace.steps(100)[0]).toEqual(['transition.timing', { index: 2, after: 1000 }])
})

test('times read as minutes and seconds', () => {
  expect([0, 61_500, 3_725_000].map(shownTime)).toEqual(['00:00', '01:01', '1:02:05'])
})
